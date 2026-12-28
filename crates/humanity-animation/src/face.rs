//! A FACE THAT LIVES (2026-12-25, docs/design/character-animation.md, "A face that lives"): people near you blink, look
//! about, now and then meet your eye and then smile a little. The operator: people "look very outside graphics wise compared
//! to the rest of the ship"; a face that never moves is much of why.
//!
//! A near person's own mesh (`look`) has a few joints more than their body: one for each lid, which turns about the
//! middle of its eyeball, and one for each corner of the mouth. They hang on the head, and what of the skin follows them
//! is worked out from the face as shaped (`FaceRig::new`, `FaceRig::hang`), so it holds for every face the sliders make.
//!
//! Nothing here is sent anywhere or remembered: a face is worked out from the clock and whose it is (`moves`), on each
//! person's own computer. Whom somebody's eyes meet is whoever looks at that screen.

use crate::eyes::{Ball, Lids, Opening};
use glam::{Mat4, Quat, Vec2, Vec3};
use humanity_core::skin_data::{SkinJointData, SkinnedModelData};
use serde::Deserialize;

/// The joints a face adds, after the body's: the upper lids, the lower lids, the corners of the mouth, left first.
pub const JOINTS: usize = 6;
const NAMES: [&str; JOINTS] = ["lid_upper.L", "lid_upper.R", "lid_lower.L", "lid_lower.R", "mouth_corner.L", "mouth_corner.R"];

/// How the lids share the way to meet: the lower one's part of it. And how far past each other they go, radians, so
/// that nothing shows between. (With 0.035 the shut eye of the man's body showed a sliver of the ball by the temple.)
const LOWER: f32 = 0.12;
const OVER: f32 = 0.07;
/// A shut lid lies over the ball: how much further out it stands once shut, as a share of its way from the ball's middle.
/// (Each by how far it has come of its own way: the lower lid turns so little that by the angle it hardly rose, and by the
/// man's temple it lay in the ball's own surface.)
const LIFTS: f32 = 0.04;
/// How far from its edge a lid's movement reaches, radians round the ball. (The upper one's fold stays where it is and the
/// skin comes out of it: with 0.62 the fold came down with the lid and stood as a dark hollow by the nose.)
const REACHES: (f32, f32) = (0.36, 0.5);
/// The corner of the mouth takes the skin round it along, metres on the body as made: as the sculpted smile of
/// MakeHuman's own shapes falls off.
const CORNER_M: f32 = 0.0135;
/// How much of an eye's turn up or down each lid follows.
const FOLLOWS: (f32, f32) = (0.8, 0.35);
/// Half the way between the eyes, metres.
const EYE_APART_M: f32 = 0.031;

/// `face` in data/characters/characters.ron: how much a face does of its own.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct FaceDef {
    /// From one blink to the next, seconds, on the average.
    pub blink_every_s: f32,
    /// How long a blink takes to close, stays shut and takes to open, seconds.
    pub blink_s: (f32, f32, f32),
    /// How many blinks come twice, 0 to 1.
    pub twice: f32,
    /// How long the eyes rest on one thing, seconds, and how far to the side and up or down the next one mostly is, degrees.
    pub looks_s: f32,
    pub wanders_deg: (f32, f32),
    /// Whoever comes this near, metres, and stands within this many degrees of straight ahead has their eye met, for
    /// that share of the time.
    pub meets_m: f32,
    pub meets_deg: f32,
    pub meets: f32,
    /// How far the corners of the mouth go up and out as eyes meet, millimetres.
    pub smile_mm: (f32, f32),
}

impl Default for FaceDef {
    fn default() -> Self {
        Self { blink_every_s: 4.0, blink_s: (0.08, 0.03, 0.17), twice: 0.12, looks_s: 1.7, wanders_deg: (7.0, 3.5), meets_m: 5.0, meets_deg: 24.0, meets: 0.45, smile_mm: (2.2, 0.8) }
    }
}

/// What a face does at one moment.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moves {
    /// 0 the eyes as open as they are, 1 shut.
    pub shut: f32,
    /// How far each eye (left, right) is turned from straight ahead of the head, radians: x to the person's left, y up.
    pub gaze: [Vec2; 2],
    /// 0 the mouth at rest, 1 a smile as wide as `FaceDef::smile_mm`.
    pub smile: f32,
}

