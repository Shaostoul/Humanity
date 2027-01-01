//! Tests of smoke.rs and its pictures: `just snapshot star_smoke` (or GitHub's pictures.yml with names="star_smoke") draws the trail of
//! a ghost with the game's own pass before black space, before a sunlit planet and in a room, flying, slowing, standing, and pushed
//! away by the wave of waking. The ghost in them is a stand-in of a few round limbs.

use super::*;
use glam::Vec4;
use crate::renderer::particle_pool::tests::on_the_card::{half, read, scene_format};
use crate::renderer::test_gpu::{open, Ask, Gpu};
use crate::renderer::tone_curve::tone_curve;

const FEET: Vec3 = Vec3::new(0.0, -CHEST_M, 0.0);

/// Where its eyes are as it flies.
const EYES: Vec3 = Vec3::new(0.22, 0.25, 0.0);

/// The plain body, as it flies to the right at that pace, and its skin.
fn flight(pace: f32) -> (Flight, Vec<Skin>) {
    let (feet, skin) = plain_body(Vec3::X, Vec3::Y, pace);
    (Flight { way: Vec3::X, pace, up: Vec3::Y, feet }, skin)
}

/// Fly for so many seconds at a pace.
fn fly(trail: &mut Trail, look: &SmokeLook, pace: f32, s: f32) {
    let (flight, skin) = flight(pace);
    for _ in 0..(s * 60.0) as usize {
        trail.step(1.0 / 60.0, look, &flight, &skin, None, true);
    }
}

/// IT HANGS ON THE MOVEMENT: strung out behind while it flies, all of it nearer once it has slowed, and round the feet when it stands.
/// Seen red (2026-12-26), with nothing sinking: "1.2 seconds after it stopped the 45 puffs of its flight are -0.11770115 m high from its chest";
/// and with nothing turning: "it goes round at -0.0007447007 radians a second, and lies 0.99449944".
#[test]
fn the_smoke_trails_catches_up_and_sinks() {
    let look = SmokeLook::default();
    let mut t = Trail::default();
    fly(&mut t, &look, 1.0, 5.0);
    let fast = t.middle();
    let longest = t.left.iter().map(|p| -p.at.x).fold(0.0, f32::max);
    assert!(fast.x < -2.0 && longest > 5.0, "at full pace its middle is at {fast} and it reaches {longest} m back");
    assert!((60..=PUFFS).contains(&t.left.len()), "{} puffs", t.left.len());
    fly(&mut t, &look, 0.0, 0.5);
    let near = t.left.iter().filter(|p| p.at.length() < 1.6).count();
    assert!(near * 2 > t.left.len() / 2, "half a second after it stopped {near} of {} puffs are round it", t.left.len());
    // What it left while it flew sinks from its back to its feet.
    fly(&mut t, &look, 0.0, 0.7);
    let old: Vec<f32> = t.left.iter().filter(|p| p.old > 1.25).map(|p| p.at.y).collect();
    let high = old.iter().sum::<f32>() / old.len() as f32;
    assert!(old.len() > 10 && high < -0.4, "1.2 seconds after it stopped the {} puffs of its flight are {high} m high from its chest", old.len());
    fly(&mut t, &look, 0.0, 5.0);
    let stands = t.middle();
    assert!(stands.x.hypot(stands.z) < 0.2, "standing, its middle is at {stands}");
    // What came off higher up has run down the body within a second and a half.
    let down: Vec<f32> = t.left.iter().filter(|p| p.old > 1.5).map(|p| p.at.y - FEET.y).collect();
    let low = down.iter().filter(|h| (0.0..0.55).contains(*h)).count();
    assert!(down.len() > 25 && low * 10 > down.len() * 9, "standing, {low} of {} puffs are between its feet and its knees", down.len());
    // It goes round slowly, and its billows with it.
    let round = t.left.iter().filter(|p| p.old > 1.0).map(|p| p.at.with_y(0.0).cross(p.speed).y / p.at.with_y(0.0).length_squared().max(0.04));
    let round = round.clone().sum::<f32>() / round.count() as f32;
    assert!((0.3..0.7).contains(&round) && t.lies > 0.95, "it goes round at {round} radians a second, and lies {}", t.lies);
    let farthest = t.left.iter().map(|p| p.at.length()).fold(0.0, f32::max);
    assert!(farthest < 3.0, "and none is further than {farthest} m");
    // It leaves no more, and is gone when the last has lived its life.
    for _ in 0..(look.lasts_s * 60.0) as usize + 2 {
        t.step(1.0 / 60.0, &look, &flight(0.0).0, &[], None, false);
    }
    assert!(t.is_empty());
}

/// IT COMES OFF ALL OF THE SKIN: every spot of it gives off as much as another, close to it, and where nothing comes off, nothing does.
/// Seen red (2026-12-26), when none came off below the hips: "the skin lies [0.0, 0.11295681, 0.41860464, 0.28239202, 0.13289036,
/// 0.053156145] and gives [0.0, 0.15463917, 0.5709207, 0.2744401, 0.0, 0.0]".
#[test]
fn it_comes_off_all_of_the_skin() {
    for pace in [0.0, 1.0] {
        let (flight, mut skin) = flight(pace);
        let (look, mut t) = (SmokeLook::default(), Trail::default());
        let born = |t: &mut Trail, skin: &[Skin]| -> Vec<Vec3> {
            (0..60 * 60).flat_map(|_| {
                t.step(1.0 / 60.0, &look, &flight, skin, None, true);
                t.left.iter().filter(|p| p.old == 0.0).map(|p| p.at).collect::<Vec<_>>()
            }).collect()
        };
        let all = born(&mut t, &skin);
        let far = all.iter().map(|b| skin.iter().map(|s| s.at.distance(*b)).fold(f32::MAX, f32::min)).fold(0.0, f32::max);
        assert!(all.len() > 2000 && far < 0.06, "{} puffs, and one began {far} m from the skin", all.len());
        // The body in six pieces from its feet to its head: each gives off its share.
        let along = (FEET.lerp(flight.feet, pace)).normalize();
        let share = |of: &[Vec3]| (0..6).map(|k| of.iter().filter(|p| ((p.dot(along) + 1.0) / 0.4).floor().clamp(0.0, 5.0) == k as f32).count() as f32 / of.len() as f32).collect::<Vec<_>>();
        let (has, gives) = (share(&skin.iter().map(|s| s.at).collect::<Vec<_>>()), share(&all));
        assert!(has.iter().zip(&gives).all(|(a, b)| (a - b).abs() < 0.04), "the skin lies {has:?} and gives {gives:?}");
        // Only its left half.
        skin.iter_mut().for_each(|s| s.gives = [f32::from(u8::from(s.at.z > 0.0)), 0.0]);
        let half = born(&mut t, &skin);
        assert!(half.len() > 1500 && half.iter().all(|p| p.z > -0.06), "{} puffs, some from where nothing comes off", half.len());
        assert!(born(&mut Trail::of_wisps(), &skin).is_empty(), "wisps where there are none");
    }
}

