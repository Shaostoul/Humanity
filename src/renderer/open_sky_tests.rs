//! How much of the sky a place sees (renderer/open_sky.rs), against rays: a processor copy of the
//! shader's steps (83-open-sky.wgsl) in small scenes built of boxes.

use super::super::local_shadows::{parse_levels, ShadowLevel};
use super::{directions, look_round, views, OpenGround, View, HIGHEST_EYE_M};
use glam::{Vec2, Vec3, Vec4};

const SHADER: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/83-open-sky.wgsl"));
/// `OPEN_WIDEST_M` and the step off the surface, in texels (the test below reads both back).
const WIDEST_M: f32 = 1.5;
const OFF_TEXELS: f32 = 0.75;
/// `OPEN_ASIDE_M`.
const ASIDE_M: f32 = 0.2;

type Slab = (Vec3, Vec3);

/// How far along `d` from `o` the first of `boxes` is.
fn hit(boxes: &[Slab], o: Vec3, d: Vec3) -> Option<f32> {
    boxes
        .iter()
        .filter_map(|&(lo, hi)| {
            let inv = d.recip();
            let (a, b) = ((lo - o) * inv, (hi - o) * inv);
            let (near, far) = (a.min(b).max_element(), a.max(b).min_element());
            (far >= near && far > 1e-4).then_some(if near > 1e-4 { near } else { far })
        })
        .min_by(f32::total_cmp)
}

/// A steady stream of numbers from 0 to 1.
struct Chance(u32);
impl Chance {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

fn full() -> ShadowLevel {
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")).expect("the shipped levels");
    parse_levels(Some(&text)).into_iter().find(|l| l.id == "full").expect("Full")
}

/// `behind_what`: how far `q` lies behind the first thing seen in the view `o` metres off, both taken to
/// the middle of their texel as the picture has them. None: nothing there.
fn behind(boxes: &[Slab], v: &View, q: Vec3, o: Vec2) -> f32 {
    let at = v.view_proj * q.extend(1.0);
    let half = v.tile as f32 * 0.5;
    let px = ((Vec2::new(at.x, at.y) * half + o / v.texel_m).floor() + 0.5) / half;
    let back = v.view_proj.inverse() * Vec4::new(px.x, px.y, 0.0, 1.0);
    match hit(boxes, back.truncate(), -v.toward) {
        Some(m) if m < v.deep_m => at.z * v.deep_m - m,
        _ => -1.0e6,
    }
}

/// `open_there`: how much gets past what stands `o` metres off, over the four nearest texels.
fn open_there(boxes: &[Slab], v: &View, q: Vec3, o: Vec2) -> f32 {
    let at = v.view_proj * q.extend(1.0);
    let half = v.tile as f32 * 0.5;
    let px = Vec2::new(at.x, at.y) * half + o / v.texel_m - 0.5;
    let (lo, part) = (px.floor(), px - px.floor());
    let mut open = 0.0;
    for (x, y) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let share = (if x > 0.5 { part.x } else { 1.0 - part.x }) * (if y > 0.5 { part.y } else { 1.0 - part.y });
        let mid = (lo + Vec2::new(x, y) + 0.5) / half;
        let back = v.view_proj.inverse() * Vec4::new(mid.x, mid.y, 0.0, 1.0);
        let shut = hit(boxes, back.truncate(), -v.toward).is_some_and(|m| m < v.deep_m && at.z * v.deep_m > m);
        open += if shut { 0.0 } else { share };
    }
    open
}

/// `open_over_horizon`.
fn over_horizon(o: Vec2, low: f32, dip: f32) -> Vec2 {
    Vec2::new(o.x, if low + o.y * dip < 0.0 { -o.y } else { o.y })
}

