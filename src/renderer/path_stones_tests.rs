//! Tests of path_stones.rs and of its shader, 87-path-stones.wgsl, run as it is by the shader interpreter: the
//! file's mistakes are named, the glow follows the ship's day, a path is as bright from far off as from near,
//! and its patterns stay inside the limit on strong stripes from any height. `snapshot_glow_stones` draws the
//! path on a graphics card (`just snapshot glow_stones`, or GitHub's pictures.yml).

use super::*;
use crate::renderer::exposure::curve::Look;
use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
use crate::renderer::tone_curve::tone_curve;

const SHIPPED: &str = humanity_core::embedded_data::MARKS_PATHS_RON;
const PART: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/87-path-stones.wgsl"));

fn the_day() -> Sunline {
    Sunline::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the sunline reads")
}

fn shipped() -> Paths {
    Paths::parse(SHIPPED).expect("the shipped paths read")
}

/// From the text's `from` up to its next `to`.
fn cut(text: &'static str, from: &str, to: &str) -> &'static str {
    let a = text.find(from).unwrap_or_else(|| panic!("the shader has {from}"));
    &text[a..a + text[a..].find(to).unwrap_or_else(|| panic!("the shader has {to} after {from}"))]
}

/// The shader's part with what it calls. With `rows` it reads those instead of the buffer, which the
/// interpreter has none of.
fn shader(rows: Option<&[[f32; 4]; ROWS]>) -> String {
    let patterns = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl"));
    let cover = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl"));
    let mut part = PART.to_string();
    if let Some(rows) = rows {
        let read = "return bitcast<vec4<f32>>(surface_marks[i]);";
        assert_eq!(part.matches(read).count(), 1, "path_row reads the buffer in one place");
        let all: Vec<String> = rows.iter().map(|r| format!("vec4<f32>({:?}, {:?}, {:?}, {:?})", r[0], r[1], r[2], r[3])).collect();
        part = part.replace(read, &format!("var rows = array<vec4<f32>, {ROWS}>({}); return rows[i];", all.join(", ")));
    }
    [
        "@group(0) @binding(14) var<storage, read> surface_marks: array<vec4<u32>>;\n",
        cut(patterns, "const LATTICE_HASH_KX", "// FBM"),
        cut(cover, "struct Covered {", "// `v` turned"),
        cut(cover, "fn cover_turned", "\n}\n"),
        "\n}\n",
        &part,
    ]
    .concat()
}

/// The shipped stones in a path of `pattern`, 5.6 m wide and 74 m long along +Z from the origin, seen from `over_m` up.
fn path(pattern: Pattern, over_m: f32) -> (Laid, [[f32; 4]; ROWS]) {
    let p = shipped();
    let laid = Laid { pattern, long_m: 74.0, wide_m: 5.6, ..p.laid[0].clone() };
    let packed = rows(p.of(&laid).unwrap(), &laid, (Vec3::ZERO, Quat::IDENTITY), 1.0, Vec3::Y * over_m);
    (laid, packed)
}

fn dice(i: u32, k: u32) -> f32 {
    let mut h = i.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 16)).wrapping_mul(0x7FEB_352D);
    h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

#[test]
fn the_shipped_file_reads_and_a_broken_one_says_why() {
    let p = shipped();
    assert!(!p.laid.is_empty());
    for (from, to, says) in [
        ("cell_m: 0.034", "cell_m: 0.0", "cell_m"),
        ("stone_m: (0.007, 0.032)", "stone_m: (0.007, 0.05)", "stone_m"),
        ("0.90), 0.04)", "0.90), 0.4)", "shares"),
        ("halves_h: 8.0", "halves_h: 0.0", "halves_h"),
        ("from: (108.5, -3.5), long_m: 32.5", "from: (108.5, -3.5), long_m: 0.5", "long_m"),
    ] {
        assert_eq!(SHIPPED.matches(from).count(), 1, "{from}");
        assert!(Paths::parse(&SHIPPED.replace(from, to)).unwrap_err().contains(says), "{to}");
    }
    assert!(Paths::parse(&SHIPPED.replace("stones: \"glow_stones\"", "stones: \"gravel\"")).unwrap_err().contains("gravel"));
}

/// They drink the day's light, glow brightest at dusk and fade all night, with no step at any minute.
#[test]
fn the_glow_follows_the_ships_day() {
    let day = the_day();
    let p = shipped();
    let s = &p.stones[0];
    let at = |h: f32| s.glow_left(&day, h);
    assert_eq!(at(12.0), 1.0, "full by day");
    assert!(at(day.dusk_h) > 0.95, "and at dusk: {}", at(day.dusk_h));
    let start = day.dusk_h - day.ramp_h * 0.5;
    assert!((at(start + s.halves_h) - 0.5).abs() < 1.0e-3, "half after {} hours: {}", s.halves_h, at(start + s.halves_h));
    for m in 0..1440 {
        let (a, b) = (at(m as f32 / 60.0), at((m + 1) as f32 / 60.0));
        assert!((a - b).abs() < 0.06 && a > 0.0, "minute {m}: {a} then {b}");
    }
}

