//! The ships out there: a spot sends the light its shape does, a shape is built as the record says, and the graphics card
//! does what its twin does (far_ships_twin.rs).

use super::twin::*;
use super::*;
use crate::renderer::test_gpu::{self, Ask};
use glam::{Mat3, Mat4, Vec3, Vec4};

const PX: u32 = 256;

/// A frame with the eye at the origin looking along +y (ahead along the path), the planet far below and the star at `sun`.
fn frame(sun: Vec3, ships: usize) -> FarFrame {
    // Right is x, up is z, and the way back is -y.
    let look = Mat4::from_mat3(Mat3::from_cols(Vec3::X, Vec3::Z, -Vec3::Y).transpose());
    let sun = sun.normalize();
    FarFrame {
        to_clip: (humanity_terrain::celestial_projection::celestial_projection(60.0, 1.0) * look).to_cols_array_2d(),
        sun: [sun.x, sun.y, sun.z, 2.5],
        planet: [-4.2241e7, 0.0, 0.0, 6.371e6],
        eye: [PX as f32, PX as f32, 2.0 * 30.0f32.to_radians().tan() / PX as f32, 1.0],
        rules: [ships as f32, 3.0, 5.0, 0.14],
        more: [0.5, 0.3, 3.0, 6.0],
        lamps: [3e-5, 2e-5, 1e-5, 0.12],
        inside: [0.17, 0.19, 0.12, 4.2241e7],
        train: [20.35, 80.0, 30.0, 60.0],
        core: [150.0, 785.0, 55.0, 66.0],
        craft: [0.0, 400.0, 150.0, 1.0],
        aside: [0.0; 4],
        near: [[0.0; 4]; NEAR],
        slices: std::array::from_fn(|i| [i as f32 * 10.0, 0.0, 0.0, i as f32 * 5e-5]),
    }
}

/// Day from 6 to 18 at half a unit, the lamps the rest of the time; two sails and three hulls.
fn some_tables() -> Vec<[f32; 4]> {
    let hours = std::array::from_fn(|i| if (16..48).contains(&i) { [0.6, 0.5, 0.4, 0.0] } else { [0.0, 0.0, 0.0, 1.0] });
    tables(&hours, &[[0.9, 0.7, 0.2], [0.5, 0.3, 0.9]], &[[0.4, 0.4, 0.45], [0.7, 0.69, 0.66], [0.2, 0.24, 0.28]])
}

/// The five kinds of ship the fleet has: a closed drum, a short train of glass bands, one like ours, and two with a sail.
/// `clock` 0 has our own noon, 128 midnight.
fn kinds(clock: u32) -> [Ship; 5] {
    let ship = |radius: f32, rings, parts, sail| Ship { radius, ring: radius * 1.2, rings, parts, facing: 1, clock, hull: 0, sail, state: 1, lived: 0.8 };
    let ours = BAND | DISC | SPINE | MAST;
    [ship(290.25, 2.0, 0, 0), ship(580.5, 4.0, BAND, 0), ship(2322.5, 2.0, ours, 0), ship(1451.5, 4.0, BAND | DISC | SPINE | SAIL, 0), ship(2322.5, 2.0, ours | SAIL, 15 << 4 | 1)]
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
            let (radius, ring) = (1200 + r() % 9000, 1000 + r() % 11000);
            // Every eighth place is nobody's.
            let state = u32::from(i % 8 != 0);
            [radius | ring << 16, 2 | (r() % 32) << 8 | (r() % 3 | (r() % 64) << 2) << 16 | (r() % 256) << 24, r() % 3 | (r() % 2 | (r() % 16) << 4) << 8 | state << 16 | 200 << 24, r()]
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
            sum += trace(f, o, Vec3::X * middle + u * step(i) + v * step(j), -eye, sharp).truncate();
        }
    }
    sum * (2.0 * wide / n as f32).powi(2)
}

