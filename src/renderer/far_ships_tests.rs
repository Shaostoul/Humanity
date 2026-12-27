//! The ships out there: a spot sends the light its shape does, a shape is built as the record says, and the graphics card
//! does what its twin does (far_ships_twin.rs). What takes a ship of the ship generator too is in
//! engine/far_ships_tests.rs.

use super::twin::*;
use super::*;
use crate::renderer::far_cup::{tests::{some_leaves, LONG}, Cup, A_WAY, WAYS};
use crate::renderer::test_gpu::{self, Ask};
use glam::{Mat3, Mat4, Vec3, Vec4};

const PX: u32 = 256;

/// A flower simple enough to follow, for the ships of these tests.
fn some_cup() -> &'static Cup {
    static CUP: std::sync::OnceLock<Cup> = std::sync::OnceLock::new();
    CUP.get_or_init(|| Cup::of(&some_leaves(), 1000.0, LONG))
}

/// A frame with the eye at the origin looking along +y (ahead along the path), the planet far below and the star at `sun`.
pub(crate) fn frame(sun: Vec3, ships: usize) -> FarFrame {
    // Right is x, up is z, and the way back is -y.
    let look = Mat4::from_mat3(Mat3::from_cols(Vec3::X, Vec3::Z, -Vec3::Y).transpose());
    let sun = sun.normalize();
    FarFrame {
        to_clip: (humanity_terrain::celestial_projection::celestial_projection(60.0, 1.0) * look).to_cols_array_2d(),
        sun: [sun.x, sun.y, sun.z, 2.5],
        planet: [-4.2241e7, 0.0, 0.0, 6.371e6],
        eye: [PX as f32, PX as f32, 2.0 * 30.0f32.to_radians().tan() / PX as f32, 1.0],
        rules: [ships as f32, 3.0, 5.0, 0.14],
        more: [0.5, 0.3, some_cup().reach, some_cup().ahead],
        lamps: [3e-5, 2e-5, 1e-5, 0.12],
        inside: [0.17, 0.19, 0.12, 4.2241e7],
        train: [20.35, 80.0, 30.0, 60.0],
        core: [150.0, 785.0, 55.0, 30.0],
        craft: [0.0, 400.0, 150.0, 1.0],
        aside: [0.0, 0.0, 0.046, 0.0],
        near: [[0.0; 4]; NEAR],
        slices: std::array::from_fn(|i| [i as f32 * 10.0, 0.0, 0.0, i as f32 * 5e-5]),
    }
}

/// Day from 6 to 18 at half a unit, the lamps the rest of the time; two sails, the fleet's four tiers of ring and three
/// paints.
fn some_tables() -> Vec<[f32; 4]> {
    let hours = std::array::from_fn(|i| if (16..48).contains(&i) { [0.6, 0.5, 0.4, 0.0] } else { [0.0, 0.0, 0.0, 1.0] });
    let tiers = [1.0f32, 2.0, 3.0, 4.0].map(|k| [580.6 * k, 222.0 * k + 6.0, 444.0 * k + 6.0, 666.0 * k + 6.0]);
    tables(&hours, &[[[0.9, 0.7, 0.2], [0.5, 0.3, 0.9], [0.9, 0.4, 0.5]], [[0.3, 0.7, 0.8], [0.2, 0.4, 0.9], [0.9, 0.9, 0.8]]], &tiers, some_cup(), &[[0.4, 0.4, 0.45], [0.7, 0.69, 0.66], [0.2, 0.24, 0.28]])
}

/// Kinds of ship the fleet has: a short pair of the smallest rings, a pair within a pair, one like ours, all four pairs with a
/// disc and with a sail as well, one pair with its leaves out in other colours, and a disc out alone. `clock` 0 has our own noon, 128
/// midnight.
fn kinds(clock: u32) -> [Ship; 7] {
    let ship = |pairs, length, disc, parts, sail| Ship { pairs, length, disc, parts, facing: 1, clock, paint: 0, sail, state: 1 };
    let whole = SPINE | MAST;
    [ship(1, 1, 0, 0, 0), ship(6, 3, 0, 0, 0), ship(8, 3, 4, whole, 0), ship(15, 2, 4, whole, 0), ship(15, 3, 4, whole | SAIL, 0), ship(4, 3, 3, whole | SAIL, 1), ship(0, 1, 2, 0, 0)]
}