/// THE SMOKE OFF ONE'S OWN BODY NEVER TAKES ONE'S OWN VIEW: however thick it lies before their eyes, most of what is behind it shows,
/// its thin wisps are as they were, and everybody else sees it whole. (In the game an arm held out turned half the view black.)
///
/// Seen red (2026-12-26) with the shader's limit taken out: "of 0.6 their own smoke hides 0.6".
#[test]
fn ones_own_smoke_never_takes_the_view() {
    use crate::renderer::shader_loader::wgsl_eval::{Evaluator, Value};
    let module = Evaluator::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/smoke.wgsl"))).expect("it parses");
    let shader = Evaluator::new(&module);
    let hides = |hidden: f32, eye: Vec3| {
        let told = vec![Value::F32(hidden), Value::F32(is_ones_own(eye)), Value::F32(SmokeLook::default().own_hides)];
        shader.call("hides_from", told).expect("it runs").floats().unwrap()[0]
    };
    let mut before = 0.0;
    for hidden in [0.02, 0.1, 0.3, 0.6, 0.9, 1.0_f32] {
        for own in [Vec3::ZERO, EYES] {
            let now = hides(hidden, own);
            assert!(now < 0.45 && now >= before && now <= hidden, "of {hidden} their own smoke hides {now}");
        }
        before = hides(hidden, EYES);
        assert_eq!(hides(hidden, Vec3::new(-2.0, 0.6, 0.4)), hidden, "from behind it is whole");
    }
    assert!(hides(0.05, Vec3::ZERO) > 0.045, "a thin wisp stays: {}", hides(0.05, Vec3::ZERO));
}

/// THE WAVE is 1 at its edge, falls off ahead over one width and behind over another, has softer ripples after it, and shoves the smoke outward.
/// Seen red (2026-12-26), with a push of nothing: "pushed it is 0.75310636 m out, and else 0.75310636".
#[test]
fn the_wave_is_one_number_and_pushes() {
    let w = Wave { from: Vec3::ZERO, edge_m: 6.0, ahead_m: 0.3, behind_m: 2.0, strong: 1.0, ripples: 0, light: Vec3::ZERO };
    let at = |w: &Wave, r: f32| w.at(Vec3::new(0.0, r, 0.0));
    assert_eq!((at(&w, 6.0), at(&w, 6.3), at(&w, 4.0), at(&w, 1.0)), (1.0, 0.0, 0.0, 0.0));
    assert!((at(&w, 6.15) - 0.5).abs() < 0.01 && (at(&w, 5.0) - 0.5).abs() < 0.01);
    let ripples = Wave { ripples: 2, ..w };
    let first = at(&ripples, 6.0 - 1.6 * 1.3);
    assert!((0.3..0.4).contains(&first), "its first ripple is {first}");
    let look = SmokeLook::default();
    let pushed = |push: bool| {
        let mut t = Trail::default();
        fly(&mut t, &look, 0.0, 3.0);
        for i in 0..40 {
            let w = Wave { from: Vec3::new(0.0, -0.6, 0.0), edge_m: i as f32 * 0.1, ..w };
            t.step(1.0 / 60.0, &look, &flight(0.0).0, &[], push.then_some(&w), false);
        }
        t.left.iter().map(|p| p.at.distance(Vec3::new(0.0, -0.6, 0.0))).sum::<f32>() / t.left.len() as f32
    };
    assert!(pushed(true) > pushed(false) + 0.4, "pushed it is {} m out, and else {}", pushed(true), pushed(false));
}

