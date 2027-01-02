//! EACH ANIMAL OF THE RING'S HERDS, near you (2027-01-01; docs/design/ship-animals.md, rung 4). Which block a flock stands on is
//! told by the days (`ship_herds`); which blade of grass each of its animals has its mouth on is told here, by the clock.
//!
//! NOTHING IS SIMULATED OR SENT. Every animal has a patch of its own block, a few metres wide. It has its mouth down, lifts its head now and
//! then, and every three quarters of a minute it walks on to another spot of its patch, and the whole flock's patches drift over
//! the block. All of it is a sum of the animal's number and the time, so two people who stand at the same fence see the same
//! ewe lift her head, and nobody's computer counts more than the animals round them.

use humanity_ship::floor::Floor;
use humanity_ship::ship_gen::{CellKind, GenRules, RingPlan};

use crate::det_math;
use crate::ship_herds::ShipHerds;

/// How long an animal keeps to a spot, seconds, and how fast it walks to the next, metres a second.
const SPOT_S: f64 = 46.0;
const PACE: f32 = 0.45;
/// Seconds it takes to turn round before it walks, and to lift or lower its head.
const TURN_S: f32 = 1.3;
const HEAD_S: f32 = 1.4;
/// An animal's patch of grass is its own length and this much more at the least, and so large at the most, metres across, and that far
/// from a fence.
const PATCH_M: (f32, f32) = (1.8, 7.0);
const FENCE_M: f32 = 1.6;

/// The grass cells of a ring's sections, block by block.
#[derive(Debug, Clone, Default)]
pub struct Fields {
    /// A section's blocks, a block's cells: the plan's metres along the ring, and the column.
    sections: Vec<Vec<Vec<(f64, u64)>>>,
    /// A cell's size along the ring and round it.
    cell: (f32, f32),
}

/// An animal as it stands at a moment.
#[derive(Debug, Clone, PartialEq)]
pub struct Grazer {
    pub creature: String,
    /// Its number, the same for everybody.
    pub key: u32,
    /// Where its feet are, the ring floor's metres, and the way it faces (0 looks to +z).
    pub at: (f32, f32),
    pub yaw: f32,
    /// How far it has come to this spot, how much it walks (0 to 1), how far its head is down, and where it looks (-1 to 1).
    pub walked_m: f32,
    pub walks: f32,
    pub low: f32,
    pub turned: f32,
    /// The ground it may step aside on: its cell inside the fences, from corner to corner.
    pub yard: ((f32, f32), (f32, f32)),
}

/// When: the world's days, which say on which block, and the seconds everybody's clock shows.
#[derive(Debug, Clone, Copy)]
pub struct Now {
    pub days: f64,
    pub seconds: f64,
}

/// A whole number's share of 0 to 1, as even as any.
fn dice(key: u32, n: u64) -> f32 {
    let mut h = u64::from(key).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ n.wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    h = (h ^ (h >> 32)).wrapping_mul(0xD6E8_FEB8_6659_FD93);
    ((h >> 40) as f32) / (1u64 << 24) as f32
}