/// Well-mixed numbers, the same every run.
fn well_mixed(seed: u32) -> impl FnMut() -> u32 {
    let mut s = seed;
    move || {
        s = s.wrapping_add(0x9E37_79B9);
        let z = (s ^ (s >> 16)).wrapping_mul(0x21F0_AAAD);
        let z = (z ^ (z >> 15)).wrapping_mul(0x735A_2D97);
        z ^ (z >> 15)
    }
}

fn some_looks(n: usize) -> Vec<Look> {
    let mut r = well_mixed(7);
    (0..n)
        .map(|i| {
            // Every eighth place is nobody's, and one is our own ship.
            let state = if i == 5 { OURS } else { u32::from(i % 8 != 0) };
            let (pairs, tier) = (r() % 16, r() % 4 + 1);
            let disc = if pairs == 0 || r() % 2 == 0 { tier } else { 0 };
            Ship { pairs, length: r() % 3 + 1, disc, parts: r() % 8, facing: r() % 3 | (r() % 64) << 2, clock: r() % 256, paint: r() % 3, sail: r() % 2, state }.look()
        })
        .collect()
}

/// All of a shape's light toward `eye`, looked for along `n` by `n` lines of sight.
fn added_up(f: &FarFrame, o: &Shape, eye: Vec3, n: usize, sharp: f32) -> Vec3 {
    let [middle, wide] = bounds(f, o);
    let (u, v) = eye.any_orthonormal_pair();
    let step = |i: usize| ((i as f32 + 0.5) / n as f32 * 2.0 - 1.0) * wide;
    let mut sum = Vec3::ZERO;
    for i in 0..n {
        for j in 0..n {
            sum += trace(f, some_cup(), o, Vec3::X * middle + u * step(i) + v * step(j), -eye, sharp).truncate();
        }
    }
    sum * (2.0 * wide / n as f32).powi(2)
}

/// NOTHING SHOWS WHERE A SPOT TURNS INTO A SHAPE: every kind of ship, by day, by night and in the planet's shadow, sends the
/// eye as much light as a spot as its shape does, to a fifth and on the whole to a thirtieth. (All 98 kinds with every
/// disc and sail were worked out on paper first: a fiftieth on the whole.)
#[test]
fn a_spot_sends_the_light_its_shape_does() {
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let (mut off, mut looks) = (0.0, 0);
    for (clock, lit) in [(0, 1.0), (0, 0.0), (128, 0.0)] {
        for ship in kinds(clock) {
            // A ship with its sail out has its stern to the star.
            let sail = ship.parts & SAIL != 0;
            // (The ship is small inside its leaves.)
            let lines = if sail { 280 } else { 160 };
            let suns: &[[f32; 3]] = if sail { &[[-1.0, 0.1, 0.0]] } else { &[[1.0, 0.2, 0.0], [0.1, 1.0, 0.2], [-1.0, 0.3, 0.2], [0.6, 0.6, 0.3]] };
            for sun in suns {
                let o = shape_of(&f, &t, &ship, Vec3::from(*sun).normalize(), lit);
                // What it sends at its best: how much a thing in the dark is off matters to nobody.
                let best = light_of(&f, &t, &o, o.sun.truncate()).x.max(light_of(&f, &t, &o, Vec3::new(0.7, 0.714, 0.0)).x);
                for eye in [[1.0, 0.05, 0.02], [1.0, 0.5, 0.1], [0.5, 1.0, 0.2], [0.05, 1.0, -0.3], [0.4, -1.0, 0.0], [-0.3, 1.0, 0.3], [-1.0, 0.4, 0.1], [-1.0, 0.02, 0.0]] {
                    let eye = Vec3::from(eye).normalize();
                    let (spot, shape) = (light_of(&f, &t, &o, eye).x, added_up(&f, &o, eye, lines, 0.0).x);
                    // A disc out alone in the shadow sends nothing either way.
                    let wrong = (shape - spot).abs() / spot.max(0.03 * best).max(1e-9);
                    assert!(wrong < 0.2, "{ship:?} from {eye}, the star at {sun:?} ({lit}): the spot sends {spot}, the shape {shape}");
                    off += wrong;
                    looks += 1;
                }
            }
        }
    }
    assert!(off / looks as f32 <= 0.035, "on the whole {} off", off / looks as f32);
}

