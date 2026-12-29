//! Clear water: the file, the eye's height over the sea, and the shader itself on a graphics card, in a world whose
//! picture is made here: a sea with a flat bottom and a wall beyond it, each place coloured with where it is, so
//! what the water shows can be held against Snell's law and a mirror worked out by hand
//! (docs/design/water-rendering.md section 2.7).
//!
//! Seen red (2026-12-23), one fault at a time: water that slows light by 1.05 ("seen through the water 1.6 m off
//! (unbent 2.8): 2.709, not 2.395"), a bend that may land on what stands in front ("9 of 150 places show the post
//! through the water"), a mirror that never closes in on what it met ("8 m off the wall is in the mirror: [0, 0, 0,
//! 0]"), a sky whose light comes straight down ("0.5 m down, colour 0: 0.888, not 0.868"), a net that squeezes twice
//! ("the net 1.5 m down adds up to the light that came in: 1.0141122, not 1"), an eye height in 32 bits ("1.5 m up,
//! not 1.7") and water that sends back half its light ("way 0, colour 0: 0.005, not 0.01").

use glam::{DVec3, Mat4, Vec3};

use super::*;

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/92-clear-water.wgsl"));
const SHIPPED: &str = humanity_core::embedded_data::WATER_CLEAR_WATER_RON;

#[test]
fn the_shipped_file_reads_and_a_broken_one_says_why() {
    let w = Water::parse(SHIPPED).expect("the shipped file reads");
    assert_eq!(w.levels.iter().map(|l| l.id.as_str()).collect::<Vec<_>>(), ["off", "simplified", "full"]);
    assert!(!w.level("off").clear && w.level("simplified").clear && w.level("full").mirror_steps > 0);
    assert_eq!(w.level("no such level").id, DEFAULT_LEVEL);
    let with = |a: &str, b: &str| Water::parse(&SHIPPED.replacen(a, b, 1)).unwrap_err();
    assert!(with("id: \"full\"", "id: \"finest\"").contains("full"));
    assert!(with("mirror_steps: 22", "mirror_steps: 200").contains("mirror_steps"));
    assert!(with("net: 1.0", "net: -1.0").contains("net"));
}

const RADIUS: f64 = 6_371_000.0;

fn sea(mirror_steps: f32, net: f32) -> SeaHere {
    SeaHere { centre: DVec3::new(0.0, -RADIUS, 0.0), radius: RADIUS, net, mirror_steps, seen_m: 0.0 }
}

#[test]
fn the_eyes_height_over_the_sea_is_right_to_the_centimetre() {
    for (eye, high) in [(DVec3::new(0.0, 1.7, 0.0), 1.7), (DVec3::new(0.0, -12.34, 0.0), -12.34), (DVec3::new(1000.0, 5.0, 0.0), 5.0 + 1.0e6 / (2.0 * RADIUS))] {
        let [row, more] = sea(22.0, 1.0).rows(eye);
        assert!((f64::from(row[3]) - high).abs() < 0.005, "{eye}: {} m up, not {high}", row[3]);
        assert!((Vec3::new(row[0], row[1], row[2]).length() - 1.0).abs() < 1e-6 && row[1] > 0.999);
        assert_eq!(more, [1.0, 22.0, 1.0, 0.0]);
    }
}

/// The picture: 640 by 360, from an eye at `EYE` looking along +x and a little down, 60 degrees high.
const SIZE: (u32, u32) = (640, 360);
/// The wall beyond the water stands here, metres along x, and is this high.
const WALL_X: f32 = 24.0;
const WALL_H: f32 = 6.0;

struct Scene {
    eye: Vec3,
    look: Vec3,
    /// How deep the bottom is, metres.
    deep: f32,
    /// A post across the view this far along x, one pixel column in four, in front of the water.
    post: Option<f32>,
}

impl Scene {
    fn view_proj(&self) -> Mat4 {
        let up = if self.look.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let view = glam::camera::rh::view::look_to_mat4(self.eye, self.look.normalize(), up);
        glam::camera::rh::proj::directx::perspective(60f32.to_radians(), SIZE.0 as f32 / SIZE.1 as f32, 1.0e5, 0.1) * view
    }

