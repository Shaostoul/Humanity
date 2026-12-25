//! Whose light a place has near the world ship: the shader's own functions, run on the graphics card over
//! places in and round a ship's rings, from both sides of their glass (BUG-726).
//!
//! Seen red 2026-12-23 with `key_light` giving every place the camera's light, as it was: "outside the rings the
//! Sun lights, from in the ring".

use super::*;

const WGSL: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));

/// The world ship's numbers, the axis along x at y 2,286: two rings of 2,670 m, the disc 30 m past the second.
const FLOOR_M: f32 = 2286.0;
const HULL_M: f32 = 2306.0;
const DISC_M: f32 = 5380.0;
/// What of the 0.2 from overhead the roof's own panes send.
const PANES: [f32; 3] = [0.04, 0.08, 0.16];
/// The disc's own radius: 55 m past the floor's.
const DISC_RADIUS_M: f32 = 2341.0;
/// A planet before the bow, 17 degrees wide as Earth is from the ship: the way to it, half its width, its light over pi.
const PLANET: [[f32; 4]; 2] = [[-1.0, 0.0, 0.0, 0.15], [0.10, 0.11, 0.13, 0.0]];
/// Half the lit strip's width (data/ship/sunline.ron).
const STRIP_M: f32 = 300.0;

const SUN: KeyLight = ([0.6, -0.64, 0.48], [1.0, 0.97, 0.92], 2.5);
const NIGHT: KeyLight = ([0.0, 1.0, 0.0], [1.0, 0.3, 0.03], 5.0e-6);

/// The two rows of uniforms the shader is told, the camera at `eye`.
fn place(eye: Vec3, inside: bool, viewed: bool) -> RingPlace {
    let past = if inside { 10.0 } else { 0.0 };
    RingPlace {
        axis: Vec3::new(eye.x, FLOOR_M, 0.0),
        along: Vec3::X,
        floor_radius_m: FLOOR_M,
        hull_radius_m: HULL_M,
        ends_m: [-past - eye.x, DISC_M + 0.5 - eye.x],
        inside,
        viewed,
    }
}

/// What the shader says of a place: the way to its key light, that light's colour and strength, the light in the
/// shade on a face turned the way `facing`, and whether no shadow view looks along its light.
#[derive(Debug, Clone, Copy)]
struct Told {
    way: Vec3,
    colour: Vec3,
    strength: f32,
    shade: Vec3,
    /// What the strip's length gives the face, for a light of 1 on the floor.
    along: f32,
    /// The planet's light on it.
    planet: Vec3,
    unviewed: bool,
    /// What a pane there shines with, seen from the way `facing` points.
    panes: Vec3,
}

fn ask(rows: Option<&RingLights>, eye: Vec3, inside: bool, places: &[(Vec3, Vec3)]) -> Option<Vec<Told>> {
    ask_under(SUN, rows, eye, inside, places)
}

