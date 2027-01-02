//! HOW PEOPLE STAND WHEN THEY DO NOTHING (2026-12-25, docs/design/character-animation.md section 19). Every way of
//! standing is a row of data/characters/standing.ron, which says what each number means; nothing here names one.
//!
//! HOW A ROW BECOMES A MOVEMENT (`Standing::bake`), once for each body at load, in memory: the feet are put where the
//! file says, the weight over one of them, the hip of the other leg let down; the back bent; the arms pointed; the
//! hands turned, or laid on the body; and the knees find their own bend. The row's `moves` are the same with a few
//! numbers changed, and the body goes from one to the next. Breathing and a slow sway are laid over all of it, the
//! feet kept still under them. What comes out is a looped `Clip` like any other, so a hundred people who stand cost
//! what a hundred who walk do.
//!
//! WHO STANDS HOW (`Standing::way_at`): a person's own number picks a way for them, again every so often, and on which
//! leg their weight is, for good. Whoever draws people asks for it; nothing is remembered.

use std::collections::BTreeMap;

use glam::{Mat4, Quat, Vec3};
use serde::Deserialize;

use crate::feet::{set_model_rotation, solve_leg};
use crate::library::stable_unit;
use crate::pose::{blend_into, model_matrices, Pose};
use crate::poses::{bent, pos, rot, HandDef, Shape, Three};
use crate::{Clip, ClipSet, FootRig, Grips, HandRig, HumanoidDef, Skeleton};

/// Its file under data/characters.
pub const FILE: &str = "standing.ron";

/// The clip a locomotion graph names for somebody who stands: the file's first way.
pub const STAND: &str = "stand";

/// The clip of clips.ron for somebody who fights, and for everybody when standing.ron cannot be read.
pub const GUARD: &str = "guard";

/// Frames a second of a way of standing: slow movements, with every frame blended into the next.
const FPS: f32 = 10.0;

/// data/characters/standing.ron; its own words say what each field is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Standing {
    pub feet: FeetAt,
    pub hips: HipsAt,
    pub breath: Breath,
    pub sway_m: f32,
    /// How long somebody keeps one way of standing: between these two, by who they are.
    pub keep_s: (f32, f32),
    /// How long somebody changes from one to another.
    pub change_s: f32,
    /// How long somebody stands on guard after a blow.
    pub guard_s: f32,
    /// How near somebody must be, and in front of them, to be talked with.
    pub company_m: f32,
    pub bends: BTreeMap<String, Three>,
    pub points: BTreeMap<String, Three>,
    pub left_hand: HandDef,
    pub right_hand: HandDef,
    pub ways: Vec<Way>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeetAt {
    pub apart_m: f32,
    /// The left one this far ahead of the right.
    pub ahead_m: f32,
    /// Left, right.
    pub out_deg: (f32, f32),
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HipsAt {
    pub weight_left: f32,
    pub over: f32,
    pub drop_deg: f32,
    pub knee_deg: f32,
    pub turned_deg: f32,
    pub ahead_m: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Breath {
    pub every_s: f32,
    /// The share of it that is breathing in.
    pub in_share: f32,
    pub chest_deg: f32,
    pub shoulders_deg: f32,
}

/// When somebody may stand so.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Deserialize)]
pub enum When {
    #[default]
    Always,
    /// Somebody is near, in front of them.
    WithSomebody,
    /// Nobody has their eye.
    LookingAtNothing,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Way {
    pub id: String,
    /// How often it is picked against the others.
    pub often: f32,
    #[serde(default)]
    pub when: When,
    #[serde(default)]
    pub bends: BTreeMap<String, Three>,
    #[serde(default)]
    pub points: BTreeMap<String, Three>,
    #[serde(default)]
    pub left_hand: Option<HandDef>,
    #[serde(default)]
    pub right_hand: Option<HandDef>,
    /// Then it begins again.
    pub lasts_s: f32,
    #[serde(default)]
    pub moves: Vec<Move>,
}

/// What changes, and from when to when; what is not named stays as the move before left it. One that changes nothing goes
/// back to the way's own pose.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Move {
    pub at_s: f32,
    pub takes_s: f32,
    #[serde(default)]
    pub bends: BTreeMap<String, Three>,
    #[serde(default)]
    pub points: BTreeMap<String, Three>,
    #[serde(default)]
    pub left_hand: Option<HandDef>,
    #[serde(default)]
    pub right_hand: Option<HandDef>,
}

impl Move {
    fn back(&self) -> bool {
        self.bends.is_empty() && self.points.is_empty() && self.left_hand.is_none() && self.right_hand.is_none()
    }
}

/// One body to stand, as its own mesh has it.
pub struct Stander<'a> {
    pub skel: &'a Skeleton,
    pub humanoid: &'a HumanoidDef,
    pub hands: &'a HandRig,
    pub feet: &'a FootRig,
    pub grips: &'a Grips,
}

/// On which sides somebody stands, seen from how the file says it: whether the feet have changed places, which is a habit for good, and
/// whether the weight lies on the other leg, the arms and the back with it, which goes over now and then (`Standing::sides_at`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Sides {
    pub feet: bool,
    pub weight: bool,
}