/// `open_sky`'s first number.
fn sees(boxes: &[Slab], vs: &[View], p: Vec3, n: Vec3, chance: f32) -> f32 {
    let round = look_round(vs.len() as u32);
    let turn = chance * std::f32::consts::TAU;
    let (mut light, mut faced) = (0.0, 0.0);
    for (k, v) in vs.iter().enumerate() {
        let w = n.dot(v.toward);
        if w <= 0.0 {
            continue;
        }
        faced += w;
        let q = p + n * (v.texel_m * OFF_TEXELS);
        let a = turn + k as f32 * 2.399_963_2;
        let low = v.toward.y;
        let dip = round * (1.0 - low * low).max(0.0).sqrt();
        let way = |a: f32| Vec2::new(a.cos(), a.sin());
        let aside = way(a + 1.9) * (ASIDE_M * (chance * 3.0 + k as f32 * 0.569_840_3).fract().sqrt());
        let mut near = behind(boxes, v, q, over_horizon(aside, low, dip / WIDEST_M));
        if near <= 0.0 {
            let o = way(a) * (WIDEST_M * (chance * 7.0 + k as f32 * 0.618_034).fract().sqrt());
            near = behind(boxes, v, q, over_horizon(o, low, dip / WIDEST_M)).max(behind(boxes, v, q, over_horizon(-o, low, dip / WIDEST_M)));
        }
        let mut open = 1.0;
        if near > 0.0 {
            let o = way(a + 1.9) * (chance * 5.0 + k as f32 * 0.754_877_7).fract().sqrt();
            let wide = (near * round).min(WIDEST_M);
            open = 0.5 * (open_there(boxes, v, q, over_horizon(o, low, dip) * wide) + open_there(boxes, v, q, over_horizon(-o, low, dip) * wide));
        }
        light += w * open;
    }
    light / faced
}

/// The light of the sky on a spot of level ground, as `open_sky` asks it for the ground a surface faces: from every
/// direction, two to each of the four pixels and both heights.
fn falls(boxes: &[Slab], vs: &[View], spot: Vec3) -> f32 {
    let (mut light, mut all) = (0.0, 0.0);
    for v in vs {
        light += v.toward.y * open_there(boxes, v, spot, Vec2::ZERO);
        all += v.toward.y;
    }
    light / all
}

/// `OPEN_GROUND_OUT_M`, `OPEN_GROUND_CELL_M`, `OPEN_GROUND_STEP_M`.
const OUT_M: f32 = 1.5;
const CELL_M: f32 = 2.0;
const STEP_M: f32 = 0.8;

/// `before_wall`.
fn before_wall(at: Vec3, lean: Vec3) -> Vec3 {
    at - lean * (2.0 * at.dot(lean).min(0.0) / lean.length_squared().max(1.0e-4))
}

/// What four pixels `apart` from each other round `p` make of the ground (`open_sky`'s other two numbers before the
/// roof's share): x the sky's light on it, y the Sun's, who stands along `sun`.
fn ground(boxes: &[Slab], vs: &[View], p: Vec3, n: Vec3, apart: [Vec3; 2], sun: Vec3) -> Vec2 {
    let up = Vec3::Y;
    let y = n.dot(up);
    let lean = n - up * y;
    let side = up.cross(Vec3::X).normalize();
    let round = up.cross(side);
    let mut sum = Vec2::ZERO;
    for corner in 0..4u32 {
        let own = Vec2::new((corner & 1) as f32, (corner >> 1) as f32);
        let p = p + apart[0] * own.x + apart[1] * own.y;
        let facing = p + lean * OUT_M;
        let grid = Vec2::new(facing.dot(side), facing.dot(round)) / CELL_M;
        let low = grid.floor();
        let node = low + (low - 2.0 * (low * 0.5).floor() - own).abs();
        let near = Vec2::ONE - (grid - node).abs();
        let to_node = (side * (node.x - grid.x) + round * (node.y - grid.y)) * CELL_M + lean * OUT_M;
        let from = p + n * 0.2 - up * (2.0 * (-y).max(0.0));
        let height = p.dot(up) / STEP_M;
        let level = height.ceil();
        for k in 0..2 {
            let steps = level + k as f32 - height;
            let over = up * (steps * STEP_M);
            let odd = (level + k as f32).rem_euclid(2.0);
            let which = (own.x + 2.0 * own.y + 4.0 * odd) as usize;
            let (mut falls, mut all) = (0.0, 0.0);
            for j in 0..2 {
                let v = &vs[(which + 8 * j) * vs.len() / 16];
                falls += v.toward.y * open_there(boxes, v, from + before_wall(to_node, lean) + over, Vec2::ZERO);
                all += v.toward.y;
            }
            let aside = (side + round * (1.0 - 2.0 * odd)) * (CELL_M * 0.25);
            let sunny = [1.0, -1.0].map(|s| f32::from(u8::from(hit(boxes, from + before_wall(to_node + aside * s, lean) + over, sun).is_none())));
            sum += Vec2::new(falls / all, (sunny[0] + sunny[1]) * 0.5) * ((1.0 - (steps - 1.0).abs()) * near.x * near.y);
        }
    }
    sum
}

