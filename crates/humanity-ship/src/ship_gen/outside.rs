//! WHAT A SHIP LOOKS LIKE FROM OUTSIDE, as one small mesh: a plan's parts that can be seen from space, each with as many
//! faces as show from a few tens of kilometres off (docs/design/ship-generator.md 12.4, the nearest of the ships out there).
//!
//! The zone view draws the ship you are aboard from the same plan, with its materials, in patches that split as you come
//! near (shell.rs). This is for the ships you only ever look at: under 60,000 triangles, made once.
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
    /// Its [`Look`]; the ring it turns with, counted from the stern from 1, or 0 for what stands still.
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
            what: [self.look as u8, self.ring, 0, 0],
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
    /// The outside of `plan`. Its glass is left out: from this far off a roof is what stands under it.
    pub fn of(plan: &ShipPlan) -> Outside {
        let (Some(first), Some(last)) = (plan.rings.first(), plan.rings.last()) else { return Outside::default() };
        let mut m = Maker { out: Outside::default(), middle: (first.x0 + last.x1) / 2.0, look: Look::Hull, ring: 0 };
        let closed = plan.parts.iter().any(|p| p.role == "end_cap");
        for part in &plan.parts {
            let ring = plan.rings.iter().position(|r| part.id.strip_prefix(r.id.as_str()).is_some_and(|rest| rest.starts_with('.')));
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
        m.out
    }

    pub fn triangles(&self) -> usize {
        self.indices.len() / 3
    }

    pub fn bytes(&self) -> usize {
        std::mem::size_of_val(self.corners.as_slice()) + std::mem::size_of_val(self.indices.as_slice())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fleet::TestFleet;
    use crate::ship_gen::{generate, GenData};

    /// Every ship the test fleet can have, from outside: small enough to have six of, in one piece about the middle of its
    /// rings, with faces that look away from the hull and every ring's own number on what turns with it.
    #[test]
    fn a_ship_from_outside_is_small_and_whole() {
        let dir = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
        let (fleet, data) = (TestFleet::load(dir).unwrap(), GenData::load(dir).unwrap());
        let mut most = 0;
        for order in fleet.every_order() {
            let plan = generate("near", &order, &data.rules, &data.bow);
            let mesh = Outside::of(&plan);
            let what = format!("{:?}, {} cars, {:?}", order.size, order.cars, order.shape);
            assert!(mesh.triangles() > 1000 && mesh.triangles() < 60_000, "{what}: {} triangles", mesh.triangles());
            assert!(mesh.bytes() < 5_000_000, "{what}: {} bytes", mesh.bytes());
            most = most.max(mesh.triangles());
            assert!(mesh.indices.iter().all(|&i| (i as usize) < mesh.corners.len()));
            let ring = &plan.rings[0];
            let half = ((plan.rings.last().unwrap().x1 - ring.x0) / 2.0) as f32;
            let numbers: std::collections::BTreeSet<u8> = mesh.corners.iter().map(|c| c.what[1]).collect();
            assert_eq!(numbers.iter().copied().max(), Some(plan.rings.len() as u8), "{what}");
            for c in &mesh.corners {
                let r = c.at[1].hypot(c.at[2]);
                if c.what[1] > 0 {
                    assert!(c.at[0].abs() <= half + 1.5, "{what}: a ring's corner at {:?}, its half {half}", c.at);
                    // The first ring from the stern is the plan's last.
                    let own = &plan.rings[plan.rings.len() - c.what[1] as usize];
                    let mid = half - ((own.x0 + own.x1) / 2.0 - ring.x0) as f32;
                    assert!((c.at[0] - mid).abs() <= ((own.x1 - own.x0) / 2.0) as f32 + 1.5, "{what}: {:?} is not ring {}'s", c.at, c.what[1]);
                }
                // The hull's round side looks away from the axis.
                if c.what[0] == Look::Hull as u8 && r > ring.hull_radius_m as f32 && c.out[0] == 0 {
                    assert!(c.at[1] * f32::from(c.out[1]) + c.at[2] * f32::from(c.out[2]) > 0.0, "{what}: {c:?} looks inward");
                }
            }
            // What shines and what turns the light in is there when the order has it.
            let has = |look: Look| mesh.corners.iter().any(|c| c.what[0] == look as u8);
            assert_eq!(has(Look::Ground), order.shape.vaults().is_some(), "{what}");
            assert_eq!(has(Look::Mirror), order.head == crate::ship_gen::Head::Mast, "{what}");
        }
        println!("the largest has {most} triangles");
    }
}
