//! Tests of the reflections pass (renderer/reflect.rs) and of the sky cube it reads
//! (renderer/sky_cube.rs).

use glam::{Mat4, Vec3, Vec4};

use super::*;
use crate::renderer::shader_loader::assembled_pbr_source;

const CUBE_WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/sky_cube.wgsl"));

/// EVERY COMPUTE SHADER FITS EVERY CARD: a workgroup of more than the 256 threads each graphics card must
/// offer parses, validates and compiles, and then stops the game as it starts (both cube shaders had
/// 8 x 8 x 6 for an evening).
#[test]
fn a_workgroup_fits_every_card() {
    let most = wgpu::Limits::default().max_compute_invocations_per_workgroup;
    let dir = concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders");
    let mut seen = 0;
    for file in std::fs::read_dir(dir).expect("the shaders").flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "wgsl")) {
        let text = std::fs::read_to_string(&file).expect("a shader");
        for size in text.split("@workgroup_size(").skip(1).filter_map(|t| t.split(')').next()) {
            let threads: u32 = size.split(',').map(|n| n.trim().parse::<u32>().expect("a plain number")).product();
            assert!(threads <= most, "{}: a workgroup of {size} is {threads} threads, over {most}", file.display());
            seen += 1;
        }
    }
    assert!(seen > 10, "only {seen} compute shaders found");
}

/// THE SHADER'S WAY FROM A PIXEL BACK TO THE PLACE IT SHOWS (`fs_reflect`), in Rust: the ray from the
/// uniform, and the depth's distance along it.
fn place_at(u: &ReflectUniforms, ndc: [f32; 2], depth: f32) -> Vec3 {
    let v = |a: [f32; 4]| Vec3::new(a[0], a[1], a[2]);
    let (x, y) = (ndc[0] - u.flags[0], ndc[1] - u.flags[1]);
    let ray = v(u.cam_fwd) + v(u.cam_right) * (x * u.cam_pos[3]) + v(u.cam_up) * (y * u.cam_fwd[3]);
    v(u.cam_pos) + ray * (u.cam_up[3] / (depth + u.cam_right[3]))
}

/// A pixel comes back to the place it shows: through a plain lens, one shifted to the side (a page open
/// beside the world), one leaning both ways (a mirror's), and under this frame's jitter. A shift left out
/// would slide every reflection sideways.
#[test]
fn a_pixel_comes_back_to_the_place_it_shows() {
    let eye = Vec3::new(3.0, 1.7, -2.0);
    let view = glam::camera::rh::view::look_at_mat4(eye, eye + Vec3::new(0.4, -0.3, -1.0), Vec3::Y);
    let plain = crate::renderer::Camera::new().projection_matrix();
    let shifted = Mat4::from_translation(Vec3::new(0.35, 0.0, 0.0)) * plain;
    let leaning = Mat4::from_translation(Vec3::new(-0.5, 0.8, 0.0)) * plain;
    let jitter = [0.0007, -0.0011];
    for (name, proj) in [("plain", plain), ("shifted", shifted), ("leaning", leaning)] {
        let u = uniforms(view, proj, eye, jitter, None);
        for p in [Vec3::new(3.6, 1.0, -4.0), Vec3::new(9.0, -6.0, -30.0), Vec3::new(4.5, 1.2, -3.0)] {
            let clip = proj * view * Vec4::new(p.x, p.y, p.z, 1.0);
            let ndc = [clip.x / clip.w + jitter[0], clip.y / clip.w + jitter[1]];
            let back = place_at(&u, ndc, clip.z / clip.w);
            assert!((back - p).length() < 0.002 * (p - eye).length(), "{name}: {p:?} came back as {back:?}");
        }
    }
}