/// THE SAME LIGHT FROM NEAR AND FAR, straight down and at a slant: with a pixel far smaller than a stone, as wide
/// as one, and many squares wide, the path sends what its stones add up to. Were they to differ, a dim band
/// would walk along the path ahead of you.
#[test]
fn a_path_is_as_bright_from_far_off_as_from_near() {
    let (laid, packed) = path(Pattern::Drifts, 1.7);
    let level = |packed: &[[f32; 4]; ROWS], pixel: [f32; 2], n: u32| {
        let module = Evaluator::parse(&shader(Some(packed))).expect("the part parses");
        let ev = Evaluator::new(&module);
        let v = |a: f32, b: f32| Value::vec(&[a, b]);
        let (mut sent, mut wanted) = (0.0, 0.0);
        for i in 0..n {
            let at = v((dice(i, 1) - 0.5) * 5.0, 10.0 + 50.0 * dice(i, 2));
            let half = Value::F32(laid.wide_m * 0.5);
            let share = ev.call("path_share", vec![Value::U32(0), at.clone(), half.clone(), v(pixel[0], pixel[1])]).expect("path_share runs").floats().unwrap()[0];
            let Value::Composite(light) = ev.call("path_light", vec![Value::U32(0), at, half, v(pixel[0], 0.0), v(0.0, pixel[1]), Value::F32(1.0)]).expect("path_light runs") else { panic!("a struct") };
            sent += light[0].floats().unwrap()[..3].iter().sum::<f32>();
            wanted += share * packed[7][1] * packed[8][..3].iter().sum::<f32>();
        }
        sent / wanted
    };
    let cell = packed[3][0];
    std::thread::scope(|s| {
        let runs = [([0.05, 0.05], 6000), ([0.35, 0.35], 6000), ([0.2, 0.7], 6000), ([0.9, 0.9], 3000), ([2.0, 2.0], 3000), ([0.5, 9.0], 3000)];
        let all: Vec<_> = runs.map(|(cells, n)| (cells, s.spawn(move || level(&packed, cells.map(|c| c * cell), n)))).into_iter().collect();
        for (cells, run) in all {
            let got = run.join().expect("it runs");
            assert!((got - 1.0).abs() < 0.14, "a pixel {cells:?} squares wide sees {got} of the light there is");
        }
    });
}

/// How much of a view of the path is covered by more than five pairs of light and dark, each a tenth of white
/// apart (BT.1702-3, docs/reference/findings/2026-12-23-flash-and-pattern-limits.md, B5): on the darkest street,
/// the path alone in view and the eye used to it, from `up` metres, `down` degrees down, `round` degrees off its way.
fn striped(pattern: Pattern, [up, down, round]: [f32; 3], eased: bool) -> f32 {
    const W: usize = 128;
    const H: usize = 72;
    let (laid, mut packed) = path(pattern, up);
    if !eased {
        packed[2][2] = 1.0;
    }
    let module = Evaluator::parse(&shader(Some(&packed))).expect("the part parses");
    let ev = Evaluator::new(&module);
    let ((sd, cd), (sr, cr)) = (down.to_radians().sin_cos(), round.to_radians().sin_cos());
    let nits = |x: usize, y: usize| {
        // A view 90 degrees high.
        let (a, b) = ((x as f32 + 0.5 - W as f32 * 0.5) / (H as f32 * 0.5), (H as f32 * 0.5 - y as f32 - 0.5) / (H as f32 * 0.5));
        let (rise, ahead) = (b * cd - sd, cd + b * sd);
        if rise > -1.0e-3 {
            return 0.0;
        }
        let t = up / -rise;
        let (dx, dz) = ((ahead * sr + a * cr) * t, (ahead * cr - a * sr) * t);
        if dx.abs() > laid.wide_m * 0.5 || !(0.0..=laid.long_m).contains(&(30.0 + dz)) {
            return 0.003;
        }
        let steep = -rise / (a * a + b * b + 1.0).sqrt();
        let (px, far) = (t / (H as f32 * 0.5), dx.hypot(dz).max(1.0e-3));
        let wide = [(px * dz / far).hypot(px / steep * dx / far), (px * dx / far).hypot(px / steep * dz / far)];
        let args = vec![Value::U32(0), Value::vec(&[dx, 30.0 + dz]), Value::F32(laid.wide_m * 0.5), Value::vec(&wide)];
        let share = ev.call("path_share", args).expect("path_share runs").floats().unwrap()[0];
        let c = &packed[8];
        share * packed[7][1] * packed[3][3] * light::luminance([c[0], c[1], c[2]]) * light::LUX_PER_UNIT + 0.002
    };
    let seen: Vec<f32> = (0..W * H).map(|i| nits(i % W, i / W)).collect();
    let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let gain = look.exposure_for(seen.iter().sum::<f32>() / seen.len() as f32) / light::LUX_PER_UNIT;
    let shown: Vec<f32> = seen.iter().map(|n| tone_curve(n * gain)).collect();
    let mut marked = vec![false; W * H];
    let mut line = |n: usize, at: &dyn Fn(usize) -> usize| {
        // The peaks and valleys a tenth of white or more apart.
        let (mut turns, mut rising) = (vec![0usize], None);
        for i in 1..n {
            let step = shown[at(i)] - shown[at(*turns.last().unwrap())];
            if rising.is_some_and(|r| (step > 0.0) == r && step != 0.0) {
                *turns.last_mut().unwrap() = i;
            } else if step.abs() >= 0.1 {
                rising = Some(step > 0.0);
                turns.push(i);
            }
        }
        if turns.len() - 1 > 10 {
            (turns[0]..=*turns.last().unwrap()).for_each(|i| marked[at(i)] = true);
        }
    };
    (0..H).for_each(|y| line(W, &|i| y * W + i));
    (0..W).for_each(|x| line(H, &|i| i * W + x));
    marked.iter().filter(|m| **m).count() as f32 / marked.len() as f32
}

