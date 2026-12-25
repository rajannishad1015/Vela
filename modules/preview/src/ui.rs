use crate::render::{Renderer, H, MODES, W};
use egui::{Color32 as C, Event as E, PointerButton as B, Pos2, Rect, RichText as T, Vec2};
use sdl2::{event::Event, keyboard::Keycode as K, mouse::MouseButton};
const ACCENT: C = C::from_rgb(103, 230, 194);
const FG: C = C::from_rgb(227, 232, 237);
const DIM: C = C::from_rgb(149, 163, 179);
const BG: C = C::from_rgb(23, 27, 33);
pub struct Panel {
    pub edit: crate::editor::Editor,
    pub invalid: bool,
    navigates: bool,
    ctx: egui::Context,
    painter: egui_glow::Painter,
    tex: egui::TextureId,
    events: Vec<E>,
    output: Option<egui::FullOutput>,
    cursor: Pos2,
    pub(crate) canvas: Rect,
    guides: bool,
    pub pin: Option<(egui::TextureHandle, u64)>,
}
impl Panel {
    pub fn new(scene: &Renderer) -> Self {
        let mut painter = egui_glow::Painter::new(scene.gl.clone(), "", None, false).unwrap();
        let tex = painter.register_native_texture(scene.texture);
        let ctx = egui::Context::default();
        ctx.style_mut(|style| {
            style.visuals.panel_fill = BG;
            style.visuals.override_text_color = Some(FG);
            style.visuals.selection.bg_fill = C::from_rgb(28, 87, 78);
            style.visuals.selection.stroke.color = ACCENT;
            style.animation_time = 0.;
            style.spacing.item_spacing = Vec2::new(9., 7.);
            style.spacing.button_padding = Vec2::new(10., 6.);
            style.spacing.interact_size.y = 26.;
        });
        Self {
            edit: crate::editor::Editor::new(),
            invalid: true,
            navigates: false,
            ctx,
            painter,
            tex,
            events: vec![],
            output: None,
            cursor: Pos2::ZERO,
            canvas: Rect::NOTHING,
            guides: false,
            pin: None,
        }
    }
    pub fn event(&mut self, e: Event, r: &mut Renderer) -> bool {
        match e {
            Event::MouseMotion {
                x,
                y,
                xrel,
                yrel,
                mousestate,
                ..
            } => {
                self.cursor = Pos2::new(x as _, y as _);
                self.events.push(E::PointerMoved(self.cursor));
                if self.edit.inking() {
                    self.edit.ink(r, self.cursor)
                } else if self.edit.dragging() {
                    self.edit.motion(self.cursor)
                } else if self.navigates
                    && !self.edit.confirm
                    && (mousestate.left() || mousestate.right() || mousestate.middle())
                {
                    r.drag(
                        xrel as _,
                        yrel as _,
                        if self.edit.active() {
                            mousestate.middle()
                        } else {
                            !mousestate.left()
                        },
                        0.,
                    );
                }
            }
            Event::MouseButtonDown {
                x, y, mouse_btn, ..
            }
            | Event::MouseButtonUp {
                x, y, mouse_btn, ..
            } => {
                let pos = Pos2::new(x as _, y as _);
                self.cursor = pos;
                let down = matches!(e, Event::MouseButtonDown { .. });
                self.navigates = down && self.canvas.contains(pos);
                if self.edit.painting() && mouse_btn == MouseButton::Left {
                    if down {
                        self.navigates = false;
                        self.edit.start_ink(r, pos)
                    } else if self.edit.inking() {
                        self.edit.finish_ink(r, pos)
                    }
                } else if self.edit.active() && mouse_btn == MouseButton::Left {
                    if down && self.navigates {
                        self.edit.down(r, self.canvas, pos);
                        self.navigates = false
                    }
                    if !down && self.edit.dragging() {
                        self.edit.motion(pos);
                        self.edit.up(false)
                    }
                }
                let button = match mouse_btn {
                    MouseButton::Left => B::Primary,
                    MouseButton::Right => B::Secondary,
                    _ => B::Middle,
                };
                self.events.push(E::PointerButton {
                    pos,
                    button,
                    pressed: matches!(e, Event::MouseButtonDown { .. }),
                    modifiers: Default::default(),
                });
            }
            Event::MouseWheel { y, .. } => {
                if self.canvas.contains(self.cursor) && !self.edit.dragging() && !self.edit.confirm
                {
                    if !self.edit.wheel_cuts(y) {
                        r.drag(0., 0., false, y as f32)
                    }
                } else {
                    self.events.push(E::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: Vec2::new(0., y as f32 * 40.),
                        modifiers: Default::default(),
                    });
                }
            }
            Event::TextInput { text, .. } if self.ctx.wants_keyboard_input() && !self.edit.ctrl => {
                self.events.push(E::Text(text))
            }
            Event::KeyUp { keymod, .. } => {
                self.edit.ctrl = keymod
                    .intersects(sdl2::keyboard::Mod::LCTRLMOD | sdl2::keyboard::Mod::RCTRLMOD);
                self.edit.shift = keymod
                    .intersects(sdl2::keyboard::Mod::LSHIFTMOD | sdl2::keyboard::Mod::RSHIFTMOD)
            }
            Event::KeyDown {
                keycode: Some(k),
                keymod,
                repeat: false,
                ..
            } => {
                use sdl2::keyboard::Mod;
                self.edit.ctrl = keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD);
                self.edit.shift = keymod.intersects(Mod::LSHIFTMOD | Mod::RSHIFTMOD);
                if self.ctx.wants_keyboard_input() {
                    let key = match k {
                        K::Backspace => egui::Key::Backspace,
                        K::Delete => egui::Key::Delete,
                        K::Left => egui::Key::ArrowLeft,
                        K::Right => egui::Key::ArrowRight,
                        K::Home => egui::Key::Home,
                        K::End => egui::Key::End,
                        K::Return | K::KpEnter => egui::Key::Enter,
                        K::Escape => egui::Key::Escape,
                        K::A if self.edit.ctrl => egui::Key::A,
                        _ => return true,
                    };
                    let modifiers = egui::Modifiers {
                        shift: self.edit.shift,
                        ctrl: self.edit.ctrl,
                        command: self.edit.ctrl,
                        ..Default::default()
                    };
                    for pressed in [true, false] {
                        self.events.push(E::Key {
                            key,
                            physical_key: None,
                            pressed,
                            repeat: false,
                            modifiers,
                        });
                    }
                    return true;
                }
                if self.edit.key(
                    k,
                    keymod.intersects(Mod::LCTRLMOD | Mod::RCTRLMOD),
                    self.edit.shift,
                    self.cursor,
                    self.canvas,
                    r,
                ) {
                    return true;
                }
                match k {
                    K::F => r.focus(),
                    K::Home => r.set_view("fit"),
                    K::Num1 | K::Kp1 => r.set_view("front"),
                    K::Num3 | K::Kp3 => r.set_view("side"),
                    K::Num7 | K::Kp7 => r.set_view("top"),
                    K::V => r.mode = (r.mode + 1) % 4,
                    _ => {}
                }
            }
            Event::Window {
                win_event: sdl2::event::WindowEvent::FocusLost,
                ..
            } => {
                self.navigates = false;
                self.edit.cancel();
            }
            Event::Window { .. } => {}
            _ => return false,
        }
        true
    }
    pub fn layout(&mut self, r: &mut Renderer, width: u32, height: u32) {
        self.invalid |= if self.edit.timeline.is_some() {
            r.weight_mode(0) | r.show_mask(&[])
        } else if self.edit.rigging() {
            self.edit.rig_live(r)
        } else {
            r.weight_mode(0) | self.edit.live_sculpt(r)
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                Pos2::ZERO,
                Vec2::new(width as _, height as _),
            )),
            events: std::mem::take(&mut self.events),
            ..Default::default()
        };
        let out=self.ctx.clone().run(input,|ctx|{
 egui::TopBottomPanel::top("bar").exact_height(56.).show(ctx,|ui|{ui.horizontal_centered(|ui|{
 ui.add_space(12.);ui.label(T::new("V E L A").color(ACCENT).strong().size(20.));
 ui.add_space(12.);ui.separator();ui.add_space(8.);
 for(i,s)in ["Studio","Clay","Wire","Dusk"].iter().enumerate(){ui.selectable_value(&mut r.mode,i,*s);}
 ui.separator();ui.toggle_value(&mut self.guides,"Guides");
 ui.separator();self.edit.toolbar(ui,r);
 if self.edit.active(){self.pin=None;}
 else if self.pin.is_some(){
 if ui.button("Clear split").clicked(){self.pin=None;}
 }else if ui.button("Pin frame").clicked(){
 r.moving=false;unsafe{r.render(None);}
 self.pin=Some((ctx.load_texture("comparison",unsafe{r.pin()},Default::default()),r.rev));
 }
 if width>=1100{ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
 ui.add_space(12.);ui.label(T::new(format!("●   LIVE    /    REV  {:03}",r.rev)).monospace().color(ACCENT));});}});});
 egui::TopBottomPanel::bottom("foot").exact_height(35.).show(ctx,|ui|{ui.horizontal_centered(|ui|{
 ui.add_space(12.);ui.label(T::new(if self.edit.simulating(){"Space   Play / pause     Home   Reset     Arrows   Step     Esc   Exit"}else if self.edit.timeline.is_some(){"Space   Play / pause     I   Key     Delete   Remove     Arrows   Step     Esc   Exit"}else if self.edit.rigging(){"Drag   IK / Paint     Right   Orbit     Ctrl Z   Undo     Esc   Cancel     Tab   Exit"}else if self.edit.painting() && self.edit.paint.ws.mode!=0{"Drag   Move UV      Shift   Multi-select      Esc   Cancel      Ctrl Z   Undo      P   Back"}else if self.edit.painting(){"Drag   Paint      Right   Orbit      Wheel   Zoom      Esc   Cancel      Ctrl Z   Undo      P   Back"}else if self.edit.sculpting(){"Drag   Sculpt     Shift   Smooth     Ctrl   Invert     Right   Orbit     Esc   Cancel     S   Back"}else if self.edit.active(){"S  Sculpt     1 2 3   Select     Ctrl R   Loop Cut     K   Knife     Shift Tab   Snap     Esc   Cancel     Tab   Exit"}else{"Drag   Orbit     Right drag   Pan     Wheel   Zoom     F   Focus     Home   Fit     Tab   Edit"}).color(DIM));
 ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{ui.add_space(12.);ui.label(T::new(format!("{}   /   {} × {}",MODES[r.mode].to_uppercase(),r.resolution().0,r.resolution().1)).color(DIM).monospace());});
 });});
 if self.edit.timeline.is_some(){
 egui::TopBottomPanel::bottom("animation").resizable(true).default_height(201.).min_height(124.).max_height((height as f32*0.48).max(124.)).show(ctx,|ui|self.edit.time_bar(ui,r));}
 egui::SidePanel::right("scene").exact_width(236.).resizable(false).show(ctx,|ui|{
 if self.edit.active(){egui::ScrollArea::vertical().show(ui,|ui|self.edit.sidebar(ui,r));return}
 ui.add_space(12.);ui.label(T::new("   CAMERAS").color(DIM).monospace());ui.add_space(2.);
 ui.horizontal(|ui|{for s in ["fit","iso","front","top"]{if ui.selectable_label(r.camera==s,s).clicked(){r.set_view(s);}}});
 let mut chosen=None;
 egui::ScrollArea::vertical().id_salt("cams").max_height(110.).show(ui,|ui|{
 for(k,n)in &r.nodes{if n.kind=="camera"{
 let id=format!("n{k}");if ui.selectable_label(r.camera==id,format!("   ◇   {}",n.name)).clicked(){chosen=Some(id);}
 }}});
 if let Some(s)=chosen{r.set_view(&s);}
 ui.add_space(5.);ui.separator();ui.add_space(4.);
 if matches!(r.mode,0|3){
 let l=&mut r.lighting;
 ui.checkbox(&mut l.enabled,"Environment lighting");
 if l.enabled{
 ui.label(T::new(format!("   {}  /  HDR",l.config["hdri"].as_str().unwrap_or("builtin"))).color(DIM).monospace());
 ui.add(egui::Slider::new(&mut l.rotation,-360.0..=360.0).text("Rotation"));
 ui.add(egui::Slider::new(&mut l.strength,0.0..=8.0).text("Intensity"));
 ui.add(egui::Slider::new(&mut l.softness,0.0..=3.0).text("Softness"));
 for (i,name) in ["Occlusion","Reflection","Bounce"].iter().enumerate(){
 ui.add(egui::Slider::new(&mut l.effects[i],0.0..=if i==1{1.0}else{2.0}).text(*name));
 }
 }
 ui.separator();
 }
 ui.label(T::new(format!("   OBJECTS    /    {}",r.ids.len())).monospace().color(DIM));
 egui::ScrollArea::vertical().id_salt("objs").show_rows(ui,26.,r.ids.len(),|ui,range|{
 for i in range{let k=r.ids[i];let n=&r.nodes[&k];
 ui.horizontal(|ui|{
 let rgb=n.mat.map(|m|r.nodes[&m].rgb).unwrap_or(n.rgb);
 let(rect,_)=ui.allocate_exact_size(Vec2::splat(10.),egui::Sense::hover());
 ui.painter().rect_filled(rect,2.,C::from_rgb(rgb[0],rgb[1],rgb[2]));
 if ui.add(egui::Button::new(format!("{}   ·   n{k}",n.name)).selected(r.selected==Some(k)).frame(false).truncate()).clicked(){r.selected=Some(k);}
 });}
 });
 });
 self.invalid|=self.edit.time_draw(r);
 egui::CentralPanel::default().frame(egui::Frame::new().fill(C::from_rgb(13,16,21))).show(ctx,|ui|{
 let frame=ui.max_rect();let width=(frame.width()-36.).min((frame.height()-48.)*16./9.).max(1.);
 if r.painting != self.edit.painting(){r.painting=self.edit.painting();self.invalid=true;}
 self.canvas=if self.edit.painting(){self.edit.split(frame)}else{Rect::from_center_size(frame.center(),Vec2::new(width,width*9./16.))};
 let response=ui.allocate_rect(self.canvas,egui::Sense::click_and_drag());
 if !self.edit.active()&&!self.edit.pending&&!self.edit.confirm && response.clicked(){self.invalid=true;if let Some(pos)=response.interact_pointer_pos(){
 let p=(pos-self.canvas.min)/self.canvas.size();
 unsafe{r.render(Some(((p.x*W as f32)as i32,(p.y*H as f32)as i32)));}
 }}
 let paint=ui.painter();
 let (w,h)=r.resolution();
 let (u,v)=if r.moving {((w as f32-0.5)/W as f32,(h as f32-0.5)/H as f32)}else{(1.,1.)};
 let crop=if self.edit.painting(){(1.-1.36*9./16.)*0.5}else{0.};
 paint.image(self.tex,self.canvas,Rect{min:Pos2::new(crop*u,v),max:Pos2::new(u*(1.-crop),0.)},C::WHITE);
 if let Some(t)=&mut self.edit.timeline{t.path_overlay(paint,self.canvas,r);}
 if self.edit.rigging(){self.edit.rig_overlay(paint,self.canvas,r,self.cursor)}else if self.edit.painting(){self.edit.paint_overlay(ctx,paint,r,self.cursor)}else if self.edit.sculpting(){self.edit.sculpt_overlay(paint,self.canvas,self.cursor)}else if self.edit.active()&&self.edit.timeline.is_none(){self.edit.overlay(paint,self.canvas,r,self.cursor)}
 if !self.edit.message.is_empty(){
 let mut note=egui::text::LayoutJob::simple(self.edit.message.clone(),egui::FontId::proportional(14.),FG,self.canvas.width()-44.);
 note.wrap.max_rows=3;
 let g=paint.layout_job(note);
 let pos=self.canvas.left_bottom()+Vec2::new(20.,-g.size().y-20.);
 paint.rect_filled(Rect::from_min_size(pos,g.size()).expand(9.),5.,BG);
 paint.galley(pos,g,FG);
 }
 if let Some((pin,rev))=&self.pin{
 let mid=self.canvas.center().x;
 let rect=Rect::from_min_max(self.canvas.min,Pos2::new(mid,self.canvas.max.y));
 paint.image(pin.id(),rect,Rect{min:Pos2::new(0.,1.),max:Pos2::new(0.5,0.)},C::WHITE);
 paint.vline(mid,self.canvas.y_range(),(1.5,ACCENT));
 paint.text(self.canvas.left_bottom()+Vec2::new(0.,6.),egui::Align2::LEFT_TOP,format!("PINNED   /   REV {rev:03}"),egui::FontId::monospace(12.),ACCENT);
 }
 if self.guides{
 for f in [1./3.,2./3.]{
 let pos=self.canvas.min+self.canvas.size()*f;
 let stroke=(1.,C::from_white_alpha(160));
 paint.hline(self.canvas.x_range(),pos.y,stroke);paint.vline(pos.x,self.canvas.y_range(),stroke);
 }
 paint.circle_stroke(self.canvas.center(),5.,(1.,C::WHITE));
 }
 let label=r.selected.map(|k|format!("   /   n{k}   {}",r.nodes[&k].name)).unwrap_or_default();
 let cam=r.camera.strip_prefix('n').and_then(|s|s.parse::<u64>().ok()).and_then(|i|r.nodes.get(&i)).map(|n|n.name.as_str()).unwrap_or(&r.camera);
 paint.text(self.canvas.left_top()-Vec2::new(0.,9.),egui::Align2::LEFT_BOTTOM,format!("{}{}",cam.to_uppercase(),label),egui::FontId::monospace(13.),if label.is_empty(){DIM}else{ACCENT});
 });
 self.edit.modal(ctx);
 });
        self.output = Some(out);
    }
    pub fn paint(&mut self, w: u32, h: u32) {
        let o = self.output.take().unwrap();
        let p = o.pixels_per_point;
        let shapes = self.ctx.tessellate(o.shapes, p);
        self.painter
            .paint_and_update_textures([w, h], p, &shapes, &o.textures_delta);
    }
}
impl Drop for Panel {
    fn drop(&mut self) {
        self.painter.destroy();
    }
}