/// OPEN GROUND LIGHTS EVERY SURFACE FULLY, wherever it stands and whichever way it faces: what the four pixels take of
/// the four places adds up to one, across a cell's border too.
#[test]
fn the_grounds_places_add_up() {
    let vs = views(&full(), &OpenGround { up: Vec3::Y, eye_m: 1.7 }, Vec3::new(1.0, 1.7, 1.0));
    let mut chance = Chance(3);
    for i in 0..4000 {
        let at = Vec3::new(chance.next(), chance.next(), chance.next()) * 40.0 - Vec3::splat(20.0);
        let n = (Vec3::new(chance.next(), chance.next() * 0.9, chance.next()) * 2.0 - Vec3::ONE).normalize_or(Vec3::X);
        let (a, b) = n.any_orthonormal_pair();
        let g = ground(&[], &vs[1..], at, n, [a * 0.004, b * 0.004], Vec3::new(0.3, 0.8, 0.2).normalize());
        assert!((g - Vec2::ONE).abs().max_element() < 0.02, "{i}: {g} at {at} facing {n}");
    }
}

/// THE GROUND'S LIGHT ON A WALL HAS NO GRAIN AND NO LINE (2026-12-23): inside a hut with its door open and the Sun
/// standing in it, up and along the wall that sees the lit floor, every 2 cm. Three chance spots a pixel made grain.
#[test]
fn the_grounds_light_is_smooth_on_a_wall() {
    let b = |a: [f32; 3], c: [f32; 3]| (Vec3::from(a), Vec3::from(c));
    let hut = [
        b([-2.7, 2.5, -2.7], [2.7, 2.65, 2.7]),
        b([-2.5, 0.0, 2.35], [2.5, 2.5, 2.5]),
        b([-2.5, 0.0, -2.5], [-2.35, 2.5, 2.5]),
        b([2.35, 0.0, -2.5], [2.5, 2.5, 2.5]),
        b([-2.5, 0.0, -2.5], [-0.6, 2.5, -2.35]),
        b([0.6, 0.0, -2.5], [2.5, 2.5, -2.35]),
    ];
    let vs = views(&full(), &OpenGround { up: Vec3::Y, eye_m: 1.7 }, Vec3::new(0.0, 1.7, 0.0));
    let sun = Vec3::new(0.15, 0.55, -1.0).normalize();
    let at = |x: f32, y: f32| ground(&hut, &vs[1..], Vec3::new(x, y, 2.35), -Vec3::Z, [Vec3::X * 0.002, Vec3::Y * 0.002], sun);
    let step = |line: Vec<Vec2>| line.windows(2).map(|w| (w[1] - w[0]).abs().max_element()).fold(0.0, f32::max);
    let up = step((0..115).map(|i| at(0.37, 0.05 + 0.02 * i as f32)).collect());
    let along = step((0..225).map(|i| at(-2.25 + 0.02 * i as f32, 1.1)).collect());
    let most = (0..225).map(|i| at(-2.25 + 0.02 * i as f32, 0.6).y).fold(0.0, f32::max);
    println!("steps of {up:.3} up and {along:.3} along, the Sun on {most:.2} of the floor it sees");
    assert!(most > 0.1, "the Sun lies on the floor it sees: {most}");
    assert!(up < 0.05 && along < 0.05, "steps of {up:.3} up and {along:.3} along in 2 cm");
}