/// What stands in the pictures: what is behind the smoke, how far off it is, and the stand-in for the ghost.
const STAGE: &str = r"
struct Stage { eye: vec4<f32>, right: vec4<f32>, up: vec4<f32>, ahead: vec4<f32>, key_way: vec4<f32>, key: vec4<f32>, lamp_at: vec4<f32>, lamp: vec4<f32>, around: vec4<f32>, wave: vec4<f32>, wave_light: vec4<f32> }
@group(0) @binding(0) var<uniform> g: Stage;
struct V { @builtin(position) at: vec4<f32>, @location(0) uv: vec2<f32> }
@vertex fn vs(@builtin(vertex_index) i: u32) -> V {
    let uv = vec2<f32>(f32((i << 1u) & 2u), f32(i & 2u));
    return V(vec4<f32>(uv * 2.0 - 1.0, 0.0, 1.0), uv * 2.0 - 1.0);
}
fn h3(p: vec3<f32>) -> f32 { let q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973)); let r = q + dot(q, q.yzx + 33.33); return fract((r.x + r.y) * r.z); }
fn n3(p: vec3<f32>) -> f32 {
    let i = floor(p); let f = fract(p); let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(h3(i), h3(i + vec3<f32>(1.0, 0.0, 0.0)), u.x), mix(h3(i + vec3<f32>(0.0, 1.0, 0.0)), h3(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(h3(i + vec3<f32>(0.0, 0.0, 1.0)), h3(i + vec3<f32>(1.0, 0.0, 1.0)), u.x), mix(h3(i + vec3<f32>(0.0, 1.0, 1.0)), h3(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
fn fbm(p: vec3<f32>) -> f32 { return n3(p) * 0.5 + n3(p * 2.1) * 0.25 + n3(p * 4.3) * 0.125 + n3(p * 8.7) * 0.07 + n3(p * 17.0) * 0.04; }
struct F { @location(0) light: vec4<f32>, @builtin(frag_depth) depth: f32 }
fn sphere(o: vec3<f32>, d: vec3<f32>, c: vec3<f32>, r: f32) -> f32 {
    let q = o - c; let b = dot(q, d); let k = b * b - dot(q, q) + r * r;
    return select(-1.0, -b - sqrt(max(k, 0.0)), k > 0.0);
}
@fragment fn fs(in: V) -> F {
    let ray = g.ahead.xyz + g.right.xyz * in.uv.x + g.up.xyz * in.uv.y;
    let way = normalize(ray);
    var light = vec3<f32>(0.0);
    var depth = 0.0;
    if (g.ahead.w < 1.5 || g.ahead.w > 2.5) {
        let c = floor(way * 260.0);
        light = vec3<f32>(0.9, 0.95, 1.0) * step(0.9985, h3(c)) * smoothstep(0.35, 0.0, length(fract(way * 260.0) - 0.5)) * 0.5 * h3(c + 9.0);
    }
    if (g.ahead.w > 0.5 && g.ahead.w < 1.5) {
        let c = vec3<f32>(2600.0, -4300.0, -5200.0);
        let t = sphere(g.eye.xyz, way, c, 6371.0);
        let near_to = length(cross(c - g.eye.xyz, way));
        let rim = exp(-abs(near_to - 6371.0) / 55.0);
        if (t > 0.0) {
            let n = normalize(g.eye.xyz + way * t - c);
            let clouds = smoothstep(0.50, 0.68, fbm(n * 9.0 + fbm(n * 5.0) * 1.8));
            let land = smoothstep(0.53, 0.57, fbm(n * 3.1 + 4.0));
            let ground = mix(vec3<f32>(0.012, 0.045, 0.12), vec3<f32>(0.10, 0.11, 0.05), land);
            let day = max(dot(n, g.key_way.xyz), 0.0);
            light = mix(ground, vec3<f32>(0.75), clouds) * day * g.key.rgb / 3.14159 + vec3<f32>(0.05, 0.13, 0.32) * pow(1.0 - max(dot(n, -way), 0.0), 3.0) * day * g.key.g * 0.5;
        } else {
            light = light + vec3<f32>(0.10, 0.28, 0.75) * rim * g.key.g * 0.25;
        }
    }
    if (g.ahead.w > 2.5) {
        // The side of a ship in the sun, 7 m behind.
        let t = (-7.0 - g.eye.z) / way.z;
        let p = g.eye.xyz + way * t;
        if (t > 0.0 && abs(p.y - 1.0) < 6.0) {
            let panel = p.xy / vec2<f32>(2.4, 1.5);
            let in_it = abs(fract(panel) - 0.5);
            let seam = smoothstep(0.485, 0.495, max(in_it.x, in_it.y));
            let window = step(abs(p.y - 1.6), 0.55) * step(in_it.x, 0.36);
            light = mix(vec3<f32>(0.62, 0.63, 0.65) * (0.92 + 0.12 * h3(vec3<f32>(floor(panel), 3.0))) * (1.0 - 0.6 * seam) * max(g.key_way.z, 0.0) * g.key.rgb / 3.14159, vec3<f32>(1.0, 0.72, 0.42) * 0.5 * (0.6 + 0.6 * n3(vec3<f32>(p.xy * 1.3, 2.0))), window);
            depth = g.eye.w / (t / length(ray));
        }
    }
    if (g.ahead.w > 1.5 && g.ahead.w < 2.5) {
        // A room of 6 x 5 m, 2.6 m high, the smoke's point 1.25 m over its floor.
        let lo = vec3<f32>(-3.0, -1.25, -2.2); let hi = vec3<f32>(3.0, 1.35, 4.8);
        let a = (lo - g.eye.xyz) / way; let b = (hi - g.eye.xyz) / way;
        let far = max(a, b);
        let t = min(min(far.x, far.y), far.z);
        let p = g.eye.xyz + way * t;
        var n = vec3<f32>(0.0, 0.0, 1.0);
        var color = vec3<f32>(0.62, 0.55, 0.46);
        if (t == far.x) { n = vec3<f32>(-sign(way.x), 0.0, 0.0); }
        if (t == far.y) {
            n = vec3<f32>(0.0, -sign(way.y), 0.0);
            let plank = floor(p.z / 0.14);
            color = select(vec3<f32>(0.7), mix(vec3<f32>(0.22, 0.12, 0.06), vec3<f32>(0.34, 0.20, 0.10), n3(vec3<f32>(p.x * 1.5 + plank * 7.0, plank * 3.1, p.z * 30.0))) * select(1.0, 0.55, fract(p.z / 0.14) < 0.03), way.y < 0.0);
        }
        let to = g.lamp_at.xyz - p; let d2 = dot(to, to);
        light = color / 3.14159 * (g.lamp.rgb * max(dot(n, to / sqrt(d2)), 0.0) / d2 + g.around.rgb + g.wave_light.rgb * smoothstep(0.0, max(g.wave.x, 0.001), g.wave.w - length(p)));
        depth = g.eye.w / (t / length(ray));
    }
    return F(vec4<f32>(light, 1.0), depth);
}
// ---- the stand-in ----
fn limb(p: vec3<f32>, a: vec3<f32>, b: vec3<f32>, r: f32) -> f32 { let q = p - a; let k = b - a; return length(q - k * clamp(dot(q, k) / dot(k, k), 0.0, 1.0)) - r; }
fn soft(a: f32, b: f32) -> f32 { let h = clamp(0.5 + 0.5 * (b - a) / 0.07, 0.0, 1.0); return mix(b, a, h) - 0.07 * h * (1.0 - h); }
fn body(q: vec3<f32>) -> f32 {
    let arms_only = g.up.w > 0.5;
    // Flying, it lies along the way with its arms ahead; standing, it stands.
    let f = g.right.w;
    let turn = 1.25 * f;
    let p = vec3<f32>(cos(turn) * q.x - sin(turn) * q.y, sin(turn) * q.x + cos(turn) * q.y, abs(q.z));
    var d = limb(p, vec3<f32>(0.0, 0.42, 0.0), vec3<f32>(0.02, 0.50, 0.0), 0.095);
    d = soft(d, limb(p, vec3<f32>(0.0, 0.05, 0.0), vec3<f32>(0.0, -0.33, 0.0), 0.135));
    d = soft(d, limb(p, vec3<f32>(0.0, 0.17, 0.0), vec3<f32>(0.0, 0.16, 0.17), 0.06));
    if (arms_only) { d = 9.0; }
    d = soft(d, limb(p, vec3<f32>(0.0, 0.16, 0.19), mix(vec3<f32>(0.0, -0.12, 0.25), vec3<f32>(0.14, 0.50, 0.25), f), 0.042));
    d = soft(d, limb(p, mix(vec3<f32>(0.0, -0.12, 0.25), vec3<f32>(0.14, 0.50, 0.25), f), mix(vec3<f32>(0.08, -0.38, 0.27), vec3<f32>(0.12, 0.82, 0.20), f), 0.034));
    if (arms_only) { return d; }
    d = soft(d, limb(p, vec3<f32>(0.0, -0.36, 0.09), vec3<f32>(0.03, -0.80, 0.11), 0.068));
    d = soft(d, limb(p, vec3<f32>(0.03, -0.80, 0.11), vec3<f32>(-0.03, -1.2, 0.11), 0.045));
    return d;
}
@fragment fn fs_body(in: V) -> @location(0) vec4<f32> {
    let way = normalize(g.ahead.xyz + g.right.xyz * in.uv.x + g.up.xyz * in.uv.y);
    var t = max(length(g.eye.xyz) - 1.6, 0.05);
    let end = length(g.eye.xyz) + 1.6;
    for (var i = 0; i < 90 && t < end; i = i + 1) {
        let d = body(g.eye.xyz + way * t);
        if (d < 0.0015) {
            let p = g.eye.xyz + way * t;
            let e = vec2<f32>(0.002, 0.0);
            let n = normalize(vec3<f32>(body(p + e.xyy) - body(p - e.xyy), body(p + e.yxy) - body(p - e.yxy), body(p + e.yyx) - body(p - e.yyx)));
            let edge = pow(1.0 - max(dot(n, -way), 0.0), 2.2);
            return vec4<f32>(vec3<f32>(0.35, 0.30, 0.85) * (0.06 + 0.9 * edge) + vec3<f32>(0.10, 0.09, 0.16) * max(dot(n, g.key_way.xyz), 0.0) * g.key.rgb * 0.3, 0.35 + 0.4 * edge);
        }
        t = t + d * 0.9;
    }
    discard;
}
";

/// One picture: where it is, where the eye stands and looks, how its flight went (pace and seconds, one after the other), and how long ago the
/// wave set out, seconds.
struct Shot {
    name: &'static str,
    /// 0 black space, 1 a planet, 2 a room, 3 the side of a ship; below 0 black space for eyes that have opened wide.
    place: f32,
    eye: Vec3,
    at: Vec3,
    went: &'static [(f32, f32)],
    wave_s: Option<f32>,
}

const SIZE: (u32, u32) = (960, 540);

/// Waking: from the sleeper's chest, 5 m a second at first and slower as it goes.
fn wave_at(t: f32) -> Wave {
    Wave { from: Vec3::new(0.0, -0.5, 0.0), edge_m: 5.0 * t / (1.0 + 0.25 * t), ahead_m: 0.3, behind_m: 2.2, strong: 1.0, ripples: 2, light: Vec3::new(1.0, 0.72, 0.45) * 2.6 * (t / 0.9).min(1.0) }
}

/// A ghost and its smoke as they are now.
struct Now {
    body: Trail,
    wisps: Trail,
    pace: f32,
    /// How long ago the wave set out.
    wave_s: Option<f32>,
    /// It is back in its body.
    home: bool,
    own_eyes: bool,
}

impl Now {
    fn new() -> Self {
        Self { body: Trail::default(), wisps: Trail::of_wisps(), pace: 0.0, wave_s: None, home: false, own_eyes: false }
    }

    fn step(&mut self, look: &SmokeLook, to: f32, dt: f32) {
        let wave = self.wave_s.map(wave_at);
        self.pace += (to - self.pace) * (dt / 0.18).min(1.0);
        let (flight, mut skin) = flight(self.pace);
        if look.shape == Shape::Star {
            skin = smoke_form::ball_skin(&flight, look.cloud);
        } else if look.shape == Shape::Inside {
            skin = smoke_form::cave_skin(look.cloud);
        } else if self.own_eyes {
            skin.iter_mut().for_each(|s| s.gives = from_own_eyes(s.at - EYES, f32::from(u8::from(s.at.x > EYES.x + 0.1 && s.at.z.abs() > 0.12))));
        }
        self.body.step(dt, look, &flight, &skin, wave.as_ref(), wave.is_none());
        self.wisps.step(dt, &look.of_wisps(), &flight, &skin, wave.as_ref(), wave.is_none());
        if let Some(t) = &mut self.wave_s {
            *t += dt;
        }
    }
}

fn picture(gpu: &Gpu, pass: &mut SmokePass, look: &SmokeLook, shot: &Shot) {
    let mut now = Now { own_eyes: shot.eye == EYES, ..Now::new() };
    for &(to, s) in shot.went {
        for _ in 0..(s * 60.0) as usize {
            now.step(look, to, 1.0 / 60.0);
        }
    }
    if let Some(end) = shot.wave_s {
        now.wave_s = Some(0.0);
        for _ in 0..(end * 60.0) as usize {
            now.step(look, 0.0, 1.0 / 60.0);
        }
    }
    paint(gpu, pass, look, &now, shot.place, shot.eye, shot.at, SIZE, &format!("star_smoke_{}", shot.name));
}

/// The Sun for eyes that have opened wide for the dark round them: 25 times what it is by day (on the fifth film a fifth was still too much).
const WIDE_OPEN: f32 = 100.0;

/// THE SUN DOES NOT BURN THE SMOKE OUT: for eyes open wide in black space it is a little brighter than by day and no more, in the same
/// colors; by day and in a dim room nothing is held back.
#[test]
fn the_smoke_does_not_burn_out_for_wide_open_eyes() {
    let look = SmokeLook::default();
    let at = |place: f32| seen_from(place, Vec3::new(0.6, 0.2, 4.0), Vec3::ZERO, SIZE);
    let held = |s: Seen| s.held(Vec3::ZERO, look.most_light);
    for place in [0.0, 1.0, 2.0, 3.0] {
        assert_eq!(held(at(place)), at(place), "place {place} is as it was");
    }
    let (day, wide) = (at(0.0), held(at(-1.0)));
    let times = wide.key / day.key;
    assert!((1.0..1.3).contains(&times.x), "the Sun on it is {} times as bright as by day", times.x);
    assert!((times - Vec3::splat(times.x)).length() < 1e-4, "in the same color: {times}");
    // And it never gets darker when there is more light,
    // nor burns out for the widest eyes: these go to 30,000 times a sunny day.
    let keys: Vec<f32> = (0..18).map(|k| held(Seen { key: Vec3::splat(2f32.powi(k)), ..day }).key.x).collect();
    assert!(keys.windows(2).all(|w| w[1] >= w[0]) && keys[17] < 1.3 * look.most_light, "{keys:?}");
}

/// What the smoke is told of an eye there, with the light of so numbered a place (`Shot::place`).
fn seen_from(place: f32, eye: Vec3, at: Vec3, size: (u32, u32)) -> Seen {
    let near = 0.05;
    let ahead = (at - eye).normalize();
    let right = ahead.cross(Vec3::Y).normalize();
    let up = right.cross(ahead);
    let high = (52f32.to_radians() * 0.5).tan();
    let proj = glam::camera::rh::proj::directx::perspective_infinite_reverse(52f32.to_radians(), size.0 as f32 / size.1 as f32, near);
    let room = place == 2.0;
    Seen {
        view_proj: proj * glam::camera::rh::view::look_at_mat4(eye, at, Vec3::Y),
        eye,
        ahead,
        right: right * high * size.0 as f32 / size.1 as f32,
        up: up * high,
        near_m: near,
        size,
        key_way: [Vec3::new(0.35, 0.75, -0.55), Vec3::new(-0.45, 0.85, 0.15), Vec3::Y, Vec3::new(0.3, 0.75, 0.6)][place as usize].normalize(),
        key: if room { Vec3::ZERO } else { Vec3::new(1.0, 0.96, 0.9) * if place < 0.0 { WIDE_OPEN } else { 4.0 } },
        lamp_at: Vec3::new(-1.7, 0.95, -1.5),
        lamp: if room { Vec3::new(1.0, 0.72, 0.46) * 5.0 } else { Vec3::ZERO },
        around: if room { Vec3::new(0.30, 0.25, 0.22) * 0.8 } else if place > 0.5 { Vec3::new(0.10, 0.16, 0.30) * 1.5 } else { Vec3::splat(0.004) },
    }
}

/// WHAT STANDS BEFORE THE SMOKE KEEPS ITS EDGE: the rays are at half the picture's size, and a post a metre from the eye is neither darkened
/// along its side nor has it a bright seam beside it. Its edge is on an odd pixel, inside one ray's square.
/// Seen red (run 52051606987) by a real fault: the half picture kept the smoke's light and not what it hides, so that it only glowed. "there is
/// smoke there: 1 of the light is left"; and its edge (run 52053292083) with every ray counted alike, whatever stands before it: "a seam beside
/// the post, 0 pixels off: 0.49908447 and not 0.0022265434"
#[test]
fn a_post_before_the_smoke_keeps_its_edge() {
    let Some(gpu) = open(Ask::new("a post before the smoke")) else { return println!("no graphics card that may be used: not run") };
    let (device, queue) = (&gpu.device, &gpu.queue);
    let mut pass = SmokePass::new(device, queue, scene_format());
    // In the dark, so that it only takes away: what is left is the picture behind it.
    let look = SmokeLook { stars: 0, edge_light: 0.0, behind_light: 0.0, ..SmokeLook::default() };
    let mut now = Now::new();
    for _ in 0..240 {
        now.step(&look, 1.0, 1.0 / 60.0);
    }
    const W: (u32, u32) = (257, 145);
    const EDGE: u32 = 129;
    let seen = Seen { key: Vec3::ZERO, around: Vec3::ZERO, ..seen_from(1.0, Vec3::new(-2.2, 0.5, 5.6), Vec3::new(-2.0, -0.1, 0.0), W) };
    let texture = |format, usage| {
        let size = wgpu::Extent3d { width: W.0, height: W.1, depth_or_array_layers: 1 };
        device.create_texture(&wgpu::TextureDescriptor { label: None, size, mip_level_count: 1, sample_count: 1, dimension: wgpu::TextureDimension::D2, format, usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT, view_formats: &[] })
    };
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor {
        label: Some("a post"),
        source: wgpu::ShaderSource::Wgsl("@vertex fn vs(@builtin(vertex_index) i: u32) -> @builtin(position) vec4<f32> { return vec4<f32>(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.05, 1.0); }".into()),
    });
    let post = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
        label: Some("a post"),
        layout: None,
        vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
        fragment: None,
        primitive: Default::default(),
        depth_stencil: Some(wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Always), stencil: Default::default(), bias: Default::default() }),
        multisample: Default::default(),
        multiview_mask: None,
        cache: None,
    });
    pass.rooms(device, 1);
    // How much is left of a white picture behind the smoke, along its middle row.
    let drawn = |stands: bool| -> Vec<f32> {
        let (color, depth) = (texture(scene_format(), wgpu::TextureUsages::COPY_SRC), texture(wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::TEXTURE_BINDING));
        let (color_view, depth_view) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
        let mut enc = device.create_command_encoder(&Default::default());
        {
            let mut stage = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment { view: &depth_view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
                ..Default::default()
            });
            if stands {
                stage.set_pipeline(&post);
                stage.set_scissor_rect(0, 0, EDGE, W.1);
                stage.draw(0..3, 0..1);
            }
        }
        enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &color_view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::WHITE), store: wgpu::StoreOp::Store } })],
            ..Default::default()
        });
        let smoke = Smoke { trail: now.body.clone(), look: look.clone(), flight: flight(now.pace).0, wave: None, at: Vec3::ZERO, turn: Quat::IDENTITY, size: 1.0, away: 0.0 };
        pass.one(device, queue, &mut enc, &color_view, &depth_view, &smoke, &seen, 0, (None, None));
        let row = (W.0 * 8).next_multiple_of(256);
        let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * W.1), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
        enc.copy_texture_to_buffer(color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, color.size());
        queue.submit([enc.finish()]);
        let bytes = read(&gpu, &back);
        let at = |x: u32, y: u32| { let i = (y * row + x * 8) as usize; half(u16::from_le_bytes([bytes[i + 2], bytes[i + 3]])) };
        // The mean of a few rows: the rays' own grain is not asked for.
        (0..W.0).map(|x| (62..82).map(|y| at(x, y)).sum::<f32>() / 20.0).collect()
    };
    let (open, with) = (drawn(false), drawn(true));
    let near = EDGE as usize;
    println!("left of the light, open {:?}, with the post {:?}", &open[near - 4..near + 6], &with[near - 4..near + 6]);
    assert!(open[near] < 0.8, "there is smoke there: {} of the light is left", open[near]);
    assert!(with[..near].iter().all(|v| (v - 1.0).abs() < 0.02), "the smoke darkens the post's edge: {:?}", &with[near - 4..near]);
    for x in near..near + 6 {
        assert!((with[x] - open[x]).abs() < 0.06, "a seam beside the post, {} pixels off: {} and not {}", x - near, with[x], open[x]);
    }
}

