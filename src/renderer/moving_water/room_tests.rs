//! The room's water worked out on a graphics card and read back: none of it is lost, it lies as deep as it should, hangs without
//! weight, stands against the wall that comes toward it while the room begins to turn, runs out and comes in. And pictures:
//!
//!     gh workflow run pictures.yml --ref <branch> -f names="flood"

use super::super::tests::{self as whole, save, Block, Studio, NOON};
use super::super::{draw, fountain, Fall};
use super::*;
use crate::renderer::test_gpu::{self, Ask, Gpu};

const SHIPPED: &str = humanity_core::embedded_data::WATER_FLOOD_RON;

fn shipped() -> Def {
    Def::parse(SHIPPED).expect("the shipped file reads")
}

/// A room small enough for a processor that stands in for a graphics card.
fn small(lumps: &[(Vec3, f32)]) -> Def {
    Def {
        size: (0.9, 0.9, 1.5),
        cell_m: 0.06,
        most: 20_000,
        lumps: lumps.iter().map(|(at, across)| Lump { at: (*at).into(), across: *across }).collect(),
        pipe: Pipe { at: (0.05, 0.7, 0.75), way: (1.0, 0.0, 0.0), wide_m: 0.12, speed_m_s: 3.0 },
        drain: Drain { at: (0.45, 0.4), wide_m: 0.3 },
        ..shipped()
    }
}

/// On a ring's floor that turns so that `g` m/s2 pull there.
fn turning(d: &Def, g: f32) -> Now {
    Now { axis: Vec3::NEG_X, radius_m: d.floor_radius_m, turns: Now::turning_for(g, d.floor_radius_m), grows: 0.0, pipe: false, drain: false, again: 0, lies: false }
}

struct Test {
    gpu: Gpu,
    kit: Kit,
    room: Room,
    def: Def,
}

impl Test {
    fn of(name: &'static str, def: Def, now: &Now) -> Option<Self> {
        let gpu = test_gpu::open(Ask::new(name))?;
        let kit = Kit::new(&gpu.device, draw::WATER);
        let room = Room::new(&gpu.device, &gpu.queue, &kit, &def, 1.0, now);
        Some(Self { gpu, kit, room, def })
    }
    fn on(&mut self, now: &Now, seconds: f32) {
        let one = 1.0 / self.def.steps_a_second;
        for _ in 0..(seconds / one).round() as u32 {
            let mut enc = self.gpu.device.create_command_encoder(&Default::default());
            self.room.step(&self.gpu.queue, &mut enc, &self.kit, &self.def, now, one, &|| None);
            self.gpu.queue.submit([enc.finish()]);
        }
    }
    /// Whether one more frame is worked out.
    fn works(&mut self, now: &Now) -> bool {
        let one = 1.0 / self.def.steps_a_second;
        let mut enc = self.gpu.device.create_command_encoder(&Default::default());
        let works = self.room.step(&self.gpu.queue, &mut enc, &self.kit, &self.def, now, one, &|| None);
        self.gpu.queue.submit([enc.finish()]);
        works
    }
    /// Every bit that is there.
    fn bits(&self) -> Vec<(Vec3, Vec3)> {
        let read = whole::read(&self.gpu, &self.room.drops);
        let bits: &[Drop] = bytemuck::cast_slice(&read);
        let v = |a: [f32; 4]| Vec3::new(a[0], a[1], a[2]);
        assert!(bits.iter().all(|b| b.at.iter().chain(&b.goes).all(|n| n.is_finite())), "a bit is nowhere");
        bits.iter().filter(|b| b.at[3] > 0.0).map(|b| (v(b.at), v(b.goes))).collect()
    }
    fn free(&self) -> i32 {
        bytemuck::cast_slice::<u8, i32>(&whole::read(&self.gpu, &self.room.spare))[0]
    }
    fn litres(&self, bits: usize) -> f32 {
        bits as f32 / self.def.bits * self.room.grid.cell_m.powi(3) * 1000.0
    }
}

fn mean(v: impl Iterator<Item = f32>) -> f32 {
    let (n, sum) = v.fold((0.0, 0.0), |(n, s), x| (n + 1.0, s + x));
    sum / f32::max(n, 1.0)
}

/// How deep it lies in slices along the room: over each, where nine tenths of its bits lie under.
fn depths(bits: &[(Vec3, Vec3)], long: f32, slices: usize) -> Vec<f32> {
    (0..slices)
        .map(|k| {
            let within = |z: f32| (z / long * slices as f32) as usize == k;
            let mut y: Vec<f32> = bits.iter().filter(|b| within(b.0.z)).map(|b| b.0.y).collect();
            y.sort_by(f32::total_cmp);
            y.get(y.len() * 9 / 10).map_or(0.0, |y| y / 0.9)
        })
        .collect()
}

