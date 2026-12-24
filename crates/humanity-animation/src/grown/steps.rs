//! THE STEPS OF A GROWN BODY (alien invasions rung 6b, step 3, 2026-12-23; docs/design/alien-invasions.md, section 10).
//!
//! One rule for any number of legs, from measurements of animals (docs/reference/research/2026-12-23-creature-bodies, "Steps"):
//! a foot is in the air for the same time at every speed, and down for as long as it takes the body to pass over the ground one
//! step covers. So a slow one has most of its feet down and a fast one few. Left and right take turns, and each leg follows
//! the one behind it, so steps run along it from the back to the front.
//!
//! A four-legged one that runs fast enough gallops: its hind feet land one shortly after the other, then its forefeet, its back
//! bends and stretches with them, and for a moment none is on the ground.
//!
//! Each foot is put down where its leg will be half way through its time on the ground, and stays on that place of the world
//! until its turn comes: the body passes over it. One that is left too far behind, by a turn or a push, steps early. The
//! body is drawn as low as the feet that are down ask, and the legs reach from it to them.
//!
//! What the legs hang on moves too: the back bends into a turn and sways with the steps, the head looks where it is going and keeps
//! level, the tail comes after, and it leans into a turn and noses up as it sets off.
//!
//! Dead, its feet let go and it comes down as fast as a thing falls: a tall one over onto its side, a low and wide one onto its
//! belly.
//!
//! No clip of a movement is played and none is copied: everything follows from the creature's own legs and weight.

use glam::{Mat4, Quat, Vec3};

use super::{knee, Grown, Leg};
use crate::feet::Ground;

/// How a species steps, from its sheet.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Gait {
    /// The ground it covers while a foot is down, metres.
    pub cover_m: f32,
    /// How long a foot is in the air, seconds.
    pub swing_s: f32,
}

/// The share of a leg's length it stretches to and no further.
const STRETCH: f32 = 0.985;
/// How far through its swing a foot has chosen where it comes down.
const CHOSEN: f32 = 0.6;
/// Standing or shuffling, a foot this far from its place steps back to it, in shares of a step.
const SHUFFLE: f32 = 0.16;
/// How low its feet may draw the body, in shares of its hips' height: one that asks for more steps on.
const LOWEST: f32 = 0.18;
/// It gallops from this many times the square root of g times its hips' height on (Heglund and Taylor's 1.67 x M^0.216 m/s
/// within a twelfth, for 12 to 300 kg), and how long it takes to change over, seconds.
const GALLOPS: f32 = 1.7;
const CHANGES_S: f32 = 0.7;
/// When each foot of a gallop lands, in shares of a step: hind and fore, left and right. As Maes and Abourachid 2013 tell a
/// transverse gallop from others: the second foot of a pair less than half a step after the first, and more than half a step from
/// the first forefoot to the first hind foot. How much is by eye.
const LANDS: [[f32; 2]; 2] = [[0.0, 0.2], [0.35, 0.55]];
/// When its feet are gathered under it and none is down, in shares of a step; and when its hind legs have pushed it up.
const GATHERED: f32 = 0.92;
const PUSHED: f32 = 0.2;
/// How far its back bends and stretches in a gallop, how far it rocks, both radians, and how far it rises and falls in a gallop
/// and in a trot, in shares of its hips' height.
const ARCHES: f32 = 0.3;
const ROCKS: f32 = 0.07;
const BOUNDS: f32 = 0.05;
const BOBS: f32 = 0.03;
/// How long a dead one's feet take to let go of the ground, seconds.
const LET_GO_S: f32 = 0.25;
/// It comes down this much slower than a stone would: its legs give way, they do not vanish.
const GIVES: f32 = 1.35;
/// How long what was running goes on when it dies, seconds, and how far at the most, metres.
const SKID: (f32, f32) = (0.12, 0.3);

#[derive(Debug, Clone, Copy)]
struct Air {
    /// How far through its swing, 0 to 1.
    t: f32,
    from: Vec3,
    yaw: f32,
    to: Vec3,
    chosen: bool,
}