fn ease(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// An animal's own ground in its cell: the patch's corner and side, metres from the cell's corner.
struct Patch {
    key: u32,
    at: (f32, f32),
    side: f32,
    /// How long the animal is: it keeps half of that from the patch's edge, so that no two stand in one another.
    long: f32,
    /// How far the patches of this cell may drift round the ring.
    drift: f32,
}

impl Patch {
    /// Its spot number `k`.
    fn spot(&self, k: i64) -> (f32, f32) {
        let n = k as u64;
        let edge = self.long * 0.5;
        let own = self.side - self.long;
        // The flock goes up and down its block in some two hours.
        let over = self.drift * (0.5 - 0.5 * det_math::cos((k as f64 * SPOT_S / 7000.0) * std::f64::consts::TAU) as f32);
        (self.at.0 + edge + own * dice(self.key, n.wrapping_mul(2)), self.at.1 + over + edge + own * dice(self.key, n.wrapping_mul(2) | 1))
    }

    /// The animal at `seconds`, metres from its cell's corner.
    fn stands(&self, creature: &str, seconds: f64) -> Grazer {
        let own = seconds + f64::from(dice(self.key, u64::MAX)) * SPOT_S;
        let k = (own / SPOT_S).floor() as i64;
        let t = (own - k as f64 * SPOT_S) as f32;
        let (before, from, to) = (self.spot(k - 2), self.spot(k - 1), self.spot(k));
        let way = |a: (f32, f32), b: (f32, f32)| (b.0 - a.0, b.1 - a.1);
        let (was, is) = (way(before, from), way(from, to));
        let long = (is.0 * is.0 + is.1 * is.1).sqrt();
        let (was, is) = (det_math::atan2(was.0, was.1), det_math::atan2(is.0, is.1));
        let round = std::f32::consts::TAU;
        let off = (is - was + round * 0.5).rem_euclid(round) - round * 0.5;
        let there = TURN_S + long / PACE;
        let walked_m = ((t - TURN_S) * PACE).clamp(0.0, long);
        let share = if long > 0.0 { walked_m / long } else { 1.0 };
        let walks = ease((t - TURN_S) / 0.4) * ease((there - t) / 0.4 + 0.2);
        // Its mouth goes down when it has come, comes up before it walks on, and once in between, to look round.
        let last = SPOT_S as f32;
        let up = there + 6.0 + (last - there - 16.0).max(0.0) * dice(self.key, k as u64 ^ 0x55);
        let for_s = 2.0 + 4.0 * dice(self.key, k as u64 ^ 0xAA);
        let down = ease((t - there - 0.6) / HEAD_S) * ease((last - t) / HEAD_S);
        let looks = ease((t - up) / HEAD_S) * ease((up + for_s + 2.0 * HEAD_S - t) / HEAD_S);
        Grazer {
            creature: creature.to_string(),
            key: self.key,
            at: (from.0 + (to.0 - from.0) * share, from.1 + (to.1 - from.1) * share),
            yaw: was + off * ease(t / TURN_S),
            walked_m,
            walks: if (TURN_S..there + 0.1).contains(&t) { walks } else { 0.0 },
            low: down * (1.0 - looks),
            turned: looks * (dice(self.key, k as u64 ^ 0x33) * 2.0 - 1.0),
            yard: ((0.0, 0.0), (0.0, 0.0)),
        }
    }
}

impl Fields {
    /// The grass of `ring` for the sections of `rules`.
    pub fn of(ring: &RingPlan, rules: &GenRules) -> Self {
        let g = &ring.grid;
        let per = (g.cells_around / g.blocks.max(1)).max(1);
        let mut sections = vec![vec![Vec::new(); g.blocks as usize]; rules.sections.len()];
        for ((row, col), kind) in g.cell_kinds(rules) {
            let CellKind::Grass(s) = kind else { continue };
            if let Some(block) = sections.get_mut(s).and_then(|s| s.get_mut((col / per) as usize)) {
                block.push((ring.x0 + g.row_x(rules, row), col));
            }
        }
        Fields { sections, cell: (rules.grid.cell_along_m as f32, rules.grid.cell_around_m as f32) }
    }

    /// The animals of `herds` within `within` metres of `eye` (the ring floor's x and z). `long` says how long a creature is, metres.
    pub fn near(&self, herds: &ShipHerds, floor: &Floor, now: Now, (eye, within): ((f32, f32), f32), long: impl Fn(&str) -> f32) -> Vec<Grazer> {
        let mut out = Vec::new();
        let round = floor.round_m() as f32;
        for (s, (section, blocks)) in herds.data.sections.iter().zip(&self.sections).enumerate() {
            for (h, herd) in section.herds.iter().enumerate() {
                let longest = herd.animals.iter().map(|a| long(&a.creature)).fold(0.0, f32::max);
                let heads = herd.animals.iter().map(|a| a.heads).sum::<f64>() / herd.flocks.max(1) as f64;
                for (f, block) in herd.stands(blocks.len() as u64, now.days).into_iter().enumerate() {
                    let cells = &blocks[block as usize];
                    for (n, &(row_x, col)) in cells.iter().enumerate() {
                        let corner = floor.cell_corner(row_x, col).as_vec3();
                        // The ring is round: the way to it that is shorter.
                        let z = corner.z + ((eye.1 - corner.z) / round).round() * round;
                        let past = |lo: f32, size: f32, v: f32| (lo - v).max(v - lo - size).max(0.0);
                        let (dx, dz) = (past(corner.x, self.cell.0, eye.0), past(z, self.cell.1, eye.1));
                        if dx * dx + dz * dz > within * within {
                            continue;
                        }
                        let share = |n: usize| (heads * n as f64 / cells.len() as f64).round() as u32;
                        let place = [s, h, f, n].into_iter().fold(7u32, |key, v| key.wrapping_mul(1009).wrapping_add(v as u32));
                        for (i, patch) in self.patches(place, share(n + 1) - share(n), longest).into_iter().enumerate() {
                            let mut g = patch.stands(kind(&herd.animals, share(n) + i as u32, heads), now.seconds);
                            g.at = (corner.x + g.at.0, z + g.at.1);
                            let edge = longest * 0.5;
                            g.yard = ((corner.x + edge, z + edge), (corner.x + self.cell.0 - edge, z + self.cell.1 - edge));
                            out.push(g);
                        }
                    }
                }
            }
        }
        out
    }

    /// The patches of `many` animals in one cell: side by side, and none over a fence however far they drift.
    fn patches(&self, place: u32, many: u32, long: f32) -> Vec<Patch> {
        let (wide, deep) = (self.cell.0 - 2.0 * FENCE_M, self.cell.1 - 2.0 * FENCE_M);
        let least = long + PATCH_M.0;
        if many == 0 || wide < least || deep < least {
            return Vec::new();
        }
        // Over half of the cell, so that they keep together and have somewhere to go.
        let side = (wide * deep * 0.55 / many as f32).sqrt().clamp(least, PATCH_M.1.max(least));
        let across = ((wide / side) as u32).max(1);
        let side = (wide / across as f32).min(PATCH_M.1.max(least));
        let rows = many.div_ceil(across);
        let drift = (deep - rows as f32 * side).max(0.0);
        (0..many)
            .map(|i| Patch { key: place.wrapping_mul(4099).wrapping_add(i), at: (FENCE_M + (i % across) as f32 * side, FENCE_M + (i / across) as f32 * side), side, long, drift })
            .filter(|p| p.at.1 + p.side <= self.cell.1)
            .collect()
    }
}

/// Which kind a flock's animal number `i` of `heads` is: every kind spread evenly through it.
fn kind(animals: &[crate::ship_herds::Heads], i: u32, heads: f64) -> &str {
    let all: f64 = animals.iter().map(|a| a.heads).sum();
    let at = (f64::from(i) * 0.618_033_988_75).fract() * all;
    let mut sum = 0.0;
    let found = animals.iter().find(|a| {
        sum += a.heads;
        at < sum
    });
    debug_assert!(heads > 0.0);
    found.or(animals.last()).map_or("", |a| &a.creature)
}

#[cfg(test)]
#[path = "ship_flock_tests.rs"]
mod tests;
