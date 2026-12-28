//! A FACE THAT LIVES (2026-12-25, docs/design/character-animation.md, "A face that lives"): people near you blink, look
//! about, now and then meet your eye, look content and now and then smile. The operator: people "look very outside graphics wise compared
//! to the rest of the ship"; a face that never moves is much of why.
//!
//! A near person's own mesh (`look`) has a few joints more than their body: one for each lid, which turns about the
//! middle of its eyeball, one for each corner of the mouth and one for each cheek. They hang on the head, and what of the skin follows them
//! is worked out from the face as shaped (`FaceRig::new`, `FaceRig::hang`), so it holds for every face the sliders make.
//!
//! WHAT IT SHOWS (2026-12-28; the operator: "Can we have them be happy/glad/pleased?"): nobody's face is blank. At rest it is
//! content, by a mood of the file's (`Mood`), each person's in a strength and shape of its own and one side a little more than the
//! other; and it warms into a whole smile when somebody comes up or looks at them, talks with them or is a friend (`Feeling`), then
//! fades slowly. A whole smile lifts the cheeks and the lower lids with them: a mouth alone looks false (Ekman, Davidson and Friesen
//! 1990, "The Duchenne smile").
//!
//! Nothing here is sent anywhere: a face is worked out on each person's own computer from the clock and whose it is (`moves`) and
//! from who has come up to them. Whom somebody's eyes meet is whoever looks at that screen, or somebody beside them.

use crate::eyes::{Ball, Lids, Opening};
use glam::{Mat4, Quat, Vec2, Vec3};
use humanity_core::skin_data::{SkinJointData, SkinnedModelData};
use serde::Deserialize;

/// The joints a face adds, after the body's: the upper lids, the lower lids, the corners of the mouth, the cheeks, left first.
pub const JOINTS: usize = 8;
const NAMES: [&str; JOINTS] = ["lid_upper.L", "lid_upper.R", "lid_lower.L", "lid_lower.R", "mouth_corner.L", "mouth_corner.R", "cheek.L", "cheek.R"];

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
/// A cheek: how far up from the corner of the mouth to the eye its middle lies (a share of the way) and how much further out,
/// metres; how far its movement reaches, metres; and from how near the eyeball it is the lower lid's alone, in the ball's radii.
const CHEEK_AT: (f32, f32) = (0.45, 0.008);
const CHEEK_M: f32 = 0.0155;
const CHEEK_FROM: (f32, f32) = (1.5, 2.3);
/// How much of an eye's turn up or down each lid follows.
const FOLLOWS: (f32, f32) = (0.8, 0.35);
/// Half the way between the eyes, metres.
const EYE_APART_M: f32 = 0.031;

/// `face` in data/characters/characters.ron: how much a face does of its own.
#[derive(Debug, Clone, PartialEq, Deserialize)]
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
    /// A whole smile: how far the corners of the mouth go up and out, millimetres; the cheeks up and forward; and how far the
    /// lower lids come up, degrees round the eyeball.
    pub smile_mm: (f32, f32),
    pub cheeks_mm: (f32, f32),
    pub lids_deg: f32,
    /// How much more one side of a smile goes than the other, at the most.
    pub uneven: f32,
    pub warms: Warms,
    /// The first is everybody's unless the others are drawn.
    pub moods: Vec<Mood>,
}

/// How a face warms into a whole smile. A pair is from the least to the most, drawn anew each time.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Warms {
    /// How often it does when somebody comes up or looks at them; when it is a friend, or they talk.
    pub chance: f32,
    pub friend: f32,
    /// How long until it begins, how long it takes, how long it stays and how long it takes to fade, seconds; and how long until the next.
    pub waits_s: (f32, f32),
    pub comes_s: f32,
    pub stays_s: (f32, f32),
    pub goes_s: (f32, f32),
    pub again_s: (f32, f32),
}