/// A SHAPE IS BUILT AS THE RECORD SAYS, seen along one line of sight at a time.
#[test]
fn a_shape_has_the_rings_disc_spine_mast_and_sail_of_its_record() {
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let [short, two, ours, nest, _, flower, alone] = kinds(0).map(|s| shape_of(&f, &t, &s, Vec3::new(0.0, 1.0, 0.0), 1.0));
    let from = |o: &Shape, p: [f32; 3], d: [f32; 3]| trace(&f, some_cup(), o, p.into(), Vec3::from(d).normalize(), 0.0);
    let down = [-1.0, 0.0, 0.0];
    // From the bow a ring is open: the ground inside shows, and past it the sky, or a disc. Its spokes are a veil before that,
    // thin near the floor and close round the hub; the wall at the stern end stands 30 m up from the floor.
    let veil = |y: f32| from(&short, [0.0, y, 0.0], down).w;
    assert!(veil(540.0) < 0.12 && veil(300.0) < 0.2 && veil(60.0) > 0.6 && veil(20.0) == 1.0, "{} {} {} {}", veil(540.0), veil(300.0), veil(60.0), veil(20.0));
    assert!(veil(560.0) == 1.0 && veil(640.0) == 0.0);
    assert_eq!(from(&short, [600.0, 0.0, 0.0], [-1.0, 1.5, 0.0]).truncate(), short.ground);
    assert!(from(&ours, [0.0, 1000.0, 0.0], down).abs_diff_eq(ours.inner.extend(1.0), 1e-6), "the disc closes ours");
    assert_eq!(from(&ours, [0.0, 2400.0, 0.0], down), Vec4::ZERO);
    // Rings within rings, out from the middle: a hole, a wall, room to the next. Of the four pairs each has the same room.
    let walls = |o: &Shape| {
        let steel = |y: usize| from(o, [0.0, y as f32, 0.0], down) == Vec4::W;
        (1..2400).filter(|y| steel(*y) && !steel(y - 1)).collect::<Vec<_>>()
    };
    assert_eq!(walls(&two), [1162, 1742]);
    assert_eq!(walls(&nest), [581, 1162, 1742, 2323]);
    // Seen a little from the side, the hull of the ring inside hangs over the homes of the one outside.
    assert_eq!(from(&two, [two.half, 1500.0, 0.0], [-1.0, -0.3, 0.0]).truncate(), two.inner + two.lamps);
    // From the star's side: a ring is lit, the gap between two is darker, and the disc stands behind the last.
    let side = |o: &Shape, x: f32| from(o, [x, 0.0, 0.0], [0.0, -1.0, 0.0]);
    assert!(side(&ours, 1000.0).x > 5.0 * side(&ours, 0.0).x && side(&ours, 0.0).w == 1.0);
    assert!(side(&ours, -ours.half - 60.0).w == 1.0 && side(&ours, -ours.half - 10.0).w == 0.0 && side(&ours, -ours.half - 100.0).w == 0.0);
    // The mast reaches ahead of the first ring, and only where there is one.
    assert!(side(&ours, ours.half + 700.0).w == 1.0 && side(&ours, ours.half + 800.0).w == 0.0 && side(&two, two.half + 100.0).w == 0.0);
    // A disc out alone is as deep as it is, about its own middle, and as wide as the rings it is made for and a rim.
    assert!(side(&alone, 29.0).w == 1.0 && side(&alone, -29.0).w == 1.0 && side(&alone, 31.0).w == 0.0 && side(&alone, -31.0).w == 0.0);
    assert!(from(&alone, [0.0, 1200.0, 0.0], down).w == 1.0 && from(&alone, [0.0, 1230.0, 0.0], down).w == 0.0);
    // Leaves reach far past the rings all round, and from ahead none stands before the ship.
    let middle = flower.leaves_middle(&f);
    let round = (0..15).map(|i| { let (s, c) = (i as f32 / 15.0 * std::f32::consts::TAU).sin_cos(); [middle, 0.35 * flower.sail * c, 0.35 * flower.sail * s] });
    let film = |o: &Shape| round.clone().filter(|p| from(o, *p, down).w > 0.3).count();
    assert!(film(&flower) > 8 && film(&ours) == 0, "{} of 15 places have film", film(&flower));
    assert!(from(&flower, [middle, 1000.0, 0.0], down).w > 0.99);
    // The star astern: the leaves shine and light the rings inside them, which have none of the star itself.
    let astern = shape_of(&f, &t, &kinds(0)[5], Vec3::new(-1.0, 0.1, 0.0).normalize(), 1.0);
    assert!(astern.film > 0.0 && astern.glow.x > 0.0 && astern.glow.w == 0.0 && ours.glow == Vec4::W);
    let ring = |o: &Shape| trace(&f, some_cup(), &Shape { pictured: 0.0, ..*o }, Vec3::X * (astern.half * 0.5), -Vec3::Y, 0.0);
    assert!(ring(&astern).w == 1.0 && (ring(&astern).truncate() - astern.hull * astern.glow.truncate() - astern.lamps).length() < 1e-4, "{}", ring(&astern));
}

