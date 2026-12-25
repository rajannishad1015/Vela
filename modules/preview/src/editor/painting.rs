use super::*;
mod workspace;
use egui::{Align2, FontId, Painter, TextureHandle};
use vela_mcp::{geometry::Geometry, surface::Image};
type Uv = [f32; 2];
const SWATCHES: [[u8; 3]; 8] = [
    [255, 180, 55],
    [255, 95, 79],
    [247, 236, 207],
    [39, 228, 187],
    [28, 137, 153],
    [31, 62, 99],
    [148, 116, 241],
    [25, 31, 49],
];
pub(super) struct Stroke {
    in_uv: bool,
    paths: Vec<Vec<Uv>>,
    screen: Vec<Vec<P>>,
    gap: bool,
    island: usize,
    count: usize,
}
pub(crate) struct Painting {
    pub(crate) ws: workspace::Workspace,
    pub open: bool,
    pub atlas: bool,
    pub custom: bool,
    stroke: Option<Stroke>,
    pub uv_rect: Rect,
    view: Rect,
    full: Rect,
    padding: f32,
    radius: f32,
    hardness: f32,
    opacity: f32,
    color: [u8; 3],
    size: u32,
    show_edges: bool,
    texture: Option<TextureHandle>,
    cached: Option<u64>,
    proj: Vec<Point>,
    projected: Option<(Mat4, Rect)>,
}
impl Default for Painting {
    fn default() -> Self {
        Self {
            ws: Default::default(),
            open: false,
            atlas: false,
            custom: false,
            stroke: None,
            uv_rect: Rect::NOTHING,
            view: Rect::NOTHING,
            full: Rect::NOTHING,
            padding: 0.06,
            radius: 10.,
            hardness: 0.85,
            opacity: 1.,
            color: SWATCHES[0],
            size: 512,
            show_edges: true,
            texture: None,
            cached: None,
            proj: vec![],
            projected: None,
        }
    }
}
fn base(r: &Renderer, id: u64) -> Option<&Image> {
    let n = &r.nodes[&id];
    n.mat
        .and_then(|k| r.nodes[&k].surface.as_ref())
        .and_then(|s| s.base_map.as_deref())
}
fn mapped(r: &Renderer, id: u64) -> bool {
    r.nodes[&id]
        .mat
        .and_then(|k| r.nodes[&k].surface.as_ref())
        .is_some_and(|s| s.mapped())
}
fn mapping(r: &Renderer, id: u64) -> (V2, V2) {
    r.nodes[&id]
        .mat
        .and_then(|i| r.nodes[&i].surface.as_ref())
        .map(|s| (V2::from(s.uv_scale), V2::from(s.uv_offset)))
        .unwrap_or((V2::splat(1.), V2::ZERO))
}
fn location(rect: Rect, uv: Uv) -> P {
    rect.min + rect.size() * V2::new(uv[0], 1. - uv[1])
}
fn hit(g: &Geometry, screen: &[Point], cursor: P) -> Option<(V2, usize)> {
    let mut result = None;
    let mut near = 0.;
    for t in g.indices.chunks_exact(3) {
        let [a, b, c] = [t[0], t[1], t[2]].map(|i| screen[i as usize]);
        if a.w * b.w * c.w <= 0. {
            continue;
        }
        let det = cross(b.p - a.p, c.p - a.p);
        if det.abs() < 1e-6 {
            continue;
        }
        let u = cross(cursor - a.p, c.p - a.p) / det;
        let v = cross(b.p - a.p, cursor - a.p) / det;
        if u < 0. || v < 0. || u + v > 1. {
            continue;
        }
        let weights = [(1. - u - v) * a.w, u * b.w, v * c.w];
        let w = weights.iter().sum::<f32>();
        if w > near {
            near = w;
            let mut uv = V2::ZERO;
            for j in 0..3 {
                uv += V2::from(g.uvs[t[j] as usize]) * weights[j]
            }
            result = Some((uv / w, t[0] as usize))
        }
    }
    result
}
impl Painting {
    pub fn close(&mut self) {
        self.ws.mode = 0;
        self.ws.drag = None;
        self.open = false;
        self.stroke = None;
        self.proj = vec![];
        self.projected = None;
        self.texture = None;
        self.cached = None;
        self.uv_rect = Rect::NOTHING;
    }
    pub fn invalidate(&mut self) {
        self.projected = None;
        self.stroke = None;
        self.cached = None
    }
    fn to_uv(&self, g: &Geometry, cursor: P, uv_view: bool, map: (V2, V2)) -> Option<(Uv, usize)> {
        if uv_view {
            if !self.uv_rect.contains(cursor) {
                return None;
            }
            let d = (cursor - self.uv_rect.min) / self.uv_rect.size();
            return Some(([d.x, 1. - d.y], 0));
        }
        if !self.view.contains(cursor) || self.proj.len() != g.vertices.len() || g.uvs.is_empty() {
            return None;
        }
        let (point, corner) = hit(g, &self.proj, cursor)?;
        let island = if self.atlas {
            let i = self
                .ws
                .offsets
                .partition_point(|&k| k <= corner)
                .saturating_sub(1);
            *self.ws.groups.get(i)?
        } else {
            0
        };
        if self.atlas && map == (V2::splat(1.), V2::ZERO) {
            return Some((
                point.clamp(V2::ZERO, V2::splat(1. - f32::EPSILON)).into(),
                island,
            ));
        }
        let s = point * map.0 + map.1;
        Some(([s.x.rem_euclid(1.), s.y.rem_euclid(1.)], island))
    }
}
impl Editor {
    pub fn painting(&self) -> bool {
        self.active() && self.paint.open
    }
    pub fn inking(&self) -> bool {
        self.paint.stroke.is_some() || self.paint.ws.drag.is_some()
    }
    pub fn stop_ink(&mut self) {
        self.paint.ws.drag = None;
        self.paint.stroke = None
    }
    pub(super) fn paint_mode(&mut self, on: bool) {
        self.clear();
        self.message.clear();
        if on {
            self.paint.open = true
        } else {
            self.paint.close()
        }
    }
    fn begin_unwrap(&mut self, replace: bool) {
        self.send(json!({"ui":if self.paint.ws.seams.is_empty(){"unwrap"}else{"unfold"},"padding":self.paint.padding,"replace_uv":replace}))
    }
    pub(super) fn uv_key(&mut self, r: &Renderer) {
        self.paint_mode(true);
        if self.paint.atlas || self.paint.custom || mapped(r, self.id.unwrap()) {
            if self.paint.atlas {
                self.paint.ws.mode = 1;
            }
            self.message.clear()
        } else {
            self.begin_unwrap(false)
        }
    }
    pub fn start_ink(&mut self, r: &Renderer, p: P) {
        if self.pending || self.confirm || !self.painting() {
            return;
        }
        if !self.paint.atlas && !self.paint.custom {
            self.message = "Unwrap first to create UV islands".into();
            return;
        }
        if self.paint.ws.mode != 0 {
            if mapping(r, self.id.unwrap()) == (V2::splat(1.), V2::ZERO) {
                self.uv_down(r, p)
            }
            return;
        }
        let in_uv = self.paint.uv_rect.contains(p);
        if !in_uv && !self.paint.view.contains(p) {
            return;
        }
        self.message.clear();
        self.paint.stroke = Some(Stroke {
            in_uv,
            paths: vec![],
            screen: vec![],
            gap: true,
            island: 0,
            count: 0,
        });
        self.ink(r, p)
    }
    pub fn ink(&mut self, r: &Renderer, p: P) {
        if self.paint.ws.drag.is_some() {
            self.uv_motion(p);
            return;
        }
        let Some(stroke) = self.paint.stroke.as_ref() else {
            return;
        };
        let id = self.id.unwrap();
        let map = mapping(r, id);
        let uv = self
            .paint
            .to_uv(r.nodes[&id].geo.as_ref().unwrap(), p, stroke.in_uv, map);
        let s = self.paint.stroke.as_mut().unwrap();
        let Some((uv, island)) = uv else {
            s.gap = true;
            return;
        };
        if s.count >= 2048 {
            return;
        }
        if let Some(&last) = s.paths.last().and_then(|v| v.last()) {
            if !s.in_uv && (s.island != island || (V2::from(uv) - V2::from(last)).length() > 0.35) {
                s.gap = true
            }
            if !s.gap && p.distance(*s.screen.last().unwrap().last().unwrap()) < 0.45 {
                return;
            }
        }
        if s.gap {
            if s.paths.len() >= 256 {
                return;
            }
            s.paths.push(vec![]);
            s.screen.push(vec![]);
            s.gap = false;
        }
        s.island = island;
        s.paths.last_mut().unwrap().push(uv);
        s.screen.last_mut().unwrap().push(p);
        s.count += 1;
    }
    pub fn finish_ink(&mut self, r: &Renderer, p: P) {
        self.ink(r, p);
        if self.paint.ws.drag.is_some() {
            self.uv_finish();
            return;
        }
        let Some(s) = self.paint.stroke.take() else {
            return;
        };
        if s.count == 0 {
            return;
        }
        let id = self.id.unwrap();
        let b = &self.paint;
        let [red, green, blue] = b.color;
        let clip = b.atlas && !b.ws.free && !s.in_uv && mapping(r, id) == (V2::splat(1.), V2::ZERO);
        let mut msg = json!({"ui":"paint","erase":b.ws.erase,"color":format!("#{red:02X}{green:02X}{blue:02X}"),"radius_px":b.radius,"hardness":b.hardness,"opacity":b.opacity,"paths":s.paths,"clip_islands":clip});
        if base(r, id).is_none() {
            msg["resolution"] = json!(b.size)
        }
        self.send(msg)
    }
    pub(super) fn paint_controls(&mut self, ui: &mut egui::Ui, r: &Renderer) {
        let id = self.id.unwrap();
        let image = base(r, id);
        let ready = self.paint.atlas || self.paint.custom;
        ui.spacing_mut().item_spacing.y = 3.;
        ui.horizontal(|ui| {
            ui.label(T::new("UV  /  PAINT").monospace().color(MINT));
            if ui.button("Back   P").clicked() {
                self.paint_mode(false)
            }
        });
        if !self.paint.open {
            return;
        }
        if self.uv_panel(ui, r) {
            return;
        }
        if !ready {
            ui.label("Mark seams in Edge mode, or use Auto for a per-face atlas.");
            return;
        }
        ui.horizontal(|ui| {
            ui.checkbox(&mut self.paint.show_edges, "UV edges");
            if ui
                .add_enabled(image.is_some(), egui::Button::new("Export PNG"))
                .clicked()
            {
                self.send(json!({"ui":"export_texture"}))
            }
        });
        ui.separator();
        if let Some(img) = image {
            ui.label(
                T::new(format!("BASE COLOR    {} × {}", img.width, img.height))
                    .monospace()
                    .color(DIM),
            );
        } else {
            ui.horizontal(|ui| {
                for s in [128, 256, 512, 1024] {
                    ui.spacing_mut().item_spacing.x = 2.;
                    ui.selectable_value(&mut self.paint.size, s, s.to_string());
                }
            });
        }
        self.layer_panel(ui, image.is_some());
        ui.separator();
        let b = &mut self.paint;
        ui.horizontal(|ui| {
            ui.color_edit_button_srgb(&mut b.color);
            let [a, c, d] = b.color;
            ui.label(T::new(format!("#{a:02X}{c:02X}{d:02X}")).monospace());
        });
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.;
            for rgb in SWATCHES {
                let (rect, res) = ui.allocate_exact_size(V2::splat(22.), egui::Sense::click());
                ui.painter()
                    .rect_filled(rect, 4., C::from_rgb(rgb[0], rgb[1], rgb[2]));
                if rgb == b.color {
                    ui.painter().circle_stroke(rect.center(), 5., (2., INK));
                }
                if res.clicked() {
                    b.color = rgb
                }
            }
        });
        ui.add(
            egui::Slider::new(&mut b.radius, 1.0..=96.)
                .step_by(1.)
                .text("Radius"),
        );
        ui.add(egui::Slider::new(&mut b.opacity, 0.01..=1.).text("Opacity"));
        ui.add(egui::Slider::new(&mut b.hardness, 0.0..=1.).text("Hardness"));
        ui.separator();
        ui.label(
            T::new("Drag on the model or the UV map. Release to apply. Esc cancels a stroke.")
                .color(DIM),
        );
        if !matches!(r.mode, 0 | 3) {
            ui.label(T::new("Use Studio or Dusk to see color.").color(GOLD));
        }
    }
    pub fn split(&mut self, frame: Rect) -> Rect {
        let side = (frame.width() * 0.412).min(frame.height() - 88.).max(30.);
        let left = Rect::from_min_max(
            frame.min,
            P::new(frame.right() - side - 40., frame.bottom()),
        );
        self.paint.uv_rect = Rect::from_center_size(
            P::new(frame.right() - side * 0.5 - 18., frame.center().y),
            V2::splat(side),
        );
        let width = (left.width() - 30.)
            .min((frame.height() - 66.) * 1.36)
            .max(1.);
        self.paint.view = Rect::from_center_size(left.center(), V2::new(width, width / 1.36));
        self.paint.full = Rect::from_center_size(
            left.center(),
            V2::new(width * 16. / (1.36 * 9.), width / 1.36),
        );
        self.paint.view
    }
    pub fn paint_overlay(&mut self, ctx: &egui::Context, p: &Painter, r: &Renderer, cursor: P) {
        let id = self.id.unwrap();
        let m = self.matrix(r);
        let g = r.nodes[&id].geo.as_ref().unwrap();
        let b = &mut self.paint;
        let rect = b.uv_rect;
        let map = mapping(r, id);
        let ready = b.atlas || b.custom;
        let img = base(r, id);
        let (w, h) = img.map(|i| (i.width, i.height)).unwrap_or((b.size, b.size));
        let label = if b.atlas {
            format!(
                "UV ATLAS   /   {} ISLANDS   /   {} SEAMS",
                b.ws.count(),
                b.ws.seams.len()
            )
        } else if b.custom {
            "UV MAP    /    CUSTOM".into()
        } else {
            "UV MAP".into()
        };
        p.text(
            rect.left_top() - V2::new(0., 9.),
            Align2::LEFT_BOTTOM,
            label,
            FontId::monospace(13.),
            MINT,
        );
        p.rect_filled(rect, 3., INK);
        let n = &r.nodes[&id];
        let rgb = n.mat.map(|k| r.nodes[&k].rgb).unwrap_or(n.rgb);
        let aspect = w as f32 / h as f32;
        let fit = Rect::from_center_size(
            rect.center(),
            V2::new(
                rect.width() * aspect.min(1.),
                rect.height() / aspect.max(1.),
            ),
        );
        b.uv_rect = fit;
        if !ready {
            p.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Press U to unwrap",
                FontId::proportional(17.),
                DIM,
            );
            return;
        }
        if b.projected != Some((m, b.full)) {
            b.proj.clear();
            b.proj
                .extend(g.vertices.iter().map(|v| project(m, b.full, v.as_vec3())));
            b.projected = Some((m, b.full));
        }
        if b.cached != Some(r.rev) {
            b.texture = img.and_then(|i| i.pixels().ok()).map(|mut rgba| {
                for a in rgba.iter_mut().skip(3).step_by(4) {
                    *a = 255
                }
                ctx.load_texture(
                    "UV base",
                    egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba),
                    egui::TextureOptions::LINEAR,
                )
            });
            b.cached = Some(r.rev)
        }
        if let Some(tex) = &b.texture {
            p.image(
                tex.id(),
                fit,
                Rect::from_min_max(P::ZERO, P::new(1., 1.)),
                C::WHITE,
            );
        } else {
            p.rect_filled(fit, 0., C::from_rgb(rgb[0], rgb[1], rgb[2]));
        }
        let uvp = p.with_clip_rect(fit);
        let editing = b.ws.mode != 0 && b.atlas && map == (V2::splat(1.), V2::ZERO);
        if editing {
            b.ws.draw(&uvp, fit, g, &self.mesh.uv_edges)
        } else if b.show_edges {
            let edges = if b.atlas {
                &self.mesh.uv_edges
            } else {
                &self.mesh.edges
            };
            for &[a, c] in edges {
                let at = |i: usize| {
                    let v = V2::from(g.uvs[i]) * map.0 + map.1;
                    location(fit, [v.x, v.y])
                };
                uvp.line_segment([at(a), at(c)], (1.2, C::from_white_alpha(165)));
            }
        }
        p.text(
            fit.left_bottom() + V2::new(0., 10.),
            Align2::LEFT_TOP,
            format!("{w} × {h}    /    sRGB"),
            FontId::monospace(12.),
            DIM,
        );
        if b.ws.mode != 0 {
            return;
        }
        let color = C::from_rgb(b.color[0], b.color[1], b.color[2]);
        let line = |paint: &Painter, pts: &[P], radius: f32| {
            if pts.len() > 1 {
                paint.add(egui::Shape::line(pts.to_vec(), (radius * 2., color)));
            }
            for &pt in pts {
                paint.circle_filled(pt, radius, color);
            }
        };
        let radius = (b.radius * fit.width() / w as f32).max(0.75);
        if let Some(s) = &b.stroke {
            for path in &s.paths {
                let pts: Vec<_> = path.iter().map(|&uv| location(fit, uv)).collect();
                line(&uvp, &pts, radius);
            }
            if !s.in_uv {
                let scene = p.with_clip_rect(b.view);
                for path in &s.screen {
                    line(&scene, path, radius.max(2.))
                }
            }
        }
        if let Some((uv, _)) = b.to_uv(g, cursor, fit.contains(cursor), map) {
            let q = location(fit, uv);
            uvp.circle_stroke(q, radius + 1., (3., INK));
            uvp.circle_stroke(q, radius + 1., (1.5, color));
            if b.view.contains(cursor) {
                p.circle_stroke(cursor, 6., (2., color));
            }
        }
    }
}