/// A mood: what a face shows while nothing happens, and how it takes what does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Mood {
    pub id: String,
    /// How many people have it by day and late in the evening and at night, beside the others.
    pub by_day: f32,
    pub late: f32,
    /// How much of a whole smile the face rests in, from the least cheerful person to the most, and how much of one it warms to.
    pub rests: (f32, f32),
    pub warms: f32,
    /// How much wider the eyes stand, degrees; how often they blink and look at something else beside a content person.
    pub open_deg: f32,
    pub blinks: f32,
    pub looks: f32,
    /// How long the face takes to come into this mood, seconds.
    pub comes_s: f32,
}

impl Mood {
    fn new(id: &str, shares: (f32, f32), rests: (f32, f32), warms: f32, eyes: (f32, f32, f32), comes_s: f32) -> Self {
        Self { id: id.to_owned(), by_day: shares.0, late: shares.1, rests, warms, open_deg: eyes.0, blinks: eyes.1, looks: eyes.2, comes_s }
    }
}

/// What somebody is about, which says their mood before chance does.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct About {
    /// An alarm sounds where they are.
    pub alarm: bool,
    /// They are at work on something.
    pub works: bool,
    /// The ship's hour, 0 to 24.
    pub hour: f32,
}

impl FaceDef {
    fn named(&self, id: &str) -> Option<&Mood> {
        self.moods.iter().find(|m| m.id == id)
    }

    /// The mood person `who` is in at `clock` (seconds). None: the file has none.
    pub fn mood(&self, who: u64, clock: f32, about: About) -> Option<&Mood> {
        if let Some(m) = self.named("startled").filter(|_| about.alarm).or_else(|| self.named("busy").filter(|_| about.works)) {
            return Some(m);
        }
        let day = (6.0..21.0).contains(&about.hour);
        let share = |m: &Mood| (if day { m.by_day } else { m.late }).max(0.0);
        // (Twenty minutes in one mood, not all from the same minute on.)
        let mut left = chance(who, (clock / 1200.0 + chance(who, -1, 13)).floor() as i64, 14) * self.moods.iter().map(share).sum::<f32>();
        let drawn = self.moods.iter().find(|m| {
            left -= share(m);
            left < 0.0
        });
        drawn.or(self.moods.first())
    }
}

/// Who is before somebody.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Met {
    #[default]
    Nobody,
    /// Somebody who has come up to them or looks at them.
    Seen,
    /// A friend, or somebody they talk with.
    Friend,
}

/// How a face came to what it shows, from frame to frame.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Feeling {
    begun: bool,
    /// How much of a whole smile it rests in now, how much it may warm to, and how much wider the eyes stand, radians.
    rest: f32,
    warms: f32,
    open: f32,
    /// How far into a whole smile it is, 0 to 1; how long until that begins and how long it stays, how long until another; how long
    /// this one takes to fade; and which it is.
    up: f32,
    waits: f32,
    stays: f32,
    again: f32,
    goes: f32,
    nth: i64,
    met: Met,
}

impl Feeling {
    /// Somebody at rest in `mood`, for a picture: `warm` 0, or 1 for a whole smile.
    pub fn still(mood: &Mood, who: u64, warm: f32) -> Self {
        let mut out = Self { up: warm, ..Default::default() };
        out.settle(mood, who, 1.0);
        out
    }

    fn settle(&mut self, mood: &Mood, who: u64, by: f32) {
        let to = |now: &mut f32, to: f32| *now += (to - *now) * by;
        to(&mut self.rest, mood.rests.0 + (mood.rests.1 - mood.rests.0) * chance(who, -1, 20));
        to(&mut self.warms, mood.warms);
        to(&mut self.open, mood.open_deg.to_radians());
    }

