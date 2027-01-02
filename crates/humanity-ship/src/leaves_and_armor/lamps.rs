//! `data/ship/outside_lamps.ron`: the lamps on the ship's outside. The file says which edge gets which kind; the places
//! follow from the ship.

use std::f64::consts::TAU;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use super::{round, Checked, Color, LeavesAndArmor, Stands};
use crate::det_math;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutsideLamps {
    pub every_m: f64,
    pub pair_m: f64,
    /// How many times brighter each is by day.
    pub by_day: f64,
    pub kinds: Vec<LampLook>,
    pub strings: Vec<LampString>,
    pub floods: Vec<Flood>,
}

/// A ring of soft lamps that stands still behind a drum and lights its hull, low along the steel toward the bow.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flood {
    pub on: FloodsOn,
    /// Their light on the steel at the brightest place of a pool, lux, and the share of it left at the far end of the drum.
    pub lx: f64,
    pub far_end: f64,
    /// Half a pool's width at the far end, degrees round the ship; a little over half of that at the lamp.
    pub half_deg: f64,
    /// How warm their light is.
    pub kelvin: f64,
}

/// What a ring of floodlights hangs on.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum FloodsOn {
    /// One on the post of each leaf of the largest crown, on the last still ring: they light the last drum.
    LeafPosts,
}

/// Where a ring of floodlights stands: the drum it lights, how far aft and how far out, the first lamp's place round the ship and how far it is
/// from one to the next, radians.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloodRing {
    pub drum: usize,
    pub x: f64,
    pub r: f64,
    pub first: f64,
    pub step: f64,
}

impl Flood {
    /// None on a ship that has no such place.
    pub fn ring(&self, ship: &ShipEdges, parts: &LeavesAndArmor) -> Option<FloodRing> {
        match self.on {
            FloodsOn::LeafPosts => {
                let flower = &parts.flower;
                let largest = (0..flower.crowns.len()).max_by(|a, b| flower.crowns[*a].long_m.total_cmp(&flower.crowns[*b].long_m))?;
                Some(FloodRing {
                    drum: ship.drums.len().checked_sub(1)?,
                    x: *ship.still_rings(parts.ring.gap_m).last()?,
                    r: flower.hinge.out_m,
                    first: flower.theta(largest, 0),
                    step: TAU / f64::from(flower.leaves),
                })
            }
        }
    }
}

/// What a lamp says.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LampKind {
    /// It stands still.
    White,
    /// It moves or turns.
    Amber,
    /// An open dock or door.
    Green,
    /// Keep away.
    Red,
    /// The ship's own lights, to be found and read from far away: its left side, its right side, what is behind.
    Port,
    Starboard,
    Stern,
    /// Short white flashes at its outermost ends.
    Flash,
}

impl LampKind {
    pub const ALL: [Self; 8] = [Self::White, Self::Amber, Self::Green, Self::Red, Self::Port, Self::Starboard, Self::Stern, Self::Flash];

    /// Whether it is one of those that show the way close to the ship.
    pub fn shows_the_way(self) -> bool {
        matches!(self, Self::White | Self::Amber | Self::Green | Self::Red)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampLook {
    pub kind: LampKind,
    pub color: Color,
    /// Candela; of one that flashes, what the eye takes the flash for.
    pub cd: f64,
    /// The arc it shines into, degrees from straight ahead toward starboard; to every side without.
    #[serde(default)]
    pub arc_deg: Option<(f64, f64)>,
    #[serde(default)]
    pub beat: Option<Beat>,
    /// Instead of the file's own `by_day`.
    #[serde(default)]
    pub by_day: Option<f64>,
    /// How large the lamp itself is, metres.
    #[serde(default)]
    pub wide_m: Option<f64>,
}

/// One flash of `lasts_s` every `every_s` seconds, each row of leaves `rows_apart_s` after the one before.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Beat {
    pub every_s: f64,
    pub lasts_s: f64,
    pub rows_apart_s: f64,
}

impl Beat {
    /// The clock the flashes go by starts again after so many seconds: a whole number of beats.
    pub const CLOCK_S: f64 = 3600.0;

    /// When in its beat a lamp flashes, seconds.
    pub fn starts_s(&self, hangs: Hangs) -> f64 {
        let row = if let Hangs::Leaf(row, _) = hangs { row } else { 0 };
        (row as f64 * self.rows_apart_s).rem_euclid(self.every_s)
    }