    /// What the eye meets along each pixel's line without any water: red its x, green its height over the bottom
    /// (or its z on it), blue 0 for the bottom, 1 the wall, 2 the post, 3 the sky; alpha the metres ahead.
    fn picture(&self) -> Vec<[f32; 4]> {
        let back = self.view_proj().inverse();
        let ahead = self.look.normalize();
        let mut out = Vec::with_capacity((SIZE.0 * SIZE.1) as usize);
        for y in 0..SIZE.1 {
            for x in 0..SIZE.0 {
                let ndc = Vec3::new((x as f32 + 0.5) / SIZE.0 as f32 * 2.0 - 1.0, 1.0 - (y as f32 + 0.5) / SIZE.1 as f32 * 2.0, 0.5);
                let ray = (back.project_point3(ndc) - self.eye).normalize();
                let mut best = (f32::MAX, [0.2, 0.4, 3.0]);
                let mut meet = |t: f32, c: [f32; 3]| {
                    if t > 0.0 && t < best.0 {
                        best = (t, c);
                    }
                };
                let t = (-self.deep - self.eye.y) / ray.y;
                let p = self.eye + ray * t;
                if ray.y < 0.0 && p.x < WALL_X {
                    meet(t, [p.x, p.z, 0.0]);
                }
                let t = (WALL_X - self.eye.x) / ray.x;
                let p = self.eye + ray * t;
                if p.y < WALL_H && p.y > -self.deep {
                    meet(t, [p.x, p.y, 1.0]);
                }
                if let Some(at) = self.post.filter(|_| x % 4 == 0) {
                    meet((at - self.eye.x) / ray.x, [at, 0.0, 2.0]);
                }
                let far = if best.0 < f32::MAX { best.0 * ray.dot(ahead) } else { 6.5e4 };
                out.push([best.1[0], best.1[1], best.1[2], far]);
            }
        }
        out
    }
}