impl Sides {
    /// All four, as `insert` lays their clips.
    pub const ALL: [Sides; 4] = [Sides { feet: false, weight: false }, Sides { feet: false, weight: true }, Sides { feet: true, weight: false }, Sides { feet: true, weight: true }];

    /// Which of `ALL` it is.
    pub fn nth(self) -> usize {
        usize::from(self.feet) * 2 + usize::from(self.weight)
    }
}

/// The file's numbers, a way's and a move's put together, for somebody whose weight is on the one leg or the other.
struct Whole {
    bends: BTreeMap<String, Three>,
    points: BTreeMap<String, Three>,
    hands: [HandDef; 2],
}

impl Whole {
    fn shape(&self) -> Shape<'_> {
        Shape { bends: &self.bends, points: &self.points, hands: [&self.hands[0], &self.hands[1]] }
    }

    /// The same, seen in a mirror.
    fn mirrored(self) -> Self {
        let swap = |name: &str| match (name.strip_prefix("left"), name.strip_prefix("right")) {
            (Some(rest), _) => format!("right{rest}"),
            (_, Some(rest)) => format!("left{rest}"),
            _ => name.to_string(),
        };
        let across = |t: Three| (-t.0, t.1, t.2);
        let hand = |h: HandDef| HandDef { palm: h.palm.map(across), fingers: h.fingers.map(across), at: h.at.map(across), on: h.on.as_deref().map(swap), grip: h.grip };
        let [left, right] = self.hands;
        Whole {
            bends: self.bends.iter().map(|(j, b)| (swap(j), (b.0, -b.1, -b.2))).collect(),
            points: self.points.iter().map(|(j, d)| (swap(j), across(*d))).collect(),
            hands: [hand(right), hand(left)],
        }
    }
}

/// Where the feet are, and how each foot is turned (left, right), in the mesh's own space.
type Feet = [(Vec3, Quat); 2];

fn smooth(x: f32) -> f32 {
    let x = x.clamp(0.0, 1.0);
    x * x * (3.0 - 2.0 * x)
}

/// 0 breathed out, 1 breathed in, at this share of a breath.
fn breathed(b: &Breath, share: f32) -> f32 {
    if share < b.in_share { smooth(share / b.in_share) } else { 1.0 - smooth((share - b.in_share) / (1.0 - b.in_share)) }
}

impl Standing {
    pub fn parse(text: &str) -> Result<Self, String> {
        let s: Standing = crate::parse_ron(text, "data/characters/standing.ron")?;
        s.numbers().map_err(|e| format!("data/characters/standing.ron: {e}"))?;
        Ok(s)
    }