#[test]
fn the_shaders_validate_and_their_rows_are_these() {
    let seen = [draw::WATER, ROOM, draw::SKIN, SEEN].join("\n");
    for (name, src) in [("the steps", [ROOM, STEPS].join("\n")), ("what is shown", [draw::WATER, ROOM, SHOWN].join("\n")), ("the surface", seen)] {
        let module = wgpu::naga::front::wgsl::parse_str(&src).unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
        wgpu::naga::valid::Validator::new(wgpu::naga::valid::ValidationFlags::all(), wgpu::naga::valid::Capabilities::all())
            .validate(&module)
            .unwrap_or_else(|e| panic!("{name}: {}", e.emit_to_string(&src)));
    }
    let body = &ROOM[ROOM.find("struct Room {").expect("the block")..];
    let body = &body[..body.find("\n}").expect("its end")];
    let rows = body.matches(": vec4<").count() + 2 * BOXES;
    assert!(body.contains(&format!("array<vec4<i32>, {}>", 2 * BOXES)));
    assert_eq!(size_of::<Row>(), 16 * rows);
}

#[test]
fn the_file_says_what_is_wrong_with_it() {
    let d = shipped();
    let grid = Grid::of(&d, 1.0);
    assert!((grid.size() - d.size()).abs().max_element() < 0.5 * grid.cell_m, "its cells fill {} m of {} m", grid.size(), d.size());
    let bits = begins(&d, &grid, false).len();
    assert!((60_000..d.most as usize * 9 / 10).contains(&bits), "{bits} bits: too few to look like water, or none left for the pipe");
    let with = |a: &str, b: &str| {
        assert!(SHIPPED.contains(a), "{a:?} is in the shipped file");
        Def::parse(&SHIPPED.replacen(a, b, 1)).unwrap_err()
    };
    assert!(with("cell_m: 0.06", "cell_m: 0.001").contains("cell_m is 0.03 to 0.3"));
    assert!(with("way: (1.0, -0.15, -0.55)", "way: (0.0, 0.0, 0.0)").contains("points somewhere"));
    assert!(with("at: (2.0, 0.9)", "at: (20.0, 0.9)").contains("inside the room"));
    assert!(with("weight: 1.0", "weight: 3.0").contains("by_itself"));
}

/// By itself the ring does one thing after another, and then the first again.
#[test]
fn by_itself_it_stops_and_starts_over_and_over() {
    let turn = |for_s, weight| Turn { for_s, weight };
    let d = Def { by_itself: vec![turn(8.0, 0.0), turn(30.0, 1.0), turn(4.0, 0.4)], ..shipped() };
    let weighs: Vec<f32> = [0.0, 7.9, 8.1, 37.9, 38.1, 41.9, 42.1, 50.1].into_iter().map(|t| d.weighs_by_itself(t)).collect();
    assert_eq!(weighs, [0.0, 0.0, 1.0, 1.0, 0.4, 0.4, 0.0, 1.0]);
}

/// The ring's own arithmetic: a floor 2286 m from the axis pulls 9.81 m/s2 at 0.0655 radians a second, and while that grows
/// what lies loose is left behind.
#[test]
fn the_room_pulls_as_the_ring_does() {
    let mut n = turning(&shipped(), 9.81);
    assert!((n.turns - 0.065_508).abs() < 1.0e-5, "{}", n.turns);
    assert!(n.pull().distance(Vec3::NEG_Y * 9.81) < 1.0e-3, "{}", n.pull());
    n.grows = 0.001;
    // About -x the floor goes toward +z: what is loose stays back, toward -z.
    assert!((n.pull().z + 2.286).abs() < 1.0e-3, "{}", n.pull());
}

/// WITH WEIGHT it comes to rest, level, as deep as so much water lies there, and all of it is still there.
/// Seen red 2026-12-24, when water that a splash had thinned out never closed up again: "it should lie 0.19869334 m deep and
/// lies [0.25052246, 0.25353393, 0.24579641, 0.23847707, 0.2436855]".
#[test]
fn it_settles_level_and_none_is_lost() {
    let def = small(&[(Vec3::new(0.45, 0.45, 0.5), 0.8)]);
    let now = turning(&def, 9.81);
    let Some(mut t) = Test::of("a room's water settles", def, &now) else { return };
    let first = t.bits().len();
    t.on(&now, 6.0);
    let bits = t.bits();
    assert_eq!(bits.len(), first, "bits were lost or made");
    let deep = t.litres(first) / 1000.0 / (0.9 * 1.5);
    let lies = depths(&bits, 1.5, 5);
    assert!(lies.iter().all(|d| (d / deep - 1.0).abs() < 0.12), "it should lie {deep} m deep and lies {lies:?}");
    let fast = mean(bits.iter().map(|b| b.1.length()));
    assert!(fast < 0.25, "after 6 s it still goes {fast} m/s");
}