#[allow(clippy::too_many_arguments)]
fn paint(gpu: &Gpu, pass: &mut SmokePass, look: &SmokeLook, now: &Now, place: f32, eye: Vec3, at: Vec3, size: (u32, u32), name: &str) {
    let (device, queue) = (&gpu.device, &gpu.queue);
    let (pace, wave) = (now.pace, now.wave_s.map(wave_at));
    let seen = seen_from(place, eye, at, size);
    let near = seen.near_m;
    let texture = |label, format, usage| {
        device.create_texture(&wgpu::TextureDescriptor {
            label: Some(label),
            size: wgpu::Extent3d { width: size.0, height: size.1, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: usage | wgpu::TextureUsages::RENDER_ATTACHMENT,
            view_formats: &[],
        })
    };
    let color = texture("Stage", scene_format(), wgpu::TextureUsages::COPY_SRC);
    let depth = texture("Stage depth", wgpu::TextureFormat::Depth32Float, wgpu::TextureUsages::TEXTURE_BINDING);
    let (color_view, depth_view) = (color.create_view(&Default::default()), depth.create_view(&Default::default()));
    let w = wave.unwrap_or(Wave { from: Vec3::ZERO, edge_m: 0.0, ahead_m: 1.0, behind_m: 1.0, strong: 0.0, ripples: 0, light: Vec3::ZERO });
    let numbers: Vec<[f32; 4]> = vec![
        seen.eye.extend(near).to_array(), seen.right.extend(pace).to_array(), seen.up.extend(f32::from(u8::from(eye.length() < 0.9))).to_array(), seen.ahead.extend(place).to_array(), seen.key_way.extend(0.0).to_array(), seen.key.extend(0.0).to_array(),
        seen.lamp_at.extend(0.0).to_array(), seen.lamp.extend(0.0).to_array(), seen.around.extend(0.0).to_array(), [w.behind_m, 0.0, 0.0, w.edge_m], w.light.extend(0.0).to_array(),
    ];
    let told = device.create_buffer(&wgpu::BufferDescriptor { label: Some("Stage"), size: (numbers.len() * 16) as u64, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
    queue.write_buffer(&told, 0, bytemuck::cast_slice(&numbers));
    let module = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("Stage"), source: wgpu::ShaderSource::Wgsl(STAGE.into()) });
    let pipe = |fs: &'static str, writes_depth: bool| {
        device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some(fs),
            layout: None,
            vertex: wgpu::VertexState { module: &module, entry_point: Some("vs"), compilation_options: Default::default(), buffers: &[] },
            fragment: Some(wgpu::FragmentState {
                module: &module,
                entry_point: Some(fs),
                compilation_options: Default::default(),
                targets: &[Some(wgpu::ColorTargetState { format: scene_format(), blend: Some(wgpu::BlendState::PREMULTIPLIED_ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: Default::default(),
            depth_stencil: writes_depth.then(|| wgpu::DepthStencilState { format: wgpu::TextureFormat::Depth32Float, depth_write_enabled: Some(true), depth_compare: Some(wgpu::CompareFunction::Always), stencil: Default::default(), bias: Default::default() }),
            multisample: Default::default(),
            multiview_mask: None,
            cache: None,
        })
    };
    let mut enc = device.create_command_encoder(&Default::default());
    let stage = |enc: &mut wgpu::CommandEncoder, fs, behind: bool| {
        let pipe = pipe(fs, behind);
        let group = device.create_bind_group(&wgpu::BindGroupDescriptor { label: None, layout: &pipe.get_bind_group_layout(0), entries: &[wgpu::BindGroupEntry { binding: 0, resource: told.as_entire_binding() }] });
        let load = if behind { wgpu::LoadOp::Clear(wgpu::Color::BLACK) } else { wgpu::LoadOp::Load };
        let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
            color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &color_view, depth_slice: None, resolve_target: None, ops: wgpu::Operations { load, store: wgpu::StoreOp::Store } })],
            depth_stencil_attachment: behind.then(|| wgpu::RenderPassDepthStencilAttachment { view: &depth_view, depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(0.0), store: wgpu::StoreOp::Store }), stencil_ops: None }),
            ..Default::default()
        });
        pass.set_pipeline(&pipe);
        pass.set_bind_group(0, &group, &[]);
        pass.draw(0..3, 0..1);
    };
    stage(&mut enc, "fs", true);
    let (flight, fine) = (flight(pace).0, look.of_wisps());
    pass.rooms(device, 2);
    for (k, (trail, look)) in [(&now.body, look), (&now.wisps, &fine)].into_iter().enumerate() {
        let smoke = Smoke { trail: trail.clone(), look: look.clone(), flight, wave, at: Vec3::ZERO, turn: Quat::IDENTITY, size: 1.0, away: 0.0 };
        pass.one(device, queue, &mut enc, &color_view, &depth_view, &smoke, &seen, k, (None, None));
    }
    if now.wave_s.is_none() && !now.home {
        stage(&mut enc, "fs_body", false);
    }
    let row = size.0 * 8;
    let back = device.create_buffer(&wgpu::BufferDescriptor { label: None, size: u64::from(row * size.1), usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::COPY_SRC, mapped_at_creation: false });
    enc.copy_texture_to_buffer(color.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &back, layout: wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: None } }, color.size());
    queue.submit([enc.finish()]);
    let bytes: Vec<u8> = read(gpu, &back).chunks_exact(8).flat_map(|d| {
        let c = |k: usize| humanity_terrain::planet_albedo::linear_to_srgb_byte(tone_curve(half(u16::from_le_bytes([d[k * 2], d[k * 2 + 1]]))));
        [c(0), c(1), c(2), 255]
    }).collect();
    let path = format!("tests/snapshots/{name}.png");
    image::RgbaImage::from_raw(size.0, size.1, bytes).expect("a picture").save(&path).expect("it is written");
}