/// The shader's own functions with plain ones in place of the rest of the surface shader's, and `body` run once: it
/// writes `answers`. `waves`: how far the sea's pattern leans, 0 for a pattern that is flat.
fn ask(scene: &Scene, sea: SeaHere, waves: bool, body: &str, answers: usize) -> Option<Vec<[f32; 4]>> {
    use crate::renderer::test_gpu;
    use wgpu::util::DeviceExt;
    let gpu = test_gpu::open(test_gpu::Ask::new("clear water test"))?;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let text = |file: &str| match file {
        "20" => include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/20-surface-detail.wgsl")).replace('\r', ""),
        "93" => include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/93-lakes.wgsl")).replace('\r', ""),
        "84" => include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl")).replace('\r', ""),
        _ => include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl")).replace('\r', ""),
    };
    let from = |file: &str, start: &str, end: &str| {
        let t = text(file);
        let at = t.find(start).unwrap_or_else(|| panic!("{file} has {start}"));
        t[at..at + t[at..].find(end).expect("it ends") + end.len()].to_owned()
    };
    let constants: String = text("90").lines().filter(|l| l.starts_with("const WATER_EXT_") || l.starts_with("const WATER_REFRACTED")).map(|l| format!("{l}\n")).collect();
    let f0: String = text("20").lines().filter(|l| l.starts_with("const WATER_F0")).map(|l| format!("{l}\n")).collect();
    let source = format!(
        "struct Eye {{ view_proj: mat4x4<f32>, view_pos: vec4<f32>, taa: vec4<f32>, taa_hash: vec4<f32>, sea: vec4<f32>, sea_more: vec4<f32>,\n\
             light5_cone_inner: vec4<f32>, light6_cone_inner: vec4<f32>, cover_place: vec4<f32>, cover_turn: vec4<f32>, sun_color: vec4<f32> }}\n\
         @group(0) @binding(0) var<uniform> camera: Eye;\n@group(0) @binding(1) var<storage, read_write> answers: array<vec4<f32>>;\n\
         @group(0) @binding(2) var ground_tex: texture_2d_array<f32>;\n@group(0) @binding(3) var ground_samp: sampler;\n\
         @group(0) @binding(4) var albedo_texture: texture_2d<f32>;\n@group(0) @binding(5) var albedo_sampler: sampler;\n\
         const PI: f32 = 3.14159265;\nconst GROUND_LAYER_OCEAN: i32 = 0;\n{f0}{constants}\n\
         fn open_air_level(up: vec3<f32>) -> vec3<f32> {{ return vec3<f32>(1.0); }}\nfn camera_sky_here(up: vec3<f32>) -> f32 {{ return 1.0; }}\n\
         fn water_sea_state01() -> f32 {{ return 0.2; }}\nfn light_seen(c: vec3<f32>) -> vec3<f32> {{ return c; }}\n\
         fn aerial_apply(c: vec3<f32>, p: vec3<f32>) -> vec3<f32> {{ return c; }}\nfn sun_shadow(p: vec3<f32>, n: f32) -> f32 {{ return 1.0; }}\n\
         fn body_sun_dir() -> vec3<f32> {{ return vec3<f32>(0.0, 1.0, 0.0); }}\nfn body_sun() -> vec4<f32> {{ return vec4<f32>(1.0, 1.0, 1.0, 0.0); }}\n\
         fn micro_noise(p: vec3<f32>, period: f32) -> f32 {{ return 0.5; }}\n\
         fn water_sky_along(refl: vec3<f32>, n: vec3<f32>, sun: vec4<f32>, l: vec3<f32>, day: f32) -> vec3<f32> {{ return vec3<f32>(0.0, 0.0, 9.0); }}\n\
         {}\n{}\n{}\n{SHADER}\n{}\n{}\n\
         @compute @workgroup_size(1) fn ask() {{\n_ = camera.view_pos;\n_ = ground_tex;\n_ = ground_samp;\n_ = albedo_texture;\n_ = albedo_sampler;\n{body}\n}}\n",
        from("20", "struct WaterParts {", "\n}\n"),
        from("84", "fn cover_turned(", "\n}\n"),
        from("90", "fn underwater_apply(", "\n}\n"),
        from("93", "fn lake_takes(", "\n}\n"),
        from("93", "fn lake_near(", "\n}\n"),
    );
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("clear water test"), source: wgpu::ShaderSource::Wgsl(source.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("clear water test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    let [high, more] = sea.rows(scene.eye.as_dvec3());
    let m = scene.view_proj().to_cols_array_2d();
    let block: Vec<[f32; 4]> = [
        m[0], m[1], m[2], m[3],
        [scene.eye.x, scene.eye.y, scene.eye.z, 0.0],
        [0.0; 4], [0.0; 4],
        high, more,
        [0.0, 1.0, 0.0, 0.0], // the water takes its full share
        [sea.centre.x as f32, sea.centre.y as f32, sea.centre.z as f32, sea.radius as f32],
        [0.0; 4], [0.0, 0.0, 0.0, 1.0], [0.0; 4],
    ]
    .to_vec();
    let camera = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: None, contents: bytemuck::cast_slice(&block), usage: wgpu::BufferUsages::UNIFORM });
    let bytes = (answers * 16) as u64;
    let out = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    let read = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: bytes, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let texture = |size: (u32, u32), levels: u32, format, texels: &[u8]| {
        device.create_texture_with_data(
            queue,
            &wgpu::TextureDescriptor {
                label: None,
                size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
                mip_level_count: levels,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING,
                view_formats: &[],
            },
            wgpu::util::TextureDataOrder::MipMajor,
            texels,
        )
    };
    let halves: Vec<u16> = scene.picture().iter().flatten().map(|v| crate::renderer::atmo_luts::f32_to_f16_bits(*v)).collect();
    let picture = texture(SIZE, 1, wgpu::TextureFormat::Rgba16Float, bytemuck::cast_slice(&halves)).create_view(&Default::default());
    // The sea's pattern, 16 m across: 12 waves of every way, 0.6 to 2 m long, their slopes in red and green.
    let n = 512u32;
    let slope = |x: f32, y: f32| {
        let mut g = [0.0f32; 2];
        for k in 0..12 {
            let a = k as f32 * 2.399_963;
            let turns = 8.0 + (k * 7 % 18) as f32;
            let (kx, ky) = ((turns * a.cos()).round(), (turns * a.sin()).round());
            let s = (std::f32::consts::TAU * (kx * x + ky * y) + k as f32 * 1.7).sin() * 0.28;
            let len = kx.hypot(ky).max(1.0);
            g[0] += s * kx / len;
            g[1] += s * ky / len;
        }
        g
    };
    let mut level: Vec<[f32; 2]> = (0..n * n).map(|i| if waves { slope((i % n) as f32 / n as f32, (i / n) as f32 / n as f32) } else { [0.0; 2] }).collect();
    let (mut size, mut levels, mut texels) = (n, 0, Vec::<i8>::new());
    loop {
        texels.extend(level.iter().flat_map(|g| [(g[0].clamp(-1.0, 1.0) * 127.0) as i8, (g[1].clamp(-1.0, 1.0) * 127.0) as i8]));
        levels += 1;
        if size == 1 {
            break;
        }
        let half = size / 2;
        let at = |x: u32, y: u32| level[(y * size + x) as usize];
        level = (0..half * half)
            .map(|i| {
                let (x, y) = (i % half * 2, i / half * 2);
                let four = [at(x, y), at(x + 1, y), at(x, y + 1), at(x + 1, y + 1)];
                [0, 1].map(|c| four.iter().map(|g| g[c]).sum::<f32>() / 4.0)
            })
            .collect();
        size = half;
    }
    // The shader reads the slopes as 0..1 about a half, as the ground's array holds them.
    let bytes8: Vec<u8> = texels.chunks(2).flat_map(|g| [(i16::from(g[0]) + 128) as u8, (i16::from(g[1]) + 128) as u8, 128, 255]).collect();
    let ground = texture((n, n), levels, wgpu::TextureFormat::Rgba8Unorm, &bytes8)
        .create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() });
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        address_mode_u: wgpu::AddressMode::Repeat,
        address_mode_v: wgpu::AddressMode::Repeat,
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        mipmap_filter: wgpu::MipmapFilterMode::Linear,
        ..Default::default()
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: None,
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: camera.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: out.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(&ground) },
            wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(&sampler) },
            wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&picture) },
            wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&sampler) },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(1, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&out, 0, &read, 0, bytes);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers map"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let got = bytemuck::cast_slice(&read.slice(..).get_mapped_range().expect("mapped")).to_vec();
    Some(got)
}