/// NO STRONG STRIPES. Swirls and waves are bands, so from every height they stay under 40% of the view; drawn at
/// full strength from a balcony they would not, which shows that this can fail.
#[test]
fn no_pattern_fills_the_view_with_strong_stripes() {
    let views = [[1.75, 45.0, 45.0], [2.4, 60.0, 45.0], [2.6, 90.0, 90.0], [4.0, 90.0, 90.0], [8.0, 75.0, 90.0], [14.0, 60.0, 90.0]];
    std::thread::scope(|s| {
        let mut all = Vec::new();
        for pattern in [Pattern::Swirls, Pattern::Waves] {
            for view in views {
                all.push((pattern, view, s.spawn(move || striped(pattern, view, true))));
            }
        }
        let full = s.spawn(|| striped(Pattern::Swirls, [3.5, 90.0, 90.0], false));
        for (pattern, view, run) in all {
            let got = run.join().expect("it runs");
            assert!(got <= 0.4, "{pattern:?} from {view:?}: strong stripes over {:.0}% of the view", got * 100.0);
        }
        assert!(full.join().expect("it runs") > 0.4, "at full strength from a balcony the limit is passed");
    });
}

/// THE PICTURE: the shipped path at midnight and at noon, from where a person stands on it, drawn by the shader
/// itself on a graphics card. The paving round it is plain and the street's lamps are an even light.
#[test]
#[ignore = "draws a picture on a graphics card: just snapshot glow_stones"]
fn snapshot_glow_stones() {
    let Some(gpu) = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("glow stones")) else {
        return eprintln!("no graphics card: no picture");
    };
    const SIZE: (u32, u32) = (1280, 720);
    let day = the_day();
    let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("the eye's file reads");
    let p = shipped();
    // Along +Z, as they lie one behind the other on the street.
    let first = p.laid[0].from.0;
    let draw = |name: &str, hour: f32, lux: f32, eye: Vec3, down: f32| {
        let mut buffer: Vec<[f32; 4]> = vec![[0.0, 0.0, f32::from_bits(p.laid.len() as u32), f32::from_bits(1)]];
        for l in &p.laid {
            let s = p.of(l).unwrap();
            buffer.extend(rows(s, l, (Vec3::Z * (l.from.0 - first), Quat::IDENTITY), s.glow_left(&day, hour), eye));
        }
        let how = [[eye.x, eye.y, eye.z, down.to_radians()], [SIZE.0 as f32, SIZE.1 as f32, light::units(lux, [1.0; 3]) / std::f32::consts::PI, 0.0]];
        let seen = run(&gpu, &buffer, &how, SIZE);
        let nits = seen.iter().map(|c| light::luminance([c[0], c[1], c[2]])).sum::<f32>() / seen.len() as f32 * light::LUX_PER_UNIT;
        let gain = look.exposure_for(nits);
        let bytes = seen.iter().flat_map(|c| {
            let to = |v: f32| humanity_terrain::planet_albedo::linear_to_srgb_byte(tone_curve(v * gain));
            [to(c[0]), to(c[1]), to(c[2]), 255]
        });
        let path = format!("tests/snapshots/{name}.png");
        image::RgbaImage::from_raw(SIZE.0, SIZE.1, bytes.collect()).expect("a picture").save(&path).expect("it is written");
        println!("{path}: {nits:.2} nits");
    };
    let eye = Vec3::new(1.2, 1.75, 0.4);
    draw("glow_stones_midnight", 0.0, 12.0, eye, 22.0);
    draw("glow_stones_by_day", 12.0, day.day.lux, eye, 22.0);
    draw("glow_stones_drifts", 0.0, 12.0, Vec3::new(1.2, 1.75, 33.0), 22.0);
    draw("glow_stones_close", 0.0, 12.0, Vec3::new(0.0, 0.6, 9.0), 55.0);
}