#[derive(Debug, Clone, Copy)]
struct Foot {
    /// Where it stands, or where it was last, in the world, and which way it points.
    at: Vec3,
    yaw: f32,
    /// It has been down since its last turn to step.
    ready: bool,
    air: Option<Air>,
    /// Its toes hang by this angle while it is lifted.
    droop: f32,
}

/// One creature's feet, and how its body is carried over them.
#[derive(Debug, Clone, Default)]
pub struct Walk {
    feet: Vec<Foot>,
    /// How many pairs of legs are behind each foot's.
    behind: Vec<f32>,
    pairs: f32,
    /// How far through a step the last left leg is, 0 to 1.
    phase: f32,
    last: Vec3,
    velocity: Vec3,
    /// Which way it is drawn facing, how fast that turns, and how far it noses down along the ground it is on.
    yaw: f32,
    turn: f32,
    pitch: f32,
    /// The height it is drawn at, before it sinks to reach its feet, and how far it does.
    height: f32,
    sink: f32,
    /// 0 alive, 1 when its feet have let go; how long it has been dead; how fast it went then; and which side it lies on.
    limp: f32,
    dead_s: f32,
    skid: Vec3,
    side: f32,
    /// 0 when it walks or trots, 1 when it gallops; and with that, how far its back is arched, how far it rocks nose down, and how
    /// far it is above where it stands.
    gallop: f32,
    arch: f32,
    rock: f32,
    bob: f32,
    /// How far its whole back bends into a turn, how far each bone of its tail is behind, and how hard it speeds up.
    bend: f32,
    tail: Vec<f32>,
    surge: f32,
    breath: f32,
    /// Where each bone that is not a leg's is and how it is turned, in the body's frame.
    trunk: Vec<(Vec3, Quat)>,
}

fn ease(dt: f32, over_s: f32) -> f32 {
    1.0 - (-dt / over_s).exp()
}

fn flat(v: Vec3) -> Vec3 {
    Vec3::new(v.x, 0.0, v.z)
}

fn round(a: f32) -> f32 {
    (a + std::f32::consts::PI).rem_euclid(std::f32::consts::TAU) - std::f32::consts::PI
}

impl Walk {
    /// One that steps in its own time: `own` is any number of its own.
    pub fn new(own: u64) -> Walk {
        Walk { phase: super::drawn(own, "phase"), side: if super::drawn(own, "side") < 0.5 { -1.0 } else { 1.0 }, ..Walk::default() }
    }

    /// How fast it goes over the ground, metres a second.
    pub fn speed(&self) -> f32 {
        self.velocity.length()
    }

    fn turned(&self) -> Quat {
        let into_turn = (self.speed() * self.turn / 9.81).atan() * 0.6;
        let nose = self.pitch + self.rock - (self.surge * 0.025).clamp(-0.1, 0.1);
        Quat::from_rotation_y(self.yaw) * Quat::from_rotation_x(nose) * Quat::from_rotation_z(-into_turn.clamp(-0.2, 0.2) * (1.0 - self.limp))
    }