const UP: &str = "let up = vec3<f32>(0.0, 1.0, 0.0);\nlet eye = camera.view_pos.xyz;\n";

fn near(got: f32, want: f32, by: f32, what: &str) {
    assert!((got - want).abs() <= by, "{what}: {got}, not {want}");
}

#[test]
fn calm_water_bends_what_lies_under_it_as_snells_law_says() {
    let scene = Scene { eye: Vec3::new(0.0, 2.0, 0.0), look: Vec3::new(1.0, -0.6, 0.0), deep: 1.5, post: None };
    let at = [1.6f32, 3.0, 8.0];
    let body: String = at
        .iter()
        .enumerate()
        .map(|(i, x)| {
            format!(
                "{{ let p = vec3<f32>({x:?}, 0.0, 0.1); let ray = normalize(p - eye);\n\
                 let b = sea_behind(p, ray, refract(ray, up, 1.0 / SEA_INDEX), sea_on_screen(p));\n\
                 answers[{i}] = vec4<f32>(b.light, b.wet); }}\n"
            )
        })
        .collect();
    let Some(a) = ask(&scene, sea(22.0, 1.0), false, &format!("{UP}{body}"), 3) else { return println!("no graphics card: not checked") };
    for (x, got) in at.iter().zip(&a) {
        // Down to the bottom 1.5 m under the surface, at the bent angle.
        let ray = (Vec3::new(*x, 0.0, 0.1) - scene.eye).normalize();
        let sin = ray.x.hypot(ray.z) / 1.333;
        let lands = x + 1.5 * sin / (1.0 - sin * sin).sqrt() * ray.x / ray.x.hypot(ray.z);
        let unbent = x + 1.5 * *x / 2.0;
        assert_eq!(got[2], 0.0, "the bottom is what shows at {x} m");
        near(got[0], lands, 0.12 * (unbent - lands) + 0.03, &format!("seen through the water {x} m off (unbent {unbent})"));
    }
}