/// The same with the Sun as `sun`.
fn ask_under(sun: KeyLight, rows: Option<&RingLights>, eye: Vec3, inside: bool, places: &[(Vec3, Vec3)]) -> Option<Vec<Told>> {
    use wgpu::util::DeviceExt;
    let gpu = crate::renderer::test_gpu::open(crate::renderer::test_gpu::Ask::new("ring light test"))?;
    let text = WGSL.replace('\r', "");
    let from = |name: &str| {
        let at = text.find(&format!("fn {name}(")).unwrap_or_else(|| panic!("80-fragment-shared.wgsl has {name}"));
        let end = text[at..].find("\n}\n").expect("it ends") + at + 3;
        text[at..end].to_owned()
    };
    let src = format!(
        "struct Eye {{ view_pos: vec4<f32>, sun_direction: vec4<f32>, sun_color: vec4<f32>, true_sun: vec4<f32>, ring_light: array<vec4<f32>, 2>, ring_shade: array<vec4<f32>, 3>, ring_key: array<vec4<f32>, 2>, ring_disc: vec4<f32>, planet_light: array<vec4<f32>, 2> }}
@group(0) @binding(0) var<uniform> camera: Eye;
@group(0) @binding(1) var<storage, read> asked: array<vec4<f32>>;
@group(0) @binding(2) var<storage, read_write> told: array<vec4<f32>>;
var<private> g_key: vec4<f32>;
var<private> g_key_dir: vec3<f32>;
var<private> g_unviewed: bool = false;
var<private> g_rings: bool = false;
const SUN_WIDE: f32 = 0.00465;
{}
{}
{}
{}
{}
{}
{}
{}
@compute @workgroup_size(1)
fn ask(@builtin(global_invocation_id) id: vec3<u32>) {{
    let p = asked[id.x * 2u].xyz;
    stand_at(p);
    let n = asked[id.x * 2u + 1u].xyz;
    told[id.x * 5u] = vec4<f32>(g_key_dir, select(0.0, 1.0, g_unviewed));
    told[id.x * 5u + 1u] = g_key;
    told[id.x * 5u + 2u] = vec4<f32>(ring_env(p, n, vec4<f32>(1.0)), ring_along(p, n, vec3<f32>(1.0)).x);
    told[id.x * 5u + 3u] = vec4<f32>(ring_sky(p, n), 0.0);
    told[id.x * 5u + 4u] = vec4<f32>(planet_light(p, n), 0.0);
}}
{}",
        from("ring_up"),
        from("key_light_dir"),
        from("past_the_disc"),
        from("key_light"),
        from("stand_at"),
        from("ring_env"),
        from("ring_along"),
        from("ring_sky"),
        from("planet_light"),
    );
    let own = if inside { NIGHT } else { sun };
    let shade = rows.map_or([[0.0; 4]; 3], |r| {
        let [_, [_, [floor_radius_m, a, b, _]]] = r.rows;
        RingShade { from_above: [0.2; 3], from_below: [0.4; 3], panes: PANES, key: own.2, floor_radius_m, ends_m: [a, b], along: 1.0, strip_half_m: STRIP_M, disc_radius_m: DISC_RADIUS_M, eye_m: 0.0, roof_m: 30.0 }.rows([1.0, 1.0, 0.0, 0.0])
    });
    let [light, key] = rows.map(|r| r.rows).unwrap_or_default();
    let dir = |l: KeyLight, w: f32| [l.0[0], l.0[1], l.0[2], w];
    let mut camera: Vec<[f32; 4]> = vec![eye.extend(1.0).to_array(), dir(own, own.2), [own.1[0], own.1[1], own.1[2], 0.0], dir(sun, 0.0)];
    camera.extend(light);
    camera.extend(shade);
    camera.extend(key);
    camera.push([if rows.is_some() { DISC_RADIUS_M } else { 0.0 }, 0.0, 0.0, 0.0]);
    camera.extend(PLANET);
    let asked: Vec<[f32; 4]> = places.iter().flat_map(|(p, n)| [p.extend(1.0).to_array(), n.extend(0.0).to_array()]).collect();
    let size = (places.len() * 5 * 16) as u64;
    let (device, queue) = (&gpu.device, &gpu.queue);
    let init = |usage, rows: &[[f32; 4]]| device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("ring light test"), contents: bytemuck::cast_slice(rows), usage });
    let camera = init(wgpu::BufferUsages::UNIFORM, &camera);
    let asked = init(wgpu::BufferUsages::STORAGE, &asked);
    let buffer = |usage| device.create_buffer(&wgpu::BufferDescriptor { label: Some("ring light test"), size, usage, mapped_at_creation: false });
    let told = buffer(wgpu::BufferUsages::STORAGE | wgpu::BufferUsages::COPY_SRC);
    let read = buffer(wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST);
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ring light test"), source: wgpu::ShaderSource::Wgsl(src.into()) });
    let pipeline = device.create_compute_pipeline(&wgpu::ComputePipelineDescriptor {
        label: Some("ring light test"),
        layout: None,
        module: &module,
        entry_point: Some("ask"),
        compilation_options: Default::default(),
        cache: None,
    });
    let group = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("ring light test"),
        layout: &pipeline.get_bind_group_layout(0),
        entries: &[
            wgpu::BindGroupEntry { binding: 0, resource: camera.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 1, resource: asked.as_entire_binding() },
            wgpu::BindGroupEntry { binding: 2, resource: told.as_entire_binding() },
        ],
    });
    let mut encoder = device.create_command_encoder(&Default::default());
    {
        let mut pass = encoder.begin_compute_pass(&Default::default());
        pass.set_pipeline(&pipeline);
        pass.set_bind_group(0, &group, &[]);
        pass.dispatch_workgroups(places.len() as u32, 1, 1);
    }
    encoder.copy_buffer_to_buffer(&told, 0, &read, 0, size);
    queue.submit([encoder.finish()]);
    read.slice(..).map_async(wgpu::MapMode::Read, |r| r.expect("the answers can be read"));
    device.poll(wgpu::PollType::wait_indefinitely()).expect("the card answers");
    let bytes = read.slice(..).get_mapped_range().expect("mapped").to_vec();
    let rows: Vec<[f32; 4]> = bytemuck::cast_slice(&bytes).to_vec();
    Some(
        rows.chunks(5)
            .map(|r| Told {
                way: Vec3::from_slice(&r[0]),
                colour: Vec3::from_slice(&r[1]),
                strength: r[1][3],
                shade: Vec3::from_slice(&r[2]),
                along: r[2][3],
                planet: Vec3::from_slice(&r[4]),
                unviewed: r[0][3] > 0.5,
                panes: Vec3::from_slice(&r[3]),
            })
            .collect(),
    )
}