/// The same by rays, spread as a matt surface weighs light.
fn truth(boxes: &[Slab], p: Vec3, n: Vec3, chance: &mut Chance) -> f32 {
    let (t, b) = n.any_orthonormal_pair();
    let (mut open, mut all) = (0u32, 0u32);
    for _ in 0..20_000 {
        let (r, a) = (chance.next().sqrt(), chance.next() * std::f32::consts::TAU);
        let d = t * (r * a.cos()) + b * (r * a.sin()) + n * (1.0 - r * r).max(0.0).sqrt();
        if d.y > 0.0 {
            all += 1;
            open += u32::from(hit(boxes, p + n * 1e-3, d).is_none());
        }
    }
    open as f32 / all as f32
}

/// A CLOSED HUT IS DARK, A PORCH IS HALF LIT AND OPEN GROUND HAS IT ALL, each as rays say it. The slack is
/// the method's own (the head of open_sky.rs): it is widest straight across from an open doorway, which
/// one direction in sixteen looks through.
#[test]
fn a_place_gets_the_part_of_the_sky_it_sees() {
    let b = |a: [f32; 3], c: [f32; 3]| (Vec3::from(a), Vec3::from(c));
    let roof = b([-2.7, 2.5, -2.7], [2.7, 2.65, 2.7]);
    let back = b([-2.5, 0.0, 2.35], [2.5, 2.5, 2.5]);
    let sides = [b([-2.5, 0.0, -2.5], [-2.35, 2.5, 2.5]), b([2.35, 0.0, -2.5], [2.5, 2.5, 2.5])];
    let shut = [vec![roof, back, b([-2.5, 0.0, -2.5], [2.5, 2.5, -2.35])], sides.to_vec()].concat();
    let door = [b([-2.5, 0.0, -2.5], [-0.45, 2.5, -2.35]), b([0.45, 0.0, -2.5], [2.5, 2.5, -2.35]), b([-0.45, 2.05, -2.5], [0.45, 2.5, -2.35])];
    let doorway = [vec![roof, back], sides.to_vec(), door.to_vec()].concat();
    let porch = vec![roof, back];
    let mut chance = Chance(7);
    let leaves: Vec<Slab> = (0..60)
        .map(|_| {
            let (a, r, h) = (chance.next() * std::f32::consts::TAU, chance.next().sqrt() * 4.0, 5.0 + chance.next() * 4.0);
            let c = Vec3::new(a.cos() * r, h, a.sin() * r);
            (c - Vec3::new(0.5, 0.0, 0.5), c + Vec3::new(0.5, 0.1, 0.5))
        })
        .collect();
    let (up, floor) = (Vec3::Y, Vec3::ZERO);
    let scenes: [(&str, &[Slab], Vec3, Vec3, f32); 10] = [
        ("the middle of a closed hut's floor", &shut, floor, up, 0.02),
        ("a closed hut's wall", &shut, Vec3::new(-2.35, 1.0, 0.0), Vec3::X, 0.05),
        ("a closed hut's floor beside a wall", &shut, Vec3::new(-2.3, 0.0, 0.0), up, 0.12),
        ("a metre in from an open door", &doorway, Vec3::new(0.0, 0.0, -1.35), up, 0.08),
        ("the wall across from an open door", &doorway, Vec3::new(0.0, 1.0, 2.35), -Vec3::Z, 0.25),
        ("the back wall of a porch", &porch, Vec3::new(0.0, 1.0, 2.35), -Vec3::Z, 0.08),
        ("the floor of a porch", &porch, floor, up, 0.08),
        ("the ground half a metre from a wall", &shut, Vec3::new(-3.0, 0.0, 0.0), up, 0.1),
        ("the ground under a tree", &leaves, floor, up, 0.08),
        ("open ground", &[], floor, up, 0.0),
    ];
    let ground = OpenGround { up, eye_m: 1.7 };
    let vs = views(&full(), &ground, Vec3::new(1.0, 1.7, 1.0));
    for (what, boxes, p, n, slack) in scenes {
        let rays = truth(boxes, p, n, &mut chance);
        let seen = (0..64).map(|i| sees(boxes, &vs[1..], p, n, (i as f32 + 0.5) / 64.0)).sum::<f32>() / 64.0;
        println!("{what}: sees {seen:.3}, rays say {rays:.3}");
        assert!((seen - rays).abs() <= slack, "{what}: sees {seen:.3} of its sky, rays say {rays:.3}");
        // And as ground that lights what stands over it.
        if n == up && p.y == 0.0 {
            let spot = p + up * 0.2;
            let (lit, rays) = (falls(boxes, &vs[1..], spot), truth(boxes, spot, up, &mut chance));
            assert!((lit - rays).abs() <= slack.max(0.15), "{what}: the sky lights it {lit:.3}, rays say {rays:.3}");
        }
    }
}