#[test]
fn nothing_in_front_of_the_water_is_drawn_in_it() {
    let scene = Scene { eye: Vec3::new(0.0, 2.0, 0.0), look: Vec3::new(1.0, -0.6, 0.0), deep: 1.5, post: Some(1.2) };
    // Every place along a stretch whose own line of sight misses the post. (Here and below a loop's length comes
    // from the camera's block: one the shader compiler knows it writes out turn by turn, which took it 30 s.)
    let body = format!(
        "{UP}var worst = 0.0;\nvar asked = 0.0;\nfor (var i = 0; i < 200 * i32(camera.sea_more.z); i = i + 1) {{\n\
           let p = vec3<f32>(3.0, 0.0, -1.0 + f32(i) * 0.01);\nlet here = sea_on_screen(p);\nif (sea_far_at(here.xy) < here.z) {{ continue; }}\n\
           let ray = normalize(p - eye);\nlet wavy = normalize(vec3<f32>(0.2 * sin(f32(i)), 1.0, 0.2 * cos(f32(i) * 1.7)));\n\
           let b = sea_behind(p, ray, refract(ray, wavy, 1.0 / SEA_INDEX), here);\nasked = asked + 1.0;\n\
           if (b.wet <= 0.0) {{ worst = worst + 1.0; }}\n}}\nanswers[0] = vec4<f32>(worst, asked, 0.0, 0.0);\n"
    );
    let Some(a) = ask(&scene, sea(22.0, 1.0), false, &body, 1) else { return println!("no graphics card: not checked") };
    assert!(a[0][1] > 100.0, "asked {} places", a[0][1]);
    assert_eq!(a[0][0], 0.0, "{} of {} places show the post through the water", a[0][0], a[0][1]);
}

#[test]
fn the_mirror_shows_the_wall_beyond_the_water_at_its_own_height() {
    let scene = Scene { eye: Vec3::new(0.0, 2.0, 0.0), look: Vec3::new(1.0, -0.1, 0.0), deep: 3.0, post: None };
    let at = [8.0f32, 10.0, 18.0, 2.5];
    let body: String = at
        .iter()
        .enumerate()
        .map(|(i, x)| format!("{{ let p = vec3<f32>({x:?}, 0.0, 0.1); let ray = normalize(p - eye); answers[{i}] = sea_mirrors(p, reflect(ray, up), 0.5); }}\n"))
        .collect();
    let Some(a) = ask(&scene, sea(22.0, 1.0), false, &format!("{UP}{body}"), 4) else { return println!("no graphics card: not checked") };
    for (x, got) in at.iter().zip(&a).take(3) {
        let height = (WALL_X - x) * 2.0 / x; // as steeply up as the eye looked down
        assert!(got[3] > 0.9 && (got[2] - 1.0).abs() < 0.05, "{x} m off the wall is in the mirror: {got:?}");
        near(got[1], height, 0.25, &format!("the mirror {x} m off shows the wall at its height"));
    }
    // Close by, the mirrored line goes over the wall, 17 m up: the sky's.
    assert_eq!(a[3][3], 0.0, "over the wall there is nothing: {:?}", a[3]);
}

#[test]
fn from_below_the_world_above_is_one_circle_and_the_rest_a_mirror() {
    let scene = Scene { eye: Vec3::new(0.0, -2.0, 0.0), look: Vec3::new(1.0, 0.3, 0.0), deep: 5.0, post: None };
    let ways = [20.0f32, 40.0, 60.0, 75.0];
    let body: String = ways
        .iter()
        .enumerate()
        .map(|(i, deg)| {
            let x = 2.0 * deg.to_radians().tan();
            format!("{{ let p = vec3<f32>({x:?}, 0.0, 0.0); answers[{i}] = vec4<f32>(sea_from_below(p, vec2<f32>(10.0, 10.0), up, up, normalize(eye - p)), 0.0); }}\n")
        })
        .collect();
    let Some(a) = ask(&scene, sea(22.0, 1.0), false, &format!("{UP}{body}"), 4) else { return println!("no graphics card: not checked") };
    // The sky is 9 units of blue here; 2 to 3 m of water leave most of it.
    assert!(a[0][2] > 7.5 && a[1][2] > 7.0, "inside 48.6 degrees the sky comes in: {:?} {:?}", a[0], a[1]);
    assert!(a[2][2] < 1.5 && a[3][2] < 1.5, "outside it none does: {:?} {:?}", a[2], a[3]);
}