/// A ship shines by its star and its own day, by night with its lamps, and in the planet's shadow without its star.
#[test]
fn a_ship_shines_by_its_star_its_own_day_and_its_lamps() {
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let light = |ship: &Ship, lit| light_of(&f, &t, &shape_of(&f, &t, ship, Vec3::new(0.0, 1.0, 0.0), lit), Vec3::new(0.8, 0.6, 0.0)).x;
    let ([_, day, ..], [_, night, ..]) = (kinds(0), kinds(128));
    assert!(light(&day, 1.0) > 3.0 * light(&day, 0.0) && light(&day, 0.0) > 30.0 * light(&night, 0.0) && light(&night, 0.0) > 0.0);

    // The planet's shadow: whole behind it, none beside it, and part at its edge.
    let behind = |off: f32| sunlit(&f, Vec3::new(-8.0e7, off, 0.0));
    assert_eq!((behind(0.0), behind(7.0e6)), (0.0, 1.0));
    assert!(behind(6.371e6) > 0.4 && behind(6.371e6) < 0.6, "{}", behind(6.371e6));
    assert_eq!(sunlit(&f, Vec3::new(1.0e7, 0.0, 0.0)), 1.0, "a ship before the planet is in the light");
}

/// The shader's numbers are this file's.
#[test]
fn the_shader_and_this_file_say_the_same_numbers() {
    let mut lines = vec![
        format!("const SLICES: u32 = {SLICES}u;"),
        format!("const HOURS: u32 = {HOURS}u;"),
        format!("const SAILS_AT: u32 = {HOURS}u;"),
        format!("const TIERS_AT: u32 = {TIERS_AT}u;"),
        format!("const PAINTS_AT: u32 = {PAINTS_AT}u;"),
        format!("const TIERS: u32 = {TIERS}u;"),
        format!("const TURNS_S: f32 = {TURNS_S:.1};"),
        format!("const NEAR: u32 = {NEAR}u;"),
        format!("const CRAFT_SHIPS: u32 = {CRAFT_SHIPS}u;"),
        format!("const CROWNS: u32 = {CROWNS}u;"),
        format!("const CUP_AT: u32 = {CUP_AT}u;"),
        format!("const WAYS: u32 = {WAYS}u;"),
        format!("const A_WAY: u32 = {A_WAY}u;"),
        format!("const THROUGH: f32 = {};", far_cup::THROUGH),
        format!("array<atomic<u32>, {}>", none_yet(0).len()),
        format!("const SEEN: vec3<f32> = vec3<f32>({:.1}, {:.1}, {});", SEEN[0], SEEN[1], SEEN[2]),
    ];
    lines.extend([("SPINE", SPINE), ("MAST", MAST), ("HAS_SAIL", SAIL), ("OURS", OURS)].map(|(name, bit)| format!("const {name}: u32 = {bit}u;")));
    for line in lines {
        assert!(FAR_SHIPS_WGSL.contains(&line), "the shader has no \"{line}\"");
    }
    assert_eq!(slice_len(160_000), 1250);
    assert_eq!((slice_len(10), slice_len(129), slice_len(0)), (1, 2, 1));
}