/// LIGHT AND SHADE JOIN WITHOUT A STEP (2026-12-23): along the floor from the middle of a porch out into
/// the open, every 5 cm. Each direction's shade used to end at a hard line (a look from the lit side counted all
/// that lay past the thing's own width as open), and the inside of a hut was a patchwork of sixteen of them.
#[test]
fn light_and_shade_join_without_a_step() {
    let b = |a: [f32; 3], c: [f32; 3]| (Vec3::from(a), Vec3::from(c));
    let porch = [b([-2.7, 2.5, -2.7], [2.7, 2.65, 2.7]), b([-2.5, 0.0, 2.35], [2.5, 2.5, 2.5])];
    let vs = views(&full(), &OpenGround { up: Vec3::Y, eye_m: 1.7 }, Vec3::new(1.0, 1.7, 1.0));
    let at = |z: f32| (0..256).map(|i| sees(&porch, &vs[1..], Vec3::new(0.3, 0.0, z), Vec3::Y, (i as f32 + 0.5) / 256.0)).sum::<f32>() / 256.0;
    let seen: Vec<f32> = (0..=120).map(|i| at(-0.05 * i as f32)).collect();
    let step = seen.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
    println!("from {:.3} to {:.3}, at most {step:.3} in 5 cm", seen[0], seen[120]);
    assert!(seen[120] > seen[0] + 0.4, "the porch is darker than the open");
    assert!(step < 0.03, "a step of {step:.3} in 5 cm: {seen:.2?}");
}