    /// How much more light the lamp itself gives in a flash than the eye takes it for: the eye wants 0.2 seconds (14 CFR 25.1401 (e)).
    pub fn brighter(&self) -> f64 {
        (0.2 + self.lasts_s) / self.lasts_s
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampString {
    pub kind: LampKind,
    pub along: Edge,
    #[serde(default)]
    pub every_m: Option<f64>,
    #[serde(default)]
    pub cd: Option<f64>,
}

/// Where a string of lamps runs.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Edge {
    StillRings,
    DrumEnds,
    /// Both sides of every strip with the ship's name.
    NameStrips,
    LeafKeels,
    LeafEnds,
    PetalPoints,
    DiscEdges,
    /// One on the end of the large leaf that stands farthest to that side, and one on the still ring before the disc.
    Abeam(Side),
    /// One in the middle of the disc's back, so many metres off it.
    DiscBack(u32),
    /// Straight rows on the disc's back that point away from its middle.
    DiscRows(DiscRows),
}

/// Placed as gen_rules.ron's `discs.back` places what stands there: `count` evenly round, the first `turned` of the way to the next one past
/// the middle of the first town centre, `beside_m` to one side of its own line and `foot_m` off the plate.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DiscRows {
    pub count: u32,
    #[serde(default)]
    pub turned: f64,
    /// From and to so far out from the axis.
    pub from_m: f64,
    pub to_m: f64,
    #[serde(default)]
    pub beside_m: f64,
    #[serde(default)]
    pub foot_m: f64,
}

/// A side of the ship, for one who looks ahead and has the leaves' numbers upright.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Side {
    Port,
    Starboard,
}

/// The sizes of a ship that its lamps hang on. Along the ship: metres aft of its bow drum's front end.
#[derive(Debug, Clone, PartialEq)]
pub struct ShipEdges {
    pub blocks: u32,
    pub floor_r: f64,
    pub hull_r: f64,
    /// Each drum from its front end to its back end, from bow to stern.
    pub drums: Vec<(f64, f64)>,
    /// From, to, and how far from the middle line its wall is.
    pub disc: Option<(f64, f64, f64)>,
}

/// What a lamp moves with.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Hangs {
    Still,
    Drum(usize),
    /// Crown and leaf.
    Leaf(usize, usize),
    /// Row and petal.
    Petal(usize, usize),
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Lamp {
    pub at: DVec3,
    pub kind: LampKind,
    pub cd: f64,
    pub hangs: Hangs,
}

/// How far off its wall a lamp stands, metres.
const OFF_THE_WALL_M: f64 = 4.0;

impl ShipEdges {
    /// The middle of every still ring, from bow to stern.
    pub fn still_rings(&self, gap_m: f64) -> Vec<f64> {
        self.drums.first().map(|d| d.0 - gap_m / 2.0).into_iter().chain(self.drums.iter().map(|d| d.1 + gap_m / 2.0)).collect()
    }
}

impl OutsideLamps {
    pub fn look(&self, kind: LampKind) -> &LampLook {
        self.kinds.iter().find(|k| k.kind == kind).expect("checked when the file is read")
    }

