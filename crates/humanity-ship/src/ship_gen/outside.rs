//! WHAT A SHIP LOOKS LIKE FROM OUTSIDE, as one small mesh: a plan's parts that can be seen from space, each with as many
//! faces as show from a few tens of kilometres off (docs/design/ship-generator.md 12.4, the nearest of the ships out there).
//!
//! The zone view draws the ship you are aboard from the same plan, with its materials, in patches that split as you come
//! near (shell.rs). This is for the ships you only ever look at: under 60,000 triangles, made once.
//!
//! A SHIP WITH RINGS WITHIN RINGS is a plan for each pair of them, laid about one middle ([`Outside::nested`]); a disc out
//! alone is what stands still behind a plan's rings ([`Outside::disc`]).
//!
//! ITS AXES: x toward the bow, 0 in the middle of the rings; y and z across it. A ring's corners carry its number, so the
//! graphics card can turn it.

use std::f64::consts::{PI, TAU};

use glam::DVec3;

use super::fittings::{self, Quad};
use super::{mast, Shape, ShipPlan};
use crate::det_math;

/// What a face is, which is how it is lit.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
pub enum Look {
    /// The hull in its paint, with the lamps on it by night.
    Hull = 0,
    /// Bare steel: hubs, spokes, the mast, what stands on the disc.
    Steel = 1,
    /// The ground inside a ring, in the ring's own day.
    Ground = 2,
    /// What else the ring's day shines on: the spine, the gutters.
    Inside = 3,
    /// The mirror on the mast.
    Mirror = 4,
    /// The radiators.
    Radiator = 5,
}

/// A corner: 20 bytes.
#[repr(C)]
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corner {
    /// Metres, in the ship's axes.
    pub at: [f32; 3],
    /// The way out of the face, in 127ths.
    pub out: [i8; 4],
    /// Its [`Look`]; the ring it turns with, counted from the stern from 1, or 0 for what stands still; the size of that ring,
    /// as the caller numbers them.
    pub what: [u8; 4],
}

#[derive(Debug, Clone, PartialEq, Default)]
pub struct Outside {
    pub corners: Vec<Corner>,
    pub indices: Vec<u32>,
}

/// How many flat sides a circle gets: enough that its middle stands 3 m in from the true one at most, 16 to 128.
fn sides(radius_m: f64) -> u32 {
    (PI * (radius_m / 6.0).sqrt()).ceil().clamp(16.0, 128.0) as u32
}

struct Maker {
    out: Outside,
    /// Where the middle of the rings is in the plan's own frame.
    middle: f64,
    look: Look,
    ring: u8,
    tier: u8,
}

/// Which of a plan's parts go into the mesh.
#[derive(Clone, Copy, PartialEq)]
enum Take {
    All,
    /// What turns with the rings.
    Rings,
    Disc,
}

impl Maker {
    /// From the plan's frame, whose x goes aft, to the ship's axes: half a turn about the way up.
    fn turned(v: DVec3) -> DVec3 {
        DVec3::new(-v.x, v.y, -v.z)
    }

    fn corner(&mut self, at: DVec3, out: DVec3) {
        let at = Self::turned(at - DVec3::X * self.middle);
        let n = (Self::turned(out).normalize_or_zero() * 127.0).round();
        self.out.corners.push(Corner {
            at: [at.x as f32, at.y as f32, at.z as f32],
            out: [n.x as i8, n.y as i8, n.z as i8, 0],
            what: [self.look as u8, self.ring, self.tier, 0],
        });
    }

    /// A band of faces all the way round, between two rows of `n` + 1 corners.
    fn round(&mut self, n: u32, corners: impl Fn(f64) -> [(DVec3, DVec3); 2]) {
        let first = self.out.corners.len() as u32;
        for i in 0..=n {
            for (at, out) in corners(TAU * f64::from(i) / f64::from(n)) {
                self.corner(at, out);
            }
        }
        for i in 0..n {
            let a = first + 2 * i;
            self.out.indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
        }
    }