/// WITHOUT WEIGHT a lump stays where it is, and an oblong one is drawn round by its skin.
#[test]
fn without_weight_it_hangs_and_grows_round() {
    // Three balls in a line: a sausage.
    let def = small(&[(Vec3::new(0.45, 0.45, 0.55), 0.36), (Vec3::new(0.45, 0.45, 0.75), 0.36), (Vec3::new(0.45, 0.45, 0.95), 0.36)]);
    let now = turning(&def, 0.0);
    let Some(mut t) = Test::of("a lump without weight", def, &now) else { return };
    let shape = |bits: &[(Vec3, Vec3)]| {
        let mid = Vec3::from([0, 1, 2].map(|a| mean(bits.iter().map(|b| b.0[a]))));
        let wide = [0, 1, 2].map(|a| mean(bits.iter().map(|b| (b.0[a] - mid[a]).powi(2))).sqrt());
        (mid, wide[2] / (0.5 * (wide[0] + wide[1])))
    };
    let (from, long) = shape(&t.bits());
    // It overshoots and comes back: the least oblong it gets.
    let mut least = f32::MAX;
    for _ in 0..12 {
        t.on(&now, 0.25);
        least = least.min(shape(&t.bits()).1);
    }
    let (to, _) = shape(&t.bits());
    assert!(to.distance(from) < 0.03, "it went {} m by itself", to.distance(from));
    assert!(long > 1.4 && least < 1.15, "it was {long} times as long as wide, and at its roundest {least}");
}

/// WHILE THE ROOM BEGINS TO TURN the water stands against the wall behind, the one that comes toward it, and while it is
/// stopped against the other.
#[test]
fn it_stands_against_the_wall_that_comes_toward_it() {
    let def = Def { cell_m: 0.075, ..small(&[(Vec3::new(0.45, 0.45, 0.5), 0.8)]) };
    let mut now = Now { lies: true, ..turning(&def, 4.0) };
    // As much sideways as half its weight.
    now.grows = 2.0 / def.floor_radius_m;
    let Some(mut t) = Test::of("a room begins to turn", def, &now) else { return };
    let mut lean = |now: &Now| {
        let mut sum = 0.0;
        for _ in 0..10 {
            t.on(now, 0.2);
            let d = depths(&t.bits(), 1.5, 5);
            sum += d[0] - d[4];
        }
        sum / 10.0
    };
    let on = lean(&now);
    now.grows = -now.grows;
    let off = lean(&now);
    assert!(on > 0.1, "speeding up it stands {on} m higher behind");
    assert!(off < -0.1, "slowing down it stands {off} m higher behind");
}

#[test]
fn it_runs_out_of_the_drain_and_comes_out_of_the_pipe() {
    let def = small(&[(Vec3::new(0.45, 0.45, 0.5), 0.7)]);
    let mut now = Now { lies: true, drain: true, ..turning(&def, 9.81) };
    let Some(mut t) = Test::of("a drain and a pipe", def, &now) else { return };
    let first = t.bits().len();
    t.on(&now, 5.0);
    let left = t.bits().len();
    assert!(left * 5 < first, "of {first} bits {left} are left");
    assert_eq!(t.free() as usize + left, t.def.most as usize, "the list of free bits does not add up");
    (now.drain, now.pipe) = (false, true);
    t.on(&now, 2.0);
    let came = t.litres(t.bits().len() - left);
    let should = std::f32::consts::PI * 0.06f32.powi(2) * 3.0 * 2.0 * 1000.0;
    assert!((came / should - 1.0).abs() < 0.05, "{came} litres came, not {should}");
}

/// The hall as it is built: a floor, posts, rails.
fn hall(d: &Def) -> Vec<Block> {
    let (s, v) = (d.size(), Vec3::new);
    let (post, dark) = (v(0.10, 0.11, 0.12), v(0.22, 0.23, 0.24));
    let mut out = vec![(v(-0.12, -0.10, -0.12), v(s.x + 0.12, 0.0, s.z + 0.12), dark)];
    for x in [-0.09, s.x + 0.02] {
        for z in [-0.09, 0.5 * s.z - 0.035, s.z + 0.02] {
            out.push((v(x, 0.0, z), v(x + 0.07, s.y + 0.02, z + 0.07), post));
        }
        out.push((v(x, s.y + 0.02, -0.09), v(x + 0.07, s.y + 0.09, s.z + 0.09), post));
    }
    for z in [-0.09, s.z + 0.02] {
        out.push((v(-0.09, s.y + 0.02, z), v(s.x + 0.09, s.y + 0.09, z + 0.07), post));
    }
    // What stands behind it.
    out.extend([
        (v(-9.0, -0.1, -9.0), v(-8.0, 2.4, 14.0), v(0.05, 0.09, 0.03)),
        (v(-24.0, -0.1, -10.0), v(-15.0, 7.0, 0.0), v(0.55, 0.40, 0.30)),
        (v(-24.0, -0.1, 3.0), v(-15.0, 5.5, 12.0), v(0.50, 0.48, 0.44)),
        (v(-6.0, -0.1, -24.0), v(5.0, 7.5, -15.0), v(0.52, 0.44, 0.34)),
    ]);
    out
}