    /// Every number is one a body can take.
    fn numbers(&self) -> Result<(), String> {
        let within = |what: &str, x: f32, low: f32, high: f32| if (low..=high).contains(&x) { Ok(()) } else { Err(format!("{what} is {x}: from {low} to {high}")) };
        within("feet: apart_m", self.feet.apart_m, 0.0, 1.0)?;
        within("feet: ahead_m", self.feet.ahead_m, -0.5, 0.5)?;
        within("feet: out_deg", self.feet.out_deg.0, -60.0, 60.0)?;
        within("feet: out_deg", self.feet.out_deg.1, -60.0, 60.0)?;
        within("hips: weight_left", self.hips.weight_left, 0.0, 1.0)?;
        within("hips: over", self.hips.over, 0.0, 1.0)?;
        within("hips: drop_deg", self.hips.drop_deg, 0.0, 15.0)?;
        within("hips: knee_deg", self.hips.knee_deg, 0.0, 90.0)?;
        within("hips: turned_deg", self.hips.turned_deg, -45.0, 45.0)?;
        within("hips: ahead_m", self.hips.ahead_m, -0.2, 0.2)?;
        within("breath: every_s", self.breath.every_s, 1.0, 20.0)?;
        within("breath: in_share", self.breath.in_share, 0.1, 0.9)?;
        within("breath: chest_deg", self.breath.chest_deg, 0.0, 10.0)?;
        within("breath: shoulders_deg", self.breath.shoulders_deg, 0.0, 10.0)?;
        within("sway_m", self.sway_m, 0.0, 0.05)?;
        within("keep_s", self.keep_s.0, 2.0, 3600.0)?;
        within("keep_s", self.keep_s.1, self.keep_s.0, 3600.0)?;
        within("change_s", self.change_s, 0.05, 5.0)?;
        within("guard_s", self.guard_s, 0.0, 10.0)?;
        within("company_m", self.company_m, 0.0, 20.0)?;
        if self.ways.is_empty() {
            return Err("no way to stand is listed".into());
        }
        for (i, w) in self.ways.iter().enumerate() {
            let named = |e: String| format!("way {}: {e}", w.id);
            if self.ways[..i].iter().any(|o| o.id == w.id) {
                return Err(named("it is listed twice".into()));
            }
            within("often", w.often, 0.0, 1000.0).map_err(named)?;
            within("lasts_s", w.lasts_s, 1.0, 120.0).map_err(named)?;
            let mut free = 0.0;
            for m in &w.moves {
                within("at_s", m.at_s, free, w.lasts_s).map_err(named)?;
                within("takes_s", m.takes_s, 0.05, w.lasts_s - m.at_s).map_err(named)?;
                free = m.at_s + m.takes_s;
            }
        }
        if self.ways[0].when != When::Always {
            return Err(format!("way {} is the first, so it is for anybody at any time", self.ways[0].id));
        }
        Ok(())
    }

    /// Every name in it is one there is.
    pub fn check(&self, humanoid: &HumanoidDef, grips: &Grips) -> Result<(), String> {
        for w in &self.ways {
            for moves in 0..=w.moves.len() {
                let whole = self.whole(w, moves);
                whole.shape().check(humanoid, grips).map_err(|e| format!("data/characters/standing.ron: way {}: {e}", w.id))?;
                if whole.bends.contains_key("hips") || whole.points.keys().any(|k| k.ends_with("Leg") || k.ends_with("Foot")) {
                    return Err(format!("data/characters/standing.ron: way {}: `feet` and `hips` say how the legs and the hips stand", w.id));
                }
            }
        }
        Ok(())
    }

    /// A way's own pose, or as its first `moves` moves have left it.
    fn whole(&self, way: &Way, moves: usize) -> Whole {
        let (mut bends, mut points) = (self.bends.clone(), self.points.clone());
        bends.extend(way.bends.clone());
        points.extend(way.points.clone());
        let mut hands = [way.left_hand.as_ref().unwrap_or(&self.left_hand), way.right_hand.as_ref().unwrap_or(&self.right_hand)];
        let done = &way.moves[..moves];
        for m in &done[done.iter().rposition(Move::back).map_or(0, |b| b + 1)..] {
            bends.extend(m.bends.clone());
            points.extend(m.points.clone());
            hands = [m.left_hand.as_ref().unwrap_or(hands[0]), m.right_hand.as_ref().unwrap_or(hands[1])];
        }
        Whole { bends, points, hands: hands.map(Clone::clone) }
    }