#[test]
fn daylight_fails_with_depth_red_first_and_the_net_moves_light_without_making_any() {
    let scene = Scene { eye: Vec3::new(0.0, 1.0, 0.0), look: Vec3::new(0.0, -1.0, 0.0), deep: 3.0, post: None };
    let depths = [0.5f32, 1.5, 4.0, 10.0, 40.0];
    let each: String = depths
        .iter()
        .enumerate()
        .map(|(i, d)| {
            format!(
                "{{ let one = day_under(vec3<f32>(0.0, {:?}, 0.0), up); var mean = 0.0; var square = 0.0;\n\
                 for (var k = 0; k < 4096 * i32(camera.sea_more.z); k = k + 1) {{ let q = vec3<f32>(f32(k % 64) * 0.125 - 4.0, {:?}, f32(k / 64) * 0.125 - 4.0);\n\
                   let n = sea_net(q, vec3<f32>(0.0, -1.0, 0.0), up, {d:?}); mean = mean + n / 4096.0; square = square + n * n / 4096.0; }}\n\
                 answers[{}] = vec4<f32>(one.sky, mean); answers[{}] = vec4<f32>(sqrt(max(square - mean * mean, 0.0))); }}\n",
                -d, -d, i * 2, i * 2 + 1
            )
        })
        .collect();
    let Some(a) = ask(&scene, sea(22.0, 1.0), true, &format!("{UP}{each}answers[10] = vec4<f32>(day_under(vec3<f32>(3.0, 0.5, 0.0), up).sun, 0.0);\n"), 11) else { return println!("no graphics card: not checked") };
    for (i, d) in depths.iter().enumerate() {
        let (sky, contrast) = (a[i * 2], a[i * 2 + 1][0]);
        for (c, takes) in [0.115f32, 0.042, 0.021].iter().enumerate() {
            near(sky[c], (-takes * d * 1.2).exp() * 0.93, 0.01, &format!("the sky's light {d} m down, colour {c}"));
        }
        near(sky[3], 1.0, 0.005, &format!("the net {d} m down adds up to the light that came in"));
        match i {
            1 | 2 => assert!(contrast > 0.09, "{d} m down the net is plain to see: it varies by {contrast}"),
            4 => assert!(contrast < 0.03, "{d} m down it is all but gone: {contrast}"),
            _ => {}
        }
    }
    assert_eq!(a[10], [1.0, 1.0, 1.0, 0.0], "over the water the day is whole");
}

#[test]
fn the_water_between_shines_with_what_is_left_of_the_day_at_each_depth() {
    // Down from the surface through 5,000 m, level at 30 m, and up from 30 m to the surface.
    let ways = [(Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, -5000.0, 0.0)), (Vec3::new(0.0, -30.0, 0.0), Vec3::new(50.0, -30.0, 0.0)), (Vec3::new(0.0, -30.0, 0.0), Vec3::new(20.0, -0.001, 0.0))];
    for (i, (eye, to)) in ways.iter().enumerate() {
        let scene = Scene { eye: *eye, look: Vec3::new(1.0, -0.1, 0.0), deep: 100.0, post: None };
        let body = format!("answers[0] = vec4<f32>(underwater_apply(vec3<f32>(0.0), vec3<f32>({:?}, {:?}, {:?}), false), 0.0);\n", to.x, to.y, to.z);
        let Some(a) = ask(&scene, sea(22.0, 1.0), false, &body, 1) else { return println!("no graphics card: not checked") };
        for (c, (takes, own)) in [(0.115f64, 0.010f64), (0.042, 0.0375), (0.021, 0.069)].iter().enumerate() {
            // The same sum, step by step.
            let wet = if eye.y > 0.0 { (Vec3::new(0.0, 0.0, 0.0), *to) } else { (*eye, *to) };
            let long = f64::from(wet.0.distance(wet.1));
            let steps = 200_000;
            let sum: f64 = (0..steps)
                .map(|k| {
                    let s = (k as f64 + 0.5) / steps as f64;
                    let depth = -(f64::from(wet.0.y) + f64::from(wet.1.y - wet.0.y) * s);
                    2.0 * own * takes * (-takes * (depth + s * long)).exp() * long / steps as f64
                })
                .sum();
            near(a[0][c], sum as f32, 0.02 * sum as f32 + 1e-5, &format!("way {i}, colour {c}"));
        }
    }
}