    /// Bend its back and its tail.
    fn flex(&mut self, body: &Grown, dt: f32) {
        let slack = self.limp * self.side;
        self.bend += ((self.turn * 0.35).clamp(-0.7, 0.7) + 0.45 * slack - self.bend) * ease(dt, 0.12);
        let going = (self.speed() / (0.5 * (9.81 * body.hips_m).sqrt())).min(1.0);
        let pairs = self.pairs.max(1.0);
        let lag = if pairs <= 3.0 { 0.25 } else { 1.0 / pairs };
        let (phase, sway) = (self.phase, body.sway);
        let wave = move |k: f32| sway * going * (std::f32::consts::TAU * (phase - k * lag)).sin();
        self.tail.resize(body.tail.len(), 0.0);
        for (i, t) in self.tail.iter_mut().enumerate() {
            let k = i as f32;
            let to = 0.2 * slack - 0.1 * self.turn.clamp(-4.0, 4.0) + 1.6 * wave(-0.8 * (k + 1.0));
            *t += (to - *t) * ease(dt, 0.08 + 0.05 * k);
        }
        let joints = (body.back.len().max(2) - 1) as f32;
        // Its middle bends up and down in a gallop, and its hips and its head keep the other half of that.
        let arch = |i: usize| self.arch * if i == 0 || i + 1 == body.back.len() { -0.5 } else { 1.0 / (joints - 1.0).max(1.0) };
        let mut sum = 0.0;
        self.trunk.clear();
        for j in 0..body.trunk {
            let own = if let Some(i) = body.back.iter().position(|b| *b == j) {
                let k = i as f32;
                let last = i + 1 == body.back.len();
                let by = if i == 0 { wave(0.0) - self.bend * 0.5 } else if last { self.bend * 0.6 - sum } else { self.bend / joints + wave(k) - wave(k - 1.0) };
                sum += by;
                Quat::from_rotation_y(by) * Quat::from_rotation_x(arch(i) - if last { 0.7 * self.pitch + self.rock } else { 0.0 })
            } else {
                Quat::from_rotation_y(body.tail.iter().position(|b| *b == j).map_or(0.0, |i| self.tail[i]))
            };
            let bone = match body.skeleton.parents[j] {
                Some(p) => (self.with(body, p, rest(body, j)), self.trunk[p].1 * own),
                None => (rest(body, j), own),
            };
            self.trunk.push(bone);
        }
    }

    /// Where a point of the standing body is that goes with bone `j` of its trunk, in the body's frame.
    fn with(&self, body: &Grown, j: usize, p: Vec3) -> Vec3 {
        self.trunk.get(j).map_or(p, |(at, turn)| *at + *turn * (p - rest(body, j)))
    }

    /// Where a leg's foot belongs under a body that stands as this one does now, in its frame.
    fn under(&self, body: &Grown, l: &Leg) -> Vec3 {
        flat(self.with(body, body.skeleton.parents[l.joints[0]].unwrap_or(0), l.foot))
    }

    /// Where its body is, from its own frame to the world. `lean` is what a blow does to it.
    pub fn stands(&self, body: &Grown, lean: Quat) -> Mat4 {
        let at = Vec3::new(self.last.x, self.height + self.bob - self.sink, self.last.z);
        if self.limp <= 0.0 {
            // It rocks about its hips' height, not about the ground.
            let (turn, about) = (lean * self.turned(), Quat::from_rotation_x(self.rock) * Vec3::Y * body.hips_m);
            return Mat4::from_rotation_translation(turn, at + Quat::from_rotation_y(self.yaw) * (Vec3::Y * body.hips_m - about));
        }
        let (middle, half) = ((body.barrel.0 + body.barrel.1) * 0.5, (body.barrel.1 - body.barrel.0) * 0.5);
        // How far over it goes, and how high its middle is then: on its side it lies on its shoulder and its hip.
        let hips = body.legs.iter().map(|l| -self.side * self.hangs(body, l).x).fold(0.0, f32::max) + 0.07 * body.hips_m;
        let (over, lies) = if topples(body) { (std::f32::consts::FRAC_PI_2, half.x.max(hips)) } else { (0.12, half.y * 0.95) };
        let drop = (middle.y - self.sink - lies).max(0.01);
        let down = (self.dead_s / (GIVES * (2.0 * drop / 9.81).sqrt())).min(1.0).powi(2);
        let turn = self.turned() * Quat::from_rotation_z(over * down * self.side);
        let aside = Quat::from_rotation_y(self.yaw) * Vec3::new(-self.side * down * (over.sin() * half.y), 0.0, middle.z);
        let skid = (self.skid * SKID.0 * (1.0 - (-self.dead_s / SKID.0).exp())).clamp_length_max(SKID.1);
        let to = at + aside + skid + Vec3::Y * (middle.y - drop * down);
        Mat4::from_rotation_translation(turn, to - turn * middle)
    }