/// NOTHING SHOWS WHERE A SPOT TURNS INTO A SHAPE: every kind of ship, by day, by night and in the planet's shadow, sends the
/// eye as much light as a spot as its shape does, to a seventh of a magnitude and on the whole to a thirtieth.
#[test]
fn a_spot_sends_the_light_its_shape_does() {
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let (mut off, mut looks) = (0.0, 0);
    for (clock, lit) in [(0, 1.0), (0, 0.0), (128, 0.0)] {
        for ship in kinds(clock) {
            // A ship with its sail out has its stern to the star.
            let suns: &[[f32; 3]] = if ship.parts & SAIL != 0 { &[[-1.0, 0.1, 0.0]] } else { &[[1.0, 0.2, 0.0], [0.1, 1.0, 0.2], [-1.0, 0.3, 0.2], [0.6, 0.6, 0.3]] };
            for sun in suns {
                let o = shape_of(&f, &t, &ship, Vec3::from(*sun).normalize(), lit);
                // What it sends at its best: how much a thing in the dark is off matters to nobody.
                let best = light_of(&o, o.sun.truncate()).x.max(light_of(&o, Vec3::new(0.7, 0.714, 0.0)).x);
                for eye in [[1.0, 0.05, 0.02], [1.0, 0.5, 0.1], [0.5, 1.0, 0.2], [0.05, 1.0, -0.3], [0.4, -1.0, 0.0], [-0.3, 1.0, 0.3], [-1.0, 0.4, 0.1], [-1.0, 0.02, 0.0]] {
                    let eye = Vec3::from(eye).normalize();
                    let (spot, shape) = (light_of(&o, eye).x, added_up(&f, &o, eye, 120, 0.0).x);
                    // A closed drum in the shadow by day sends nothing either way.
                    let wrong = (shape - spot).abs() / spot.max(0.03 * best).max(1e-9);
                    assert!(wrong < 0.14, "{ship:?} from {eye}, the star at {sun:?} ({lit}): the spot sends {spot}, the shape {shape}");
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
    let [drum, band, ours, _, flower] = kinds(0).map(|s| shape_of(&f, &t, &s, Vec3::new(0.0, 1.0, 0.0), 1.0));
    let from = |o: &Shape, p: [f32; 3], d: [f32; 3]| trace(&f, o, p.into(), Vec3::from(d).normalize(), 0.0);
    let down = [-1.0, 0.0, 0.0];
    // From the bow: a drum's end is steel, a band's is open and shows the ground inside, and past it there is nothing.
    assert_eq!(from(&drum, [0.0, 100.0, 0.0], down).w, 1.0);
    assert_eq!(from(&band, [0.0, 100.0, 0.0], down), Vec4::ZERO, "straight down the middle of a band with no disc is sky");
    assert_eq!(from(&band, [2000.0, 0.0, 0.0], [-1.0, 0.5, 0.0]).truncate(), band.ground);
    assert_eq!(from(&ours, [0.0, 1000.0, 0.0], down).truncate(), ours.inner, "the disc closes ours");
    assert_eq!(from(&ours, [0.0, 2400.0, 0.0], down), Vec4::ZERO);
    // From the star's side: a ring is lit, the gap between two is darker, and the disc stands behind the last.
    let side = |o: &Shape, x: f32| from(o, [x, 0.0, 0.0], [0.0, -1.0, 0.0]);
    assert!(side(&ours, 1000.0).x > 5.0 * side(&ours, 0.0).x && side(&ours, 0.0).w == 1.0);
    assert!(side(&ours, -ours.half - 60.0).w == 1.0 && side(&ours, -ours.half - 10.0).w == 0.0 && side(&ours, -ours.half - 100.0).w == 0.0);
    // The mast reaches ahead of the first ring, and only where there is one.
    assert!(side(&ours, ours.half + 700.0).w == 1.0 && side(&ours, ours.half + 800.0).w == 0.0 && side(&band, band.half + 100.0).w == 0.0);
    // A sail stands behind the ship and hides it from behind.
    let past = [0.0, 0.7 * flower.sail, 0.0];
    assert!(from(&flower, past, down).w > 0.5 && from(&ours, past, down).w == 0.0);
    // The star astern: the film shines, and four tenths of the disc's back come through it.
    let astern = shape_of(&f, &t, &kinds(0)[4], Vec3::new(-1.0, 0.0, 0.0), 1.0);
    let (seen, want) = (from(&astern, [0.0; 3], [1.0, 0.0, 0.0]).truncate(), astern.film + astern.hull * (astern.sun.w * 0.4));
    assert!(astern.film.x > 0.0 && (seen - want).length() < 1e-4, "{seen} against {want}");
}

/// A ship shines by its star and its own day, by night with its lamps, and in the planet's shadow without its star.
#[test]
fn a_ship_shines_by_its_star_its_own_day_and_its_lamps() {
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let light = |ship: &Ship, lit| light_of(&shape_of(&f, &t, ship, Vec3::new(0.0, 1.0, 0.0), lit), Vec3::new(0.8, 0.6, 0.0)).x;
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
        format!("const HULLS_AT: u32 = {}u;", HOURS + SAILS),
        format!("const TURNS_S: f32 = {TURNS_S:.1};"),
        format!("const NEAR: u32 = {NEAR}u;"),
        format!("const CRAFT_SHIPS: u32 = {CRAFT_SHIPS}u;"),
        format!("const LEAF: vec4<f32> = vec4<f32>({:.1}, {}, {}, {});", LEAF[0], LEAF[1], LEAF[2], LEAF[3]),
        format!("const LEAF_SHARE: f32 = {LEAF_SHARE};"),
    ];
    lines.extend([("DISC", DISC), ("SPINE", SPINE), ("MAST", MAST), ("HAS_SAIL", SAIL), ("BAND", BAND)].map(|(name, bit)| format!("const {name}: u32 = {bit}u;")));
    for line in lines {
        assert!(FAR_SHIPS_WGSL.contains(&line), "the shader has no \"{line}\"");
    }
    use humanity_ship::fleet::parts;
    assert_eq!([DISC, SPINE, MAST, SAIL, BAND], [parts::DISC, parts::SPINE, parts::MAST, parts::SAIL, parts::BAND].map(u32::from));
    assert_eq!(slice_len(160_000), 1250);
    assert_eq!((slice_len(10), slice_len(129), slice_len(0)), (1, 2, 1));
}

/// CRAFT FLY AS THINGS WITH ENGINES DO. Between two moments a second apart, for the whole of the clock and across where it
/// starts over, one that shows moves on from where it was, never pushed much harder than the file says; one bound for
/// another ship comes from the hull of the first to the hull of the second; one that only goes out stays near its ship.
#[test]
fn a_craft_flies_without_a_jump_and_no_harder_than_it_can() {
    let mut f = frame(Vec3::X, 1);
    let (at, other, bow, large) = (Vec3::new(2.0e5, 1.0e5, 0.0), Vec3::new(-6.0e4, 2.5e5, 9.0e4), Vec3::Y, 4000.0);
    for (i, k) in (0..40).flat_map(|i| (0..12).map(move |k| (i, k))) {
        let bound = k % 2 == 0;
        let mut seen: Vec<Option<Vec3>> = Vec::new();
        for t in 0..=TURNS_S as u32 + 2 {
            f.more[1] = (f64::from(t) / TURNS_S).fract() as f32;
            let c = craft_at(&f, i, k, at, Some(other), bow, large);
            let c = (c.w > 0.0).then(|| c.truncate());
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

/// Ships of the made-up fleet with their records as the card has them and the generator's own plan of each from outside:
/// the first of every design.
fn planned_ships() -> Vec<(Look, humanity_ship::ship_gen::outside::Outside)> {
    use humanity_ship::{fleet, ship_gen};
    let dir = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
    let (file, data) = (fleet::TestFleet::load(dir).unwrap(), ship_gen::GenData::load(dir).unwrap());
    let mut kinds = std::collections::HashSet::new();
    fleet::Fleet::made_up(&file, &data.rules, 1000)
        .ships
        .iter()
        .filter(|s| kinds.insert((s.parts, s.rings > 2)))
        .map(|s| {
            let b = s.to_bytes();
            let word = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
            let plan = ship_gen::generate("near", &file.order(s.seed), &data.rules, &data.bow);
            ([word(20), word(24), word(28), word(0)], ship_gen::outside::Outside::of(&plan))
        })
        .collect()
}

/// A SHIP'S OWN PLAN STANDS WHERE ITS SHAPE STOOD: seen from the bow, the side and the stern, the two cover the same of the
/// sky, but for the little things only a plan has.
#[test]
fn a_ships_own_plan_covers_what_its_shape_does() {
    const N: usize = 160;
    let (f, t) = (frame(Vec3::X, 1), some_tables());
    let ships = planned_ships();
    assert!(ships.len() >= 5, "{} kinds of ship", ships.len());
    for (look, plan) in &ships {
        let ship = Ship::of(*look);
        let mut o = shape_of(&f, &t, &ship, Vec3::Y, 1.0);
        // No plan has a sail: the shape's stays, alone.
        o.sail = 0.0;
        let [middle, wide] = bounds(&f, &o);
        for eye in [[1.0, 0.3, 0.1], [0.1, 1.0, 0.2], [-0.8, 0.5, 0.4]] {
            let eye = Vec3::from(eye).normalize();
            let (u, v) = eye.any_orthonormal_pair();
            // The plan's faces laid on a grid across the line of sight.
            let on = |c: &humanity_ship::ship_gen::outside::Corner| {
                let p = Vec3::from(c.at) - Vec3::X * middle;
                glam::Vec2::new(p.dot(u), p.dot(v)) / wide * (N as f32 / 2.0) + N as f32 / 2.0 - 0.5
            };
            let mut covered = vec![false; N * N];
            for face in plan.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| on(&plan.corners[face[i] as usize]));
                let (lo, hi) = (a.min(b).min(c).ceil().max(glam::Vec2::ZERO), a.max(b).max(c).floor().min(glam::Vec2::splat(N as f32 - 1.0)));
                for y in lo.y as i32..=hi.y as i32 {
                    for x in lo.x as i32..=hi.x as i32 {
                        let p = glam::Vec2::new(x as f32, y as f32);
                        let sides = [(b - a).perp_dot(p - a), (c - b).perp_dot(p - b), (a - c).perp_dot(p - c)];
                        if sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0) {
                            covered[y as usize * N + x as usize] = true;
                        }
                    }
                }
            }
            let (mut both, mut only_shape, mut only_plan) = (0, 0, 0);
            for (i, plan) in covered.iter().enumerate() {
                let step = |k: usize| ((k as f32 + 0.5) / N as f32 * 2.0 - 1.0) * wide;
                let shape = trace(&f, &o, Vec3::X * middle + u * step(i % N) + v * step(i / N), -eye, 0.0).w > 0.0;
                both += usize::from(*plan && shape);
                only_shape += usize::from(!*plan && shape);
                only_plan += usize::from(*plan && !shape);
            }
            println!("{ship:?} from {eye}: both {both}, only the shape {only_shape}, only the plan {only_plan}");
            assert!(both > 200, "{ship:?} from {eye}: the plan covers {both} of its shape");
            assert!(only_shape + only_plan < both / 10, "{ship:?} from {eye}: both {both}, only the shape {only_shape}, only the plan {only_plan}");
        }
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
struct Drawn {
    shapes: usize,
    craft: usize,
    spots: Vec<([f32; 2], Vec3)>,
    pixels: Vec<Vec3>,
}

fn drawn_by_the_card(gpu: &test_gpu::Gpu, f: &FarFrame, looks: &[Look], places: &[Place], plan: Option<&humanity_ship::ship_gen::outside::Outside>) -> Drawn {
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut ships = FarShips::default();
    ships.set(device, queue, crate::renderer::scene_target::SCENE_FORMAT, looks, &some_tables(), f.craft[0] as u32);
    ships.place(queue, 0, places);
    if let Some(p) = plan {
        let corners: Vec<Corner> = p.corners.iter().map(|c| Corner { at: c.at, out: c.out, what: c.what }).collect();
        ships.set_near(device, queue, 0, Some((0, &corners, &p.indices)));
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
    let light = |rg: u32, b: u32| Vec3::new(half_float(rg as u16), half_float((rg >> 16) as u16), half_float(b as u16));
    // Craft behind their ships are on the points' list too: only as many as there are ships are read.
    let spots = (0..(word(&draws, 1) as usize).min(looks.len()))
        .map(|i| {
            let w: [u32; 5] = std::array::from_fn(|k| word(&list, 5 * i + k));
            ([f32::from_bits(w[0]), f32::from_bits(w[1])], light(w[3], w[4]))
        })
        .collect();
    Drawn { shapes: word(&draws, 5) as usize, craft: word(&draws, 9) as usize, spots, pixels: (0..(PX * PX) as usize).map(|i| light(word(&pixels, 2 * i), word(&pixels, 2 * i + 1))).collect() }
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
    let mut got = drawn_by_the_card(&gpu, &f, &looks, &places, None);
    assert_eq!(got.shapes, 0);

    let clip = Mat4::from_cols_array_2d(&f.to_clip);
    let mut want: Vec<([f32; 2], Vec3)> = Vec::new();
    for i in 0..n {
        let (at, ship) = (place_of(&f, &places, i), Ship::of(looks[i]));
        let (c, far) = (clip * at.extend(1.0), at.length());
        if c.w <= 0.0 || ship.state == 0 {
            continue;
        }
        let axes = axes_of(&f, &ship).transpose();
        let shape = shape_of(&f, &tables, &ship, axes * xyz(f.sun), sunlit(&f, at));
        let wide = 2.0 * bounds(&f, &shape)[1] / (far * f.eye[2]);
        let edge = 1.0 + 2.0 * (wide * 1.5).max(2.0) * far / c.w.max(0.05 * far) / PX as f32;
        let ndc = [c.x / c.w, c.y / c.w];
        let sky = f.eye[2] * f.eye[2] * (c.w / far).powi(3) * far * far;
        let light = light_of(&shape, axes * (-at / far)) * (f.eye[3] / sky);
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

/// THE CARD'S SHAPE IS THE TWIN'S: each kind of ship in the middle of the picture, large and four pixels wide, gives it the
/// light the twin adds up, and halfway between spot and shape the same.
#[test]
fn the_card_draws_a_ship_as_its_twin_does() {
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let t = some_tables();
    let sun = Vec3::new(0.6, -0.7, 0.4);
    for (kind, (radius, parts, sail)) in [(290.25f32, 0, 0), (580.5, BAND, 0), (2322.5, BAND | DISC | SPINE | MAST, 0), (1451.5, BAND | DISC | SPINE | SAIL, 1 | 9 << 4)].into_iter().enumerate() {
        let look = [(radius * 4.0) as u32 | ((radius * 4.8) as u32) << 16, 2 | parts << 8 | (if sail > 0 { 0 } else { 1 } | 20 << 2) << 16, 1 | sail << 8 | 1 << 16 | 200 << 24, 5];
        let ship = Ship::of(look);
        for wide in [140.0f32, 12.0, 4.0] {
            let mut f = frame(sun, 1);
            f.slices = [[0.0; 4]; SLICES];
            let axes = axes_of(&f, &ship).transpose();
            let shape = shape_of(&f, &t, &ship, axes * xyz(f.sun), 1.0);
            let far = 2.0 * bounds(&f, &shape)[1] / (wide * f.eye[2]);
            let got = drawn_by_the_card(&gpu, &f, &[look], &[[0.0, far, 0.0, 0.0, 0.0, 0.0]], None);
            assert_eq!((got.shapes, got.spots.len()), (1, usize::from(wide < 5.0)), "kind {kind}, {wide} pixels wide");
            let sky = (f.eye[2] * far).powi(2);
            let want = added_up(&f, &shape, axes * -Vec3::Y, 300, smoothstep(10.0, 30.0, wide)) / sky;
            let drawn: Vec3 = got.pixels.iter().copied().sum();
            assert!((drawn - want).length() < 0.08 * want.length(), "kind {kind}, {wide} pixels wide: {drawn} against {want}");
        }
    }
}

/// THE CARD GOES FROM A SHIP'S SHAPE TO ITS OWN PLAN WITH THE SAME LIGHT: every kind of ship of the made-up fleet 150
/// pixels wide, before, halfway and after, sends the eye nearly as much, and with craft about it each of them is a spot more.
#[test]
fn the_card_draws_a_ships_own_plan_as_bright_as_its_shape() {
    let Some(gpu) = test_gpu::open(Ask::new("far ships")) else { return };
    let t = some_tables();
    for (look, plan) in &planned_ships() {
        let ship = Ship::of(*look);
        for sun in [Vec3::new(0.6, -0.7, 0.4), Vec3::new(-0.5, -0.3, 0.8)] {
            let mut f = frame(sun, 1);
            f.slices = [[0.0; 4]; SLICES];
            let axes = axes_of(&f, &ship).transpose();
            let shape = shape_of(&f, &t, &ship, axes * xyz(f.sun), 1.0);
            let far = 2.0 * bounds(&f, &shape)[1] / (150.0 * f.eye[2]);
            let mut light = |there: f32, craft: f32| {
                f.near[0] = [1.0, there, 0.0, 0.0];
                f.craft[0] = craft;
                let got = drawn_by_the_card(&gpu, &f, &[*look], &[[0.0, far, 0.0, 0.0, 0.0, 0.0]], Some(plan));
                (got.pixels.iter().copied().sum::<Vec3>().x, got.craft)
            };
            let [before, halfway, after] = [0.0, 0.75, 1.0].map(|there| light(there, 0.0).0);
            println!("{ship:?}, the star at {sun}: {before} as a shape, {halfway} halfway, {after} from its plan");
            assert!((after / before - 1.0).abs() < 0.3 && (halfway / before - 1.0).abs() < 0.3, "{ship:?}, the star at {sun}: {before}, {halfway}, {after}");
            assert!(light(1.0, 12.0).1 > 3, "craft about {ship:?}");
        }
    }
}