    /// The next `dt` seconds, with `met` before them.
    pub fn step(&mut self, def: &Warms, mood: &Mood, who: u64, met: Met, dt: f32) {
        self.settle(mood, who, if self.begun { 1.0 - (-dt / mood.comes_s.max(0.01)).exp() } else { 1.0 });
        self.begun = true;
        let between = |r: (f32, f32), c: f32| r.0 + (r.1 - r.0) * c;
        // Whoever comes up may be met at once; whoever stays, now and then.
        self.again -= dt;
        let warmer = met == Met::Friend && self.met != Met::Friend;
        if met != Met::Nobody && self.waits <= 0.0 && self.stays <= 0.0 && (self.again <= 0.0 || warmer) {
            self.nth += 1;
            let c = |what| chance(who, self.nth, what);
            self.again = between(def.again_s, c(31));
            let often = if met == Met::Friend { def.friend } else { def.chance };
            if c(30) < often {
                (self.waits, self.stays, self.goes) = (between(def.waits_s, c(32)), between(def.stays_s, c(33)), between(def.goes_s, c(34)));
            }
        }
        self.met = met;
        if self.waits > 0.0 {
            self.waits -= dt;
            if met == Met::Nobody {
                (self.waits, self.stays) = (0.0, 0.0);
            }
        } else if self.stays > 0.0 {
            self.up = (self.up + dt / def.comes_s.max(0.05)).min(1.0);
            if self.up >= 1.0 {
                self.stays -= dt;
            }
        } else {
            self.up = (self.up - dt / self.goes.max(0.05)).max(0.0);
        }
    }

    /// How far into a whole smile it is, 0 to 1.
    pub fn warm(&self) -> f32 {
        smooth(self.up)
    }

    /// What this puts on the face of person `who`: how much of a smile, in what shape, and how much more on one side.
    pub fn shows(&self, def: &FaceDef, who: u64, out: &mut Moves) {
        let own = |what| chance(who, -1, what);
        let whole = self.warms * (0.75 + 0.25 * own(21));
        let much = self.rest + (whole - self.rest).max(0.0) * self.warm();
        let side = def.uneven * (2.0 * own(23) - 1.0);
        out.smile = [much * (1.0 + side), much * (1.0 - side)];
        out.cheeks = out.smile.map(|s| s * (0.8 + 0.2 * own(24)));
        out.wide = 2.0 * own(22) - 1.0;
        out.open = self.open;
    }
}

impl Default for FaceDef {
    fn default() -> Self {
        Self { blink_every_s: 4.0, blink_s: (0.08, 0.03, 0.17), twice: 0.12, looks_s: 1.7, wanders_deg: (7.0, 3.5), meets_m: 5.0, meets_deg: 24.0, meets: 0.45,
            smile_mm: (4.2, 3.4),
            cheeks_mm: (2.6, 1.2),
            lids_deg: 5.0,
            uneven: 0.2,
            warms: Warms { chance: 0.7, friend: 0.95, waits_s: (0.3, 2.2), comes_s: 0.7, stays_s: (1.5, 4.5), goes_s: (2.0, 4.0), again_s: (12.0, 35.0) },
            moods: vec![
                Mood::new("content", (0.86, 0.6), (0.24, 0.46), 1.0, (0.0, 1.0, 1.0), 3.0),
                Mood::new("busy", (0.1, 0.05), (0.14, 0.26), 0.8, (0.0, 0.8, 0.8), 3.0),
                Mood::new("tired", (0.04, 0.35), (0.14, 0.26), 0.7, (-3.5, 1.4, 0.7), 4.0),
                Mood::new("startled", (0.0, 0.0), (0.0, 0.0), 0.0, (6.0, 0.5, 2.2), 0.2),
            ],
        }
    }
}

/// What a face does at one moment.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Moves {
    /// 0 the eyes as open as they are, 1 shut.
    pub shut: f32,
    /// How far each eye (left, right) is turned from straight ahead of the head, radians: x to the person's left, y up.
    pub gaze: [Vec2; 2],
    /// How much the corners of the mouth (left, right) and the cheeks go: 0 as the face was made, 1 a whole smile (`FaceDef::smile_mm`).
    pub smile: [f32; 2],
    pub cheeks: [f32; 2],
    /// Whose smile this is: from -1, more up, to 1, more out.
    pub wide: f32,
    /// How much wider the eyes stand, radians.
    pub open: f32,
}