/// A place `round` radians round a ring from its lowest point, `up` metres over its floor and `x` along; and up there.
fn on_deck(x: f32, round: f32, up: f32) -> (Vec3, Vec3) {
    let n = Vec3::new(0.0, round.cos(), -round.sin());
    (Vec3::new(x, FLOOR_M, 0.0) - n * (FLOOR_M - up), n)
}

fn is(told: &Told, light: KeyLight) -> bool {
    (told.colour - Vec3::from(light.1)).abs().max_element() < 1.0e-5 && (told.strength - light.2).abs() < 1.0e-4 * light.2.max(1.0e-3)
}

/// THE ROOF IS A SKY FROM UNDER IT (2026-12-25): a pane over the deck shines with the light its glass scatters, evenly to an eye anywhere
/// below it; from the axis' side it is clear, so the far side's homes across the ring are not behind a second one, and so is
/// glass off the ship. The same at night, when the panes are clear.
/// Seen red 2026-12-25 with the side left out: the pane shone from above too.
#[test]
fn the_roof_is_a_sky_from_under_it() {
    let eye = Vec3::new(400.0, 1.7, 0.0);
    let lights = RingLights::new(&place(eye, true, true), NIGHT, SUN);
    let (pane, up) = on_deck(420.0, 0.02, 30.0);
    let (far, far_up) = on_deck(420.0, 3.1, 30.0);
    let aslant = (-up * 0.3 + Vec3::X * 0.954).normalize();
    let asked = [(pane, -up), (pane, aslant), (pane, up), (far, far_up), (Vec3::new(9000.0, 0.0, 0.0), -Vec3::X)];
    let Some(told) = ask(Some(&lights), eye, true, &asked) else {
        println!("no graphics card: skipped");
        return;
    };
    for t in &told[..2] {
        assert!((t.panes - Vec3::from(PANES)).abs().max_element() < 1.0e-3, "from under it a pane shines with {}", t.panes);
    }
    for t in &told[2..] {
        assert_eq!(t.panes, Vec3::ZERO);
    }
    let night = RingShade { from_above: [0.2; 3], from_below: [0.4; 3], panes: [0.0; 3], key: 0.0, floor_radius_m: FLOOR_M, ends_m: [0.0, 1.0], along: 1.0, strip_half_m: STRIP_M, disc_radius_m: 0.0, eye_m: 0.0, roof_m: 30.0 };
    assert_eq!(night.rows([1.0, 1.0, 0.0, 4.0])[1][3], 0.0, "clear panes say nothing");
}