    /// The side of a drum or a cone from `x0`, `r0` out, to `x1`, `r1` out; `way` 1 seen from outside, -1 from the axis.
    fn side(&mut self, (x0, r0): (f64, f64), (x1, r1): (f64, f64), way: f64) {
        let lean = DVec3::X * (r0 - r1) / (x1 - x0).abs().max(1e-9);
        self.round(sides(r0.max(r1)), |theta| {
            let o = radial(theta);
            let n = (o + lean) * way;
            [(DVec3::X * x0 + o * r0, n), (DVec3::X * x1 + o * r1, n)]
        });
    }

    /// A flat ring across the axis at `x`, facing `way` along it (1 aft).
    fn end(&mut self, x: f64, r_in: f64, r_out: f64, way: f64) {
        self.round(sides(r_out), |theta| [r_in, r_out].map(|r| (DVec3::X * x + radial(theta) * r, DVec3::X * way)));
    }

    fn solid(&mut self, (x0, x1): (f64, f64), (r_in, r_out): (f64, f64)) {
        self.side((x0, r_out), (x1, r_out), 1.0);
        self.end(x0, r_in, r_out, -1.0);
        self.end(x1, r_in, r_out, 1.0);
    }

    fn quads(&mut self, quads: Vec<Quad>) {
        for q in quads {
            let first = self.out.corners.len() as u32;
            for (at, out) in q.at.into_iter().zip(q.normals) {
                self.corner(at, out);
            }
            self.out.indices.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
        }
    }

    /// A bar from `r_in` to `r_out` out at `theta`, `width_m` across: its four long sides.
    fn bar(&mut self, (x0, x1): (f64, f64), (r_in, r_out): (f64, f64), theta: f64, width_m: f64) {
        let (o, s) = (radial(theta), radial(theta + PI / 2.0) * (width_m / 2.0));
        let at = |x: f64, k: f64, r: f64| DVec3::X * x + o * r + s * k;
        self.quads(
            [[(x0, -1.0), (x0, 1.0)], [(x0, 1.0), (x1, 1.0)], [(x1, 1.0), (x1, -1.0)], [(x1, -1.0), (x0, -1.0)]]
                .into_iter()
                .zip([-DVec3::X, s, DVec3::X, -s])
                .map(|([(xa, ka), (xb, kb)], n)| Quad { at: [at(xa, ka, r_in), at(xb, kb, r_in), at(xb, kb, r_out), at(xa, ka, r_out)], normals: [n.normalize_or_zero(); 4] })
                .collect(),
        );
    }
}

/// Out from the axis at `theta`, 0 straight down, as every part of a plan is counted.
fn radial(theta: f64) -> DVec3 {
    let (s, c) = det_math::sin_cos(theta);
    DVec3::new(0.0, -c, s)
}

impl Outside {
    /// The outside of a ship with these pairs of rings, the widest first, each with the number of its size and its plan. The
    /// first plan's disc, spine and mast are the ship's, and of the others only what turns is taken. Glass is left out:
    /// from this far off a roof is what stands under it.
    pub fn nested(plans: &[(u8, ShipPlan)]) -> Outside {
        let mut m = Maker::new();
        for (i, (tier, plan)) in plans.iter().enumerate() {
            m.tier = *tier;
            m.add(plan, if i == 0 { Take::All } else { Take::Rings });
        }
        m.out
    }

    /// The still disc of `plan` with what stands on it, about its own middle.
    pub fn disc(plan: &ShipPlan) -> Outside {
        let mut m = Maker::new();
        m.add(plan, Take::Disc);
        m.out
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(self.corners.as_slice()) + std::mem::size_of_val(self.indices.as_slice())
    }
}

impl Maker {
    fn new() -> Maker {
        Maker { out: Outside::default(), middle: 0.0, look: Look::Hull, ring: 0, tier: 0 }
    }