    /// Somebody stood one way, still; and where that puts their feet.
    fn strike(&self, b: &Stander, whole: &Whole, sides: Sides, pose: &mut Pose, model: &mut Vec<Mat4>) -> Feet {
        let (skel, legs) = (b.skel, &b.feet.legs);
        let (feet, mut hips) = (self.feet, self.hips);
        // The feet change places, or the weight and the turn of the hips change sides.
        let (ahead, out) = if sides.feet { (-feet.ahead_m, [feet.out_deg.1, feet.out_deg.0]) } else { (feet.ahead_m, [feet.out_deg.0, feet.out_deg.1]) };
        if sides.weight {
            (hips.weight_left, hips.turned_deg) = (1.0 - hips.weight_left, -hips.turned_deg);
        }
        *pose = skel.rest_pose();
        model_matrices(skel, pose, model);
        let stand: Feet = [0, 1].map(|i| {
            let side = if i == 0 { 1.0 } else { -1.0 };
            let (ankle, toes) = (skel.rest_position(legs[i].foot), skel.rest_position(legs[i].toes));
            let turn = side * out[i].to_radians() - (toes.x - ankle.x).atan2(toes.z - ankle.z);
            let at = Vec3::new(side * feet.apart_m * 0.5, ankle.y, ankle.z + side * ahead * 0.5);
            (at, (Quat::from_rotation_y(turn) * skel.rest_world_rotation(legs[i].foot)).normalize())
        });

        // The hips over the foot that carries them, the hip of the other leg let down.
        let h = b.feet.hips;
        let weight = [hips.weight_left, 1.0 - hips.weight_left];
        let rest = skel.rest_position(h);
        let mut at = Vec3::new((stand[0].0.x * weight[0] + stand[1].0.x * weight[1]) * hips.over, rest.y, rest.z + hips.ahead_m);
        put(skel, pose, model, h, at);
        let tipped = bent((0.0, (0.5 - hips.weight_left) * 2.0 * hips.drop_deg, hips.turned_deg));
        set_model_rotation(skel, pose, model, h, (tipped * rot(model, h)).normalize());

        let shape = whole.shape();
        shape.bend(skel, b.humanoid, pose, model);
        shape.point(skel, b.humanoid, pose, model);

        // As high as the leg that carries them lets them be with its knee bent this far.
        let c = if weight[0] >= 0.5 { 0 } else { 1 };
        let bone = |p: usize, q: usize| (skel.rest_position(q) - skel.rest_position(p)).length();
        let (u, l) = (bone(legs[c].upper, legs[c].lower), bone(legs[c].lower, legs[c].foot));
        let long = u * u + l * l + 2.0 * u * l * hips.knee_deg.to_radians().cos();
        let off = pos(model, legs[c].upper) - stand[c].0;
        at.y += (long - off.x * off.x - off.z * off.z).max(0.0).sqrt() - off.y;
        put(skel, pose, model, h, at);
        for (leg, (ankle, foot)) in legs.iter().zip(stand) {
            // The foot first: the knee bends over the toes.
            set_model_rotation(skel, pose, model, leg.foot, foot);
            solve_leg(skel, pose, model, *leg, ankle, foot);
        }

        shape.turn_hands(skel, b.hands, b.grips, pose, model);
        model_matrices(skel, pose, model);
        shape.place_hands(skel, b.humanoid, b.hands, b.grips, 1.0, 0.0, pose, model);
        stand
    }