/// FROM A ROOM BY DAY THE GARDEN'S SHADE IS HELD BACK AS ITS SUNLIT GROUND IS (2026-12-25), so what is outside a window keeps its own light and dark:
/// the shade under a tree stays the same share of the open ground beside it that it is to someone standing there. Out of doors nothing
/// is held, and nothing by lamplight.
/// Seen red 2026-12-25 with the shade left as it was: the shade was shown at 2.6 and the sunlit slab at 0.7.
#[test]
fn from_a_room_the_shade_outside_is_held_back_as_the_sunlight_is() {
    let look = crate::renderer::exposure::curve::Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
    let day = |key: f32| RingShade { from_above: [0.03; 3], from_below: [0.05; 3], panes: [0.015; 3], key, floor_radius_m: FLOOR_M, ends_m: [0.0, 1.0], along: 1.0, strip_half_m: STRIP_M, disc_radius_m: 0.0, eye_m: 0.0, roof_m: 30.0 };
    // A noon of 32,000 lux; what the eye is used to in the square, and in a room beside it.
    let noon = 32_000.0 / crate::renderer::light::LUX_PER_UNIT;
    let seen = |key: f32, used_to: f32| {
        let e = look.exposure_for(used_to);
        let row = crate::renderer::camera::exposure_row(e, look.sunlit_at(e));
        let white = key * std::f32::consts::FRAC_1_PI * e;
        (white.min(row[3]), day(key).rows(row).map(|r| r[0] * e))
    };
    let (sun, [above, below, _]) = seen(noon, 60.0);
    assert!((1.0..=2.5).contains(&sun), "a white wall in the sun is shown at {sun}");
    let (out_sun, [out_above, out_below, _]) = seen(noon, 2300.0);
    for (what, inside, outside) in [("from overhead", above / sun, out_above / out_sun), ("from the ground", below / sun, out_below / out_sun)] {
        assert!((inside / outside - 1.0).abs() < 0.01, "the shade's light {what} is {inside} of the sunlight from a room, {outside} out there");
    }
    assert_eq!(day(noon).rows([4.0, 0.25, 0.0, 0.0])[0][0], 0.03, "a page's picture holds nothing back");
    let evening = 10.0 / crate::renderer::light::LUX_PER_UNIT;
    let e = look.exposure_for(1.0);
    assert_eq!(day(evening).rows(crate::renderer::camera::exposure_row(e, look.sunlit_at(e)))[1][0], 0.05, "nor does an eye in the lamp-lit street");
}

/// A RING IS LIT THE SAME FROM BOTH SIDES OF ITS GLASS. The far garden, the second ring and the disc have the
/// ring's light at its hour whether the eye stands in the ring, just before its glass or far off; what is
/// outside has the Sun's from every one of them.
#[test]
fn a_ring_has_its_own_light_from_both_sides_of_the_glass() {
    let eyes = [
        ("in the ring", Vec3::new(400.0, 1.7, 0.0), true, true),
        ("before the glass", Vec3::new(-40.0, 25.0, 0.0), false, true),
        ("far off", Vec3::new(-7600.0, -314.0, 2600.0), false, false),
    ];
    let gardens = [on_deck(100.0, 0.0, 1.0), on_deck(900.0, 3.1, 0.05), on_deck(1500.0, 1.6, 6.0), on_deck(4000.0, 2.2, 1.0)];
    let disc = (Vec3::new(DISC_M, FLOOR_M + 1200.0, 300.0), -Vec3::X);
    // Past the stern, and another ship beside this one. (From inside, nobody sees the hull's outer face.)
    let outside = [(Vec3::new(9000.0, 0.0, 0.0), Vec3::X), (Vec3::new(800.0, 2000.0, 6000.0), -Vec3::Z)];
    let hull = on_deck(700.0, 0.4, FLOOR_M - HULL_M);
    for (from, eye, inside, viewed) in eyes {
        let lights = RingLights::new(&place(eye, inside, viewed), NIGHT, SUN);
        assert_eq!(lights.near.is_some(), viewed);
        let places: Vec<(Vec3, Vec3)> = gardens.iter().copied().chain([disc]).chain(outside).chain([hull]).collect();
        let Some(told) = ask(Some(&lights), eye, inside, &places) else {
            println!("no graphics card: skipped");
            return;
        };
        for (t, (p, up)) in told.iter().zip(&places).take(gardens.len()) {
            assert!(is(t, NIGHT), "the far garden from {from}: the ring's light at its hour, not the Sun's: {t:?} at {p}");
            assert!(t.way.dot(*up) > 0.99999, "straight down its own up, {from}: {t:?} at {p}");
            assert!(t.shade.min_element() > 0.1, "and the ring's light in the shade, {from}: {t:?} at {p}");
            assert_eq!(t.unviewed, !viewed, "{from}, {p}");
        }
        let d = &told[gardens.len()];
        assert!(is(d, NIGHT) && d.shade.min_element() > 0.1, "the disc's face from {from} has the rings' light: {d:?}");
        assert!(d.way.x.abs() < 1.0e-4, "which passes along it: {d:?}");
        let past = gardens.len() + 1;
        let beyond = if inside { outside.len() } else { outside.len() + 1 };
        for (t, (p, _)) in told[past..past + beyond].iter().zip(&places[past..]) {
            assert!(is(t, SUN), "outside the rings the Sun lights, from {from}: {t:?} at {p}");
            assert!((t.way - Vec3::from(SUN.0)).abs().max_element() < 1.0e-5, "from its one direction, {from}: {t:?}");
            assert_eq!(t.shade, Vec3::ZERO, "and no ring's shade, {from}, {p}");
            assert_eq!(t.unviewed, viewed, "{from}, {p}");
        }
    }
}