    /// Put every foot where it belongs.
    fn stand(&mut self, body: &Grown, at: Vec3, yaw: f32, ground: &dyn Ground) {
        let mut rows: Vec<usize> = body.legs.iter().map(|l| l.pair).collect();
        rows.dedup();
        rows.sort_by(|a, b| {
            let z = |p: &usize| body.legs.iter().find(|l| l.pair == *p).map_or(0.0, |l| l.foot.z);
            z(a).total_cmp(&z(b))
        });
        self.behind = body.legs.iter().map(|l| rows.iter().position(|p| *p == l.pair).unwrap_or(0) as f32).collect();
        self.pairs = rows.len() as f32;
        (self.last, self.velocity, self.yaw, self.turn, self.pitch) = (at, Vec3::ZERO, yaw, 0.0, 0.0);
        (self.height, self.sink, self.limp, self.bend, self.surge) = (at.y, 0.0, 0.0, 0.0, 0.0);
        self.flex(body, 0.0);
        self.feet = body.legs.iter().map(|l| Foot { at: on(ground, at + Quat::from_rotation_y(yaw) * l.foot, at.y), yaw, ready: true, air: None, droop: 0.0 }).collect();
    }

    /// On by `dt`: the creature is `at` this place of the world (its feet's height) and faces `yaw`. `dead_s`: how long it
    /// has been dead.
    pub fn step(&mut self, body: &Grown, gait: &Gait, at: Vec3, yaw: f32, dt: f32, dead_s: Option<f32>, ground: &dyn Ground) {
        let hips = body.hips_m;
        // New, another body, or somewhere else at once.
        if self.feet.len() != body.legs.len() || at.distance(self.last) > 3.0 * hips.max(1.0) {
            self.stand(body, at, yaw, ground);
        }
        if dt <= 0.0 {
            return;
        }
        if let Some(s) = dead_s {
            if self.limp <= 0.0 {
                (self.skid, self.velocity) = (self.velocity, Vec3::ZERO);
            }
            let less = 1.0 - ease(dt.min(0.1), 0.1);
            (self.turn, self.surge, self.bob) = (self.turn * less, self.surge * less, self.bob * less);
            (self.arch, self.rock) = (self.arch * less, self.rock * less);
            (self.dead_s, self.limp) = (s, (s / LET_GO_S).clamp(0.01, 1.0));
            self.flex(body, dt.min(0.1));
            return;
        }
        self.limp = 0.0;
        let going = flat(at - self.last) / dt;
        let dt = dt.min(0.1);
        let was = self.speed();
        self.velocity = self.velocity.lerp(going, ease(dt, 0.06));
        self.surge += ((self.speed() - was) / dt - self.surge) * ease(dt, 0.15);
        let turned = round(yaw - self.yaw) * ease(dt, 0.1);
        self.yaw = round(self.yaw + turned);
        self.turn += (turned / dt - self.turn) * ease(dt, 0.06);
        self.height += (at.y - self.height) * ease(dt, 0.08);
        self.last = at;

        let v = self.speed();
        self.breath = (self.breath + dt * (0.25 + 0.5 * (v / 3.0).min(1.0))).fract();
        // Short steps when it only shuffles, whole ones from a slow walk on.
        let cover = gait.cover_m * (0.55 + 0.45 * (v / (0.4 * (9.81 * hips).sqrt())).min(1.0));
        let down = cover / (cover + v * gait.swing_s);
        self.phase = (self.phase + dt * v * down / cover).fract();
        let lag = if self.pairs <= 3.0 { (1.0 - down).min(0.5) } else { 1.0 / self.pairs };
        // It goes on galloping a little below the speed where it began to.
        let quick = GALLOPS * (9.81 * hips).sqrt();
        let from = if self.gallop > 0.5 { 0.93 * quick } else { 1.03 * quick };
        let to = if self.pairs == 2.0 && v > from { 1.0 } else { 0.0 };
        self.gallop += (to - self.gallop).clamp(-dt / CHANGES_S, dt / CHANGES_S);
        let gallop = self.gallop * self.gallop * (3.0 - 2.0 * self.gallop);
        let wave = |at: f32| (std::f32::consts::TAU * (self.phase - at)).cos();
        (self.arch, self.rock) = (gallop * ARCHES * wave(GATHERED), -gallop * ROCKS * wave(PUSHED));
        let trots = BOBS * (v / quick).min(1.0) * (2.0 * wave(down * 0.5).powi(2) - 1.0);
        self.bob = if self.pairs == 2.0 { hips * (gallop * BOUNDS * wave(GATHERED) - (1.0 - gallop) * trots) } else { 0.0 };
        self.flex(body, dt);
        let slow = v * gait.swing_s < 0.06 * gait.cover_m;
        let facing = Quat::from_rotation_y(self.yaw);
        let mut lifted = self.feet.iter().filter(|f| f.air.is_some()).count();
        let hangs = Mat4::from_translation(Vec3::Y * self.sink) * self.stands(body, Quat::IDENTITY);

        for (i, l) in body.legs.iter().enumerate() {
            let right = l.side < 0.0;
            let mut lands = if right { 0.5 } else { 0.0 } + lag * self.behind[i];
            if gallop > 0.0 {
                // At this speed a trot's fore and hind feet are half a step apart.
                lands += (LANDS[self.behind[i] as usize][usize::from(right)] - lands) * gallop;
            }
            let turn = (self.phase - lands).rem_euclid(1.0);
            // Both feet of a pair are never lifted because they were left behind.
            let other = body.legs.iter().zip(&self.feet).any(|(o, f)| o.pair == l.pair && o.side != l.side && f.air.is_some());
            // Where a foot belongs that comes down in `t` seconds: under its hip then, and further on by half of what the
            // body will cover while it is down, or by less.
            let (velocity, spin, height, place) = (self.velocity, self.turn, at.y, self.under(body, l));
            let belongs = |t: f32, ahead: f32| {
                let there = flat(at) + velocity * t;
                let out = Quat::from_rotation_y(spin * t) * facing * place;
                let over = velocity + Vec3::new(spin * out.z, 0.0, -spin * out.x);
                let half = if v > 1e-3 { cover / v * 0.5 } else { 0.0 };
                there + flat(out) + (over * half).clamp_length_max(cover * 0.5) * ahead + Vec3::Y * height
            };
            let pulls = self.misses(body, l, &self.feet[i], &hangs);
            let f = &mut self.feet[i];
            if f.air.is_none() {
                f.ready |= turn < down;
                let left = flat(f.at - at - facing * place).length();
                let most = if slow { SHUFFLE * gait.cover_m } else { 0.65 * cover };
                let its_turn = !slow && f.ready && turn >= down;
                let too_far = pulls || left > 0.8 * gait.cover_m;
                if its_turn || (left > most && !other && lifted * 2 < self.behind.len()) || too_far {
                    let to = on(ground, belongs(gait.swing_s, 1.0), at.y);
                    (f.air, f.ready) = (Some(Air { t: 0.0, from: f.at, yaw: f.yaw, to, chosen: false }), false);
                    lifted += 1;
                }
            }
            let Some(mut a) = self.feet[i].air else { continue };
            // One that was lifted out of its time hurries or waits a little, so that it comes down in time again: without that,
            // feet that lost their order as it broke into a gallop never found it.
            let left_s = if turn < down || slow { 0.0 } else { (1.0 - turn) * cover / (v * down) };
            let pace = if left_s > 0.0 { ((1.0 - a.t) * gait.swing_s / left_s).clamp(0.6, 1.5) } else { 1.0 };
            a.t += dt / gait.swing_s * pace;
            let left_s = (1.0 - a.t).max(0.0) * gait.swing_s;
            if !a.chosen {
                let to = belongs(left_s, 1.0);
                a.chosen = a.t >= CHOSEN;
                a.to = if a.chosen { on(ground, to, at.y) } else { Vec3::new(to.x, a.to.y, to.z) };
            }
            // Its body may stop or turn away after that. A place that its leg will not reach is given up for a nearer one.
            for ahead in [1.0, 0.5, 0.0] {
                let there = Foot { at: a.to - velocity * left_s, yaw: self.yaw, droop: 0.0, ..self.feet[i] };
                if !a.chosen || !self.misses(body, l, &there, &hangs) {
                    break;
                }
                a.to = on(ground, belongs(left_s, ahead), at.y);
            }
            let f = &mut self.feet[i];
            if a.t >= 1.0 {
                (f.at, f.yaw, f.air, f.ready, f.droop) = (a.to, self.yaw, None, turn < down, 0.0);
                lifted -= 1;
                continue;
            }
            // Off gently and down gently, highest early, the toes hanging as it leaves the ground.
            let (t, pi) = (a.t, std::f32::consts::PI);
            let along = t * t * t * (10.0 - 15.0 * t + 6.0 * t * t);
            f.at = a.from.lerp(a.to, along) + Vec3::Y * hips * (0.1 + 0.1 * (v / 4.0).min(1.0)) * (pi * t.powf(0.75)).sin();
            f.yaw = a.yaw + round(self.yaw - a.yaw) * along;
            f.droop = (pi * t.powf(0.6)).sin() * (1.0 - t);
            f.air = Some(a);
        }
        self.carry(body, hips, dt);
    }