/// CRAFT FLY AS THINGS WITH ENGINES DO. Between two moments a second apart, for the whole of the clock and across where it
/// starts over, one that shows moves on from where it was, never pushed much harder than the file says; one bound for
/// another ship comes from the hull of the first to the hull of the second; one that only goes out stays near its ship.
#[test]
fn a_craft_flies_without_a_jump_and_no_harder_than_it_can() {
    // One coming out of a hangar or going in shows a few hundredths of itself: that is no jump.
    const SHOWS: f32 = 0.03;
    let mut f = frame(Vec3::X, 1);
    let (at, other, bow, large) = (Vec3::new(2.0e5, 1.0e5, 0.0), Vec3::new(-6.0e4, 2.5e5, 9.0e4), Vec3::Y, 4000.0);
    for (i, k) in (0..40).flat_map(|i| (0..12).map(move |k| (i, k))) {
        let bound = k % 2 == 0;
        let mut seen: Vec<Option<Vec3>> = Vec::new();
        for t in 0..=TURNS_S as u32 + 2 {
            f.more[1] = (f64::from(t) / TURNS_S).fract() as f32;
            let c = craft_at(&f, i, k, at, Some(other), bow, large);
            let c = (c.w > SHOWS).then(|| c.truncate());
            if let Some(p) = c {
                let near = |q: Vec3| (p - q).length();
                if bound {
                    let (from, to, way) = (near(at), near(other), at.distance(other));
                    assert!(from > 0.49 * large && to > 0.49 * large && from + to < way + 1.0, "craft {i}, {k} at {t} s is {from} and {to} m from them");
                } else {
                    assert!(near(at) > 0.39 * large && near(at) < 6.0 * large, "craft {i}, {k} at {t} s is {} m off", near(at));
                }
            }
            if let [.., Some(a), Some(b)] = seen[..] {
                if let Some(c) = c {
                    let push = (c - b - (b - a)).length();
                    assert!(push < 2.5, "craft {i}, {k} at {t} s is pushed {push} m/s2");
                }
            }
            seen.push(c);
        }
        let shown = seen.iter().flatten().count();
        assert!(shown > seen.len() * 3 / 4, "craft {i}, {k} shows {shown} s of {}", seen.len());
    }
}

/// Where ship `i` is from the eye: `place_of` in the shader.
fn place_of(f: &FarFrame, places: &[Place], i: usize) -> Vec3 {
    let p = places[i];
    let (at, v, s) = (Vec3::new(p[0], p[1], p[2]), Vec3::new(p[3], p[4], p[5]), f.slices[i / slice_len(places.len())]);
    let (a, off, t) = (f.inside[3], xyz(s), s[3]);
    let r = (at + off - xyz(f.planet)) / a;
    let bend = (Vec3::new(r.x, r.y, 0.0) - r / r.length().powi(3)) * a + Vec3::new(2.0 * v.y, -2.0 * v.x, 0.0);
    at + off + v * t + bend * (0.5 * t * t)
}

/// A half float as the graphics card writes it.
fn half_float(bits: u16) -> f32 {
    let (sign, up, part) = (if bits >> 15 == 1 { -1.0 } else { 1.0 }, i32::from(bits >> 10 & 31), f32::from(bits & 1023) / 1024.0);
    sign * if up == 0 { part * 2f32.powi(-14) } else { (1.0 + part) * 2f32.powi(up - 15) }
}

/// What the card made of some ships: how many spots and shapes, the spots (where in the picture, how bright), and the
/// picture's light, a pixel a row after row.
pub(crate) struct Drawn {
    pub shapes: usize,
    pub craft: usize,
    pub spots: Vec<([f32; 2], Vec3)>,
    pub pixels: Vec<Vec3>,
    /// How much of each pixel is something other than sky.
    pub there: Vec<f32>,
}