/// NO PATCH WITH SHARP EDGES ON A HUT'S WALL (2026-12-23): every 2 cm along a side wall of a hut with an open door, at
/// three heights, and up it at three places. A first look exactly
/// straight on drew the outline of what stands before the door on the inside of the hut, in steps of 0.06.
#[test]
fn a_huts_wall_has_no_sharp_edged_patch() {
    let b = |a: [f32; 3], c: [f32; 3]| (Vec3::from(a), Vec3::from(c));
    let hut = [
        b([-2.7, 2.5, -2.7], [2.7, 2.65, 2.7]),
        b([-2.5, 0.0, 2.35], [2.5, 2.5, 2.5]),
        b([-2.5, 0.0, -2.5], [-2.35, 2.5, 2.5]),
        b([2.35, 0.0, -2.5], [2.5, 2.5, 2.5]),
        b([-2.5, 0.0, -2.5], [-0.45, 2.5, -2.35]),
        b([0.45, 0.0, -2.5], [2.5, 2.5, -2.35]),
        b([-0.45, 2.05, -2.5], [0.45, 2.5, -2.35]),
    ];
    let vs = views(&full(), &OpenGround { up: Vec3::Y, eye_m: 1.7 }, Vec3::new(1.0, 1.7, 1.0));
    let at = |y: f32, z: f32| {
        let p = Vec3::new(-2.35, y, z);
        (0..256).map(|i| sees(&hut, &vs[1..], p, Vec3::X, (i as f32 + 0.5) / 256.0)).sum::<f32>() / 256.0
    };
    let mut worst = (0.0, String::new());
    let mut brightest = 0.0f32;
    let mut walk = |what: &str, seen: Vec<f32>| {
        for (i, w) in seen.windows(2).enumerate() {
            brightest = brightest.max(w[0]);
            if (w[1] - w[0]).abs() > worst.0 {
                worst = ((w[1] - w[0]).abs(), format!("{what}, {:.2} m on: {:.3} beside {:.3}", i as f32 * 0.02, w[0], w[1]));
            }
        }
    };
    for y in [0.3, 1.0, 1.8] {
        walk(&format!("{y} m up"), (0..=225).map(|i| at(y, -2.25 + 0.02 * i as f32)).collect());
    }
    for z in [-1.6, -0.5, 1.0] {
        walk(&format!("up the wall at {z}"), (0..=115).map(|i| at(0.1 + 0.02 * i as f32, z)).collect());
    }
    println!("the largest step is {:.4}, {}; the brightest place {brightest:.3}", worst.0, worst.1);
    assert!(brightest > 0.05, "some of the sky comes in at the door");
    assert!(worst.0 < 0.025, "a step of {:.3} in 2 cm, {}", worst.0, worst.1);
}

/// Each direction is an equal share of the sky, so a level surface under a clear one gets what the sum of
/// them says: the mean of the heights is a half, and none looks down.
#[test]
fn the_directions_share_the_sky_equally() {
    for up in [Vec3::Y, Vec3::new(1.0, 0.2, -0.4).normalize(), -Vec3::X] {
        let d = directions(16, up);
        assert_eq!(d.len(), 16);
        assert!(d.iter().all(|d| (d.length() - 1.0).abs() < 1e-5 && d.dot(up) > 0.0));
        assert!((d.iter().map(|d| d.dot(up)).sum::<f32>() / 16.0 - 0.5).abs() < 1e-5);
        let lean = d.iter().copied().sum::<Vec3>() / 16.0 - up * 0.5;
        assert!(lean.length() < 0.1, "they lean {lean}");
    }
}

/// The views hold what stands round the eye out to their half width whichever way they look, upright, and
/// there are none from high up or at a level without them.
#[test]
fn the_views_hold_what_stands_round_the_eye() {
    let level = full();
    let up = Vec3::new(0.3, 0.8, -0.5).normalize();
    let eye = Vec3::new(4.0, 2.0, -7.0);
    let vs = views(&level, &OpenGround { up, eye_m: 1.7 }, eye);
    assert_eq!(vs.len(), 1 + level.sky_views as usize);
    assert!((vs[0].toward - up).length() < 1e-5, "the first looks straight down");
    let (side, round) = up.any_orthonormal_pair();
    for v in &vs[1..] {
        for (a, b, h) in [(0.0, 0.0, 0.0), (0.6, 0.0, 0.0), (-0.4, 0.4, 6.0), (0.0, -0.6, 2.0)] {
            let p = eye - up * (1.7 - h) + (side * a + round * b) * level.sky_extent_m;
            let c = v.view_proj * p.extend(1.0);
            assert!(c.x.abs() < 1.0 && c.y.abs() < 1.0 && c.z > 0.0 && c.z < 1.0, "{p} is at {c} looking along {}", v.toward);
        }
        let (foot, top) = (v.view_proj * eye.extend(1.0), v.view_proj * (eye + up).extend(1.0));
        assert!(top.y > foot.y, "a view stands on its head: a look below the horizon would go up");
    }
    assert!(views(&level, &OpenGround { up, eye_m: HIGHEST_EYE_M }, eye).is_empty());
    assert!(views(&ShadowLevel { sky_views: 0, ..level }, &OpenGround { up, eye_m: 1.7 }, eye).is_empty());
}