/// THE STRIP OF LIGHT HAS A LENGTH: what it gives a face over what its one point overhead does, against the
/// same strip added up piece by piece: 1 m of it sends sin(angle) toward the face and falls with the square of the
/// way. A wall that faces fore or aft had none of the ship's day, and the disc's face was dark green
/// (2026-12-24, the operator: "Right now it's just a flat black circle").
#[test]
fn a_wall_that_faces_along_the_ship_has_its_share_of_the_strips_light() {
    let eye = Vec3::new(400.0, 1.7, 0.0);
    let lights = RingLights::new(&place(eye, true, true), NIGHT, SUN);
    let ends = [-10.0_f64, f64::from(DISC_M) + 0.5];
    // (the place, the way it faces): walls fore and aft, slopes, an eave, the disc's face at three heights.
    let (deck, up) = on_deck(2700.0, 0.7, 1.5);
    let round = up.cross(Vec3::X).normalize();
    let mut places = vec![(deck, Vec3::X), (deck, -Vec3::X), (deck, up), (deck, round), (deck, -up)];
    places.extend([(deck, (up + Vec3::X).normalize()), (deck, (Vec3::X * 2.0 - up).normalize()), (deck, (round + Vec3::X).normalize())]);
    let (front, _) = on_deck(5.0, 2.0, 1.5);
    places.extend([(front, Vec3::X), (front, -Vec3::X)]);
    for r in [100.0, 762.0, 2280.0] {
        places.push((Vec3::new(DISC_M, FLOOR_M + r, 0.0), -Vec3::X));
    }
    let far = (Vec3::new(9000.0, 0.0, 0.0), -Vec3::X);
    places.push(far);
    let Some(told) = ask(Some(&lights), eye, true, &places) else {
        println!("no graphics card: skipped");
        return;
    };
    let by_hand = |(p, n): (Vec3, Vec3)| -> f64 {
        let (p, n) = (p.as_dvec3(), n.as_dvec3());
        let to_axis = glam::DVec3::new(0.0, f64::from(FLOOR_M) - p.y, -p.z);
        let (r, off) = (to_axis.length(), to_axis.length().max(f64::from(STRIP_M)));
        let (rise, ahead) = (n.dot(to_axis) / r, n.x);
        let step = 1.0;
        let pieces = ((ends[1] - ends[0]) / step) as usize;
        let sum: f64 = (0..pieces)
            .map(|k| {
                let x = (ends[0] + (k as f64 + 0.5) * step - p.x) / off;
                (rise + ahead * x).max(0.0) / (1.0 + x * x).powi(2) * step / off
            })
            .sum();
        let floor = std::f64::consts::FRAC_PI_2;
        (sum / floor - rise.max(0.0)).max(0.0) * f64::from(FLOOR_M) / off / std::f64::consts::PI
    };
    for (t, at) in told.iter().zip(&places).take(places.len() - 1) {
        let right = by_hand(*at);
        assert!((f64::from(t.along) - right).abs() < 1.0e-3, "{at:?}: {} and by hand {right}", t.along);
    }
    // In shares of the floor's light.
    let share = |k: usize| told[k].along * std::f32::consts::PI;
    assert!(share(2) == 0.0 && share(3) == 0.0 && share(4) == 0.0, "straight up it has it all already; round the ring and down, none");
    assert!((share(8) - 0.318 * 0.85).abs() < 0.02, "at the front wall, the whole strip before it: {}", share(8));
    assert!(share(9) < 0.001, "and nothing behind it: {}", share(9));
    assert!((share(11) - 0.94).abs() < 0.02, "the disc's face a third of the way out: {}", share(11));
    assert!(share(10) > 2.0 && share(12) > 0.25, "bright in its middle, less at its rim: {} and {}", share(10), share(12));
    assert_eq!(told.last().map(|t| t.along), Some(0.0), "nothing outside the ship");
}