/// THE FILM, a picture every twenty-fourth of a second: past the planet, slower, standing; then in the room, half a second of quiet, and
/// the wave.
#[test]
#[ignore = "draws pictures: just snapshot star_smoke_film"]
fn snapshot_star_smoke_film() {
    let Some(gpu) = open(Ask::new("star smoke film")) else { return };
    let mut pass = SmokePass::new(&gpu.device, &gpu.queue, scene_format());
    let look = SmokeLook::default();
    let size = (768, 432);
    const DT: f32 = 1.0 / 24.0;
    let mut now = Now::new();
    let mut n = 0;
    for _ in 0..96 {
        now.step(&look, 1.0, DT);
    }
    for i in 0..204 {
        let t = i as f32 * DT;
        now.step(&look, if t < 3.2 { 1.0 } else { 0.0 }, DT);
        let k = (t / 8.5).min(1.0);
        let k = k * k * (3.0 - 2.0 * k);
        let eye = Vec3::new(-3.4, 1.0, 5.4).lerp(Vec3::new(1.3, 0.25, 4.0), k);
        paint(&gpu, &mut pass, &look, &now, 1.0, eye, Vec3::new(-1.7, 0.0, 0.0).lerp(Vec3::new(0.0, -0.35, 0.0), k), size, &format!("star_smoke_film_{n:03}"));
        n += 1;
    }
    now.home = true;
    for i in 0..108 {
        if i == 36 {
            now.wave_s = Some(0.0);
        }
        now.step(&look, 0.0, DT);
        paint(&gpu, &mut pass, &look, &now, 2.0, Vec3::new(2.3, 0.35, 3.4), Vec3::new(0.0, -0.4, 0.0), size, &format!("star_smoke_film_{n:03}"));
        n += 1;
    }
}

