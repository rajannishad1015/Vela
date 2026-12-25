use super::*;
use glow::{self as gl, HasContext};
pub fn render(d: &Data, out: &mut [F], auto: bool) -> Result<()> {
    let s = sdl2::init()?;
    let v = s.video()?;
    let attr = v.gl_attr();
    attr.set_context_profile(sdl2::video::GLProfile::Core);
    attr.set_context_version(4, 3);
    let w = v
        .window("Vela Render", 8, 8)
        .opengl()
        .hidden()
        .build()
        .map_err(|e| e.to_string())?;
    let _ctx = w.gl_create_context()?;
    // The hidden context lives for one job. Buffers and program die with it.
    unsafe {
        let g = gl::Context::from_loader_function(|name| v.gl_get_proc_address(name) as *const _);
        let renderer = g.get_parameter_string(gl::RENDERER);
        eprintln!("OpenGL compute on {renderer}");
        if auto
            && ["llvmpipe", "softpipe", "swiftshader", "software"]
                .iter()
                .any(|s| renderer.to_lowercase().contains(s))
        {
            return Err("software GL".into());
        }
        if g.get_parameter_i32(gl::MAX_COMPUTE_SHADER_STORAGE_BLOCKS) < 5 {
            return Err("insufficient storage bindings".into());
        }
        let pr = g.create_program()?;
        let sh = g.create_shader(gl::COMPUTE_SHADER)?;
        g.shader_source(sh, include_str!("path.comp"));
        g.compile_shader(sh);
        if !g.get_shader_compile_status(sh) {
            return Err(g.get_shader_info_log(sh));
        }
        g.attach_shader(pr, sh);
        g.link_program(pr);
        if !g.get_program_link_status(pr) {
            return Err(g.get_program_info_log(pr));
        }
        g.use_program(Some(pr));
        let target = gl::SHADER_STORAGE_BUFFER;
        let empty = [F::ZERO; 2];
        let lights = if d.lights.is_empty() {
            &empty[..]
        } else {
            d.lights.as_flattened()
        };
        // glam Vec4 is four contiguous floats with the std430 vec4 layout.
        for (i, vals) in [
            d.tri.as_flattened(),
            d.tree.as_flattened(),
            lights,
            &d.tex[..],
            &out[..],
        ]
        .into_iter()
        .enumerate()
        {
            let buf = g.create_buffer()?;
            g.bind_buffer(target, Some(buf));
            let bytes =
                std::slice::from_raw_parts(vals.as_ptr().cast::<u8>(), std::mem::size_of_val(vals));
            g.buffer_data_u8_slice(target, bytes, gl::DYNAMIC_COPY);
            g.bind_buffer_base(target, i as u32, Some(buf));
            if g.get_error() != gl::NO_ERROR {
                return Err("GPU allocation failed".into());
            }
        }
        let loc = |name| g.get_uniform_location(pr, name);
        let int = |name, value: usize| g.uniform_1_i32(loc(name).as_ref(), value as i32);
        for (name, c) in ["eye", "forward", "rightdir", "up"].iter().zip(d.cam) {
            g.uniform_3_f32(loc(name).as_ref(), c.x, c.y, c.z)
        }
        int("width", d.width);
        int("height", d.height);
        int("lights", d.lights.len());
        int("depth", d.depth);
        g.uniform_1_f32(loc("radius").as_ref(), d.radius);
        for start in (0..d.spp).step_by(4) {
            int("startSample", start);
            int("endSample", (start + 4).min(d.spp));
            for row in (0..d.height).step_by(32) {
                int("baseRow", row);
                g.dispatch_compute(d.width.div_ceil(8) as u32, 4, 1);
            }
            g.memory_barrier(gl::SHADER_STORAGE_BARRIER_BIT | gl::BUFFER_UPDATE_BARRIER_BIT);
            if g.get_error() != gl::NO_ERROR {
                return Err("compute dispatch failed".into());
            }
        }
        let bytes = std::slice::from_raw_parts_mut(
            out.as_mut_ptr().cast::<u8>(),
            std::mem::size_of_val(out),
        );
        g.get_buffer_sub_data(target, 0, bytes);
        if g.get_error() != gl::NO_ERROR {
            return Err("GPU readback failed".into());
        }
        for v in out {
            *v /= d.spp as f32;
            if !v.is_finite() {
                return Err("non-finite GPU sample".into());
            }
        }
    }
    Ok(())
}