/// THE FRONT WALL HAS TWO FACES. It bows out ahead of the ring: from inside you see the face the ring's light
/// falls on, from outside the Sun's.
#[test]
fn the_front_wall_is_the_rings_from_inside_and_the_suns_from_outside() {
    let wall = [(Vec3::new(-3.0, 12.0, 0.0), Vec3::X)];
    for (inside, light) in [(true, NIGHT), (false, SUN)] {
        let eye = Vec3::new(if inside { 20.0 } else { -20.0 }, 5.0, 0.0);
        let Some(told) = ask(Some(&RingLights::new(&place(eye, inside, true), NIGHT, SUN)), eye, inside, &wall) else {
            println!("no graphics card: skipped");
            return;
        };
        assert!(is(&told[0], light), "inside {inside}: {:?}", told[0]);
    }
}

/// THE SHIP STANDS IN THE SHADE OF ITS DISC (2026-12-25), which it holds at the star: the hull of both rings, the mast
/// before the bow and its mirror, and the last kilometres the shade is whole in are dark; the disc's own back, what
/// flies beside the ship and what is nearer the star have the whole Sun; and its edge is as soft as the Sun is wide.
/// The rings' own light, the disc's face with it, is what it was. The same from inside a ring.
#[test]
fn behind_the_disc_there_is_no_sun() {
    let sun: KeyLight = ([1.0, 0.0, 0.0], [1.0, 0.97, 0.92], 2.5);
    let at = |x: f32, off: f32, round: f32| (Vec3::new(x, FLOOR_M - off * round.cos(), off * round.sin()), Vec3::X);
    // (what, the place, the share of the Sun it has, how near)
    let places = [
        ("the second ring's hull", at(4000.0, HULL_M, 0.7), 0.0, 1.0e-4),
        ("the first ring's hull at the bow", at(1.0, HULL_M, 3.0), 0.0, 1.0e-4),
        ("the mast's mirror", at(-900.0, 300.0, 1.0), 0.0, 1.0e-4),
        ("the last of the whole shade", at(-90_000.0, 100.0, 0.0), 0.0, 1.0e-4),
        ("the shade's edge", at(0.0, DISC_RADIUS_M, 2.0), 0.5, 0.02),
        ("past its soft edge", at(0.0, DISC_RADIUS_M + 26.0, 2.0), 1.0, 1.0e-4),
        ("beside the ship", at(2000.0, 5000.0, 1.0), 1.0, 1.0e-4),
        ("the disc's back", at(DISC_M + 8.0, 1000.0, 0.0), 1.0, 1.0e-4),
        ("a thousand kilometres on, where the Sun is wider than the disc", at(-1.0e6, 0.0, 0.0), 0.747, 0.01),
    ];
    let garden = on_deck(1200.0, 1.0, 1.0);
    for inside in [false, true] {
        let eye = Vec3::new(400.0, if inside { 1.7 } else { -300.0 }, 0.0);
        let lights = RingLights::new(&place(eye, inside, inside), NIGHT, sun);
        let asked: Vec<(Vec3, Vec3)> = places.iter().map(|p| p.1).chain([garden]).collect();
        let Some(told) = ask_under(sun, Some(&lights), eye, inside, &asked) else {
            println!("no graphics card: skipped");
            return;
        };
        for (t, (what, p, share, near)) in told.iter().zip(&places) {
            // (From inside, the hull bounds the rings' light: its outer face is nobody's to see.)
            if inside && what.contains("hull") {
                continue;
            }
            assert!((t.strength / sun.2 - share).abs() < *near, "{what}, inside {inside}: {} of the Sun, wanted {share}: {t:?} at {}", t.strength / sun.2, p.0);
            assert!((t.way - Vec3::X).length() < 1.0e-5, "{what}: the Sun stays where it is");
        }
        assert!(told.last().is_some_and(|t| is(t, NIGHT)), "a garden keeps the ring's light: {:?}", told.last());
    }
}