/// The smoke of a shipped effect.
fn shipped(effect: &str) -> SmokeLook {
    let path = format!("{}/data/effects/{effect}.ron", env!("HUMANITY_REPO_ROOT"));
    let effect = crate::renderer::effect_player::Effect::from_text(&std::fs::read_to_string(&path).expect(&path)).expect(&path);
    effect.layers(false).iter().find_map(|l| if let crate::renderer::effect_player::Layer::Smoke(s) = l { Some(s.clone()) } else { None }).expect("it has a smoke")
}

/// THE STEADY STARS KEEP THEIR PLACES just outside the smoke's shape, each its own.
#[test]
fn steady_stars_stand_round_the_shape() {
    for name in ["own_shape", "star_cloud", "inside_cloud"] {
        let look = shipped(name);
        let mut now = Now::new();
        let stand = |now: &Now| now.body.form.spots(&look)[smoke_form::STREAMS * smoke_form::NODES * 2..][..look.steady.len() * 2].iter().step_by(2).map(|s| Vec4::from(*s).truncate()).collect::<Vec<_>>();
        (0..60).for_each(|_| now.step(&look, 0.0, 1.0 / 60.0));
        let were = stand(&now);
        (0..120).for_each(|_| now.step(&look, 0.0, 1.0 / 60.0));
        let are = stand(&now);
        assert_eq!(are.len(), 10, "{name}");
        for (k, at) in are.iter().enumerate() {
            assert!(at.distance(were[k]) < 0.03, "{name}: {} went from {} to {at}", look.steady[k].id, were[k]);
            assert!(are[..k].iter().all(|b| b.distance(*at) > 0.08), "{name}: {} stands on another", look.steady[k].id);
        }
    }
}