/// The atlas holds every view at every level: the ones from above, and still the lamps' faces.
#[test]
fn the_views_leave_room_for_the_lamps() {
    let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/shadow_levels.json")).expect("the shipped levels");
    for l in parse_levels(Some(&text)).into_iter().filter(|l| l.atlas > 0) {
        assert!(l.sky_views > 0, "{} has none", l.id);
        let square = |t: u32| u64::from(t) * u64::from(t);
        let above = square(l.sun_tile) + square(l.mid_tile) + square(l.far_tile) + square(l.wide_tile.max(if l.wide_tile == 0 { l.sky_tile } else { 0 })) + u64::from(l.sky_views) * square(l.sky_tile);
        let lamps: u64 = (0..l.lights as usize).map(|r| 6 * square(super::super::local_shadows::face_for_rank(r, l.face, l.face_min))).sum();
        assert!(above + lamps <= square(l.atlas), "{}: {above} and {lamps} texels of {}", l.id, square(l.atlas));
    }
}

/// A FLAKE IS NEVER A DARK SPECK: it is turned only where it sends the light to the eye, so a spot of snow with one in it is as bright as
/// the snow round it or brighter, wherever the Sun and the eye are. And some do shine.
/// Seen red (run 52050446363) with every flake turned that is half way there: "Sun 12 degrees high, eye 40: the flake at 1 is 0 of the snow round it"
#[test]
#[cfg(feature = "native")]
fn a_flake_shines_or_is_not_seen() {
    use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
    use crate::renderer::test_pictures::cut;
    let cover = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl"));
    let noise = cut(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl")), "fn hash21(", "// INTEGER");
    let src = [noise, cut(cover, "const FLAKE_SEEN", "// The rings"), cut(cover, "fn flake_lies(", "// The surface as")].concat();
    let module = Evaluator::parse(&src).expect("the flake's part parses");
    let ev = Evaluator::new(&module);
    let up = Vec3::Y;
    // What a spot sends to the eye of a light of 1: the matt white, and the mirror (GGX, the shader's own lobe).
    let sent = |n: Vec3, to_sun: Vec3, to_eye: Vec3, rough: f32, f0: f32| {
        let (h, nl, nv) = ((to_sun + to_eye).normalize(), n.dot(to_sun).max(0.0), n.dot(to_eye).max(1.0e-3));
        let a2 = rough.powi(4);
        let d = a2 / (std::f32::consts::PI * (n.dot(h).powi(2) * (a2 - 1.0) + 1.0).powi(2));
        0.86 * nl / std::f32::consts::PI + d * f0 * nl / (4.0 * nl * nv).max(1.0e-3)
    };
    let (mut shine, mut asked) = (0, 0);
    for (high, round, down) in [(12.0f32, 0.0f32, 40.0f32), (30.0, 0.6, 35.0), (30.0, 2.8, 50.0), (55.0, 1.6, 30.0), (70.0, 3.1, 60.0)] {
        let to_sun = Vec3::new(high.to_radians().cos(), high.to_radians().sin(), 0.0);
        let to_eye = Vec3::new(-round.cos() * down.to_radians().cos(), down.to_radians().sin(), round.sin() * down.to_radians().cos());
        let between = (to_sun + to_eye).normalize();
        let flat = sent(up, to_sun, to_eye, 0.75, 0.02);
        for i in 0..1600 {
            let k = Value::vec(&[(i % 40) as f32, (i / 40) as f32]);
            let own = ev.call("flake_lies", vec![k, Value::vec(&up.to_array()), Value::vec(&between.to_array())]).expect("it runs").floats().unwrap();
            let own = Vec3::from_slice(&own);
            asked += 1;
            if own != up {
                shine += 1;
                let bright = sent(own, to_sun, to_eye, 0.16, 0.04) / flat;
                assert!(bright > 0.97, "Sun {high} degrees high, eye {down}: the flake at {i} is {bright} of the snow round it");
            }
        }
    }
    assert!((8..400).contains(&shine), "{shine} of {asked} flakes shine");
}

/// A FAR TREE IN THE SNOW IS A TREE: its card is white in part, more at its top than low down, white where a bough ends against the sky, and green
/// between. (In the game the whole card was white, and the far forest one gray band.)
/// Seen red (run 52051958193) with the whole card white: "1 1 1"
#[test]
#[cfg(feature = "native")]
fn a_far_tree_is_snowed_on_in_part() {
    use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
    use crate::renderer::test_pictures::cut;
    let cover = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/84-ground-cover.wgsl"));
    let patterns = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/10-lighting-patterns.wgsl"));
    let src = [cut(patterns, "const LATTICE_HASH_KX", "fn value_noise("), cut(patterns, "fn value_noise(", "\n}"), "\n}\n", cut(cover, "fn snow_on_card(", "// `v` turned")].concat();
    let module = Evaluator::parse(&src).expect("the card's part parses");
    let ev = Evaluator::new(&module);
    let on = |x: f32, y: f32, above: f32| ev.call("snow_on_card", vec![Value::vec(&[x, y]), Value::F32(above)]).expect("it runs").floats().unwrap()[0];
    let share = |low: f32| (0..1200).map(|n| on((n as f32 * 0.754_877_7).fract(), low + 0.3 * (n as f32 * 0.569_840_3).fract(), 1.0)).sum::<f32>() / 1200.0;
    let (bottom, middle, top) = (share(0.1), share(0.35), share(0.65));
    println!("white: {bottom:.2} low, {middle:.2} in the middle, {top:.2} at the top");
    assert!(bottom < middle && middle < top && bottom > 0.05 && top < 0.85 && (0.25..0.65).contains(&middle), "{bottom} {middle} {top}");
    assert!((0..20).all(|n| on(n as f32 * 0.05, 0.3, 0.0) == 1.0), "a bough's end against the sky bears snow");
    // And the shader asks it, and lays no more than it says.
    let main = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/90-fragment-main.wgsl"));
    assert!(main.contains("g_snow_kept = snow_on_card(") && cover.contains("lies - 0.03 * rolls) * g_snow_kept;"));
}

/// The copy above takes the shader's own steps.
#[test]
fn the_shader_takes_the_same_steps() {
    for says in [
        format!("const OPEN_WIDEST_M: f32 = {WIDEST_M:?};"),
        format!("const OPEN_ASIDE_M: f32 = {ASIDE_M:?};"),
        "(OPEN_ASIDE_M * sqrt(fract(chance * 3.0 + f32(k) * 0.5698403)))".into(),
        "let there = behind_what(v, q, open_over_horizon(aside, low, dip / OPEN_WIDEST_M));".into(),
        format!("let q = p + n * (-shadow_table[v + 5u].w * {OFF_TEXELS:?});"),
        "let dip = head.w * sqrt(max(1.0 - low * low, 0.0));".into(),
        "(OPEN_WIDEST_M * sqrt(fract(chance * 7.0 + f32(k) * 0.618034)))".into(),
        "* sqrt(fract(chance * 5.0 + f32(k) * 0.7548777));".into(),
        "let wide = min(near * head.w, OPEN_WIDEST_M);".into(),
        format!("const OPEN_GROUND_OUT_M: f32 = {OUT_M:?};"),
        format!("const OPEN_GROUND_CELL_M: f32 = {CELL_M:?};"),
        format!("const OPEN_GROUND_STEP_M: f32 = {STEP_M:?};"),
        "let node = low_node + abs(low_node - 2.0 * floor(low_node * 0.5) - own);".into(),
        "((which + 8u * j) * count / 16u)".into(),
        "let which = u32(own.x + 2.0 * own.y + 4.0 * odd);".into(),
        "(1.0 - abs(steps - 1.0));".into(),
    ] {
        assert!(SHADER.contains(&says), "83-open-sky.wgsl no longer says {says}");
    }
}