    /// One way of standing as a movement of this body, which begins again where it ends.
    pub fn bake(&self, b: &Stander, way: &Way, sides: Sides) -> Clip {
        let skel = b.skel;
        let (mut pose, mut model) = (Pose::default(), Vec::new());
        let mut struck = |moves: usize| {
            let whole = self.whole(way, moves);
            let whole = if sides.weight { whole.mirrored() } else { whole };
            let feet = self.strike(b, &whole, sides, &mut pose, &mut model);
            (pose.clone(), feet)
        };
        let (own, stand) = struck(0);
        let keys: Vec<(f32, f32, Pose)> = way.moves.iter().enumerate().map(|(i, m)| (m.at_s, m.takes_s, struck(i + 1).0)).collect();

        // A whole number of breaths, so the end meets the beginning.
        let breaths = (way.lasts_s / self.breath.every_s).round().max(1.0);
        let duration = breaths * self.breath.every_s;
        let frames = (duration * FPS).round().max(2.0) as usize;
        let across = |every_s: f32| (duration / every_s).round().max(1.0) * std::f32::consts::TAU;
        let (side, fore) = (across(SWAY_S.0), across(SWAY_S.1));

        // Only the joints from the hips to the toes are worked out for each frame.
        let mut legs_only = skel.clone();
        let mut on_the_way = vec![false; skel.joint_count()];
        for leg in b.feet.legs {
            let mut j = Some(leg.toes);
            while let Some(k) = j {
                on_the_way[k] = true;
                j = skel.parents[k];
            }
        }
        legs_only.order.retain(|&k| on_the_way[k]);
        let h = b.feet.hips;
        let above = skel.parents[h].map_or(skel.outer[h], |p| {
            model_matrices(skel, &own, &mut model);
            model[p]
        });

        let mut rotations: Vec<Vec<Quat>> = vec![Vec::with_capacity(frames); skel.joint_count()];
        let mut hips = Vec::with_capacity(frames);
        for f in 0..frames {
            let through = f as f32 / frames as f32;
            // Where the way's own movements are.
            let t = through * way.lasts_s;
            let now = keys.iter().rposition(|k| k.0 <= t);
            match (now, keys.last()) {
                (Some(i), Some(last)) => {
                    let from = if i == 0 { &last.2 } else { &keys[i - 1].2 };
                    blend_into(from, &keys[i].2, smooth((t - keys[i].0) / keys[i].1), &mut pose);
                }
                (None, Some(last)) => pose.clone_from(&last.2),
                _ => pose.clone_from(&own),
            }
            self.breathe(b, breathed(&self.breath, (through * breaths).fract()), &mut pose);
            let sway = Vec3::new((through * side).sin(), 0.0, (through * fore).cos() * 0.7) * self.sway_m;
            pose.joints[h].t += above.inverse().transform_vector3(sway);
            model_matrices(&legs_only, &pose, &mut model);
            for (leg, (ankle, foot)) in b.feet.legs.iter().zip(stand) {
                solve_leg(&legs_only, &mut pose, &mut model, *leg, ankle, foot);
            }
            for (track, j) in rotations.iter_mut().zip(&pose.joints) {
                track.push(j.r);
            }
            hips.push(pose.joints[h].t - skel.rest[h].t);
        }

        // A joint that stays as it is keeps one frame, and none when that is how it was made.
        let still = |a: Quat, b: Quat| a.dot(b).abs() > 1.0 - 1.0e-6;
        let rotations = rotations
            .into_iter()
            .zip(&skel.rest)
            .map(|(track, rest)| match track.iter().all(|r| still(*r, track[0])) {
                true if still(track[0], rest.r) => None,
                true => Some(vec![track[0]]),
                false => Some(track),
            })
            .collect();
        let mut translations = vec![None; skel.joint_count()];
        translations[h] = Some(hips);
        Clip { name: way.id.clone(), duration, fps: frames as f32 / duration, frames, looped: true, speed_mps: 0.0, rotations, translations, contacts: Vec::new() }
    }

    /// Breathed in this far (0 to 1): the chest back and the shoulders up, the head and the arms level under them.
    fn breathe(&self, b: &Stander, level: f32, pose: &mut Pose) {
        let chest = Quat::from_rotation_x(-(self.breath.chest_deg * level).to_radians());
        let lift = |side: f32| Quat::from_rotation_z(side * (self.breath.shoulders_deg * level).to_radians());
        let mut turn = |role: &str, by: Quat| {
            let Some(j) = b.skel.joint_by_role(b.humanoid, role) else { return };
            let parent = b.skel.parents[j].map_or(Quat::IDENTITY, |p| b.skel.rest_world_rotation(p));
            pose.joints[j].r = (parent.inverse() * by * parent * pose.joints[j].r).normalize();
        };
        turn("chest", chest);
        turn("neck", chest.inverse());
        for (side, way) in [("left", 1.0), ("right", -1.0)] {
            turn(&format!("{side}Shoulder"), lift(way));
            turn(&format!("{side}UpperArm"), (chest * lift(way)).inverse());
        }
    }

    /// The clip a way of standing is known by, on these sides.
    fn clip_id(&self, way: usize, sides: Sides) -> String {
        let id = if way == 0 { STAND.to_string() } else { format!("{STAND}_{}", self.ways[way].id) };
        format!("{id}{}{}", if sides.feet { "_feet" } else { "" }, if sides.weight { "_other" } else { "" })
    }