/// WATER AT REST COSTS NOTHING: a while after the last change it is not worked out any more, and as soon as the pipe opens it is again. Without
/// weight it drifts for long, so it never rests.
/// Seen red (run 52094513651) without the rest: "it lies still and is worked out all the same".
#[test]
fn water_at_rest_takes_no_work() {
    let def = Def { rests_after_s: 0.2, ..shipped() };
    let mut now = turning(&def, 9.81);
    let Some(mut t) = Test::of("water at rest", def, &now) else { return };
    assert!(t.works(&now), "it began at rest");
    t.on(&now, 0.4);
    assert!(!t.works(&now), "it lies still and is worked out all the same");
    let still = t.bits();
    t.on(&now, 0.2);
    assert_eq!(t.bits(), still);
    now.pipe = true;
    assert!(t.works(&now), "the pipe is open and nothing comes");
    let mut floats = turning(&t.def, 0.0);
    floats.again = 1;
    t.on(&floats, 0.4);
    assert!(t.works(&floats), "it hangs in the air and stands still");
}

/// The flood: it hangs, falls as the ring begins to turn, sloshes, a pipe bursts, it is calm.
#[test]
#[ignore]
fn snapshot_flood() {
    let Some(studio) = Studio::open("pictures of the flood") else { return };
    let gpu = &studio.gpu;
    println!("flood: drawn by {}", gpu.describe());
    let kit = studio.room_kit();
    // A little coarser than the game's: a processor draws this.
    let def = Def { cell_m: 0.07, ..shipped() };
    let mut now = turning(&def, 0.0);
    let mut room = Room::new(&gpu.device, &gpu.queue, &kit.steps, &def, 1.0, &now);
    let blocks = draw::Blocks::new(&gpu.device);
    let look = whole::town().1;
    let round = hall(&def);
    let (s, lo) = (def.size(), Vec3::splat(-0.1));
    let across = (Vec3::new(s.x + 4.4, 1.6, 0.25 * s.z), Vec3::new(0.5 * s.x, 0.85, 0.5 * s.z), 50.0);
    let near = (Vec3::new(s.x + 1.3, 1.5, 0.85 * s.z), Vec3::new(0.4 * s.x, 0.5, 0.25 * s.z), 60.0);
    let full = Now::turning_for(9.81, def.floor_radius_m);
    // How long it goes on so, how it grows meanwhile, what is open, from where it is seen.
    let grows = full / def.spin_up_s;
    let scenes = [
        ("hangs", 0.8, 0.0, false, across),
        ("begins_to_fall", 1.0, grows, false, across),
        ("leans", 1.5, grows, false, across),
        ("sloshes", 9.5, grows, false, near),
        ("at_full_turn", def.spin_up_s - 12.0, grows, false, across),
        ("calm", 9.0, 0.0, false, near),
        ("a_pipe_bursts", 1.2, 0.0, true, across),
        ("close_to_the_pipe", 0.4, 0.0, true, near),
        ("the_spin_stops", 6.0, -grows, false, across),
    ];
    let one = 1.0 / def.steps_a_second;
    for (n, (name, seconds, grows, pipe, view)) in scenes.into_iter().enumerate() {
        (now.grows, now.pipe) = (grows, pipe);
        for _ in 0..(seconds / one) as u32 {
            now.turns = (now.turns + grows * one).clamp(0.0, full);
            let mut enc = gpu.device.create_command_encoder(&Default::default());
            room.step(&gpu.queue, &mut enc, &kit.steps, &def, &now, one, &|| None);
            gpu.queue.submit([enc.finish()]);
        }
        let shot = draw::Shot {
            blocks: &blocks,
            into: glam::Mat4::IDENTITY,
            fall: Fall { turn: now.axis * now.turns, pull: now.pull().length() },
            pool: None,
            rim_m: 0.0,
            playing: &[],
            room: Some(draw::RoomShot { kit: &kit, room: &room, def: &def }),
            clock: 0.0,
            share: 1.0,
            lamps: Vec::new(),
            look: &look as &fountain::Look,
            dt: one,
            part: [0; 4],
        };
        let (w, h) = (960, 600);
        let big = studio.paint_shot(shot, (lo, s - lo), &round, &NOON, view, (w * 2, h * 2));
        save(&big, (w, h), 0.62, &format!("flood_{}_{name}", n + 1));
    }
}