impl Moves {
    /// The same smile on both sides.
    pub fn smiling(much: f32) -> Self {
        Self { smile: [much; 2], cheeks: [much; 2], ..Default::default() }
    }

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
/// between their eyes in their head's own directions (x to their left, y up, z ahead); None for nobody to meet. `mood` and
/// `feeling`: what they are in the middle of.
pub fn moves(def: &FaceDef, who: u64, clock: f32, viewer: Option<Vec3>, mood: Option<&Mood>, feeling: &Feeling) -> Moves {
    // (Everybody has a pace and a start of their own.)
    let own = |what| chance(who, -1, what);
    let mut out = Moves::default();

    // One blink in each stretch of time, somewhere in it.
    let every = def.blink_every_s.max(0.5) * (0.8 + 0.5 * own(1)) / mood.map_or(1.0, |m| m.blinks.max(0.1));
    let t = clock / every + own(2) * 64.0;
    for k in [t.floor() as i64 - 1, t.floor() as i64] {
        let since = (t - k as f32 - 0.15 - 0.7 * chance(who, k, 3)) * every;
        out.shut = out.shut.max(blinked(def, since));
        if chance(who, k, 4) < def.twice {
            out.shut = out.shut.max(blinked(def, since - 0.36));
        }
    }

    // The eyes rest on one thing, jump to the next, and rest again.
    let rests = def.looks_s.max(0.2) * (0.8 + 0.5 * own(5)) / mood.map_or(1.0, |m| m.looks.max(0.1));
    let t = clock / rests + own(6) * 64.0;
    let begins = |k: i64| k as f32 + 0.7 * chance(who, k, 7);
    let mut k = t.floor() as i64;
    if t < begins(k) {
        k -= 1;
    }
    let met = viewer.filter(|v| v.length() < def.meets_m && v.normalize_or_zero().z > def.meets_deg.to_radians().cos());
    // (Whoever smiles at somebody looks at them.)
    let share = if feeling.warm() > 0.15 { 0.95 } else { def.meets };
    let meets = |k: i64| met.is_some() && chance(who, k, 8) < share;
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

    // What they feel; and it is never quite still.
    feeling.shows(def, who, &mut out);
    let stirs = 1.0 + 0.12 * (clock * 0.7 + own(11) * 40.0).sin() * (clock * 0.23 + own(12) * 40.0).sin();
    out.smile = out.smile.map(|s| s * stirs);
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
                // (So there are two, and no place goes with more than two of these.)
                for (joint, share) in self.share(Vec3::from(v.position), lash).into_iter().flatten() {
                    let Some(free) = (0..4).find(|&k| v.weights[k] == 0) else { break };
                    let given = v.weights.map(|w| (f32::from(w) * share).round() as u16);
                    for (w, g) in v.weights.iter_mut().zip(given) {
                        *w -= g;
                    }
                    (v.joints[free], v.weights[free]) = ((self.first + joint) as u16, given.iter().sum::<u16>());
                }
            }
        }
    }

    /// Which of the face's joints a place on the skin goes with, and how much of it: the cheek's first, then a lid's or the
    /// corner of the mouth's share of all that is there, the cheek's with it.
    fn share(&self, p: Vec3, lash: bool) -> [Option<(usize, f32)>; 2] {
        let side = usize::from(p.x < 0.0);
        let round = |at: Vec3, reach: f32| {
            let d = (p - at).length() / (reach * self.size);
            ((-d * d).exp() - 0.03) / 0.97
        };
        let lid = self.eyes[side].as_ref().and_then(|e| e.share(p, lash)).map(|(upper, s)| (if upper { side } else { 2 + side }, s));
        let corner = self.corners[side].filter(|_| !lash).map(|c| (4 + side, round(c, CORNER_M)));
        // (Measured across the face alone: how far the skin lies forward there is each face's own.)
        let cheek = self.middle(6 + side).filter(|c| !lash && p.z > c.z - 0.045 * self.size).map(|c| {
            let near = self.eyes[side].as_ref().map_or(1.0, |e| smooth(((p - e.ball.middle).length() / e.ball.radius - CHEEK_FROM.0) / (CHEEK_FROM.1 - CHEEK_FROM.0)));
            (6 + side, round(c.with_z(p.z), CHEEK_M) * near)
        });
        let much = |s: &(usize, f32)| s.1 > 0.004;
        [cheek.filter(much), lid.or(corner).filter(much)]
    }

    fn middle(&self, joint: usize) -> Option<Vec3> {
        match joint {
            0..4 => self.eyes[joint % 2].as_ref().map(|e| e.ball.middle),
            4..6 => self.corners[joint % 2],
            _ => {
                let (eye, corner) = (self.eyes[joint % 2].as_ref()?.ball.middle, self.corners[joint % 2]?);
                Some(corner.lerp(eye, CHEEK_AT.0) + Vec3::X * (corner.x.signum() * CHEEK_AT.1 * self.size))
            }
        }
    }

    /// How far each lid of eye `side` is turned towards the other, radians.
    fn turned(&self, side: usize, m: &Moves, def: &FaceDef) -> (f32, f32) {
        let Some(e) = self.eyes[side].as_ref() else { return (0.0, 0.0) };
        let up = m.gaze[side].y;
        let open = (-self.wider - m.open - up * FOLLOWS.0, up * FOLLOWS.1 - 0.3 * m.open + def.lids_deg.to_radians() * m.cheeks[side].max(0.0));
        let to = |from: f32, shut: f32| from + (shut - from) * m.shut.clamp(0.0, 1.0);
        // (Never wider than a surprised eye, nor past shut.)
        (to(open.0, e.upper).clamp(-0.3, e.upper), to(open.1, e.lower).clamp(-0.25, e.lower.max(0.1)))
    }

    /// The face's joints for this moment as palette rows after the body's, from the head's own skinning matrix.
    pub fn rows(&self, head: &Mat4, m: &Moves, def: &FaceDef, out: &mut Vec<[f32; 4]>) {
        let lids = [self.turned(0, m, def), self.turned(1, m, def)];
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
                (4..6, Some(_)) => {
                    let much = m.smile[side] * 0.001 * self.size;
                    let (up, wide) = (def.smile_mm.0 * much * (1.0 - 0.25 * m.wide), def.smile_mm.1 * much * (1.0 + 0.35 * m.wide));
                    Mat4::from_translation(Vec3::new(wide * way, up, -0.4 * wide))
                }
                (_, Some(_)) => {
                    let much = m.cheeks[side] * 0.001 * self.size;
                    Mat4::from_translation(Vec3::new(0.3 * def.cheeks_mm.1 * much * way, def.cheeks_mm.0 * much, def.cheeks_mm.1 * much))
                }
                _ => Mat4::IDENTITY,
            };
            out.extend_from_slice(&crate::pose::affine_rows(&(*head * own)));
        }
    }

    /// Where the lids lie on the balls at this moment, measured from straight ahead of the head (not from where the eye
    /// looks): what the shader draws along them.
    pub fn lids(&self, m: &Moves, def: &FaceDef) -> Option<Lids> {
        let of = |side: usize| {
            let mut l = self.eyes[side].as_ref()?.open.lids;
            let (upper, lower) = self.turned(side, m, def);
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
        let at = |who: u64, k: usize| moves(&def, who, k as f32 / 60.0, None, None, &Feeling::default()).shut;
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

    /// EYES MEET whoever stands near and in front, now and then and exactly; nobody behind or far off. Whoever smiles at somebody looks at them.
    #[test]
    fn eyes_now_and_then_meet_whoever_stands_in_front() {
        let def = FaceDef::default();
        let share = |v: Vec3| {
            let mut met = 0;
            for k in 0..36_000 {
                let m = moves(&def, 7, k as f32 / 60.0, Some(v), None, &Feeling::default());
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
        let warm = Feeling::still(&def.moods[0], 7, 1.0);
        let all: Vec<Moves> = (0..3_000).map(|k| moves(&def, 7, k as f32 / 60.0, Some(Vec3::new(0.0, 0.0, 0.5)), None, &warm)).collect();
        let met = all.iter().filter(|m| (m.gaze[1].x - m.gaze[0].x).to_degrees() > 6.0).count();
        assert!(met > 2_500, "smiling at somebody half a metre off, their eyes turn in on them in {met} of 3000 frames");
    }

    /// NOBODY'S FACE IS BLANK, AND A SMILE IS MEANT FOR SOMEBODY: twelve people whom somebody comes up to and stays with. Each rests
    /// content, in a measure of their own; each smiles wholly at some time, cheeks and lids with the mouth, one side a little more; never
    /// all at once; nothing jumps; and once left alone they are back at rest within some seconds.
    #[test]
    fn a_face_rests_content_and_warms_to_whoever_comes_up() {
        let def = FaceDef::default();
        let content = def.named("content").expect("a mood");
        let by_day = (0..400).filter(|&who| def.mood(who, 0.0, About { hour: 12.0, ..Default::default() }) == Some(content)).count();
        assert!((300..390).contains(&by_day), "{by_day} of 400 people are content at noon");
        let (dt, stays) = (1.0 / 30.0, 180.0);
        let mut people: Vec<(u64, Feeling, f32, f32, f32)> = (100..112).map(|who| (who, Feeling::default(), 0.0, f32::MAX, -1.0)).collect();
        let mut most_together = 0;
        for k in 0..(200.0 / dt) as usize {
            let at = k as f32 * dt;
            let met = if (5.0..stays).contains(&at) { Met::Seen } else { Met::Nobody };
            let mut together = 0;
            for (who, f, most, least, was) in &mut people {
                f.step(&def.warms, content, *who, met, dt);
                let mut m = Moves::default();
                f.shows(&def, *who, &mut m);
                let s = (m.smile[0] + m.smile[1]) * 0.5;
                assert!(*was < 0.0 || (s - *was).abs() < 0.1, "person {who}: a smile jumps from {was} to {s}");
                assert!(m.cheeks.iter().zip(m.smile).all(|(c, s)| *c >= s * 0.79), "a mouth smiles alone: {m:?}");
                assert!((m.smile[0] - m.smile[1]).abs() <= 2.0 * def.uneven * s + 1.0e-4, "{m:?}");
                (*most, *least, *was) = (most.max(s), least.min(s), s);
                together += usize::from(f.warm() > 0.5);
                assert!(at < stays + 14.0 || f.warm() == 0.0, "person {who} still smiles {:.0} s after being left", at - stays);
            }
            assert!(at > 5.0 || together == 0, "somebody smiles at nobody");
            most_together = most_together.max(together);
        }
        assert!(most_together >= 2 && most_together < people.len(), "{most_together} of {} smile at once", people.len());
        for (who, _, most, least, _) in &people {
            assert!(*least >= content.rests.0 * 0.99 && *most > 0.7, "person {who} smiles from {least:.2} to {most:.2}");
        }
        assert!(people.iter().map(|p| (p.3 * 100.0) as i32).collect::<std::collections::HashSet<_>>().len() > 6, "they all rest alike");
    }

    /// AN ALARM TAKES THE SMILE OFF at once, and opens the eyes; work and a late hour show too.
    #[test]
    fn a_mood_shows() {
        let def = FaceDef::default();
        let of = |id: &str| def.moods.iter().find(|m| m.id == id).unwrap();
        let shows = |f: &Feeling| {
            let mut m = Moves::default();
            f.shows(&def, 5, &mut m);
            m
        };
        let mut f = Feeling::still(of("content"), 5, 1.0);
        assert!(shows(&f).smile[0] > 0.55);
        let startled = def.mood(5, 0.0, About { alarm: true, works: true, hour: 12.0 }).unwrap();
        assert_eq!(startled.id, "startled");
        f.begun = true;
        (0..30).for_each(|_| f.step(&def.warms, startled, 5, Met::Seen, 1.0 / 30.0));
        let m = shows(&f);
        assert!(m.smile[0].abs() < 0.02 && m.open > 0.09, "a second into an alarm: {m:?}");
        assert_eq!(def.mood(5, 0.0, About { works: true, ..Default::default() }).unwrap().id, "busy");
        let tired = |hour: f32| (0..400).filter(|&who| def.mood(who, 0.0, About { hour, ..Default::default() }).unwrap().id == "tired").count();
        assert!(tired(12.0) < 40 && tired(23.0) > 90, "tired at noon {} and at eleven at night {} of 400", tired(12.0), tired(23.0));
    }
}
