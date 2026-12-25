use super::*;
use std::f32::consts::PI;
use vela_mcp::lighting::{decode, SKY};

const VERT: &str = "#version 330 core
void main(){
 vec2 xy=vec2((gl_VertexID<<1)&2,gl_VertexID&2);
 gl_Position=vec4(xy*2.-1.,0.,1.);
}";

pub struct Lighting {
    pub enabled: bool,
    pub config: V,
    pub hdr_uploaded: bool,
    pub width: usize,
    pub custom: bool,
    pub effects: [f32; 3],
    pub softness: f32,
    pub rotation: f32,
    pub strength: f32,
    buffer: Option<Buffer>,
}
struct Buffer {
    forward: gl::Program,
    screen: gl::Program,
    vao: gl::VertexArray,
    fbo: gl::Framebuffer,
    color: gl::Texture,
    data: gl::Texture,
    z: gl::Texture,
    sky: gl::Texture,
    diffuse: [D; 6],
}
impl Default for Lighting {
    fn default() -> Self {
        Self {
            enabled: false,
            config: json!({"hdri":"builtin"}),
            hdr_uploaded: false,
            width: 0,
            custom: false,
            effects: [1.; 3],
            softness: 1.,
            rotation: 0.,
            strength: 1.,
            buffer: None,
        }
    }
}
impl Lighting {
    pub fn apply(&mut self, g: &Gl, opts: &V) {
        self.hdr_uploaded = false;
        if opts["action"] == "sync" {
            return;
        }
        self.enabled = opts["lighting"].is_object();
        if !self.enabled {
            return;
        }
        self.config = opts["lighting"].clone();
        let f = |k: &str| self.config[k].as_f64().unwrap_or(1.) as f32;
        self.effects = [f("ao"), f("ssr"), f("gi")];
        self.rotation = f("rotation_deg");
        self.strength = f("strength");
        self.softness = f("softness");
        if let Some(encoded) = opts["hdr_data"].as_str() {
            let bytes = STANDARD.decode(encoded).unwrap();
            unsafe { self.upload(g, &bytes) }
            self.custom = true;
        } else if self.config["hdri"] == "builtin" && self.custom {
            self.width = 0;
            self.custom = false;
        }
    }
    unsafe fn upload(&mut self, g: &Gl, bytes: &[u8]) {
        let b = self.buffer.get_or_insert_with(|| Buffer::new(g));
        let (w, rgbe) = decode(bytes).expect("validated RGBE");
        let h = w / 2;
        let mut rgb = Vec::with_capacity(w * h * 3);
        let mut sums = [D::ZERO; 6];
        let mut weights = [0.; 6];
        let stride = (w / 128).max(1);
        for (idx, p) in rgbe.iter().enumerate() {
            let c = if p[3] == 0 {
                D::ZERO
            } else {
                D::new(p[0] as _, p[1] as _, p[2] as _) * 2f32.powi(p[3] as i32 - 136)
            };
            rgb.extend(c.min(D::splat(64000.)).to_array());
            let (x, y) = (idx % w, idx / w);
            if x % stride != stride / 2 || y % stride != stride / 2 {
                continue;
            }
            // Cosine-integrate the sky against six axes, including solid angle.
            let (sa, ca) = ((0.5 - (x as f32 + 0.5) / w as f32) * 2. * PI).sin_cos();
            let (st, ct) = ((0.5 - (y as f32 + 0.5) / h as f32) * PI).sin_cos();
            for (i, k) in [ct * ca, -ct * ca, ct * sa, -ct * sa, st, -st]
                .into_iter()
                .enumerate()
            {
                let weight = k.max(0.) * ct;
                sums[i] += c.min(D::splat(64.)) * weight;
                weights[i] += weight;
            }
        }
        b.diffuse = std::array::from_fn(|i| sums[i] / weights[i].max(1e-8));
        g.active_texture(gl::TEXTURE4);
        g.bind_texture(gl::TEXTURE_2D, Some(b.sky));
        let slice = std::slice::from_raw_parts(rgb.as_ptr().cast::<u8>(), rgb.len() * 4);
        g.tex_image_2d(
            gl::TEXTURE_2D,
            0,
            gl::RGB16F as _,
            w as _,
            h as _,
            0,
            gl::RGB,
            gl::FLOAT,
            gl::PixelUnpackData::Slice(Some(slice)),
        );
        g.tex_parameter_i32(
            gl::TEXTURE_2D,
            gl::TEXTURE_MIN_FILTER,
            gl::LINEAR_MIPMAP_LINEAR as _,
        );
        g.tex_parameter_i32(gl::TEXTURE_2D, gl::TEXTURE_WRAP_T, gl::CLAMP_TO_EDGE as _);
        g.generate_mipmap(gl::TEXTURE_2D);
        g.active_texture(gl::TEXTURE0);
        self.width = w;
        self.hdr_uploaded = true;
    }
    unsafe fn bind(&self, g: &Gl, p: gl::Program, dusk: bool) {
        g.use_program(Some(p));
        g.active_texture(gl::TEXTURE4);
        g.bind_texture(gl::TEXTURE_2D, Some(self.buffer.as_ref().unwrap().sky));
        g.uniform_1_i32(g.get_uniform_location(p, "sky").as_ref(), 4);
        g.uniform_4_f32(
            g.get_uniform_location(p, "envParams").as_ref(),
            self.rotation.to_radians(),
            self.strength * if dusk { 0.72 } else { 1. },
            self.softness,
            (self.width as f32).log2() - 1.,
        );
        g.active_texture(gl::TEXTURE0);
    }
    pub unsafe fn start(&mut self, g: &Gl, dusk: bool) -> gl::Program {
        if self.width == 0 {
            self.upload(g, SKY)
        }
        let b = self.buffer.as_ref().unwrap();
        g.bind_framebuffer(gl::FRAMEBUFFER, Some(b.fbo));
        self.bind(g, b.forward, dusk);
        for (i, d) in b.diffuse.iter().enumerate() {
            g.uniform_3_f32_slice(
                g.get_uniform_location(b.forward, &format!("irradiance[{i}]"))
                    .as_ref(),
                &d.to_array(),
            );
        }
        b.forward
    }
    pub unsafe fn finish(
        &self,
        g: &Gl,
        vp: M,
        eye: D,
        moving: bool,
        dusk: bool,
        wh: (i32, i32),
        target: gl::Framebuffer,
    ) {
        let b = self.buffer.as_ref().unwrap();
        let p = b.screen;
        g.bind_framebuffer(gl::FRAMEBUFFER, Some(target));
        g.disable(gl::DEPTH_TEST);
        self.bind(g, p, dusk);
        for (i, (name, tex)) in [
            ("sceneColor", b.color),
            ("sceneData", b.data),
            ("sceneDepth", b.z),
        ]
        .into_iter()
        .enumerate()
        {
            g.active_texture(gl::TEXTURE0 + i as u32);
            g.bind_texture(gl::TEXTURE_2D, Some(tex));
            g.uniform_1_i32(g.get_uniform_location(p, name).as_ref(), i as _);
        }
        g.active_texture(gl::TEXTURE0);
        let loc = |name: &str| g.get_uniform_location(p, name);
        g.uniform_matrix_4_f32_slice(loc("vp").as_ref(), false, &vp.to_cols_array());
        g.uniform_matrix_4_f32_slice(
            loc("inverseVP").as_ref(),
            false,
            &vp.inverse().to_cols_array(),
        );
        g.uniform_3_f32_slice(loc("eye").as_ref(), &eye.to_array());
        g.uniform_3_f32_slice(
            loc("effects").as_ref(),
            if moving { &[0.; 3] } else { &self.effects },
        );
        g.uniform_2_f32(loc("activeSize").as_ref(), wh.0 as _, wh.1 as _);
        g.bind_vertex_array(Some(b.vao));
        g.draw_arrays(gl::TRIANGLES, 0, 3);
        // Remove framebuffer inputs before the next forward pass.
        for unit in (0..3).rev() {
            g.active_texture(gl::TEXTURE0 + unit);
            g.bind_texture(gl::TEXTURE_2D, None);
        }
        g.bind_vertex_array(None);
    }
}
impl Buffer {
    unsafe fn new(g: &Gl) -> Self {
        let source = include_str!("surface.frag").replacen(
            "#version 330 core",
            "#version 330 core\n#define IBL",
            1,
        );
        let forward = program(g, &source);
        let screen = compile(g, VERT, include_str!("screen.frag"));
        let vao = g.create_vertex_array().unwrap();
        g.active_texture(gl::TEXTURE0);
        let color = allocate(g, false, W, H, None);
        let data = allocate(g, false, W, H, None);
        let z = g.create_texture().unwrap();
        g.bind_texture(gl::TEXTURE_2D, Some(z));
        g.tex_image_2d(
            gl::TEXTURE_2D,
            0,
            gl::DEPTH_COMPONENT24 as _,
            W,
            H,
            0,
            gl::DEPTH_COMPONENT,
            gl::UNSIGNED_INT,
            gl::PixelUnpackData::Slice(None),
        );
        for k in [gl::TEXTURE_MIN_FILTER, gl::TEXTURE_MAG_FILTER] {
            g.tex_parameter_i32(gl::TEXTURE_2D, k, gl::NEAREST as _)
        }
        let fbo = g.create_framebuffer().unwrap();
        g.bind_framebuffer(gl::FRAMEBUFFER, Some(fbo));
        for (k, t) in [
            (gl::COLOR_ATTACHMENT0, color),
            (gl::COLOR_ATTACHMENT1, data),
            (gl::DEPTH_ATTACHMENT, z),
        ] {
            g.framebuffer_texture_2d(gl::FRAMEBUFFER, k, gl::TEXTURE_2D, Some(t), 0);
        }
        g.draw_buffers(&[gl::COLOR_ATTACHMENT0, gl::COLOR_ATTACHMENT1]);
        assert_eq!(
            g.check_framebuffer_status(gl::FRAMEBUFFER),
            gl::FRAMEBUFFER_COMPLETE
        );
        g.bind_framebuffer(gl::FRAMEBUFFER, None);
        Self {
            forward,
            screen,
            vao,
            fbo,
            color,
            data,
            z,
            sky: g.create_texture().unwrap(),
            diffuse: [D::ZERO; 6],
        }
    }
}