pub(crate) fn drawn_by_the_card(gpu: &test_gpu::Gpu, f: &FarFrame, tables: &[[f32; 4]], cup: &Cup, looks: &[Look], places: &[Place], plan: Option<(&[Corner], &[u32])>) -> Drawn {
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut ships = FarShips::default();
    ships.set(device, queue, crate::renderer::scene_target::SCENE_FORMAT, looks, tables, cup, f.craft[0] as u32);
    ships.place(queue, 0, places);
    if let Some((corners, indices)) = plan {
        ships.set_near(device, queue, 0, Some((0, corners, indices)));
    }
    let picture = |format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some("far ships test"),
            size: wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    };
    let color = picture(crate::renderer::scene_target::SCENE_FORMAT, wgpu::TextureUsages::COPY_SRC);
    let depth = picture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::empty());
    let (color_view, depth_view) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
    let mut encoder = device.create_command_encoder(&Default::default());
    ships.choose(queue, &mut encoder, f, None);
    {
        let mut pass = encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
            label: Some("far ships test"),
            color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                view: &color_view,
                depth_slice: None,
                resolve_target: None,
                ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::TRANSPARENT), store: wgpu::StoreOp::Store },
            })],
            depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                view: &depth_view,
                depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }),
                stencil_ops: None,
            }),
            ..Default::default()
        });
        ships.draw(&mut pass, f, false);
    }
    let b = ships.ships.as_ref().unwrap();
    let back = |size| device.create_buffer(&wgpu::BufferDescriptor { label: Some("read back"), size, usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ, mapped_at_creation: false });
    let reads = [back(48), back(looks.len() as u64 * POINT_BYTES), back(u64::from(PX * PX * 8))];
    encoder.copy_buffer_to_buffer(&b.draws, 0, &reads[0], 0, 48);
    encoder.copy_buffer_to_buffer(&b.points, 0, &reads[1], 0, looks.len() as u64 * POINT_BYTES);
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo { texture: &color, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
        wgpu::TexelCopyBufferInfo { buffer: &reads[2], layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(PX * 8), rows_per_image: Some(PX) } },
        wgpu::Extent3d { width: PX, height: PX, depth_or_array_layers: 1 },
    );
    queue.submit([encoder.finish()]);
    for r in &reads {
        r.slice(..).map_async(wgpu::MapMode::Read, |_| {});
    }
    let _ = device.poll(wgpu::PollType::wait_indefinitely());
    let [draws, list, pixels] = reads.map(|r| r.slice(..).get_mapped_range().expect("the readback is mapped").to_vec());
    let word = |b: &[u8], i: usize| u32::from_le_bytes([b[4 * i], b[4 * i + 1], b[4 * i + 2], b[4 * i + 3]]);
    let there = (0..(PX * PX) as usize).map(|i| half_float((word(&pixels, 2 * i + 1) >> 16) as u16)).collect();
    let light = |rg: u32, b: u32| Vec3::new(half_float(rg as u16), half_float((rg >> 16) as u16), half_float(b as u16));
    // Craft behind their ships are on the points' list too: only as many as there are ships are read.
    let spots = (0..(word(&draws, 1) as usize).min(looks.len()))
        .map(|i| {
            let w: [u32; 5] = std::array::from_fn(|k| word(&list, 5 * i + k));
            ([f32::from_bits(w[0]), f32::from_bits(w[1])], light(w[3], w[4]))
        })
        .collect();
    Drawn { shapes: word(&draws, 5) as usize, craft: word(&draws, 9) as usize, spots, pixels: (0..(PX * PX) as usize).map(|i| light(word(&pixels, 2 * i), word(&pixels, 2 * i + 1))).collect(), there }
}