/// What the eye sees of `buffer`'s paths (light in the render's units): `how` is where it stands and how far down it
/// looks, then the picture's size and what falls on the ground over pi. Eight looks a pixel, as the game's frames add up.
fn run(gpu: &crate::renderer::test_gpu::Gpu, buffer: &[[f32; 4]], how: &[[f32; 4]; 2], (w, h): (u32, u32)) -> Vec<[f32; 4]> {
    use wgpu::util::DeviceExt;
    let src = shader(None)
        + "
@group(1) @binding(0) var<uniform> how: array<vec4<f32>, 2>;
@group(1) @binding(1) var<storage, read_write> told: array<vec4<f32>>;
fn way(xy: vec2<f32>) -> vec3<f32> {
    let a = vec2<f32>(how[1].x * 0.5 - xy.x, how[1].y * 0.5 - xy.y) / (how[1].y * 0.62);
    let c = cos(how[0].w);
    let s = sin(how[0].w);
    return vec3<f32>(a.x, a.y * c - s, c + a.y * s);
}
fn ground(xy: vec2<f32>) -> vec3<f32> {
    let d = way(xy);
    return how[0].xyz + d * (how[0].y / max(-d.y, 1.0e-4));
}
@compute @workgroup_size(8, 8) fn look(@builtin(global_invocation_id) id: vec3<u32>) {
    let w = u32(how[1].x);
    if (id.x >= w || id.y >= u32(how[1].y)) { return; }
    var sum = vec3<f32>(0.0);
    for (var k = 0u; k < 8u; k = k + 1u) {
        let xy = vec2<f32>(id.xy) + vec2<f32>((f32(k) + 0.5) / 8.0, fract(f32(k) * 0.618 + 0.3));
        let d = way(xy);
        if (d.y > -0.002) { continue; }
        let p = ground(xy);
        let plain = Covered(vec3<f32>(0.37, 0.35, 0.32), vec3<f32>(0.0, 1.0, 0.0), 0.0, 0.8, 1.0, vec3<f32>(0.04));
        let s = path_stones(p, vec3<f32>(0.0, 1.0, 0.0), -normalize(d), ground(xy + vec2<f32>(1.0, 0.0)) - p, ground(xy + vec2<f32>(0.0, 1.0)) - p, plain);
        let n = normalize(s.on.normal + s.lean);
        sum = sum + s.on.albedo * how[1].z * (0.6 + 0.4 * dot(n, normalize(vec3<f32>(0.5, 0.8, 0.3))) / 0.808) + s.sends;
    }
    told[id.y * w + id.x] = vec4<f32>(sum / 8.0, 1.0);
}
";
    let (device, queue) = (&gpu.device, &gpu.queue);
    let init = |rows: &[[f32; 4]], usage| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("glow stones"), contents: bytemuck::cast_slice(rows), usage });
    let (paths, how) = (init(buffer, wgpu::BufferUsages::STORAGE), init(how, wgpu::BufferUsages::UNIFORM));
    let size = u64::from(w * h) * 16;
    let empty = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("glow stones"), size, usage, mapped_at_creation: false });
    let told = empty(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = empty(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("glow stones"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("glow stones"),
        layout: None,
        module: &module,
        entry_point: Some("look"),
        compilation_options: Default::default(),
        cache: None,
    });
    let marks = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glow stones"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[wgpu::BindGroupEntry { binding: 14, resource: paths.as_entire_binding() }],
    });
    let view = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("glow stones"),
        layout: &pipeline.get_bind_group_layout(1),
        entries: &[wgpu::BindGroupEntry { binding: 0, resource: how.as_entire_binding() }, wgpu::BindGroupEntry { binding: 1, resource: told.as_entire_binding() }],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &marks, &[]);
        pass.set_bind_group(1, &view, &[]);
        pass.dispatch_workgroups(w.div_ceil(8), h.div_ceil(8), 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the picture can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card finishes");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    bytemuck::cast_slice(&bytes).to_vec()
}