/// The Rust and the WGSL say the same of what they share: the uniform's seven rows, the group's numbers,
/// the cube's mips, and the cube shader is one the graphics card takes.
#[test]
fn the_shaders_and_the_rust_agree() {
    let src = assembled_pbr_source();
    let at = src.find("struct ReflectUniforms {").expect("the uniform");
    let body = &src[at..at + src[at..].find('}').expect("its end")];
    assert_eq!(body.matches(": vec4<f32>,").count() * 16, std::mem::size_of::<ReflectUniforms>());
    for (binding, name) in [(3, "var<uniform> reflect_u:"), (4, "var reflect_depth:"), (5, "var reflect_surf:"), (6, "var reflect_motion:"), (7, "var sky_cube:"), (8, "var sky_cube_samp:"), (9, "var<uniform> room_pictures:"), (10, "var room_cubes:")] {
        assert!(src.contains(&format!("@group(1) @binding({binding}) {name}")), "binding {binding} is {name}");
    }
    assert!(src.contains(&format!("return clamp(r, 0.0, 1.0) * {}.0;", sky_cube::MIPS - 1)), "the reader's mips are the cube's");
    assert_eq!((sky_cube::mip_roughness(0), sky_cube::mip_roughness(sky_cube::MIPS - 1)), (0.0, 1.0));
    let module = wgpu::naga::front::wgsl::parse_str(CUBE_WGSL).unwrap_or_else(|e| panic!("sky_cube.wgsl parses: {}", e.emit_to_string(CUBE_WGSL)));
    let mut v = wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all());
    v.validate(&module).unwrap_or_else(|e| panic!("sky_cube.wgsl validates: {e:?}"));
}

/// WHAT A GLOSSY SURFACE MIRRORS IS ADDED ONCE. The shared tail leaves the mirror half to the pass only
/// while the pass follows (`taa_hash.z`), and then draws none of it itself: a surface that did both would
/// shine twice, one that did neither would go dull.
#[test]
fn the_mirror_half_is_added_once() {
    let src: String = assembled_pbr_source().lines().map(|l| l.split("//").next().unwrap_or("")).collect::<Vec<_>>().join("\n");
    let flat: String = src.split_whitespace().collect();
    let tail = &flat[flat.find("fnfrag_tail(").expect("the shared tail")..];
    assert!(tail.contains("letby_pass=camera.taa_hash.z>0.5&&"), "whether the pass follows");
    let follows = tail.find("if(by_pass){").expect("the pass's branch");
    let own = tail.find("}elseif(HAS_ROOM_SPECULAR&&g_shiny){").expect("the surface's own path is the other branch");
    assert!(follows < own);
    assert_eq!(tail[follows..own].matches("surf_ambient(").count(), 1);
    assert!(!tail[follows..own].contains("shiny_ambient("));
    // The deck's own shine on a ring (`ring_gloss`) is the same light: none of it where the pass follows.
    assert_eq!(tail.matches("ring_gloss(").count(), 1);
    assert!(tail.contains("if(!by_pass){gloss=ring_gloss("), "the deck's shine only where the pass adds none");
    assert_eq!(flat.matches("surf_pack(").count(), 2, "one definition, one writer");
}

/// The level way to the Sun, and one all the same when the Sun stands overhead.
#[test]
fn the_way_to_the_sun_is_level() {
    for (sun, up) in [(Vec3::new(1.0, 2.0, 0.5), Vec3::Y), (Vec3::Z, Vec3::Z), (Vec3::new(0.2, -1.0, 0.1), Vec3::X)] {
        let l = sky_cube::level_toward(sun, up);
        assert!(l.dot(up).abs() < 1.0e-5 && (l.length() - 1.0).abs() < 1.0e-5, "{l:?}");
        assert!(l.dot(sun) > -1.0e-5, "toward the Sun, not away");
    }
}

// ── On the GPU ───────────────────────────────────────────────────────────────────────────────────