    /// Carry the body: along the ground its feet are on, and low enough for every one that is down to be reached.
    fn carry(&mut self, body: &Grown, hips: f32, dt: f32) {
        let stood = |(l, f): (&Leg, &Foot)| (l.foot.z, f.air.map_or(f.at.y, |a| a.to.y));
        let n = self.feet.len().max(1) as f32;
        let (z, y) = body.legs.iter().zip(&self.feet).map(stood).fold((0.0, 0.0), |s, p| (s.0 + p.0 / n, s.1 + p.1 / n));
        let (up, long) = body.legs.iter().zip(&self.feet).map(stood).fold((0.0, 0.0), |s, p| (s.0 + (p.0 - z) * (p.1 - y), s.1 + (p.0 - z).powi(2)));
        let slope = if long > 1e-6 { -(up / long).atan() } else { 0.0 };
        self.pitch += (slope.clamp(-0.6, 0.6) - self.pitch) * ease(dt, 0.15);

        let sink = std::mem::take(&mut self.sink);
        let most = |walk: &Walk| {
            let stands = walk.stands(body, Quat::IDENTITY);
            // One about to come down counts more and more, so the body does not drop when it does.
            let counts = |f: &Foot| f.air.map_or(1.0, |a| (a.t * 2.0 - 1.0).max(0.0).powi(2));
            // It does not go down for one in the air that is out of reach: that one chooses again.
            let unsunk = Mat4::from_translation(Vec3::Y * walk.sink) * stands;
            let near = body.legs.iter().zip(&walk.feet).filter(|(l, f)| f.air.is_none() || !walk.misses(body, l, f, &unsunk));
            near.map(|(l, f)| walk.down_to(body, l, f, &stands) * counts(f)).fold(-hips, f32::max)
        };
        // Its shoulders slide as it comes down on a slope, so once more from there.
        self.sink = most(self).clamp(0.0, LOWEST * hips);
        let need = (self.sink + most(self)).clamp(0.0, LOWEST * hips);
        self.sink = if need > sink { need } else { sink + (need - sink) * ease(dt, 0.12) };
    }

