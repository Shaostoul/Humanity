//! `data/ship/outside_lamps.ron`: the lamps on the ship's outside. The file says which edge gets which kind; the places
//! follow from the ship.

use std::f64::consts::TAU;

use glam::DVec3;
use serde::{Deserialize, Serialize};

use super::{round, Checked, Color, LeavesAndArmor, Stands};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutsideLamps {
    pub every_m: f64,
    pub pair_m: f64,
    /// How many times brighter each is by day.
    pub by_day: f64,
    pub kinds: Vec<LampLook>,
    pub strings: Vec<LampString>,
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
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LampLook {
    pub kind: LampKind,
    pub color: Color,
    pub cd: f64,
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
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Edge {
    StillRings,
    DrumEnds,
    /// Both sides of every strip with the ship's name.
    NameStrips,
    LeafKeels,
    LeafEnds,
    PetalPoints,
    SpineLines(u32),
    DiscEdges,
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
    pub spine: Option<(f64, f64, f64)>,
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
                Edge::SpineLines(n) => {
                    if let Some((a, b, r)) = ship.spine {
                        for q in 0..n {
                            line(a, b, r + 3.0, (f64::from(q) + 0.5) / f64::from(n) * TAU, Hangs::Still, &mut put);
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
        for kind in [LampKind::White, LampKind::Amber, LampKind::Green, LampKind::Red] {
            if self.kinds.iter().filter(|k| k.kind == kind).count() != 1 {
                return Err(format!("kinds needs {kind:?} once"));
            }
        }
        if self.kinds.iter().any(|k| !(k.cd >= 0.0) || [k.color.0, k.color.1, k.color.2].iter().any(|v| !(0.0..=1.0).contains(v))) {
            return Err("a lamp's light must be 0 or more and its color 0 to 1".into());
        }
        if !(self.by_day >= 1.0) {
            return Err("by_day must be 1 or more".into());
        }
        // A ship has some 130 km of strings.
        if !(self.every_m >= 5.0) || self.strings.iter().any(|s| s.every_m.is_some_and(|m| !(m >= 5.0))) {
            return Err("every_m must be 5 or more, or there would be more lamps than anybody can draw".into());
        }
        if self.strings.iter().any(|s| s.cd.is_some_and(|c| !(c >= 0.0)) || matches!(s.along, Edge::SpineLines(0 | 361..))) {
            return Err("a string's light must be 0 or more, and its lines 1 to 360".into());
        }
        Ok(())
    }
}