/// A PLANET LIGHTS THE SHIP'S OUTSIDE (2026-12-25): whatever faces it, by its cosine, going down behind a face's own
/// horizon by degrees; not behind the disc, and not in the rings, which have their own light.
#[test]
fn a_planet_lights_the_outside_of_the_ship_that_faces_it() {
    let lights = RingLights::new(&place(Vec3::new(-400.0, 0.0, 0.0), false, true), NIGHT, SUN);
    let bow = Vec3::new(-20.0, FLOOR_M + 900.0, 0.0);
    let places = [
        (bow, -Vec3::X),
        (bow, Vec3::X),
        (bow, Vec3::Y),
        (bow, Vec3::new(-0.6, 0.8, 0.0)),
        (Vec3::new(DISC_M + 40.0, FLOOR_M + 900.0, 0.0), -Vec3::X),
        (Vec3::new(DISC_M + 40.0, FLOOR_M + DISC_RADIUS_M + 200.0, 0.0), -Vec3::X),
        (on_deck(100.0, 0.0, 1.0).0, -Vec3::X),
    ];
    let Some(told) = ask(Some(&lights), Vec3::new(-400.0, 0.0, 0.0), false, &places) else {
        println!("no graphics card: skipped");
        return;
    };
    let whole = Vec3::from_slice(&PLANET[1]);
    let share = |i: usize| told[i].planet / whole;
    assert!((share(0) - Vec3::ONE).abs().max_element() < 1.0e-4, "the bow faces it: {:?}", told[0]);
    assert_eq!(told[1].planet, Vec3::ZERO, "a face turned away has none");
    assert!((share(2) - Vec3::splat(0.15 / 4.0)).abs().max_element() < 1.0e-4, "half of it stands over a wall it lies along: {:?}", share(2));
    assert!((share(3) - Vec3::splat(0.6)).abs().max_element() < 1.0e-4, "a leaning face has its cosine: {:?}", share(3));
    assert_eq!(told[4].planet, Vec3::ZERO, "the disc stands before what is behind it");
    assert!(share(5).min_element() > 0.99, "and not before what is past its edge: {:?}", share(5));
    assert_eq!(told[6].planet, Vec3::ZERO, "a ring has its own light");
}

/// FAR FROM EVERY RING nothing of it is asked: the camera's own light, from its one direction, and its shadow views.
#[test]
fn far_from_the_ship_the_one_light_stands() {
    let Some(told) = ask(None, Vec3::ZERO, false, &[on_deck(100.0, 0.0, 1.0), (Vec3::new(3.0, -1.0, 7.0), Vec3::Y)]) else {
        println!("no graphics card: skipped");
        return;
    };
    for t in &told {
        assert!(is(t, SUN) && !t.unviewed && t.shade == Vec3::ZERO && (t.way - Vec3::from(SUN.0)).length() < 1.0e-6, "{t:?}");
    }
}