    /// How far a body that stands so has to come down for a leg to reach its foot; below 0 it has that much to spare.
    fn down_to(&self, body: &Grown, l: &Leg, f: &Foot, stands: &Mat4) -> f32 {
        let (to, reach) = self.stretch(body, l, f, stands);
        to.y - (reach * reach - flat(to).length_squared()).max(0.0).sqrt()
    }

    /// Would its leg not reach a foot there, even if the body came down as far as it does for one?
    fn misses(&self, body: &Grown, l: &Leg, f: &Foot, stands: &Mat4) -> bool {
        let (to, reach) = self.stretch(body, l, f, stands);
        let down = to.y.clamp(0.0, LOWEST * body.hips_m);
        (to - Vec3::Y * down).length() > reach
    }

    /// From the ball of a foot to its hip on a body that stands so, and how far that leg reaches.
    fn stretch(&self, body: &Grown, l: &Leg, f: &Foot, stands: &Mat4) -> (Vec3, f32) {
        let hip = self.hip(body, l, stands.inverse().transform_point3(f.at));
        (stands.transform_point3(hip) - self.ball(body, l, f), bones(body, l).iter().sum::<f32>() * STRETCH)
    }

    /// Where a leg hangs that nothing draws forward or back, in the body's frame.
    fn hangs(&self, body: &Grown, l: &Leg) -> Vec3 {
        self.with(body, body.skeleton.parents[l.joints[0]].unwrap_or(0), rest(body, l.joints[0]))
    }