#[cfg(feature = "native")]
/// Run a compute entry `cs` of `code` once over a storage buffer of `n` vec4s (group 0, binding 0), with
/// a cube and its sampler bound after it (1, 2), and read the buffer back.
pub(in crate::renderer) fn run(gpu: &crate::renderer::test_gpu::Gpu, code: &str, n: usize, cube: Option<(&wgpu::TextureView, &wgpu::Sampler)>) -> Vec<[f32; 4]> {
    let (device, queue) = (&gpu.device, &gpu.queue);
    let size = (n * 16) as u64;
    let make = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("reflect test"), size, usage, mapped_at_creation: false });
    let out = make(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let back = make(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("reflect test"), source: wgpu::ShaderSource::Wgsl(code.into()) });
    let pso = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("reflect test"),
        layout: None,
        module: &module,
        entry_point: Some("cs"),
        compilation_options: Default::default(),
        cache: None,
    });
    let group = match cube {
        None => device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("reflect test"),
            layout: &pso.get_bind_group_layout(0),
            entries: &[wgpu::BindGroupEntry { binding: 0, resource: out.as_entire_binding() }],
        }),
        Some((view, sampler)) => device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("reflect test"),
            layout: &pso.get_bind_group_layout(0),
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: out.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(sampler) },
            ],
        }),
    };
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pso);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &back, 0, size);
    queue.submit([encoder.finish()]);
    back.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let bytes = back.slice(..).get_mapped_range().expect("the readback is mapped").to_vec();
    bytes.chunks_exact(16).map(bytemuck::pod_read_unaligned).collect()
}

#[cfg(feature = "native")]
/// The text of the megashader from `from` up to the next line that starts with `to`.
fn cut(from: &str, to: &str) -> String {
    let src = assembled_pbr_source();
    let at = src.find(from).unwrap_or_else(|| panic!("{from:?} in the megashader"));
    let end = src[at..].find(&format!("\n{to}")).unwrap_or_else(|| panic!("{to:?} after {from:?}"));
    src[at..at + end].to_string()
}

/// WHAT IS PACKED COMES BACK, on the graphics card: 4,096 surfaces of every facing, gloss and colour
/// through `surf_pack` and `surf_unpack`, the megashader's own. The normal within a twentieth of a degree,
/// the rest within half a step of their bits, the place exactly.
#[cfg(feature = "native")]
#[test]
fn what_is_packed_comes_back() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("surface target test")) else { return };
    let code = format!(
        "{}\n{}\n{}",
        cut("const SURF_NONE: u32", "fn frag_out("),
        cut("fn gi_sign_not_zero(", "// Top-left border texel"),
        r#"
@group(0) @binding(0) var<storage, read_write> worst: array<vec4<f32>>;
@compute @workgroup_size(1) fn cs() {
    for (var i = 0u; i < 4096u; i = i + 1u) {
        let f = fract(vec4<f32>(f32(i)) * vec4<f32>(0.6180340, 0.7548777, 0.5698403, 0.3247180));
        let z = f.x * 2.0 - 1.0;
        let a = f.y * 6.2831853;
        var s: Surf;
        s.normal = vec3<f32>(vec2<f32>(cos(a), sin(a)) * sqrt(max(1.0 - z * z, 0.0)), z);
        s.roughness = f.z;
        s.f0 = vec3<f32>(f.w, f.x, 0.04);
        s.open = f.y;
        s.place = i % 3u;
        let b = surf_unpack(surf_pack(s));
        let off = vec4<f32>(length(b.normal - s.normal), abs(b.roughness - s.roughness),
            length(sqrt(b.f0) - sqrt(s.f0)), abs(b.open - s.open));
        worst[0] = max(worst[0], off);
        worst[1].x = worst[1].x + select(1.0, 0.0, b.place == s.place);
    }
}
"#
    );
    let got = run(&gpu, &code, 2, None);
    let [normal, rough, f0, open] = got[0];
    assert!(normal > 0.0 && normal < 0.05_f32.to_radians(), "the normal is off by {normal}");
    assert!(rough < 0.51 / 255.0 && f0 < 0.9 / 255.0 && open < 0.51 / 63.0, "{:?}", got[0]);
    assert_eq!(got[1][0], 0.0, "every place comes back");
}