/// What the water of a lake takes of each colour a metre, a disc being seen `seen` metres down (`lake_takes`).
fn takes(seen: f32) -> [f32; 3] {
    let k = 1.7 / seen;
    [0.28 + 0.75 * k, 0.035 + 0.80 * k, 0.01 + 1.45 * k]
}

/// A LAKE TAKES ITS SHARE OF THE LIGHT ON BOTH WAYS (2026-12-23): of a bottom of known brightness, what comes up through
/// the water of a clear and of a murky lake is worked out by hand; the rest is the lake's own colour; at its edge it has
/// none; and where there is no bottom it is its own colour alone.
#[test]
fn a_lake_shows_its_bottom_as_far_as_it_is_clear() {
    const OWN: [f32; 3] = [0.02, 0.03, 0.05];
    for (deep, seen) in [(1.0f32, 3.0f32), (1.0, 12.0), (3.0, 3.0), (0.004, 3.0)] {
        let scene = Scene { eye: Vec3::new(0.0, 2.0, 0.0), look: Vec3::new(1.0, -0.6, 0.0), deep, post: None };
        let body = format!(
            "{UP}let p = vec3<f32>(3.0, 0.0, 0.1);\nlet ray = normalize(p - eye);\nvar parts: WaterParts;\nparts.body = vec3<f32>({:?}, {:?}, {:?});\n\
             parts.mirrored = reflect(ray, up);\nparts.sky = vec3<f32>(0.0);\nparts.glint = vec3<f32>(0.0);\nparts.turns_back = 0.0;\n\
             answers[0] = vec4<f32>(lake_near(p, vec2<f32>(10.0, 10.0), up, up, -ray, parts, {seen:?}, 1.0, up, vec3<f32>(0.0)), 0.0);\n",
            OWN[0], OWN[1], OWN[2]
        );
        let Some(a) = ask(&scene, sea(22.0, 1.0), false, &body, 1) else { return println!("no graphics card: not checked") };
        // The bottom's red is how far along x it lies (`Scene::picture`), its green how far along z, its blue nothing.
        let ray = (Vec3::new(3.0, 0.0, 0.1) - scene.eye).normalize();
        let sin = ray.x.hypot(ray.z) / 1.333;
        let up_way = deep / (1.0 - sin * sin).sqrt();
        let lands = 3.0 + up_way * sin * ray.x / ray.x.hypot(ray.z);
        for (c, (bottom, own)) in [(lands, OWN[0]), (0.1 * lands / 3.0, OWN[1]), (0.0, OWN[2])].into_iter().enumerate() {
            let left = (-takes(seen)[c] * (up_way + 1.2 * deep)).exp();
            near(a[0][c], bottom * left + own * (1.0 - left), 0.06 * bottom * left + 0.004, &format!("{deep} m of water seen {seen} m into, colour {c}"));
        }
    }
    // Over the open horizon there is no bottom.
    let scene = Scene { eye: Vec3::new(0.0, 2.0, 0.0), look: Vec3::new(-1.0, -0.3, 0.0), deep: 3000.0, post: None };
    let body = format!(
        "{UP}let p = vec3<f32>(-6.0, 0.0, 0.0);\nlet ray = normalize(p - eye);\nvar parts: WaterParts;\nparts.body = vec3<f32>(0.02, 0.03, 0.05);\n\
         parts.mirrored = reflect(ray, up);\nparts.sky = vec3<f32>(1.0, 2.0, 3.0);\nparts.glint = vec3<f32>(0.0);\nparts.turns_back = 0.25;\n\
         answers[0] = vec4<f32>(lake_near(p, vec2<f32>(10.0, 10.0), up, up, -ray, parts, 3.0, 1.0, up, vec3<f32>(0.0)), 0.0);\n"
    );
    let Some(a) = ask(&scene, sea(0.0, 0.0), false, &body, 1) else { return println!("no graphics card: not checked") };
    for (c, (own, sky)) in [(0.02, 1.0), (0.03, 2.0), (0.05, 3.0)].into_iter().enumerate() {
        near(a[0][c], own * 0.75 + sky * 0.25, 0.01, &format!("deep water is its own colour and the sky's mirror, colour {c}"));
    }
}