    /// Where a leg hangs when its foot is at `foot`, both in the body's frame: a shoulder blade slides over the ribs after it.
    fn hip(&self, body: &Grown, l: &Leg, foot: Vec3) -> Vec3 {
        self.hangs(body, l) + Vec3::Z * l.glide * (foot.z - l.foot.z).clamp(-body.hips_m * 0.7, body.hips_m * 0.7)
    }

    /// Where the ball of a foot is in the world.
    fn ball(&self, body: &Grown, l: &Leg, f: &Foot) -> Vec3 {
        f.at + Quat::from_rotation_y(f.yaw) * Quat::from_rotation_x(f.droop) * (rest(body, l.joints[3]) - l.foot)
    }

    /// The matrix of every bone, in the body's own frame. `stands` puts that in the world.
    pub fn pose(&self, body: &Grown, stands: &Mat4, out: &mut Vec<Mat4>) {
        out.clear();
        out.extend_from_slice(&body.skeleton.rest_model);
        let swell = 0.012 * (std::f32::consts::TAU * self.breath).sin() * (1.0 - self.limp);
        for (j, (at, turn)) in self.trunk.iter().enumerate() {
            let ribs = j != 0 && body.back.contains(&j) && Some(&j) != body.back.last();
            let size = if ribs { Vec3::new(1.0 + swell, 1.0 + swell, 1.0) } else { Vec3::ONE };
            out[j] = Mat4::from_scale_rotation_translation(size, *turn, *at);
        }
        let into = stands.inverse();
        let back = Quat::from_mat4(&into);
        for (l, f) in body.legs.iter().zip(&self.feet) {
            let toes = back * Quat::from_rotation_y(f.yaw) * Quat::from_rotation_x(f.droop);
            let (mut foot, mut toes, mut pole) = (into.transform_point3(f.at), toes, l.pole);
            if self.limp > 0.0 {
                // Dead, it lies half folded, sunk toward the floor as far as that lets it: before a body on its side, beside one
                // on its belly.
                let hip = self.hangs(body, l);
                let long = bones(body, l).iter().sum::<f32>() * 0.72;
                let out = if topples(body) { Vec3::NEG_Y * 0.6 } else { Vec3::new(l.side * 0.7, 0.0, (l.foot.z - hip.z) / long) };
                let lies = hip + (out + back * Vec3::NEG_Y * 0.35).normalize_or(Vec3::NEG_Y) * long;
                let mut lies = stands.transform_point3(lies);
                lies.y = lies.y.max(self.height + 0.08 * body.hips_m);
                foot = foot.lerp(into.transform_point3(lies), self.limp);
                toes = toes.slerp(Quat::from_rotation_x(0.6), self.limp);
                if topples(body) {
                    // No knee points into the floor: one that stood higher than its back does so from where it lies now.
                    pole = pole.lerp(Vec3::Z * pole.z + back * Vec3::Y * pole.y.abs(), self.limp);
                }
            }
            let hip = self.hip(body, l, foot);
            // No foot goes further than its leg does: on a stair as high as its hips one hangs before it is put down.
            let ball = toes * (rest(body, l.joints[3]) - l.foot);
            foot = hip + (foot + ball - hip).clamp_length_max(bones(body, l).iter().sum::<f32>() * (STRETCH + 0.002)) - ball;
            reach(body, l, pole, hip, foot, toes, out);
        }
    }