/// A smoke with a shape: a body that is all smoke, and the ball round a star, standing, flying and from their own eyes.
#[test]
#[ignore = "draws pictures: just snapshot shaped_smoke"]
fn snapshot_shaped_smoke() {
    let Some(gpu) = open(Ask::new("shaped smoke")) else { return };
    let mut pass = SmokePass::new(&gpu.device, &gpu.queue, scene_format());
    let [own, ball, inside] = ["own_shape", "star_cloud", "inside_cloud"].map(shipped);
    let front = Vec3::new(1.45, 0.05, 1.0);
    let side = Vec3::new(-0.6, 0.3, 3.2);
    for (name, look, place, eye, at, pace) in [
        ("body_stands_dark", &own, 0.0, front, Vec3::new(0.0, -0.35, 0.0), 0.0),
        ("body_stands_room", &own, 2.0, front, Vec3::new(0.0, -0.35, 0.0), 0.0),
        ("body_flies", &own, 1.0, side, Vec3::new(-0.6, 0.0, 0.0), 1.0),
        ("body_own_eyes", &own, 1.0, EYES, Vec3::new(3.0, 0.1, -0.25), 1.0),
        ("star_stands_dark", &ball, 0.0, front, Vec3::new(0.0, -0.34, 0.0), 0.0),
        ("star_stands_room", &ball, 2.0, front, Vec3::new(0.0, -0.34, 0.0), 0.0),
        ("star_flies", &ball, 1.0, side, Vec3::new(-0.6, -0.2, 0.0), 1.0),
        ("inside_door", &inside, 0.0, Vec3::ZERO, Vec3::X, 0.0),
        ("inside_stars", &inside, 0.0, Vec3::ZERO, Vec3::new(1.0, 0.05, -0.8), 0.0),
    ] {
        let mut now = Now { own_eyes: eye == EYES, home: true, ..Now::new() };
        (0..300).for_each(|_| now.step(look, pace, 1.0 / 60.0));
        paint(&gpu, &mut pass, look, &now, place, eye, at, SIZE, &format!("shaped_smoke_{name}"));
    }
}