    /// How many times somebody has taken another way of standing by now: one every `keep_s`, by their own number.
    fn turn(&self, seed: u64, clock_s: f32) -> u64 {
        let keep = self.keep_s.0 + (self.keep_s.1 - self.keep_s.0) * stable_unit(seed, "keep standing");
        (clock_s.max(0.0) / keep + stable_unit(seed, "stand from")).floor() as u64
    }

    /// Which way somebody stands at this moment, by their own number: another every `keep_s`, each as often as the file
    /// says. When the one picked is not for now, one of those for anybody at any time.
    pub fn way_at(&self, seed: u64, clock_s: f32, may: &dyn Fn(When) -> bool) -> usize {
        let turn = self.turn(seed, clock_s);
        let pick = |what: &str, among: &dyn Fn(&Way) -> bool| {
            let ways = || self.ways.iter().enumerate().filter(|(_, w)| among(w));
            let mut left = stable_unit(seed ^ turn.wrapping_mul(0x9E37_79B9_7F4A_7C15), what) * ways().map(|(_, w)| w.often).sum::<f32>();
            ways().find(|(_, w)| {
                left -= w.often;
                left < 0.0
            })
        };
        let first = pick("way to stand", &|_| true).filter(|(_, w)| w.when == When::Always || may(w.when));
        first.or_else(|| pick("another way", &|w| w.when == When::Always)).map_or(0, |(i, _)| i)
    }

    /// On which sides somebody stands at this moment: the feet by their own habit, the weight on the other leg each time they change
    /// how they stand (the operator of their own figure, 2026-12-28: "My character seems to favor leaning left"; everybody kept one leg for good).
    pub fn sides_at(&self, seed: u64, clock_s: f32) -> Sides {
        let first = stable_unit(seed, "standing leg") >= 0.5;
        Sides { feet: stable_unit(seed, "standing feet") >= 0.5, weight: first ^ (self.turn(seed, clock_s) % 2 == 1) }
    }

    /// The clip somebody who stands plays now. `company` says whether anybody is there to talk with, and is asked only
    /// when it matters.
    pub fn clip_for(&self, clips: &ClipSet, seed: u64, clock_s: f32, looks: bool, company: &dyn Fn() -> bool) -> Option<usize> {
        let way = self.way_at(seed, clock_s, &|when| match when {
            When::Always => true,
            When::WithSomebody => company(),
            When::LookingAtNothing => !looks,
        });
        // As `insert` lays them.
        Some(self.at_ease(clips, seed, clock_s)? + way * Sides::ALL.len())
    }

    /// The clip of somebody who stands at ease all the time, the first way: on the one leg or the other for now.
    pub fn at_ease(&self, clips: &ClipSet, seed: u64, clock_s: f32) -> Option<usize> {
        Some(clips.index(STAND)? + self.sides_at(seed, clock_s).nth())
    }
}

/// How long one sway takes, to the sides and front to back, about.
const SWAY_S: (f32, f32) = (8.0, 5.5);

/// Joint `j` moved to `at`, in the mesh's own space.
fn put(skel: &Skeleton, pose: &mut Pose, model: &mut Vec<Mat4>, j: usize, at: Vec3) {
    let parent = skel.parents[j].map_or(skel.outer[j], |p| model[p]);
    pose.joints[j].t = parent.inverse().transform_point3(at);
    model_matrices(skel, pose, model);
}

/// Every way of standing put among a body's clips, in the file's order, each on its four sides (`Sides::ALL`). A body without arms or legs, and everybody when
/// the file could not be read, stands on guard.
pub fn insert(standing: Option<&Standing>, body: Option<&Stander>, clips: &mut ClipSet) -> Result<(), String> {
    let guard = clips.index(GUARD).map(|c| clips.get(c).clone()).ok_or_else(|| format!("data/characters/clips.ron has no clip {GUARD}, the stance of somebody who fights"))?;
    let Some(s) = standing else {
        clips.insert(STAND, guard);
        return Ok(());
    };
    for (i, way) in s.ways.iter().enumerate() {
        for sides in Sides::ALL {
            let clip = body.map_or_else(|| guard.clone(), |b| s.bake(b, way, sides));
            clips.insert(&s.clip_id(i, sides), clip);
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "standing_tests.rs"]
mod tests;