    /// Every lamp of a ship whose leaves stand so, crown for crown (`Flower::opened`), and whose armor is `shut` from 0 to 1. A drum's
    /// lamps are where they are before it has turned.
    pub fn lamps(&self, ship: &ShipEdges, parts: &LeavesAndArmor, stands: &[Stands], shut: f64) -> Vec<Lamp> {
        let (flower, armor) = (&parts.flower, &parts.armor);
        let rings = ship.still_rings(parts.ring.gap_m);
        let (Some(&bow), Some(&stern)) = (rings.first(), rings.last()) else { return Vec::new() };
        let mut out = Vec::new();
        for s in &self.strings {
            let (every, cd) = (s.every_m.unwrap_or(self.every_m), s.cd.unwrap_or(self.look(s.kind).cd));
            // Amber hangs in pairs: the same number of lamps, two by two.
            let pair: &[f64] = if s.kind == LampKind::Amber { &[-0.5, 0.5] } else { &[0.0] };
            let mut put = |at: DVec3, hangs: Hangs| out.push(Lamp { at, kind: s.kind, cd, hangs });
            let circle = |x: f64, r: f64, hangs: Hangs, out: &mut dyn FnMut(DVec3, Hangs)| {
                let n = (TAU * r / every / pair.len() as f64).round().max(1.0) as u32;
                for i in 0..n {
                    for side in pair {
                        out(round(x, r, side * self.pair_m, f64::from(i) / f64::from(n) * TAU), hangs);
                    }
                }
            };
            let line = |x0: f64, x1: f64, r: f64, theta: f64, hangs: Hangs, out: &mut dyn FnMut(DVec3, Hangs)| {
                let n = ((x1 - x0) / every / pair.len() as f64).round().max(1.0) as u32;
                for i in 0..=n {
                    for along in pair {
                        out(round(x0 + (x1 - x0) * f64::from(i) / f64::from(n) + along * self.pair_m, r, 0.0, theta), hangs);
                    }
                }
            };
            match s.along {
                Edge::StillRings => {
                    let r = parts.ring.edges_m(ship.floor_r).1 + 1.0;
                    rings.iter().for_each(|x| circle(*x, r, Hangs::Still, &mut put));
                }
                Edge::DrumEnds => {
                    for (i, (a, b)) in ship.drums.iter().enumerate() {
                        for x in [a - 2.0, b + 2.0] {
                            circle(x, ship.hull_r + OFF_THE_WALL_M, Hangs::Drum(i), &mut put);
                        }
                    }
                }
                Edge::NameStrips => {
                    let half = parts.look.hull.names.strip_m / 2.0 / ship.hull_r;
                    for (i, (a, b)) in ship.drums.iter().enumerate() {
                        for theta in parts.name_strips().iter().flat_map(|m| [m - half, m + half]) {
                            line(a + 60.0, b - 60.0, ship.hull_r + OFF_THE_WALL_M, theta, Hangs::Drum(i), &mut put);
                        }
                    }
                }
                Edge::DiscEdges => {
                    if let Some((a, b, r)) = ship.disc {
                        for x in [a - 2.0, b + 2.0] {
                            circle(x, r, Hangs::Still, &mut put);
                        }
                    }
                }
                Edge::LeafKeels | Edge::LeafEnds => {
                    let scale = flower.scale(ship.blocks);
                    for (c, (crown, stand)) in flower.crowns.iter().zip(stands).enumerate() {
                        let ends = s.along == Edge::LeafEnds;
                        let places: Vec<f64> = if ends {
                            vec![crown.long_m]
                        } else {
                            // None where the lamp on the end is near.
                            (1u32..).map(|i| f64::from(i) * every / scale).take_while(|a| *a < crown.long_m - every / scale / 2.0).collect()
                        };
                        let sides: &[f64] = if ends { &[0.0] } else { pair };
                        for leaf in 0..flower.leaves as usize {
                            for along in &places {
                                // What is still in the sleeve shows no lamp.
                                let from_foot = along - (crown.long_m - stand.out_m);
                                if from_foot < 0.0 {
                                    continue;
                                }
                                let q = flower.arc(c, from_foot, stand.turn_deg);
                                for side in sides {
                                    put(round(stern + q.x * scale, q.r * scale, side * self.pair_m, flower.theta(c, leaf)), Hangs::Leaf(c, leaf));
                                }
                            }
                        }
                    }
                }
                Edge::Abeam(side) => {
                    // The bow looks toward -x and up is where the numbers have it, so starboard is a quarter turn back from up.
                    let to = parts.look.numbers.up_deg.to_radians() + if side == Side::Port { TAU / 4.0 } else { -TAU / 4.0 };
                    put(round(stern, parts.ring.edges_m(ship.floor_r).1 + OFF_THE_WALL_M, 0.0, to), Hangs::Still);
                    let near = |leaf: &usize| det_math::sin_cos(flower.theta(0, *leaf) - to).1;
                    let leaf = (0..flower.leaves as usize).max_by(|a, b| near(a).total_cmp(&near(b)));
                    if let (Some(leaf), Some(crown), Some(stand)) = (leaf, flower.crowns.first(), stands.first()) {
                        // Put away in its sleeve it shows no lamp; the one on the ring stays.
                        if stand.out_m > 0.0 {
                            let (q, scale) = (flower.arc(0, stand.out_m.min(crown.long_m), stand.turn_deg), flower.scale(ship.blocks));
                            put(round(stern + q.x * scale, q.r * scale, 0.0, flower.theta(0, leaf)), Hangs::Leaf(0, leaf));
                        }
                    }
                }
                Edge::DiscBack(off_m) => {
                    if let Some((_, b, _)) = ship.disc {
                        put(DVec3::X * (b + f64::from(off_m)), Hangs::Still);
                    }
                }
                Edge::DiscRows(rows) => {
                    if let Some((_, b, _)) = ship.disc {
                        let n = ((rows.to_m - rows.from_m) / every).round().max(1.0) as u32;
                        for k in 0..rows.count {
                            let (sin, cos) = det_math::sin_cos((f64::from(k) + rows.turned) / f64::from(rows.count) * TAU);
                            let (out_way, round_way) = (DVec3::new(0.0, -cos, sin), DVec3::new(0.0, sin, cos));
                            for i in 0..=n {
                                let far = rows.from_m + (rows.to_m - rows.from_m) * f64::from(i) / f64::from(n);
                                put(DVec3::X * (b + rows.foot_m + OFF_THE_WALL_M) + out_way * far + round_way * rows.beside_m, Hangs::Still);
                            }
                        }
                    }
                }
                Edge::PetalPoints => {
                    let scale = armor.scale(ship.blocks);
                    for row in 0..armor.rows.len() {
                        for petal in 0..armor.petals as usize {
                            put(DVec3::X * bow + armor.point(row, petal, 1.0, 0.0, shut, 0.0) * scale, Hangs::Petal(row, petal));
                        }
                    }
                }
            }
        }
        out
    }
}