    fn add(&mut self, plan: &ShipPlan, take: Take) {
        let (Some(first), Some(last)) = (plan.rings.first(), plan.rings.last()) else { return };
        let m = self;
        m.middle = (first.x0 + last.x1) / 2.0;
        if take == Take::Disc {
            let Some(Shape::Ring { x0, x1, .. }) = plan.parts.iter().find(|p| p.role == "disc_frame").map(|p| &p.shape) else { return };
            m.middle = (x0 + x1) / 2.0;
        }
        let closed = plan.parts.iter().any(|p| p.role == "end_cap");
        for part in &plan.parts {
            if take == Take::Disc && !part.id.starts_with("stern_disc") {
                continue;
            }
            let ring = plan.rings.iter().position(|r| part.id.strip_prefix(r.id.as_str()).is_some_and(|rest| rest.starts_with('.')));
            if take == Take::Rings && ring.is_none() {
                continue;
            }
            m.ring = ring.map_or(0, |i| (plan.rings.len() - i).min(255) as u8);
            m.look = match part.role {
                "deck" if closed => continue,
                "deck" => Look::Ground,
                "spine" | "gutters" => Look::Inside,
                "turning_mirror" => Look::Mirror,
                "radiators" => Look::Radiator,
                "hull" | "shield" | "end_cap" | "edge_wall" | "still_shield" | "still_shield_fore" | "still_shield_aft" | "disc_frame" | "disc_water" | "skirt" | "collar" => Look::Hull,
                "hub_frame" | "docking_collars" | "spokes" | "spoke_lifts" | "spine_end" | "mast_cone" | "mast" | "mirror_collar" | "mirror_struts" | "jump_pole" | "observatory_base" | "observatory" | "locomotive_frame" | "coupler" => {
                    Look::Steel
                }
                _ if matches!(part.shape, Shape::Fittings { .. }) => Look::Steel,
                _ => continue,
            };
            match part.shape {
                Shape::Ring { x0, x1, r_in, r_out } => match part.role {
                    "deck" => m.side((x0, r_in), (x1, r_in), -1.0),
                    // On the end of a drum, a hand's breadth off it so the two do not fight.
                    "radiators" => {
                        let (x, way) = if ring.is_some_and(|i| x0 <= plan.rings[i].x0 + 1e-6) { (x0 - 1.0, -1.0) } else { (x1 + 1.0, 1.0) };
                        m.end(x, r_in, r_out, way);
                    }
                    "edge_wall" => {
                        m.solid((x0, x1), (r_in, r_out));
                        m.side((x0, r_in), (x1, r_in), -1.0);
                    }
                    _ => m.solid((x0, x1), (r_in, r_out)),
                },
                Shape::Cone { x0, x1, r0, r1, .. } => m.side((x0, r0), (x1, r1), 1.0),
                Shape::RingsAlong { x0, pitch_m, count, width_m, r_in, .. } => {
                    for k in 0..count {
                        let x = x0 + k as f64 * pitch_m;
                        m.side((x, r_in), (x + width_m, r_in), -1.0);
                    }
                }
                Shape::BarsAround { x0, x1, r_in, r_out, count, width_m } => {
                    for k in 0..count {
                        m.bar((x0, x1), (r_in, r_out), TAU * k as f64 / count as f64, width_m);
                    }
                }
                Shape::Leaning { x, r_in, r_out, thick_m, film } => {
                    for (back, way) in [(0.0, 1.0), (-thick_m, -1.0)] {
                        let n = mast::leaning_normal(film) * way;
                        m.round(sides(r_out), |theta| [r_in, r_out].map(|r| (mast::leaning_point(x + back, r, theta, film), n)));
                    }
                }
                Shape::Ball { x, radius_m, from, to } => {
                    for k in 0..8 {
                        let at = |i: i32| from + (to - from) * f64::from(i) / 8.0;
                        m.round(16, |theta| [at(k), at(k + 1)].map(|a| mast::ball_point(x, radius_m, a, theta)));
                    }
                }
                Shape::Struts { .. } => m.quads(mast::strut_sides(&part.shape, (0.0, TAU)).into_iter().map(Quad::flat).collect()),
                Shape::Fittings { .. } => m.quads(fittings::quads(&part.shape, (0.0, TAU))),
                _ => {}
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::TestFleet;
    use crate::ship_gen::{generate, GenData, Head};

    /// Every ship the test fleet can have, from outside: small enough to have six of, in one piece about the middle of its
    /// rings, with faces that look away from the hull and every ring's own number and size on what turns with it.
    #[test]
    fn a_ship_from_outside_is_small_and_whole() {
        let dir = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
        let data = GenData::load(dir).unwrap();
        let fleet = TestFleet::load(dir, &data.rules).unwrap();
        let mut plans = std::collections::HashMap::new();
        let mut most = (0, 0);
        for kind in fleet.every_kind() {
            let plans: Vec<(u8, ShipPlan)> = fleet
                .orders(kind, 0)
                .into_iter()
                .map(|(tier, order)| (tier as u8, plans.entry((tier, kind.length, kind.disc > 0, order.head == Head::Mast)).or_insert_with(|| generate("near", &order, &data.rules, &data.bow)).clone()))
                .collect();
            let mesh = if kind.pairs == 0 { Outside::disc(&plans[0].1) } else { Outside::nested(&plans) };
            assert!(mesh.triangles() > if kind.pairs == 0 { 100 } else { 1000 } && mesh.triangles() < 120_000, "{kind:?}: {} triangles", mesh.triangles());
            assert!(mesh.bytes() < 8_000_000, "{kind:?}: {} bytes", mesh.bytes());
            most = most.max((mesh.triangles(), mesh.bytes()));
            assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.corners.len()));
            if kind.pairs == 0 {
                let [near, far] = [f32::max, f32::min].map(|of| mesh.corners.iter().map(|c| c.at[0]).fold(0.0, of));
                assert!(mesh.corners.iter().all(|c| c.what[1] == 0) && (30.0..200.0).contains(&near) && far <= -30.0, "{kind:?} reaches from {near} to {far}");
                continue;
            }
            // Both rings of every pair, each about the same waist and no farther along than its own size is long.
            let turning: std::collections::BTreeSet<[u8; 2]> = mesh.corners.iter().filter(|c| c.what[1] > 0).map(|c| [c.what[2], c.what[1]]).collect();
            let want: std::collections::BTreeSet<[u8; 2]> = fleet.rings_of(kind).flat_map(|(tier, _)| [[tier as u8, 1], [tier as u8, 2]]).collect();
            assert_eq!(turning, want, "{kind:?}");
            for c in &mesh.corners {
                let r = c.at[1].hypot(c.at[2]);
                if c.what[1] > 0 {
                    let (tier, plan) = plans.iter().find(|(tier, _)| *tier == c.what[2]).unwrap();
                    let long = (plan.rings[0].x1 - plan.rings[0].x0) as f32;
                    let half = ((plan.rings[1].x1 - plan.rings[0].x0) / 2.0) as f32;
                    let from_waist = if c.what[1] == 1 { -c.at[0] } else { c.at[0] };
                    assert!(from_waist > half - long - 1.5 && from_waist < half + 1.5, "{kind:?}: a corner of ring {} of size {tier} at {:?}", c.what[1], c.at);
                }
                // The widest hull's round side looks away from the axis.
                if c.what[0] == Look::Hull as u8 && r > plans[0].1.rings[0].hull_radius_m as f32 && c.out[0] == 0 {
                    assert!(c.at[1] * f32::from(c.out[1]) + c.at[2] * f32::from(c.out[2]) > 0.0, "{kind:?}: {c:?} looks in");
                }
            }
        }
        println!("the largest: {} triangles, {} bytes", most.0, most.1);
    }
}