/// THE SKY STANDS THE RIGHT WAY UP AND ROUND, on the graphics card: a table whose red says which way round
/// from the Sun and whose green says how high goes through the cube, and the cube read as a surface reads it
/// gives both back, along every face. Below the horizon is the ground, under that sky and the Sun. And a
/// sky of one brightness (the blue) stays that bright straight up at every roughness.
#[cfg(feature = "native")]
#[test]
fn the_cube_is_the_sky_the_right_way_round() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("sky cube test")) else { return };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (w, h) = (crate::renderer::sky_view::SKY_VIEW_W, crate::renderer::sky_view::SKY_VIEW_H);
    let half_pi = std::f32::consts::FRAC_PI_2;
    let mut table = Vec::new();
    for y in 0..h {
        for x in 0..w {
            // sky_view_lut.wgsl's own mapping: the azimuth across, the height with its texels at the horizon.
            let (u, v) = ((x as f32 + 0.5) / w as f32, (y as f32 + 0.5) / h as f32 * 2.0 - 1.0);
            let round = 0.5 + 0.5 * (u * 4.0 * half_pi).cos();
            let high = (v.signum() * v * v * half_pi).sin().max(0.0);
            table.extend([round, high, 1.0, 1.0].map(|c| (c * 255.0 + 0.5) as u8));
        }
    }
    let size = wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 };
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("sky table"),
        size,
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    queue.write_texture(
        texture.as_image_copy(),
        &table,
        wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(w * 4), rows_per_image: Some(h) },
        size,
    );
    let cube = sky_cube::SkyCube::new(device, &texture.create_view(&Default::default()));
    let mut encoder = device.create_command_encoder(&Default::default());
    let sun = sky_cube::CubeSun { colour: [1.0, 0.0, 0.0], strength: 2.0, height: 0.5 };
    cube.encode(queue, &mut encoder, sun, None);
    queue.submit([encoder.finish()]);
    // Three directions a face for the four sides, each above the horizon; straight up at every mip; down.
    let mut ways: Vec<[f32; 4]> = Vec::new();
    for k in 0..12 {
        let a = (k as f32 + 0.4) * half_pi / 3.0;
        let d = Vec3::new(a.cos(), 0.15 + 0.1 * k as f32, a.sin()).normalize();
        ways.push([d.x, d.y, d.z, 0.0]);
    }
    let sides = ways.len();
    ways.extend((0..sky_cube::MIPS).map(|m| [0.0, 1.0, 0.0, m as f32]));
    ways.push([0.1, -1.0, 0.1, 0.0]);
    let list: Vec<String> = ways.iter().map(|w| format!("vec4<f32>({:?}, {:?}, {:?}, {:?})", w[0], w[1], w[2], w[3])).collect();
    let code = format!(
        "@group(0) @binding(0) var<storage, read_write> out: array<vec4<f32>>;
@group(0) @binding(1) var cube: texture_cube<f32>;
@group(0) @binding(2) var samp: sampler;
@compute @workgroup_size(1) fn cs() {{
    var ways = array<vec4<f32>, {n}>({list});
    for (var i = 0u; i < {n}u; i = i + 1u) {{
        out[i] = textureSampleLevel(cube, samp, ways[i].xyz, ways[i].w);
    }}
}}",
        n = ways.len(),
        list = list.join(", ")
    );
    let got = run(&gpu, &code, ways.len(), Some((&cube.view, &cube.sampler)));
    let light = crate::renderer::sky_ambient::SKY_LUT_EXPOSURE * crate::renderer::sky_ambient::SKY_AMBIENT_LUT_SCALE;
    for (d, c) in ways.iter().zip(&got).take(sides) {
        let round = 0.5 + 0.5 * d[0] / (d[0] * d[0] + d[2] * d[2]).sqrt();
        for (what, want, is) in [("round", round, c[0] / light), ("high", d[1], c[1] / light), ("bright", 1.0, c[2] / light)] {
            assert!((want - is).abs() < 0.03, "{what} along {d:?}: {is}, not {want}");
        }
    }
    for m in 0..sky_cube::MIPS as usize {
        assert!((got[sides + m][2] / light - 1.0).abs() < 0.02, "mip {m} straight up: {:?}", got[sides + m]);
    }
    // The ground: a brown of 0.15, 0.14 and 0.11, under a blue of `light` all over and a red Sun half
    // way up at 2.0, which leaves 2.0 x 0.5 / pi.
    let ground = got[sides + sky_cube::MIPS as usize];
    assert!((ground[2] - 0.11 * light).abs() < 0.01, "the ground's blue: {ground:?}");
    let red = ground[0] - 0.15 * light * 0.5;
    assert!((red - 0.15 / std::f32::consts::PI).abs() < 0.15 * light * 0.5 + 0.01 && red > -0.01, "the ground's red: {ground:?}");
}