/// THE CARD'S LIST IS THE TWIN'S. Two thousand ships all round the eye, none large enough for a shape: the card lists
/// exactly those in the picture that are somebody's, each where the twin says and as bright, and all the light in the drawn
/// picture is all the light listed.
#[test]
fn the_card_lights_a_ship_as_its_twin_does() {
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let mut r = well_mixed(3);
    let mut within = move |m: f32| (r() as f32 / u32::MAX as f32 * 2.0 - 1.0) * m;
    let n = 2000;
    let places: Vec<Place> = (0..n).map(|_| [within(6e6), within(9e6), within(6e6), within(8e6), within(1.2e7), within(5e6)]).collect();
    let (looks, tables) = (some_looks(n), some_tables());
    let mut f = frame(Vec3::new(0.3, -0.8, 0.5), n);
    f.eye[3] = 1e4;
    (f.rules[1], f.rules[2]) = (1e9, 2e9);
    let mut got = drawn_by_the_card(&gpu, &f, &tables, some_cup(), &looks, &places, None);
    assert_eq!(got.shapes, 0);

    let clip = Mat4::from_cols_array_2d(&f.to_clip);
    let mut want: Vec<([f32; 2], Vec3)> = Vec::new();
    for i in 0..n {
        let (at, ship) = (place_of(&f, &places, i), Ship::of(looks[i]));
        let (c, far) = (clip * at.extend(1.0), at.length());
        if c.w <= 0.0 || ship.state == 0 || ship.state == OURS {
            continue;
        }
        let axes = axes_of(&f, &ship).transpose();
        let shape = shape_of(&f, &tables, &ship, axes * xyz(f.sun), sunlit(&f, at));
        let wide = 2.0 * bounds(&f, &shape)[1] / (far * f.eye[2]);
        let edge = 1.0 + 2.0 * (wide * 1.5).max(2.0) * far / c.w.max(0.05 * far) / PX as f32;
        let ndc = [c.x / c.w, c.y / c.w];
        let sky = f.eye[2] * f.eye[2] * (c.w / far).powi(3) * far * far;
        let light = light_of(&f, &tables, &shape, axes * (-at / far)) * (f.eye[3] / sky);
        if ndc.iter().all(|v| v.abs() * c.w <= edge * c.w.max(0.05 * far)) && light.max_element() >= 1e-5 {
            want.push((ndc, light));
        }
    }
    assert!(want.len() > 100, "{} in the picture", want.len());
    assert_eq!(got.spots.len(), want.len());
    let order = |a: &([f32; 2], Vec3), b: &([f32; 2], Vec3)| a.0[0].total_cmp(&b.0[0]);
    got.spots.sort_by(order);
    want.sort_by(order);
    for (g, w) in got.spots.iter().zip(&want) {
        assert!((g.0[0] - w.0[0]).abs() < 1e-4 && (g.0[1] - w.0[1]).abs() < 1e-4, "{:?} against {:?}", g.0, w.0);
        assert!((g.1 - w.1).length() <= 1e-2 * w.1.length() + 1e-4, "at {:?}: {} against {}", g.0, g.1, w.1);
    }
    // Every spot whole inside the picture leaves all its light there.
    let inside: Vec3 = want.iter().filter(|w| w.0.iter().all(|v| v.abs() < 1.0 - 5.0 / PX as f32)).map(|w| w.1).sum();
    let all: Vec3 = want.iter().map(|w| w.1).sum();
    let drawn: Vec3 = got.pixels.iter().copied().sum();
    assert!(drawn.x > inside.x * 0.99 && drawn.x < all.x * 1.01, "{} drawn; {} listed, {} of it well inside", drawn.x, all.x, inside.x);
}

/// AN EYE COUNTS A SHIP IT CAN SEE. The meter counts a pixel by its alpha, and until the second look (2026-12-26) no ship wrote
/// any: with nothing else in view the eye stayed open for starlight, and a lilac ship in full sun was grey. A shape writes how
/// much of the pixel it fills, over what is there; a spot is sky as a star is, and its shader says 0.
/// Seen red 2026-12-26 with colour alone written: "the meter sees nothing of it".
#[test]
fn an_eye_counts_a_ship_it_can_see_and_no_spot() {
    let format = crate::renderer::scene_target::SCENE_FORMAT;
    for (dst, there, before, want) in [(wgpu::BlendFactor::OneMinusSrcAlpha, 0.75, 0.5, 0.875), (wgpu::BlendFactor::One, 0.0, 0.5, 0.5)] {
        let state = over_the_sky(format, dst);
        assert!(state.write_mask.contains(wgpu::ColorWrites::ALL), "the meter sees nothing of it");
        let alpha = state.blend.expect("over what is there").alpha;
        assert_eq!((alpha.src_factor, alpha.operation), (wgpu::BlendFactor::One, wgpu::BlendOperation::Add));
        let keeps = if alpha.dst_factor == wgpu::BlendFactor::One { 1.0 } else { 1.0 - there };
        assert_eq!(there + before * keeps, want);
    }
    let spot = FAR_SHIPS_WGSL.split("fn fs_point(").nth(1).and_then(|s| s.split("return ").nth(1)).and_then(|s| s.split(';').next()).expect("the spots' shader");
    assert!(spot.ends_with(", 0.0)"), "a spot counts as something: {spot}");
}