    /// Which feet are down, and where each stands in the world.
    pub fn standing(&self) -> impl Iterator<Item = Option<Vec3>> + '_ {
        self.feet.iter().map(|f| f.air.is_none().then_some(f.at))
    }
}

/// Does it go over onto its side when it falls? One whose feet stand wide apart for its height sinks onto its belly.
fn topples(body: &Grown) -> bool {
    body.hips_m > 1.5 * body.legs.iter().map(|l| l.foot.x.abs()).fold(0.0, f32::max)
}

/// The ground under a point, or a floor at `height` where nobody knows of any.
fn on(ground: &dyn Ground, at: Vec3, height: f32) -> Vec3 {
    ground.ground(at).map_or(Vec3::new(at.x, height, at.z), |g| g.point)
}

fn rest(body: &Grown, joint: usize) -> Vec3 {
    body.skeleton.rest_model[joint].w_axis.truncate()
}

/// How long a leg's three bones are, from the hip to the ball of its foot.
fn bones(body: &Grown, l: &Leg) -> [f32; 3] {
    [0, 1, 2].map(|k| rest(body, l.joints[k]).distance(rest(body, l.joints[k + 1])))
}

/// Bend a leg so that it hangs at `hip` and its foot is at `foot`, turned as `toes` are, its knee toward `pole`.
fn reach(body: &Grown, l: &Leg, pole: Vec3, hip: Vec3, foot: Vec3, toes: Quat, out: &mut [Mat4]) {
    let at = l.joints.map(|j| rest(body, j));
    let [upper, lower, heel] = bones(body, l);
    let ball = foot + toes * (at[3] - l.foot);
    let to = hip - ball;
    let arc = |a: Vec3, b: Vec3| Quat::from_rotation_arc(a.normalize_or(Vec3::Y), b.normalize_or(Vec3::Y));
    // The heel goes with the leg over the ball of the foot, and further when the rest of the leg would not reach.
    let with = Quat::IDENTITY.slerp(arc(at[0] - at[3], to), 0.9);
    let mut up = with * toes * (at[2] - at[3]);
    let far = (upper + lower) * 0.997;
    if (to - up).length() > far {
        let (straight, from) = (arc(up, to), up);
        let (mut lo, mut hi) = (0.0_f32, 1.0_f32);
        for _ in 0..12 {
            let k = (lo + hi) * 0.5;
            if (to - Quat::IDENTITY.slerp(straight, k) * from).length() > far { lo = k } else { hi = k }
        }
        up = (Quat::IDENTITY.slerp(straight, hi) * from).normalize_or(Vec3::Y) * heel;
    }
    let ankle = ball + up;
    let bend = knee(hip, ankle, upper, lower, pole);
    let bone = |a: Vec3, b: Vec3, from: Vec3, to: Vec3| Mat4::from_rotation_translation(arc(b - a, to - from), from);
    out[l.joints[0]] = bone(at[0], at[1], hip, bend);
    out[l.joints[1]] = bone(at[1], at[2], bend, ankle);
    out[l.joints[2]] = bone(at[2], at[3], ankle, ball);
    out[l.joints[3]] = Mat4::from_rotation_translation(toes, ball);
}

#[cfg(test)]
#[path = "steps_tests.rs"]
mod tests;