impl Checked for OutsideLamps {
    fn check(&self) -> Result<(), String> {
        for kind in LampKind::ALL {
            if self.kinds.iter().filter(|k| k.kind == kind).count() != 1 {
                return Err(format!("kinds needs {kind:?} once"));
            }
        }
        if self.kinds.iter().any(|k| !(k.cd >= 0.0) || [k.color.0, k.color.1, k.color.2].iter().any(|v| !(0.0..=1.0).contains(v))) {
            return Err("a lamp's light must be 0 or more and its color 0 to 1".into());
        }
        for k in &self.kinds {
            if k.arc_deg.is_some_and(|(a, b)| !(b > a && b - a <= 360.0)) {
                return Err(format!("{:?}: arc_deg goes from the smaller to the larger, at most 360 degrees", k.kind));
            }
            if k.by_day.is_some_and(|b| !(b >= 1.0)) || k.wide_m.is_some_and(|w| !(w > 0.0 && w <= 100.0)) {
                return Err(format!("{:?}: by_day must be 1 or more and wide_m above 0 and at most 100", k.kind));
            }
            let whole = |x: f64| (x - x.round()).abs() < 1.0e-6;
            if let Some(b) = k.beat {
                if !(b.lasts_s >= 0.05 && b.lasts_s < b.every_s) || !whole(Beat::CLOCK_S / b.every_s) {
                    return Err(format!("{:?}: a flash lasts 0.05 seconds or more and less than every_s, and an hour is a whole number of beats", k.kind));
                }
                // More than three flashes a second can make people ill; one a second over the whole ship stays far from it.
                if !(b.rows_apart_s >= 1.0 && whole(b.every_s / b.rows_apart_s)) {
                    return Err(format!("{:?}: rows_apart_s must be 1 or more, and every_s a whole number of it, or the ship would flash more than once a second", k.kind));
                }
            }
        }
        if self.kinds.iter().filter(|k| k.beat.is_some()).count() > 1 {
            return Err("only one kind may flash, or the ship would flash more than once a second".into());
        }
        if !(self.by_day >= 1.0) {
            return Err("by_day must be 1 or more".into());
        }
        // A ship has some 130 km of strings.
        if !(self.every_m >= 5.0) || self.strings.iter().any(|s| s.every_m.is_some_and(|m| !(m >= 5.0))) {
            return Err("every_m must be 5 or more, or there would be more lamps than anybody can draw".into());
        }
        if self.strings.iter().any(|s| s.cd.is_some_and(|c| !(c >= 0.0))) {
            return Err("a string's light must be 0 or more".into());
        }
        if self.strings.iter().any(|s| matches!(s.along, Edge::DiscRows(r) if !(1..=360).contains(&r.count) || !(r.from_m >= 0.0 && r.to_m > r.from_m && r.to_m <= 10_000.0))) {
            return Err("rows on the disc: 1 to 360 of them, from the smaller distance to the larger".into());
        }
        for (i, f) in self.floods.iter().enumerate() {
            if !(f.lx >= 0.0) || !(0.0..=1.0).contains(&f.far_end) || !(f.half_deg > 0.0 && f.half_deg <= 90.0) || !(1000.0..=12_000.0).contains(&f.kelvin) {
                return Err(format!("floods: {:?} needs lx 0 or more, far_end 0 to 1, half_deg above 0 and at most 90, kelvin 1000 to 12000", f.on));
            }
            if self.floods[..i].iter().any(|o| o.on == f.on) {
                return Err(format!("floods: {:?} once, for a drum has one ring of them", f.on));
            }
        }
        Ok(())
    }
}