/// AN EYE GETS USED TO A SHIP IT CAN SEE. In the first look (2026-12-26) every ship near by was a white patch: its sail was
/// a hundred times brighter than white, with the eye open for the street. A ship 40 pixels wide now shows its brightest
/// part a little over white paper; a spot keeps all its light; in between it goes down without a step; and a ship the eye is
/// open enough for already, or one in the dark, stays as it is.
#[test]
fn a_ship_wide_enough_to_see_is_shown_by_its_brightest_part() {
    let t = some_tables();
    let mut f = frame(Vec3::new(0.6, -0.7, 0.4), 1);
    for ship in kinds(0) {
        let axes = axes_of(&f, &ship).transpose();
        let sun = axes * xyz(f.sun);
        let (lit, dark) = (shape_of(&f, &t, &ship, sun, 1.0), shape_of(&f, &t, &ship, sun, 0.0));
        for open in [1e3, 3e4] {
            f.eye[3] = open;
            let film = |o: &Shape| o.colors[0].max(o.colors[1]).max(o.colors[2]) * o.film;
            let brightest = |o: &Shape| if o.sail > 0.0 { film(o) } else { (o.hull * o.sun.w).max(o.ground) }.max_element() * open;
            assert!(brightest(&lit) > 2.0 * SEEN[2], "{}", brightest(&lit));
            assert_eq!(rests_on(&f, &lit, SEEN[0]), 1.0);
            assert!((brightest(&lit) * rests_on(&f, &lit, SEEN[1]) - SEEN[2]).abs() < 1e-3);
            let steps: Vec<f32> = (0..=64).map(|i| rests_on(&f, &lit, i as f32)).collect();
            assert!(steps.windows(2).all(|w| w[1] <= w[0] && w[1] > 0.5 * w[0]), "{steps:?}");
            assert!((brightest(&dark) * rests_on(&f, &dark, 200.0) - brightest(&dark).min(SEEN[2])).abs() < 1e-3);
        }
        f.eye[3] = 0.1;
        assert_eq!(rests_on(&f, &lit, 200.0), 1.0);
    }
}

/// THE CARD'S SHAPE IS THE TWIN'S: each kind of ship in the middle of the picture, large and four pixels wide, gives it the
/// light the twin adds up, and halfway between spot and shape the same.
#[test]
fn the_card_draws_a_ship_as_its_twin_does() {
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let t = some_tables();
    let sun = Vec3::new(0.6, -0.7, 0.4);
    for (kind, ship) in kinds(0).into_iter().enumerate() {
        // One with its sail out has its stern to the star.
        let ship = Ship { facing: u32::from(ship.parts & SAIL == 0) | 20 << 2, ..ship };
        let look = ship.look();
        assert_eq!(Ship::of(look), ship);
        for (wide, open) in [(140.0f32, 1.0), (12.0, 1.0), (4.0, 1.0), (140.0, 100.0), (12.0, 100.0)] {
            let mut f = frame(sun, 1);
            f.eye[3] = open;
            f.slices = [[0.0; 4]; SLICES];
            let axes = axes_of(&f, &ship).transpose();
            let shape = shape_of(&f, &t, &ship, axes * xyz(f.sun), 1.0);
            let far = 2.0 * bounds(&f, &shape)[1] / (wide * f.eye[2]);
            let got = drawn_by_the_card(&gpu, &f, &t, some_cup(), &[look], &[[0.0, far, 0.0, 0.0, 0.0, 0.0]], None);
            assert_eq!((got.shapes, got.spots.len()), (1, usize::from(wide < 5.0)), "kind {kind}, {wide} pixels wide");
            let sky = (f.eye[2] * far).powi(2);
            let want = added_up(&f, &shape, axes * -Vec3::Y, 300, smoothstep(10.0, 30.0, wide)) * (open * rests_on(&f, &shape, wide) / sky);
            let drawn: Vec3 = got.pixels.iter().copied().sum();
            assert!((drawn - want).length() < 0.08 * want.length(), "kind {kind}, {wide} pixels wide: {drawn} against {want}");
            // And the eye's meter sees that there is something.
            let most = got.there.iter().copied().fold(0.0, f32::max);
            assert!(if wide > 10.0 { most > 0.3 } else { most <= 1.0 } && got.there.iter().all(|a| (0.0..=1.001).contains(a)), "kind {kind}, {wide} pixels wide: {most} there");
        }
    }
}