/// THE CELLS KNOW THE BODY: on its skin they say half, in its chest less, and a hand's breadth away from it more; and every stream runs over the
/// skin from point to near point.
#[test]
fn a_shape_knows_its_inside() {
    let look = SmokeLook { shape: Shape::Body, ..Default::default() };
    let (flight, skin) = flight(0.0);
    let mut trail = Trail::default();
    trail.step(0.1, &look, &flight, &skin, None, true);
    let (corner, side, cells) = trail.form.cells();
    let n = smoke_form::CELLS;
    let at = |p: Vec3| {
        let c = ((p - corner) / side * n as f32).floor();
        cells[(c.z as usize * n + c.y as usize) * n + c.x as usize]
    };
    assert!(at(Vec3::new(0.0, -0.1, 0.0)) < 90, "the chest: {}", at(Vec3::new(0.0, -0.1, 0.0)));
    assert!(at(Vec3::new(0.24, 0.0, 0.0)) > 170, "before the chest: {}", at(Vec3::new(0.24, 0.0, 0.0)));
    let near = skin.iter().filter(|s| (90..=165).contains(&at(s.at))).count();
    assert!(near * 10 > skin.len() * 9, "only {near} of {} points lie on the skin", skin.len());
    let spots = trail.form.spots(&look);
    for s in 0..smoke_form::STREAMS {
        for k in 1..smoke_form::NODES {
            let p = |k: usize| Vec4::from(spots[(s * smoke_form::NODES + k) * 2]).truncate();
            assert!(p(k).distance(p(k - 1)) < 0.35, "stream {s} jumps {} m", p(k).distance(p(k - 1)));
        }
    }
}

#[test]
#[ignore = "draws pictures: just snapshot star_smoke"]
fn snapshot_star_smoke() {
    let Some(gpu) = open(Ask::new("star smoke")) else { return };
    let mut pass = SmokePass::new(&gpu.device, &gpu.queue, scene_format());
    let look = SmokeLook::default();
    const FLIES: &[(f32, f32)] = &[(1.0, 4.0)];
    const SLOWS: &[(f32, f32)] = &[(1.0, 4.0), (0.0, 0.55)];
    const STANDS: &[(f32, f32)] = &[(1.0, 2.0), (0.0, 6.0)];
    let side = Vec3::new(-2.2, 0.5, 5.6);
    let bed = Vec3::new(2.3, 0.35, 3.4);
    let shots = [
        Shot { name: "side_space", place: 0.0, eye: side, at: Vec3::new(-2.0, -0.1, 0.0), went: FLIES, wave_s: None },
        Shot { name: "side_planet", place: 1.0, eye: side, at: Vec3::new(-2.0, -0.1, 0.0), went: FLIES, wave_s: None },
        Shot { name: "behind_planet", place: 1.0, eye: Vec3::new(-6.0, 1.3, 2.4), at: Vec3::new(0.0, 0.0, -0.3), went: FLIES, wave_s: None },
        Shot { name: "slowing_planet", place: 1.0, eye: Vec3::new(-0.8, 0.4, 4.6), at: Vec3::new(-0.5, -0.2, 0.0), went: SLOWS, wave_s: None },
        Shot { name: "own_eyes", place: 1.0, eye: EYES, at: Vec3::new(3.0, 0.10, -0.25), went: FLIES, wave_s: None },
        Shot { name: "close_ship", place: 3.0, eye: Vec3::new(-1.6, 0.35, 2.4), at: Vec3::new(-0.9, 0.0, 0.0), went: FLIES, wave_s: None },
        Shot { name: "side_ship", place: 3.0, eye: side, at: Vec3::new(-2.0, -0.1, 0.0), went: FLIES, wave_s: None },
        Shot { name: "front_planet", place: 1.0, eye: Vec3::new(2.6, 0.5, 1.7), at: Vec3::new(-0.2, 0.0, 0.0), went: FLIES, wave_s: None },
        Shot { name: "stands_close", place: 0.0, eye: Vec3::new(0.9, 0.35, 2.3), at: Vec3::new(0.0, -0.3, 0.0), went: STANDS, wave_s: None },
        Shot { name: "stands_space", place: 0.0, eye: Vec3::new(0.6, 0.2, 4.0), at: Vec3::new(0.0, -0.4, 0.0), went: STANDS, wave_s: None },
        Shot { name: "stands_room", place: 2.0, eye: Vec3::new(1.2, 0.3, 3.8), at: Vec3::new(0.0, -0.4, 0.0), went: STANDS, wave_s: None },
        Shot { name: "wave_1", place: 2.0, eye: bed, at: Vec3::new(0.0, -0.4, 0.0), went: STANDS, wave_s: Some(0.02) },
        Shot { name: "wave_2", place: 2.0, eye: bed, at: Vec3::new(0.0, -0.4, 0.0), went: STANDS, wave_s: Some(0.12) },
        Shot { name: "wave_3", place: 2.0, eye: bed, at: Vec3::new(0.0, -0.4, 0.0), went: STANDS, wave_s: Some(0.3) },
        Shot { name: "wave_4", place: 2.0, eye: bed, at: Vec3::new(0.0, -0.4, 0.0), went: STANDS, wave_s: Some(0.65) },
    ];
    for shot in &shots {
        picture(&gpu, &mut pass, &look, shot);
    }
    // Black space for eyes that have opened wide, and the same with nothing held back, as it was until 2027-01-01.
    let unheld = SmokeLook { most_light: 1000.0, ..look.clone() };
    let (flies, stands) = ((side, Vec3::new(-2.0, -0.1, 0.0), FLIES), (Vec3::new(0.6, 0.2, 4.0), Vec3::new(0.0, -0.4, 0.0), STANDS));
    for (name, look, (eye, at, went)) in [("side_wide_eyes", &look, flies), ("side_wide_eyes_unheld", &unheld, flies), ("stands_wide_eyes", &look, stands), ("stands_wide_eyes_unheld", &unheld, stands)] {
        picture(&gpu, &mut pass, look, &Shot { name, place: -1.0, eye, at, went, wave_s: None });
    }
}