impl Moves {
    /// Both eyes in three numbers, for one material: to the person's left and up together, and each toward the nose.
    pub fn gaze_together(&self) -> [f32; 3] {
        let [l, r] = self.gaze;
        [(l.x + r.x) * 0.5, (l.y + r.y) * 0.5, (r.x - l.x) * 0.5]
    }
}

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// A number from 0 to 1 that is always the same for this person's `k`-th of these.
fn chance(who: u64, k: i64, what: u64) -> f32 {
    let mut h = who ^ (k as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ what.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    ((h ^ (h >> 32)) >> 40) as f32 / (1u64 << 24) as f32
}

/// How shut the eyes are `t` seconds after a blink began.
fn blinked(def: &FaceDef, t: f32) -> f32 {
    let (close, stay, open) = def.blink_s;
    if t < 0.0 {
        0.0
    } else if t < close {
        smooth(t / close)
    } else {
        1.0 - smooth((t - close - stay) / open.max(1.0e-3))
    }
}

/// What the face of person `who` does at `clock` (seconds). `viewer`: where whoever looks at them stands, metres from
/// between their eyes in their head's own directions (x to their left, y up, z ahead); None for nobody to meet.
pub fn moves(def: &FaceDef, who: u64, clock: f32, viewer: Option<Vec3>) -> Moves {
    // (Everybody has a pace and a start of their own.)
    let own = |what| chance(who, -1, what);
    let mut out = Moves::default();

    // One blink in each stretch of time, somewhere in it.
    let every = def.blink_every_s.max(0.5) * (0.8 + 0.5 * own(1));
    let t = clock / every + own(2) * 64.0;
    for k in [t.floor() as i64 - 1, t.floor() as i64] {
        let since = (t - k as f32 - 0.15 - 0.7 * chance(who, k, 3)) * every;
        out.shut = out.shut.max(blinked(def, since));
        if chance(who, k, 4) < def.twice {
            out.shut = out.shut.max(blinked(def, since - 0.36));
        }
    }

    // The eyes rest on one thing, jump to the next, and rest again.
    let rests = def.looks_s.max(0.2) * (0.8 + 0.5 * own(5));
    let t = clock / rests + own(6) * 64.0;
    let begins = |k: i64| k as f32 + 0.7 * chance(who, k, 7);
    let mut k = t.floor() as i64;
    if t < begins(k) {
        k -= 1;
    }
    let met = viewer.filter(|v| v.length() < def.meets_m && v.normalize_or_zero().z > def.meets_deg.to_radians().cos());
    let meets = |k: i64| met.is_some() && chance(who, k, 8) < def.meets;
    // Where eye `side` (1 the left) looks in the `k`-th rest: mostly near straight ahead, seldom far off.
    let at = |k: i64, side: f32| match met {
        Some(v) if meets(k) => {
            let d = v - Vec3::X * (side * EYE_APART_M);
            Vec2::new(d.x.atan2(d.z), d.y.atan2(d.x.hypot(d.z)))
        }
        _ => {
            let far = |what| {
                let c = chance(who, k, what) * 2.0 - 1.0;
                c * (0.5 + 1.5 * c * c)
            };
            Vec2::new(def.wanders_deg.0 * far(9), def.wanders_deg.1 * far(10)) * std::f32::consts::PI / 180.0
        }
    };
    let since = (t - begins(k)) * rests;
    for (gaze, side) in out.gaze.iter_mut().zip([1.0, -1.0]) {
        let (from, to) = (at(k - 1, side), at(k, side));
        // A jump of the eyes takes 21 ms and 2.2 ms a degree (Carpenter's line for saccades).
        let takes = 0.021 + 0.0022 * (to - from).length().to_degrees();
        *gaze = from.lerp(to, smooth(since / takes));
    }

    // Eyes that meet make a mouth smile, and it lets go slowly.
    let begun = |k: i64| (t - begins(k)) * rests;
    let (now, before) = (meets(k), meets(k - 1));
    out.smile = match (before, now) {
        (true, true) => 1.0,
        (false, true) => smooth(begun(k) / 0.6),
        (true, false) => 1.0 - smooth(begun(k) / 1.4),
        (false, false) => 0.0,
    };
    // At rest it is never quite still.
    out.smile += 0.12 * (clock * 0.7 + own(11) * 40.0).sin() * (clock * 0.23 + own(12) * 40.0).sin() * (1.0 - out.smile);
    out
}

/// One eye's lids: its ball, what they leave open of it, and how far each turns to shut, radians.
#[derive(Debug, Clone)]
pub(crate) struct Eye {
    pub(crate) ball: Ball,
    pub(crate) open: Opening,
    upper: f32,
    lower: f32,
}

impl Eye {
    fn new(ball: Ball, open: Opening) -> Self {
        let (mut upper, mut lower) = (0.0f32, 0.0f32);
        for x in open.columns() {
            let (u, l) = Self::needs(&open, x);
            (upper, lower) = (upper.max(u), lower.max(l));
        }
        Self { ball, open, upper, lower }
    }

    /// How far down the upper lid and up the lower one go to shut the eye at `x`.
    fn needs(open: &Opening, x: f32) -> (f32, f32) {
        let gap = open.gap(x);
        let over = OVER.min(gap * 0.5);
        ((1.0 - LOWER) * gap + over, LOWER * gap + over * 0.5)
    }

    /// How much what grows out of the upper or the lower lid's edge at `x` goes with it.
    pub(crate) fn goes(&self, x: f32, upper: bool) -> f32 {
        let (up, low) = Self::needs(&self.open, x);
        (if upper { up / self.upper } else { low / self.lower }).clamp(0.0, 1.0)
    }

    /// How much of the skin at `p` goes with a lid, and whether with the upper one. A lash goes wholly with its lid.
    fn share(&self, p: Vec3, lash: bool) -> Option<(bool, f32)> {
        let d = (p - self.ball.middle).length() / self.ball.radius;
        if p.z < self.ball.middle.z - 0.002 || d > 2.1 {
            return None;
        }
        let near = if lash { 1.0 } else { 1.0 - smooth((d - 1.45) / 0.6) };
        let at = self.ball.place(p);
        let (needs, (low, high)) = (Self::needs(&self.open, at.x), self.open.at(at.x));
        let falls = |past: f32, reach: f32| if lash { 1.0 } else { 1.0 - smooth(past / reach) };
        let (upper, s) = if at.y > (low + high) * 0.5 {
            (true, needs.0 / self.upper * falls(at.y - high, REACHES.0))
        } else {
            (false, needs.1 / self.lower * falls(low - at.y, REACHES.1))
        };
        (s * near > 0.004).then_some((upper, s * near))
    }
}

/// The joints of one person's face.
#[derive(Debug, Clone)]
pub struct FaceRig {
    /// The head's joint and the face's first, in the mesh's own list.
    pub(crate) head: usize,
    pub(crate) first: usize,
    /// Left, right.
    pub(crate) eyes: [Option<Eye>; 2],
    corners: [Option<Vec3>; 2],
    /// How much wider open the eyes stand than the mesh has them, radians.
    wider: f32,
    /// How large the person's head is beside the body as made.
    pub(crate) size: f32,
}

impl FaceRig {
    /// From the eyeballs, the skin near them and the corners of the mouth (left, right), all on the shaped face; the head's
    /// joint and how many joints the body has.
    pub fn new(balls: &[Ball], skin: &[[Vec3; 3]], corners: [Option<Vec3>; 2], head: usize, first: usize, wider: f32, size: f32) -> Self {
        let mut eyes = [None, None];
        for ball in balls {
            eyes[usize::from(ball.side < 0.0)] = ball.opening(skin.iter().copied()).map(|open| Eye::new(*ball, open));
        }
        Self { head, first, eyes, corners, wider, size }
    }

    /// Give the mesh the face's joints, and hang on them what goes with them. `kind` says of each primitive whether it is
    /// skin (false) or lashes (true); None: it stays on the head.
    pub fn hang(&self, model: &mut SkinnedModelData, kind: impl Fn(usize) -> Option<bool>) {
        debug_assert_eq!(model.joints.len(), self.first, "the face's joints come right after the body's");
        let head_at = model.joints.get(self.head).map_or(Vec3::ZERO, |j| Mat4::from_cols_array_2d(&j.inverse_bind).inverse().w_axis.truncate());
        for (k, name) in NAMES.iter().enumerate() {
            let at = self.middle(k).unwrap_or(head_at);
            model.joints.push(SkinJointData {
                name: (*name).to_owned(),
                parent: Some(self.head),
                translation: (at - head_at).to_array(),
                rotation: [0.0, 0.0, 0.0, 1.0],
                scale: [1.0; 3],
                inverse_bind: Mat4::from_translation(-at).to_cols_array_2d(),
                outer: None,
                rides: Vec::new(),
            });
        }
        for (pi, prim) in model.primitives.iter_mut().enumerate() {
            let Some(lash) = kind(pi) else { continue };
            for v in &mut prim.vertices {
                // (The skin round eyes and mouth hangs on the head and the jaw alone, so there is a place free.)
                let Some(free) = (0..4).find(|&k| v.weights[k] == 0) else { continue };
                let Some((joint, share)) = self.share(Vec3::from(v.position), lash) else { continue };
                let given = v.weights.map(|w| (f32::from(w) * share).round() as u16);
                for (w, g) in v.weights.iter_mut().zip(given) {
                    *w -= g;
                }
                (v.joints[free], v.weights[free]) = ((self.first + joint) as u16, given.iter().sum::<u16>());
            }
        }
    }

    /// Which of the face's joints a place on the skin goes with, and how much of it.
    fn share(&self, p: Vec3, lash: bool) -> Option<(usize, f32)> {
        let side = usize::from(p.x < 0.0);
        if let Some((upper, s)) = self.eyes[side].as_ref().and_then(|e| e.share(p, lash)) {
            return Some((if upper { side } else { 2 + side }, s));
        }
        let d = (p - self.corners[side]?).length() / (CORNER_M * self.size);
        let s = ((-d * d).exp() - 0.03) / 0.97;
        (!lash && s > 0.004).then_some((4 + side, s))
    }

    fn middle(&self, joint: usize) -> Option<Vec3> {
        match joint {
            0..4 => self.eyes[joint % 2].as_ref().map(|e| e.ball.middle),
            _ => self.corners[joint % 2],
        }
    }

    /// How far each lid of eye `side` is turned towards the other, radians.
    fn turned(&self, side: usize, m: &Moves) -> (f32, f32) {
        let Some(e) = self.eyes[side].as_ref() else { return (0.0, 0.0) };
        let up = m.gaze[side].y;
        let open = (-self.wider - up * FOLLOWS.0, up * FOLLOWS.1 + 0.03 * m.smile.max(0.0));
        let to = |from: f32, shut: f32| from + (shut - from) * m.shut.clamp(0.0, 1.0);
        // (Never wider than a surprised eye, nor past shut.)
        (to(open.0, e.upper).clamp(-0.3, e.upper), to(open.1, e.lower).clamp(-0.25, e.lower.max(0.1)))
    }

    /// The face's joints for this moment as palette rows after the body's, from the head's own skinning matrix.
    pub fn rows(&self, head: &Mat4, m: &Moves, def: &FaceDef, out: &mut Vec<[f32; 4]>) {
        let lids = [self.turned(0, m), self.turned(1, m)];
        for k in 0..JOINTS {
            let side = k % 2;
            let way = 1.0 - 2.0 * side as f32;
            let own = match (k, self.middle(k)) {
                (0..4, Some(c)) => {
                    let whole = self.eyes[side].as_ref().map_or((1.0, 1.0), |e| (e.upper, e.lower));
                    let (shuts, by) = if k < 2 { (lids[side].0 / whole.0, lids[side].0) } else { (lids[side].1 / whole.1, -lids[side].1) };
                    let out = 1.0 + LIFTS * shuts.clamp(0.0, 1.0);
                    Mat4::from_translation(c) * Mat4::from_scale(Vec3::splat(out)) * Mat4::from_quat(Quat::from_rotation_x(by)) * Mat4::from_translation(-c)
                }
                (_, Some(_)) => {
                    let (up, wide) = (def.smile_mm.0 * 0.001 * m.smile * self.size, def.smile_mm.1 * 0.001 * m.smile * self.size);
                    Mat4::from_translation(Vec3::new(wide * way, up, -0.4 * wide))
                }
                _ => Mat4::IDENTITY,
            };
            out.extend_from_slice(&crate::pose::affine_rows(&(*head * own)));
        }
    }

    /// Where the lids lie on the balls at this moment, measured from straight ahead of the head (not from where the eye
    /// looks): what the shader draws along them.
    pub fn lids(&self, m: &Moves) -> Option<Lids> {
        let of = |side: usize| {
            let mut l = self.eyes[side].as_ref()?.open.lids;
            let (upper, lower) = self.turned(side, m);
            l.up.y -= upper;
            l.low.y += lower;
            Some(l)
        };
        [of(0), of(1)].into_iter().flatten().reduce(Lids::between)
    }

    /// The same as the mesh has them, before anything moves.
    pub fn made(&self) -> Option<Lids> {
        self.eyes.iter().flatten().map(|e| e.open.lids).reduce(Lids::between)
    }

    /// The head's joint, for its matrix.
    pub fn head(&self) -> usize {
        self.head
    }
}

/// Turn the eyes by `gaze` from where they are, and say how far each then is turned from straight ahead of the head.
pub fn turn_eyes(rig: &crate::HandRig, skel: &crate::Skeleton, pose: &mut crate::Pose, model: &mut Vec<Mat4>, gaze: [Vec2; 2]) -> [Vec2; 2] {
    let Some(head) = rig.head.filter(|&h| h < model.len()) else { return gaze };
    let turn = |m: &[Mat4], j: usize| (m[j].to_scale_rotation_translation().1 * skel.rest_world_rotation(j).inverse()).normalize();
    let mut out = [Vec2::ZERO; 2];
    for (side, eye) in rig.eyes.into_iter().enumerate() {
        let Some(eye) = eye.filter(|&e| e < model.len()) else { continue };
        let upright = turn(model, head);
        let ahead = upright.inverse() * turn(model, eye) * Vec3::Z;
        let limits = Vec2::new(crate::interact::EYE_YAW_MAX_DEG.to_radians(), crate::interact::EYE_PITCH_MAX_DEG.to_radians());
        let want = (Vec2::new(ahead.x.atan2(ahead.z), ahead.y.clamp(-1.0, 1.0).asin()) + gaze[side]).clamp(-limits, limits);
        let to = upright * Quat::from_rotation_y(want.x) * Quat::from_rotation_x(-want.y) * skel.rest_world_rotation(eye);
        crate::feet::set_model_rotation(skel, pose, model, eye, to.normalize());
        out[side] = want;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// PEOPLE BLINK AS PEOPLE DO: 10 to 22 times a minute, shut for under a twelfth of the time, and not all at once.
    #[test]
    fn people_blink_each_in_their_own_time() {
        let def = FaceDef::default();
        let minutes = 10.0;
        let at = |who: u64, k: usize| moves(&def, who, k as f32 / 60.0, None).shut;
        let frames = (minutes * 3600.0) as usize;
        let mut together = 0;
        for who in 100..108u64 {
            let (mut blinks, mut shut, mut was) = (0, 0, false);
            for k in 0..frames {
                let s = at(who, k);
                assert!((0.0..=1.0).contains(&s));
                blinks += usize::from(s > 0.8 && !was);
                was = if s > 0.8 { true } else { was && s > 0.2 };
                shut += usize::from(s > 0.5);
                together += usize::from(s > 0.8 && at(who + 1, k) > 0.8);
            }
            let rate = blinks as f32 / minutes;
            assert!((9.0..24.0).contains(&rate), "person {who} blinks {rate:.1} times a minute");
            assert!((shut as f32) < frames as f32 / 12.0, "person {who} has their eyes shut {:.0}% of the time", shut as f32 / frames as f32 * 100.0);
        }
        assert!(together < 8 * frames / 300, "neighbours blink as one: {together} frames together");
    }

    /// EYES MEET whoever stands near and in front, now and then, exactly and with a smile; nobody behind or far off.
    #[test]
    fn eyes_now_and_then_meet_whoever_stands_in_front() {
        let def = FaceDef::default();
        let share = |v: Vec3| {
            let mut met = 0;
            for k in 0..36_000 {
                let m = moves(&def, 7, k as f32 / 60.0, Some(v));
                let to = |side: f32| {
                    let d = v - Vec3::X * (side * EYE_APART_M);
                    Vec2::new(d.x.atan2(d.z), d.y.atan2(d.x.hypot(d.z)))
                };
                if (m.gaze[0] - to(1.0)).length() < 0.002 && (m.gaze[1] - to(-1.0)).length() < 0.002 {
                    met += 1;
                }
                assert!(m.gaze.iter().all(|g| g.x.abs() < 0.6 && g.y.abs() < 0.6), "{:?}", m.gaze);
            }
            met as f32 / 36_000.0
        };
        let near = share(Vec3::new(0.4, 0.1, 1.5));
        assert!((0.25..0.65).contains(&near), "their eyes meet yours {near:.2} of the time");
        for (what, v) in [("behind them", Vec3::new(0.2, 0.0, -1.0)), ("far off", Vec3::new(0.0, 0.0, 12.0)), ("to their side", Vec3::new(1.5, 0.0, 0.4))] {
            assert!(share(v) < 0.01, "somebody {what} is looked at");
        }
        // Up close the two eyes turn in towards you.
        let m = (0..3_000).map(|k| moves(&def, 7, k as f32 / 60.0, Some(Vec3::new(0.0, 0.0, 0.5)))).find(|m| m.smile > 0.99).expect("their eyes meet yours once in 50 seconds");
        assert!((m.gaze[1].x - m.gaze[0].x).to_degrees() > 6.0, "at half a metre: {:?}", m.gaze);
    }
}
