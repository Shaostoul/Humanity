//! A ship plan's shell as surfaces the patch tree can draw (docs/design/ship-generator.md section 9,
//! rung 1; ship-geometry.md sections 2 and 7): the recipes the plan writes, in memory, never a file.
//!
//! WHAT BECOMES A SURFACE. Every part laid out as a solid of revolution (`Shape::Ring`: a hull, a
//! shield, an end cap, a hub, the floor's layers) gives its four faces: the inner and outer
//! cylinders and the two discs, each facing out of the solid. The cells of a ring give the homes'
//! band the same way, but for its floor, which faces the axis: people stand inside the band, on its
//! floor, and see it from above (2026-12-19). A band's roof gives one surface a few vaults wide, its gutters creases the
//! grid always keeps. The paths and the cores are rung 2's and are not drawn here.
//!
//! MEMBERS (rung 4, 2026-12-18). The parts whose roles data/ship/drums.ron's `members` names (a band
//! roof's ribs, gutters, columns and deep arches) are drawn as members at their real sizes: the
//! ribs round bars (since question 39, 2026-12-20), the rest box sections. Each is
//! one surface over its run's rectangle round and along (`SurfaceShape::Members`), and a patch of it
//! builds the members inside its own rectangle once it is fine (each side at most drums.ron's
//! `patches.member_side_per_width` times the members' width) and nothing before. A coarse patch's
//! error is the members' width, so the tree splits toward the eye only where they would be about
//! `split_px` pixels wide, never because a patch fills much of the view
//! (`PatchSurface::splits_by_angle`), and its empty patches do not count against the leaf budget
//! (`PatchSurface::draws`): a 0.3 m rib draws within about 230 m of the eye, a 2 m gutter
//! within about 1.5 km, and past that the roof's glass carries their lines in its own pattern
//! (data/ship/looks.ron). A member on a patch's far edge belongs to the next patch, so each is drawn
//! once. Rings round the axis are members too (`Member::Rings`: the gutters of vaults that run
//! round the ring, master plan 1.21); the cells' cores have no member form yet.
//!
//! THE FLOOR IS FLAT PLATES (2026-12-23, `crate::floor`; ship-generator.md section 11): one under each
//! cell and one under each cross path, from the grass down to the underside's floor. Their surfaces are
//! still the recipes' cylinders (`ShellSurface::ground`): a point of one is moved in from its circle to its
//! plate, 17 cm at most, and a patch with few enough joints in it has a line of its mesh on each, so near
//! the eye the ground is exactly flat under every home. Farther off it is drawn as the curve it makes.
//!
//! THE RING'S FRAME. Metres; x along the spin axis as the plan lays it out; the axis through the
//! origin; theta round it from straight down, so a point at radius r is (x, -r cos theta,
//! r sin theta). Theta 0 is the floor's lowest line, where the player's home stands from rung 2.
//! The engine places this frame in the ship's (`data/ship/drums.ron`).
//!
//! CUTAWAYS (section 6, "See inside"). Whole; Half, the side facing +z taken away so the cut plane
//! z = 0 shows every solid's profile, as the lineup's 2-D view does; Across, everything aft of one
//! place along the axis taken away, the cut showing each solid's ring of section. A cut face is a
//! surface like any other, so the tree draws it at the same cost.
//!
//! A PATCH'S MESH is built in f64 and written as f32 offsets from the patch's anchor (its bounding
//! sphere's centre), CLAUDE.md's planet-scale rule: a 7.8 km ring's patch keeps millimetres. Each
//! patch has a skirt, a strip turned into the solid along its edges, so the hairline gaps where a
//! fine patch meets a coarse one never show.
//!
//! CUTS (ship-geometry.md section 3: "a cut: a 2-D outline on a surface"). Each spoke lift passes
//! through its end cap and the cap's shield just outside the bearing, so each cap disc has one
//! opening a lift, the lift's width square. A patch a cut touches is triangulated exactly: every
//! triangle of its grid is clipped against the opening's rectangle in the disc's own plane, so the
//! hole's edge is straight and sharp at any depth of the tree, and the opening's four side walls are
//! surfaces of their own, through the plate. A ring's deck is cut the same way over every shaft that
//! goes down through it (`open_shafts`, 2026-12-22; shafts.rs finds them): the deck's faces are clipped
//! seen from straight above the plate it stands on, where a shaft is a rectangle, and the shaft's own
//! walls line the hole.
//!
//! A SAVE REBUILDS ONLY WHAT IT CHANGED (ship-geometry.md section 8). Each surface has a key made
//! from everything that shapes it (`surface_key`); when the files are read again, a patch whose
//! surface kept its key keeps its mesh, and only the changed surfaces' patches are built again
//! (engine/zone_view.rs).

use std::f64::consts::{PI, SQRT_2, TAU};

use glam::DVec3;
use humanity_core::surface_patches::{PatchKey, PatchSurface};
use humanity_core::vertex::Vertex;

use super::fittings::Quad;

use super::shafts::{closed_off, TallWall};
use super::{sizing, Shape, ShipPlan, VaultLayout};
use crate::det_math;
use crate::floor::{Floor, Pose};

/// How much of the ship is cut away.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Cutaway {
    Whole,
    /// The half facing +z taken away.
    Half,
    /// Everything at x past this taken away.
    Across { x: f64 },
}

/// Which face of its part a surface is, so the materials look can draw a part's faces differently
/// (data/ship/drums.ron's `skin` and `shows`): the water of a radiation shield is held in tanks, so
/// every face of it is the tanks' wall but where a cut opens it; a deck is soil on top and its steel
/// plate underneath.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
pub enum Face {
    /// The face towards the axis (a ring's inner cylinder): a deck's top, the floor people stand on.
    Inner,
    /// The face away from the axis (a ring's outer cylinder), and a roof, which is one sheet.
    Outer,
    /// A face across the axis at either end of a part (a disc or an annulus), and an opening's lined
    /// wall through one.
    Side,
    /// Where a cut takes the ship away (the half cut's plane, the across cut's end): what the part
    /// is made of shows there.
    Cut,
}

/// One surface's shape in the ring's frame. `u` and `v` run 0 to 1 over the whole surface.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum SurfaceShape {
    /// A straight line from (x0, r0) to (x1, r1) turned round the axis from theta0 to theta1: a
    /// cylinder (r0 == r1), a disc or annulus (x0 == x1), a cone between. u: theta; v: along the line.
    Revolved { x0: f64, r0: f64, x1: f64, r1: f64, theta0: f64, theta1: f64 },
    /// Vaults `first` to `last` (exclusive) of a roof of `count` round the ring, from x0 to x1.
    /// u: across the vaults; v: along x.
    Vaults { x0: f64, x1: f64, spring_r: f64, rise_m: f64, count: u64, first: u64, last: u64 },
    /// One vault of a roof whose vaults run round the ring (master plan 1.21): its arch springs at
    /// `spring_a` and `spring_b` along the axis (gutters at radius `spring_r`, rising `rise_m` at
    /// its middle), drawn from x0 to x1 (an across cut can stop it short) and theta0 to theta1 round.
    /// u: round; v: along x.
    RoundVault { spring_a: f64, spring_b: f64, x0: f64, x1: f64, spring_r: f64, rise_m: f64, theta0: f64, theta1: f64 },
    /// The first ring's glass front wall (master plan 1.21): from `r_in` to `r_out` out from the axis,
    /// meeting the ring at `x` and bowed `bow_m` toward the bow (-x) at its middle.
    /// u: round; v: out from the axis.
    FrontGlass { x: f64, r_in: f64, r_out: f64, bow_m: f64, theta0: f64, theta1: f64 },
    /// A plate leaning 45 degrees over the axis (mast.rs), or a rim of one: from `r0` to `r1` out from
    /// the axis and `d0` to `d1` aft of the plate's face, its middle at `x`, its face looking halfway
    /// between aft and `film`. A face has d0 = d1, a rim r0 = r1. u: round; v: along the rest.
    Leaning { x: f64, r0: f64, r1: f64, d0: f64, d1: f64, film: f64, theta0: f64, theta1: f64 },
    /// Part of a ball round `x` on the axis, `from` to `to` radians round it from dead ahead (-x).
    /// u: round the axis; v: from ahead.
    Ball { x: f64, r: f64, from: f64, to: f64, theta0: f64, theta1: f64 },
    /// A flat rectangle on the half cut's plane (z = 0), above the axis (`up`) or below it.
    /// u: along x; v: out from the axis.
    Flat { x0: f64, x1: f64, r0: f64, r1: f64, up: bool },
    /// The side walls of one end cap's openings through its plate: `Shell::walls[first..last]`, flat
    /// quads each facing into its opening. Drawn whole as one patch (flat faces need no splitting),
    /// so a cap's openings cost the tree one root; `Shell` builds and bounds it, not `point`.
    Walls { first: usize, last: usize },
    /// A run of members (`Member`) from x0 to x1 along and theta0 to theta1 round, its patches
    /// building the members inside them once each side is at most `side_m` (`Shell` builds and
    /// bounds it). u: round; v: along x.
    /// `error_m`: a patch too coarse to build them is out by this much, which is what sets how
    /// far off they are drawn: their width, times how much sooner than the patches' own line.
    Members { x0: f64, x1: f64, theta0: f64, theta1: f64, side_m: f64, error_m: f64, member: Member },
}

/// One run of members, box sections in the ring's frame (rung 4). Theta 0 is straight down, the
/// floor's lowest line, where the first of every run round stands (a gutter over the first cross
/// path, `Shape::BarsAround` and `Shape::Posts`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Member {
    /// Arches `width_m` across and `depth_m` deep, one every `pitch_m` from `first_m` (the first's
    /// near side), each arching over every vault of a roof laid out as `layout` (springing at
    /// `spring_r`, rising `rise_m`), `gap_m` out from the glass toward the axis: the panes hang
    /// under their ribs (master plan 3.21.3). Vaults that run along the axis carry arches standing
    /// along it, measured along; vaults that run round carry arches standing round it, measured
    /// round at `spring_r` from straight down (master plan 1.21). `round`: a round bar `width_m`
    /// across (`ROUND_SIDES` faces with normals round it), else a box.
    Arches { first_m: f64, pitch_m: f64, count: u64, width_m: f64, depth_m: f64, round: bool, gap_m: f64, spring_r: f64, rise_m: f64, layout: VaultLayout },
    /// `count` rings round the axis, each `width_m` along it, `pitch_m` apart from `x0` (the
    /// first's fore face), from `r_in` to `r_out` out from the axis: the gutters of vaults that run
    /// round the ring.
    Rings { x0: f64, pitch_m: f64, count: u64, width_m: f64, r_in: f64, r_out: f64 },
    /// `count` bars evenly round, each along the whole run, `width_m` across, from `r_in` to
    /// `r_out` out from the axis: gutters, spokes.
    Bars { count: u64, width_m: f64, r_in: f64, r_out: f64 },
    /// Posts `width_m` square from `r_in` to `r_out`, `count_around` evenly round from `phase` and
    /// `count_along` along, `pitch_m` apart, the first centred on `x0`: a band roof's columns.
    Posts { x0: f64, pitch_m: f64, count_along: u64, count_around: u64, phase: f64, width_m: f64, r_in: f64, r_out: f64 },
    /// The glass front wall's upright bars, round, `width_m` across, one every `pitch_m` round at
    /// `r_out` (the grass) from straight down, each following the bowed glass (`Shape::FrontGlass`)
    /// `gap_m` outside it.
    FrontBars { x: f64, r_in: f64, r_out: f64, bow_m: f64, pitch_m: f64, count: u64, width_m: f64, gap_m: f64 },
    /// The observatory's round bars, `width_m` across, along the edges of a ball of triangles
    /// (`mast::ball_edges` for `cuts`), their middles `r` from `x`, as far as `to` radians round from dead
    /// ahead. Each belongs to the patch its own middle is in.
    BallBars { x: f64, r: f64, to: f64, cuts: u64, width_m: f64 },
}

/// How far a straight piece of a rib may stray from its arch, metres: under the gap it stands off the
/// glass by, so a piece never dips into the panes.
const ARCH_TOL_M: f64 = 0.02;

/// The faces round a round rib: eight, each normal turned toward its neighbours', so it shades as a
/// cylinder (a 0.38 m bar draws within about 300 m of the eye, where eight faces show no corner).
const ROUND_SIDES: usize = 8;

impl Member {
    /// Its width across, metres: a coarse patch's error, and what sets how fine a patch must be.
    pub fn width_m(&self) -> f64 {
        match *self {
            Member::Arches { width_m, .. } | Member::Bars { width_m, .. } | Member::Posts { width_m, .. } | Member::Rings { width_m, .. } | Member::FrontBars { width_m, .. } | Member::BallBars { width_m, .. } => width_m,
        }
    }

    /// How far past its patch a member may stand, metres: its width (one on the patch's edge), and
    /// for a front bar the gap it stands off the glass it follows as well.
    fn pad_m(&self) -> f64 {
        match *self {
            Member::FrontBars { width_m, gap_m, .. } => gap_m + width_m,
            // Half of its longest edge: an edge of the solid is 1.11 radians, a cut one a fifth more at most.
            Member::BallBars { r, cuts, width_m, .. } => width_m + 0.7 * r / cuts.max(1) as f64,
            _ => self.width_m(),
        }
    }

    /// The radii it reaches: (nearest the axis, farthest from it).
    pub fn radii(&self) -> (f64, f64) {
        match *self {
            Member::Arches { depth_m, gap_m, spring_r, rise_m, .. } => (spring_r - rise_m - gap_m - depth_m, spring_r),
            Member::Bars { r_in, r_out, .. } | Member::Posts { r_in, r_out, .. } | Member::Rings { r_in, r_out, .. } | Member::FrontBars { r_in, r_out, .. } => (r_in, r_out),
            Member::BallBars { r, width_m, .. } => (0.0, r + width_m / 2.0),
        }
    }

    /// Theta of the `k`th of `count` evenly round, the first at theta 0.
    fn round_at(k: u64, count: u64) -> f64 {
        k as f64 / count.max(1) as f64 * TAU
    }

    /// Build the members inside the patch from theta `t` and x `x` (each from, to, and whether
    /// "to" is the run's own end, which then counts as inside) into `mesh`; `run` is the run's
    /// own x0 and x1, where a bar's ends are closed.
    fn build(&self, mesh: &mut MemberMesh, t: (f64, f64, bool), x: (f64, f64, bool), run: (f64, f64)) {
        let (ta, tb, t_end) = t;
        let (xa, xb, x_end) = x;
        let in_t = |th: f64| th >= ta - 1e-12 && (th < tb - 1e-12 || (t_end && th <= tb + 1e-12));
        let in_x = |xx: f64| xx >= xa - 1e-9 && (xx < xb - 1e-9 || (x_end && xx <= xb + 1e-9));
        // Out from the axis and round it at theta.
        let dirs = |th: f64| {
            let (s, c) = det_math::sin_cos(th);
            (DVec3::new(0.0, -c, s), DVec3::new(0.0, s, c))
        };
        match *self {
            Member::Bars { count, width_m, r_in, r_out } => {
                for k in 0..count {
                    let th = Self::round_at(k, count);
                    if !in_t(th) {
                        continue;
                    }
                    let (d, w) = dirs(th);
                    let o = DVec3::new(xa, 0.0, 0.0) + d * r_in - w * (width_m / 2.0);
                    // Its ends closed only at the run's own ends (a patch edge between them is open
                    // to the next patch's piece).
                    let faces = [xa <= run.0 + 1e-9, xb >= run.1 - 1e-9, true, true, true, true];
                    mesh.cuboid(o, DVec3::X * (xb - xa), d * (r_out - r_in), w * width_m, faces);
                }
            }
            Member::Posts { x0, pitch_m, count_along, count_around, phase, width_m, r_in, r_out } => {
                let first = (((xa - x0) / pitch_m).ceil().max(0.0)) as u64;
                for j in first..count_along {
                    let xc = x0 + j as f64 * pitch_m;
                    if !in_x(xc) {
                        if xc > xb {
                            break;
                        }
                        continue;
                    }
                    for k in 0..count_around {
                        let th = (Self::round_at(k, count_around) + phase).rem_euclid(std::f64::consts::TAU);
                        if !in_t(th) {
                            continue;
                        }
                        let (d, w) = dirs(th);
                        let o = DVec3::new(xc - width_m / 2.0, 0.0, 0.0) + d * r_in - w * (width_m / 2.0);
                        // Its four sides: its top meets the gutter, its foot the floor.
                        mesh.cuboid(o, DVec3::X * width_m, d * (r_out - r_in), w * width_m, [true, true, false, false, true, true]);
                    }
                }
            }
            Member::Rings { x0, pitch_m, count, width_m, r_in, r_out } => {
                let first = (((xa - x0) / pitch_m.max(1e-9)).ceil().max(0.0)) as u64;
                // Round the patch's turn in steps short enough that a straight piece strays under
                // ARCH_TOL_M from the ring's outer circle.
                let step = 2.0 * (2.0 * ARCH_TOL_M / r_out.max(1.0)).sqrt();
                let n = ((tb - ta) / step).ceil().max(1.0) as usize;
                for j in first..count {
                    let fx = x0 + j as f64 * pitch_m;
                    if !in_x(fx) {
                        if fx > xb {
                            break;
                        }
                        continue;
                    }
                    let bx = fx + width_m;
                    let p = |d: DVec3, r: f64, x: f64| DVec3::X * x + d * r;
                    for i in 0..n {
                        let (t0, t1) = (ta + (tb - ta) * i as f64 / n as f64, ta + (tb - ta) * (i + 1) as f64 / n as f64);
                        let ((d0, _), (d1, _)) = (dirs(t0), dirs(t1));
                        // Metres round at its outer radius, for its texture.
                        let (s0, s1) = (mesh.wrap(t0 * r_out), mesh.wrap(t1 * r_out));
                        let h = r_out - r_in;
                        // Its face toward the axis, its face toward the floor, and its fore and aft
                        // faces.
                        mesh.quad([p(d0, r_in, fx), p(d1, r_in, fx), p(d1, r_in, bx), p(d0, r_in, bx)], [-d0, -d1, -d1, -d0], [(s0, 0.0), (s1, 0.0), (s1, width_m), (s0, width_m)]);
                        mesh.quad([p(d0, r_out, fx), p(d1, r_out, fx), p(d1, r_out, bx), p(d0, r_out, bx)], [d0, d1, d1, d0], [(s0, 0.0), (s1, 0.0), (s1, width_m), (s0, width_m)]);
                        mesh.quad([p(d0, r_in, fx), p(d1, r_in, fx), p(d1, r_out, fx), p(d0, r_out, fx)], [-DVec3::X; 4], [(s0, 0.0), (s1, 0.0), (s1, h), (s0, h)]);
                        mesh.quad([p(d0, r_in, bx), p(d1, r_in, bx), p(d1, r_out, bx), p(d0, r_out, bx)], [DVec3::X; 4], [(s0, 0.0), (s1, 0.0), (s1, h), (s0, h)]);
                    }
                }
            }
            Member::FrontBars { .. } => self.build_front_bars(mesh, (ta, tb, t_end), (xa, xb)),
            Member::BallBars { x: middle, r, to, cuts, width_m } => {
                let rad = width_m / 2.0;
                let step = 2.0 * (2.0 * ARCH_TOL_M * r).sqrt();
                let edge = PI * width_m / ROUND_SIDES as f64;
                for (a, b) in super::mast::ball_edges(cuts).into_iter().filter_map(|e| super::mast::edge_ahead(e, to)) {
                    let mid = (a + b).normalize();
                    if !in_x(middle + mid.x * r) || !in_t(det_math::atan2(mid.z, -mid.y).rem_euclid(TAU)) {
                        continue;
                    }
                    // Along the ball between its two ends, its cross-section's two ways: out of the ball,
                    // and across the plane the bar bends in.
                    let w = a.cross(b).normalize_or_zero();
                    let len = a.distance(b) * r;
                    let n = (len / step).ceil().max(1.0) as usize;
                    let at = |i: usize| (a + (b - a) * (i as f64 / n as f64)).normalize();
                    let round = |nn: DVec3, k: usize| {
                        let (sk, ck) = det_math::sin_cos(k as f64 / ROUND_SIDES as f64 * TAU);
                        nn * ck + w * sk
                    };
                    for i in 0..n {
                        let (n0, n1) = (at(i), at(i + 1));
                        let (c0, c1) = (DVec3::X * middle + n0 * r, DVec3::X * middle + n1 * r);
                        let (s0, s1) = (len * i as f64 / n as f64, len * (i + 1) as f64 / n as f64);
                        for k in 0..ROUND_SIDES {
                            let (a0, a1, b0, b1) = (round(n0, k), round(n1, k), round(n0, k + 1), round(n1, k + 1));
                            let (v0, v1) = (k as f64 * edge, (k + 1) as f64 * edge);
                            mesh.quad([c0 + a0 * rad, c1 + a1 * rad, c1 + b1 * rad, c0 + b0 * rad], [a0, a1, b1, b0], [(s0, v0), (s1, v0), (s1, v1), (s0, v1)]);
                        }
                    }
                }
            }
            Member::Arches { first_m, pitch_m, count, width_m, depth_m, round, gap_m, spring_r, rise_m, layout } => {
                let VaultLayout::Along { count: vaults } = layout else {
                    self.build_round_arches(mesh, (ta, tb, t_end), (xa, xb));
                    return;
                };
                let vault = TAU / vaults.max(1) as f64;
                let span = vault * spring_r;
                // Steps short enough that a straight piece strays under ARCH_TOL_M from its arch.
                let rho = sizing::vault_radius(span, rise_m);
                let step = 2.0 * (2.0 * ARCH_TOL_M * rho).sqrt();
                let per_vault = (span / step).ceil().max(2.0);
                let glass = |th: f64| {
                    let r = spring_r - vault_height(th / TAU * vaults as f64, spring_r, rise_m, vaults);
                    let (s, c) = det_math::sin_cos(th);
                    DVec3::new(0.0, -r * c, r * s)
                };
                let first = (((xa - first_m) / pitch_m).ceil().max(0.0)) as u64;
                for j in first..count {
                    let fx = first_m + j as f64 * pitch_m;
                    if !in_x(fx) {
                        if fx > xb {
                            break;
                        }
                        continue;
                    }
                    let bx = (fx + width_m).min(run.1);
                    if bx <= fx {
                        continue;
                    }
                    // Each vault's own arch between its gutters, inside the patch's turn.
                    let mut a = ta;
                    while a < tb - 1e-12 {
                        let b = (((a / vault) + 1e-9).floor() + 1.0) * vault;
                        let b = b.min(tb);
                        let n = (((b - a) / vault) * per_vault).ceil().max(1.0) as usize;
                        // Each step's point on the glass and its normal toward the axis, in the
                        // plane across the axis.
                        let pts: Vec<(DVec3, DVec3)> = (0..=n)
                            .map(|i| {
                                let th = a + (b - a) * i as f64 / n as f64;
                                let e = 1e-7;
                                let tan = glass((th + e).min(b)) - glass((th - e).max(a));
                                let p = glass(th);
                                let mut nrm = DVec3::new(0.0, -tan.z, tan.y).normalize_or_zero();
                                if nrm.dot(p) > 0.0 {
                                    nrm = -nrm;
                                }
                                (p, nrm)
                            })
                            .collect();
                        let at = |q: DVec3, xx: f64| DVec3::new(xx, q.y, q.z);
                        for i in 0..n {
                            let ((p0, n0), (p1, n1)) = (pts[i], pts[i + 1]);
                            // Metres round the arch at each end of the step, for its texture.
                            let (s0, s1) = (mesh.wrap((a + (b - a) * i as f64 / n as f64) * spring_r), mesh.wrap((a + (b - a) * (i + 1) as f64 / n as f64) * spring_r));
                            if round {
                                // A round bar: its centre line half its width beyond the gap, each
                                // face from one angle round it to the next (0 toward the axis), its
                                // texture's second coordinate metres round the bar.
                                let rad = width_m / 2.0;
                                let xc = fx + rad;
                                let (c0, c1) = (at(p0 + n0 * (gap_m + rad), xc), at(p1 + n1 * (gap_m + rad), xc));
                                let out = |nn: DVec3, k: usize| {
                                    let (sn, cs) = det_math::sin_cos(k as f64 / ROUND_SIDES as f64 * TAU);
                                    nn * cs + DVec3::X * sn
                                };
                                let edge = PI * width_m / ROUND_SIDES as f64;
                                for k in 0..ROUND_SIDES {
                                    let (a0, a1, b0, b1) = (out(n0, k), out(n1, k), out(n0, k + 1), out(n1, k + 1));
                                    let (v0, v1) = (k as f64 * edge, (k + 1) as f64 * edge);
                                    mesh.quad([c0 + a0 * rad, c1 + a1 * rad, c1 + b1 * rad, c0 + b0 * rad], [a0, a1, b1, b0], [(s0, v0), (s1, v0), (s1, v1), (s0, v1)]);
                                }
                                continue;
                            }
                            let (lo0, hi0) = (p0 + n0 * gap_m, p0 + n0 * (gap_m + depth_m));
                            let (lo1, hi1) = (p1 + n1 * gap_m, p1 + n1 * (gap_m + depth_m));
                            let w = bx - fx;
                            // Underneath (seen from the floor through the glass), on top (seen from
                            // space), and its fore and aft sides.
                            mesh.quad([at(lo0, fx), at(lo1, fx), at(lo1, bx), at(lo0, bx)], [-n0, -n1, -n1, -n0], [(s0, 0.0), (s1, 0.0), (s1, w), (s0, w)]);
                            mesh.quad([at(hi0, fx), at(hi1, fx), at(hi1, bx), at(hi0, bx)], [n0, n1, n1, n0], [(s0, 0.0), (s1, 0.0), (s1, w), (s0, w)]);
                            mesh.quad([at(lo0, fx), at(lo1, fx), at(hi1, fx), at(hi0, fx)], [-DVec3::X; 4], [(s0, 0.0), (s1, 0.0), (s1, depth_m), (s0, depth_m)]);
                            mesh.quad([at(lo0, bx), at(lo1, bx), at(hi1, bx), at(hi0, bx)], [DVec3::X; 4], [(s0, 0.0), (s1, 0.0), (s1, depth_m), (s0, depth_m)]);
                        }
                        a = b;
                    }
                }
            }
        }
    }
}

impl Member {
    /// The glass front wall's bars inside the patch from theta `ta` to `tb` (`t_end`: whether `tb`
    /// is the run's own end) and from x `xa` to `xb`. A bar bows out and back, so a patch that does
    /// not reach its farthest point holds two pieces of it, one above and one below; each ends
    /// exactly at the patch's edge, where the next patch's begins.
    fn build_front_bars(&self, mesh: &mut MemberMesh, (ta, tb, t_end): (f64, f64, bool), (xa, xb): (f64, f64)) {
        let Member::FrontBars { x, r_in, r_out, bow_m, pitch_m, count, width_m, gap_m } = *self else { return };
        if pitch_m <= 0.0 || r_out <= r_in || bow_m <= 0.0 {
            return;
        }
        let (half, mid) = ((r_out - r_in) / 2.0, (r_out + r_in) / 2.0);
        let rho = sizing::vault_radius(r_out - r_in, bow_m);
        // How far from its middle the glass still stands at least `h` ahead of the ring.
        let reach = |h: f64| {
            let k = h + rho - bow_m;
            (rho * rho - k * k).max(0.0).sqrt().min(half)
        };
        let (far, near) = (reach((x - xb).max(0.0)), reach((x - xa).max(0.0)));
        if far <= near + 1e-9 {
            return;
        }
        let pieces: Vec<(f64, f64)> = if near <= 1e-9 { vec![(-far, far)] } else { vec![(-far, -near), (near, far)] };
        // Steps short enough that a straight piece strays under ARCH_TOL_M from its arch.
        let step = 2.0 * (2.0 * ARCH_TOL_M * rho).sqrt();
        let rad = width_m / 2.0;
        let edge = PI * width_m / ROUND_SIDES as f64;
        let first = ((ta * r_out / pitch_m) - 1e-9).ceil().max(0.0) as u64;
        for j in first..count {
            let th = j as f64 * pitch_m / r_out;
            if th > tb + 1e-12 || (th >= tb - 1e-12 && !t_end) {
                break;
            }
            // Out from the axis and round it at the bar's angle; the arch's centre is inside the ring.
            let (sn, cs) = det_math::sin_cos(th);
            let (d, w) = (DVec3::new(0.0, -cs, sn), DVec3::new(0.0, sn, cs));
            for &(a, b) in &pieces {
                let n = ((b - a) / step).ceil().max(1.0) as usize;
                // Each step's point on the bar's middle line, the arch's normal away from the ring
                // there, and its metres up from the wall's top for the texture.
                let pts: Vec<(DVec3, DVec3, f64)> = (0..=n)
                    .map(|i| {
                        let y = a + (b - a) * i as f64 / n as f64;
                        let nrm = DVec3::X * -((rho * rho - y * y).max(0.0).sqrt() / rho) + d * (y / rho);
                        let glass = DVec3::X * (x - super::arch_height(y, r_out - r_in, bow_m)) + d * (mid + y);
                        (glass + nrm * (gap_m + rad), nrm, y + half)
                    })
                    .collect();
                for i in 0..n {
                    let ((c0, n0, s0), (c1, n1, s1)) = (pts[i], pts[i + 1]);
                    let out = |nn: DVec3, k: usize| {
                        let (sk, ck) = det_math::sin_cos(k as f64 / ROUND_SIDES as f64 * TAU);
                        nn * ck + w * sk
                    };
                    for k in 0..ROUND_SIDES {
                        let (a0, a1, b0, b1) = (out(n0, k), out(n1, k), out(n0, k + 1), out(n1, k + 1));
                        let (v0, v1) = (k as f64 * edge, (k + 1) as f64 * edge);
                        mesh.quad([c0 + a0 * rad, c1 + a1 * rad, c1 + b1 * rad, c0 + b0 * rad], [a0, a1, b1, b0], [(s0, v0), (s1, v0), (s1, v1), (s0, v1)]);
                    }
                }
            }
        }
    }

    /// The arches of vaults that run round the ring (master plan 1.21) inside the patch from theta
    /// `ta` to `tb` (`t_end`: whether `tb` is the run's own end, which then counts as inside) and
    /// from x `xa` to `xb`. Each stands at its own angle round, its centre `first_m` plus half its
    /// width plus a whole number of pitches round at `spring_r` from straight down, and runs along
    /// the axis over every vault in the plane of the axis and that angle.
    fn build_round_arches(&self, mesh: &mut MemberMesh, (ta, tb, t_end): (f64, f64, bool), (xa, xb): (f64, f64)) {
        let Member::Arches { first_m, pitch_m, count, width_m, depth_m, round, gap_m, spring_r, rise_m, layout } = *self else { return };
        let Some(springs) = layout.springs_along() else { return };
        if pitch_m <= 0.0 || spring_r <= 0.0 {
            return;
        }
        let centre = |j: u64| (first_m + width_m / 2.0 + j as f64 * pitch_m) / spring_r;
        let lo = ((ta * spring_r - first_m - width_m / 2.0) / pitch_m - 1e-9).ceil().max(0.0) as u64;
        // Metres along the axis for the texture, less whole UV_WRAP_M spans from the patch's start,
        // so they stay small in f32 and two patches side by side differ by whole spans only.
        let x_off = (xa / UV_WRAP_M).floor() * UV_WRAP_M;
        for j in lo..count {
            let th = centre(j);
            if th > tb + 1e-12 || (th >= tb - 1e-12 && !t_end) {
                break;
            }
            if th < ta - 1e-12 {
                continue;
            }
            // Out from the axis and round it at the arch's angle.
            let (sn, cs) = det_math::sin_cos(th);
            let (d, w) = (DVec3::new(0.0, -cs, sn), DVec3::new(0.0, sn, cs));
            for vault in springs.windows(2) {
                let (va, vb) = (vault[0], vault[1]);
                let (a, b) = (va.max(xa), vb.min(xb));
                if b <= a + 1e-9 {
                    continue;
                }
                let (span, mid) = (vb - va, (va + vb) / 2.0);
                // Steps short enough that a straight piece strays under ARCH_TOL_M from its arch.
                let step = 2.0 * (2.0 * ARCH_TOL_M * sizing::vault_radius(span, rise_m)).sqrt();
                let n = ((b - a) / step).ceil().max(1.0) as usize;
                let glass = |x: f64| DVec3::X * x + d * (spring_r - super::arch_height(x - mid, span, rise_m));
                // Each step's point on the glass, its normal toward the axis in the arch's plane,
                // and its metres along for the texture.
                let pts: Vec<(DVec3, DVec3, f64)> = (0..=n)
                    .map(|i| {
                        let x = a + (b - a) * i as f64 / n as f64;
                        let e = 1e-4;
                        let tan = glass((x + e).min(vb)) - glass((x - e).max(va));
                        let mut nrm = (DVec3::X * -tan.dot(d) + d * tan.x).normalize_or_zero();
                        if nrm.dot(d) > 0.0 {
                            nrm = -nrm;
                        }
                        (glass(x), nrm, x - x_off)
                    })
                    .collect();
                for i in 0..n {
                    let ((p0, n0, s0), (p1, n1, s1)) = (pts[i], pts[i + 1]);
                    if round {
                        // A round bar: its centre line half its width beyond the gap, each face
                        // from one angle round it to the next (0 toward the axis), its texture's
                        // second coordinate metres round the bar.
                        let rad = width_m / 2.0;
                        let (c0, c1) = (p0 + n0 * (gap_m + rad), p1 + n1 * (gap_m + rad));
                        let out = |nn: DVec3, k: usize| {
                            let (sk, ck) = det_math::sin_cos(k as f64 / ROUND_SIDES as f64 * TAU);
                            nn * ck + w * sk
                        };
                        let edge = PI * width_m / ROUND_SIDES as f64;
                        for k in 0..ROUND_SIDES {
                            let (a0, a1, b0, b1) = (out(n0, k), out(n1, k), out(n0, k + 1), out(n1, k + 1));
                            let (v0, v1) = (k as f64 * edge, (k + 1) as f64 * edge);
                            mesh.quad([c0 + a0 * rad, c1 + a1 * rad, c1 + b1 * rad, c0 + b0 * rad], [a0, a1, b1, b0], [(s0, v0), (s1, v0), (s1, v1), (s0, v1)]);
                        }
                        continue;
                    }
                    let h = w * (width_m / 2.0);
                    let (lo0, hi0) = (p0 + n0 * gap_m, p0 + n0 * (gap_m + depth_m));
                    let (lo1, hi1) = (p1 + n1 * gap_m, p1 + n1 * (gap_m + depth_m));
                    // Underneath (seen from the floor through the glass), on top (seen from space),
                    // and its two sides round.
                    mesh.quad([lo0 - h, lo1 - h, lo1 + h, lo0 + h], [-n0, -n1, -n1, -n0], [(s0, 0.0), (s1, 0.0), (s1, width_m), (s0, width_m)]);
                    mesh.quad([hi0 - h, hi1 - h, hi1 + h, hi0 + h], [n0, n1, n1, n0], [(s0, 0.0), (s1, 0.0), (s1, width_m), (s0, width_m)]);
                    mesh.quad([lo0 - h, lo1 - h, hi1 - h, hi0 - h], [-w; 4], [(s0, 0.0), (s1, 0.0), (s1, depth_m), (s0, depth_m)]);
                    mesh.quad([lo0 + h, lo1 + h, hi1 + h, hi0 + h], [w; 4], [(s0, 0.0), (s1, 0.0), (s1, depth_m), (s0, depth_m)]);
                }
            }
        }
    }
}

/// A member patch's mesh as it is built: f32 offsets from its anchor (ring frame).
struct MemberMesh {
    anchor: DVec3,
    /// Whole `UV_WRAP_M` spans taken off the metres round, chosen once a patch.
    off: f64,
    vertices: Vec<Vertex>,
    indices: Vec<u32>,
}

impl MemberMesh {
    /// Metres round, less the patch's whole spans.
    fn wrap(&self, m: f64) -> f64 {
        m - self.off
    }

    /// A quad, its corners in order round it either way, facing `n` (each corner's normal), with
    /// each corner's texture coordinates in metres.
    fn quad(&mut self, p: [DVec3; 4], n: [DVec3; 4], uv: [(f64, f64); 4]) {
        let base = self.vertices.len() as u32;
        for k in 0..4 {
            self.vertices.push(vertex(p[k] - self.anchor, n[k], uv[k].0, uv[k].1));
        }
        let front = (p[1] - p[0]).cross(p[2] - p[0]).dot(n[0] + n[2]) >= 0.0;
        if front {
            self.indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
        } else {
            self.indices.extend_from_slice(&[base, base + 2, base + 1, base, base + 3, base + 2]);
        }
    }

    /// A straight box with corners `o + a i + b j + c k` (i, j, k each 0 or 1), the faces `faces`
    /// says of its six (-a, +a, -b, +b, -c, +c), each facing out, its texture in metres along its
    /// own two sides.
    fn cuboid(&mut self, o: DVec3, a: DVec3, b: DVec3, c: DVec3, faces: [bool; 6]) {
        let sides = [(a, b, c), (b, c, a), (c, a, b)];
        for (axis, &(n, e1, e2)) in sides.iter().enumerate() {
            let out = n.normalize_or_zero();
            let (l1, l2) = (e1.length(), e2.length());
            for (far, sign) in [(false, -1.0), (true, 1.0)] {
                if !faces[axis * 2 + far as usize] {
                    continue;
                }
                let base = if far { o + n } else { o };
                let nn = out * sign;
                self.quad([base, base + e1, base + e1 + e2, base + e2], [nn; 4], [(0.0, 0.0), (l1, 0.0), (l1, l2), (0.0, l2)]);
            }
        }
    }
}

/// An opening through a surface (ship-geometry.md section 3): a rectangle in the plane the surface is
/// clipped in (`flattened`), `h` long along `out` and `w` across it. Through an end cap's discs it is a
/// spoke lift's passage, just outside the bearing, in the disc's own plane (y, z), `out` being out from
/// the axis; through a ring's deck it is a shaft's, seen from above in ship metres (x, z).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    pub mid: (f64, f64),
    pub out: (f64, f64),
    pub w: f64,
    pub h: f64,
    /// A shaft's: from the plan's metres to the floor laid flat, where it stands. None through a disc.
    pub from: Option<Pose>,
}

impl Cut {
    /// A place (ring frame) in the plane the opening is given in.
    fn flattened(&self, p: DVec3) -> (f64, f64) {
        match &self.from {
            Some(from) => {
                let q = from.point(p);
                (q.x, q.z)
            }
            None => (p.y, p.z),
        }
    }

    /// Whether the opening may reach the place: anywhere on a disc, and of a ring's deck the half under
    /// the axis as the shaft stands, for seen from above the half overhead lies on it.
    fn reaches(&self, p: DVec3) -> bool {
        self.from.is_none_or(|from| from.point(p).y < from.off.y)
    }

    /// Its middle, and its unit directions along `h` and along `w`.
    fn frame(&self) -> ((f64, f64), (f64, f64), (f64, f64)) {
        (self.mid, self.out, (self.out.1, -self.out.0))
    }

    /// Its four sides as half-planes `n . p <= d`, a point inside the opening when all four hold.
    fn sides(&self) -> [((f64, f64), f64); 4] {
        let ((cy, cz), (ry, rz), (ty, tz)) = self.frame();
        let along = |ny: f64, nz: f64, half: f64| ((ny, nz), ny * cy + nz * cz + half);
        [along(ry, rz, self.h / 2.0), along(-ry, -rz, self.h / 2.0), along(ty, tz, self.w / 2.0), along(-ty, -tz, self.w / 2.0)]
    }

    /// Whether a point of its plane is inside the opening.
    pub fn inside(&self, y: f64, z: f64) -> bool {
        self.sides().iter().all(|((ny, nz), d)| ny * y + nz * z <= *d)
    }

    /// Its corners in order round it, in its plane.
    fn corners(&self) -> [(f64, f64); 4] {
        let ((cy, cz), (ry, rz), (ty, tz)) = self.frame();
        let (a, b) = (self.h / 2.0, self.w / 2.0);
        [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)].map(|(i, j)| (cy + ry * a * i + ty * b * j, cz + rz * a * i + tz * b * j))
    }
}

/// A corner of a clipped triangle: its place in the plane of the opening it is clipped against, its
/// place, and its (u, v).
#[derive(Clone, Copy)]
struct ClipPoint {
    y: f64,
    z: f64,
    at: DVec3,
    u: f64,
    v: f64,
}

fn lerp_clip(a: ClipPoint, b: ClipPoint, t: f64) -> ClipPoint {
    ClipPoint { y: a.y + (b.y - a.y) * t, z: a.z + (b.z - a.z) * t, at: a.at + (b.at - a.at) * t, u: a.u + (b.u - a.u) * t, v: a.v + (b.v - a.v) * t }
}

/// The part of convex polygon `poly` where `n . p <= d` (`keep_inside`) or `>= d` (Sutherland and
/// Hodgman's step for one plane).
fn clip_half(poly: &[ClipPoint], (ny, nz): (f64, f64), d: f64, keep_inside: bool) -> Vec<ClipPoint> {
    let side = |p: &ClipPoint| {
        let s = ny * p.y + nz * p.z - d;
        if keep_inside { -s } else { s }
    };
    let mut out = Vec::with_capacity(poly.len() + 2);
    for i in 0..poly.len() {
        let (a, b) = (poly[i], poly[(i + 1) % poly.len()]);
        let (sa, sb) = (side(&a), side(&b));
        if sa >= 0.0 {
            out.push(a);
        }
        if (sa >= 0.0) != (sb >= 0.0) {
            out.push(lerp_clip(a, b, sa / (sa - sb)));
        }
    }
    out
}

/// The pieces of segment `from` to `to` (as fractions along it) outside every opening (Liang and
/// Barsky's clip for each rectangle, its inside interval taken away).
fn segment_outside(from: DVec3, to: DVec3, cuts: &[&Cut]) -> Vec<(f64, f64)> {
    let mut keep = vec![(0.0, 1.0)];
    for cut in cuts.iter().filter(|c| c.reaches(from) && c.reaches(to)) {
        let (a, b) = (cut.flattened(from), cut.flattened(to));
        let (dy, dz) = (b.0 - a.0, b.1 - a.1);
        let (mut t_in, mut t_out) = (0.0f64, 1.0f64);
        for ((ny, nz), d) in cut.sides() {
            // Inside this side where n . (a + t (b - a)) <= d.
            let (start, rate) = (ny * a.0 + nz * a.1 - d, ny * dy + nz * dz);
            if rate.abs() < 1e-12 {
                if start > 0.0 {
                    t_in = 1.0;
                    t_out = 0.0;
                }
            } else {
                let t = -start / rate;
                if rate > 0.0 { t_out = t_out.min(t) } else { t_in = t_in.max(t) }
            }
        }
        if t_in >= t_out {
            continue;
        }
        keep = keep
            .into_iter()
            .flat_map(|(s, e)| {
                let mut out = Vec::new();
                if t_in > s {
                    out.push((s, t_in.min(e)));
                }
                if t_out < e {
                    out.push((t_out.max(s), e));
                }
                out.into_iter().filter(|(s, e)| e - s > 1e-9)
            })
            .collect();
    }
    keep
}

/// Triangle `t` less the opening: up to four convex pieces, each the part outside one side and
/// inside the sides before it (together exactly the triangle outside the rectangle).
fn triangle_less_cut(t: [ClipPoint; 3], cut: &Cut) -> Vec<Vec<ClipPoint>> {
    let sides = cut.sides();
    let mut pieces = Vec::new();
    for k in 0..4 {
        let mut poly = clip_half(&t, sides[k].0, sides[k].1, false);
        for side in sides.iter().take(k) {
            if poly.len() < 3 {
                break;
            }
            poly = clip_half(&poly, side.0, side.1, true);
        }
        if poly.len() >= 3 {
            pieces.push(poly);
        }
    }
    pieces
}

/// The ring's floor a surface lies on, and which of its two edges do (its x0's and its x1's: a disc
/// may stand on the ground and reach up from it).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Ground {
    pub floor: Floor,
    pub on: [bool; 2],
}

/// One surface of the shell.
#[derive(Debug, Clone, PartialEq)]
pub struct ShellSurface {
    /// The plan's part it belongs to (`ShipPlan::parts`).
    pub part: usize,
    /// Its zone kind.
    pub kind: String,
    pub shape: SurfaceShape,
    /// Which way its front faces: +1 the shape's own normal (outward for a revolved surface, +x for
    /// a disc going out, +z for a flat cut face), -1 the other way.
    pub facing: f64,
    /// Which face of its part it is.
    pub face: Face,
    /// Drawn from both sides (a thin roof).
    pub two_sided: bool,
    /// Roots across and along.
    pub roots_u: u32,
    pub roots_v: u32,
    /// The openings through it (indices into `Shell::cuts`): only a disc and a ring's deck have any.
    pub cuts: Vec<usize>,
    /// The part's own depth through its plate, the thinner of its length and its depth (0 for a
    /// roof, whose panes' depth data/ship/drums.ron's `materials` gives): see `Drums::material_of`.
    pub own_depth_m: f64,
    /// Where its ship stands: the ship frame = this ship's ring frame + `at` (zero until `place`).
    pub at: DVec3,
    /// Its texture coordinates are its metres whole, never less `UV_WRAP_M` spans: for a surface whose
    /// look must know WHERE on it a spot is (the floor showing its homes, `plot_floor`), which reads
    /// at 1 mm steps on a floor 14 km round.
    pub whole_uv: bool,
    /// Which of the shell's ships it belongs to (its plan's `parts` hold `part`).
    pub ship: usize,
    /// The flat floor it is part of, if it is (a `SurfaceShape::Revolved` alone).
    pub ground: Option<Ground>,
}

/// The surfaces of one plan, and the roots of all of them in one list for the patch tree.
#[derive(Debug, Clone, PartialEq)]
pub struct Shell {
    pub surfaces: Vec<ShellSurface>,
    /// Root i of the tree: (surface, root across, root along).
    pub roots: Vec<(u32, u32, u32)>,
    /// Grid lines a patch is built with, each way (data/ship/drums.ron's `patches.grid`).
    pub grid: u32,
    /// Every opening through a surface.
    pub cuts: Vec<Cut>,
    /// Faces drawn one by one (`SurfaceShape::Walls` ranges): every opening's side walls, facing into it, the mast's
    /// struts, and what stands on the disc's back (fittings.rs).
    pub walls: Vec<Quad>,
    /// How many ships' plans it holds.
    pub ships: usize,
}

/// The longest a root may be round or along, metres. Few roots, so the leaf budget is left for
/// splitting where the eye is, with every size in one tree (the lineup); a root's f32 offsets reach
/// eight kilometres, under a millimetre, and the patches near the eye are split far smaller.
const ROOT_M: f64 = 16000.0;

fn count_for(len: f64, root_m: f64, lo: u32, hi: u32) -> u32 {
    ((len / root_m).round() as u32).clamp(lo, hi)
}

impl ShellSurface {
    fn revolved(part: usize, kind: &str, (x0, r0, x1, r1): (f64, f64, f64, f64), (t0, t1): (f64, f64), facing: f64, face: Face, own_depth_m: f64) -> Self {
        let round = r0.max(r1) * (t1 - t0);
        let along = ((x1 - x0) * (x1 - x0) + (r1 - r0) * (r1 - r0)).sqrt();
        // One root for a small ring (a whole turn's patch splits by its curve like any other), so
        // every size can share one tree's leaf budget (the lineup, data/ship/drums.ron).
        let roots_u = count_for(round, ROOT_M, 1, 64);
        let roots_v = count_for(along, (round / roots_u as f64).max(1.0), 1, 64);
        Self { part, kind: kind.to_string(), shape: SurfaceShape::Revolved { x0, r0, x1, r1, theta0: t0, theta1: t1 }, facing, face, two_sided: false, roots_u, roots_v, cuts: Vec::new(), own_depth_m, at: DVec3::ZERO, ship: 0, whole_uv: false, ground: None }
    }

    /// A rectangle of the half cut's plane, above the axis or below it.
    fn flat(part: usize, kind: &str, (x0, x1, r0, r1): (f64, f64, f64, f64), up: bool, face: Face, own_depth_m: f64) -> Self {
        let roots_u = count_for(x1 - x0, ROOT_M, 1, 64);
        let roots_v = count_for(r1 - r0, ((x1 - x0) / roots_u as f64).max(1.0), 1, 64);
        Self { part, kind: kind.to_string(), shape: SurfaceShape::Flat { x0, x1, r0, r1, up }, facing: 1.0, face, two_sided: false, roots_u, roots_v, cuts: Vec::new(), own_depth_m, at: DVec3::ZERO, ship: 0, whole_uv: false, ground: None }
    }

    /// How long the whole surface is each way, metres: along u, along v.
    fn sides_m(&self) -> (f64, f64) {
        match self.shape {
            SurfaceShape::Revolved { x0, r0, x1, r1, theta0, theta1 } => (r0.max(r1) * (theta1 - theta0), ((x1 - x0) * (x1 - x0) + (r1 - r0) * (r1 - r0)).sqrt()),
            SurfaceShape::Vaults { x0, x1, spring_r, count, first, last, .. } => (TAU * spring_r * (last - first) as f64 / count.max(1) as f64, x1 - x0),
            SurfaceShape::RoundVault { x0, x1, spring_r, theta0, theta1, .. } => (spring_r * (theta1 - theta0), x1 - x0),
            SurfaceShape::FrontGlass { r_in, r_out, theta0, theta1, .. } => (r_out * (theta1 - theta0), r_out - r_in),
            // Its slope is no longer than its face at 45 degrees.
            SurfaceShape::Leaning { r0, r1, d0, d1, theta0, theta1, .. } => (SQRT_2 * r0.max(r1) * (theta1 - theta0), SQRT_2 * (r1 - r0) + (d1 - d0).abs()),
            SurfaceShape::Ball { r, from, to, theta0, theta1, .. } => (r * (theta1 - theta0), r * (to - from)),
            SurfaceShape::Flat { x0, x1, r0, r1, .. } => (x1 - x0, r1 - r0),
            SurfaceShape::Walls { .. } => (1.0, 1.0),
            SurfaceShape::Members { x0, x1, theta0, theta1, member, .. } => (member.radii().1 * (theta1 - theta0), x1 - x0),
        }
    }

    /// How many levels of a root's tree split it into four along its longer way alone, and whether
    /// that way is u: as many as leave its patches nearest to square (2026-12-22). Splitting both
    /// ways at every level cut the edge walls (30 m tall, 14 km round) and the glass front's bars
    /// (4.7 m deep, 14 km round) into slivers: by the time a patch was short enough round, hundreds of
    /// them stood across the thin way, millimetres each.
    fn strips(&self) -> (u8, bool) {
        let (u, v) = self.sides_m();
        let (u, v) = (u / self.roots_u.max(1) as f64, v / self.roots_v.max(1) as f64);
        let (long, short) = (u.max(v), u.min(v));
        if short <= 1e-9 {
            return (0, true);
        }
        let mut ratio = long / short;
        let mut levels = 0;
        while ratio >= 4.0 && levels < 16 {
            ratio /= 4.0;
            levels += 1;
        }
        (levels, u >= v)
    }

    /// The square of its root a patch covers: (from u, from v, how much of u, how much of v), each
    /// 0 to 1 over the root. The first `strips` levels each take a quarter of the longer way
    /// (the key's two bits count which), the rest a half each way (`PatchKey::unit_rect`).
    fn root_rect(&self, key: &PatchKey) -> (f64, f64, f64, f64) {
        let (strips, by_u) = self.strips();
        let (mut u, mut v, mut du, mut dv) = (0.0, 0.0, 1.0, 1.0);
        for level in 0..key.depth {
            let q = ((key.path >> (2 * level as u64)) & 3) as f64;
            if level >= strips {
                du *= 0.5;
                dv *= 0.5;
                u += du * (q % 2.0);
                v += dv * (q / 2.0).floor();
            } else if by_u {
                du *= 0.25;
                u += du * q;
            } else {
                dv *= 0.25;
                v += dv * q;
            }
        }
        (u, v, du, dv)
    }

    /// A disc's x, or None for anything else.
    fn disc_x(&self) -> Option<f64> {
        match self.shape {
            SurfaceShape::Revolved { x0, x1, .. } if (x1 - x0).abs() < 1e-9 => Some(x0),
            _ => None,
        }
    }

    /// How far in from its circle its plate has the ground `th` round and `v` along, metres.
    fn risen(&self, th: f64, v: f64) -> f64 {
        self.ground.map_or(0.0, |g| {
            let share = if g.on[0] { 1.0 - v } else { 0.0 } + if g.on[1] { v } else { 0.0 };
            share * g.floor.rise(th)
        })
    }

    /// The ring's joints a patch from u0 to u1 can give a line of its mesh each: None when it has more than
    /// it has lines, or is no part of the floor.
    fn joints(&self, u0: f64, u1: f64, grid: u32) -> Option<(Floor, f64, f64)> {
        let (g, SurfaceShape::Revolved { theta0, theta1, .. }) = (self.ground?, self.shape) else { return None };
        let (ta, tb) = (theta0 + (theta1 - theta0) * u0, theta0 + (theta1 - theta0) * u1);
        (g.floor.joints_between(ta, tb) < grid as usize).then_some((g.floor, ta, tb))
    }

    /// The point at (u, v), ring frame.
    pub fn point(&self, u: f64, v: f64) -> DVec3 {
        match self.shape {
            SurfaceShape::Revolved { x0, r0, x1, r1, theta0, theta1 } => {
                let th = theta0 + (theta1 - theta0) * u;
                let x = x0 + (x1 - x0) * v;
                let r = r0 + (r1 - r0) * v - self.risen(th, v);
                let (s, c) = det_math::sin_cos(th);
                DVec3::new(x, -r * c, r * s)
            }
            SurfaceShape::Vaults { x0, x1, spring_r, rise_m, count, first, last } => {
                let vault_f = first as f64 + (last - first) as f64 * u;
                let r = spring_r - vault_height(vault_f, spring_r, rise_m, count);
                let th = vault_f / count as f64 * TAU;
                let x = x0 + (x1 - x0) * v;
                let (s, c) = det_math::sin_cos(th);
                DVec3::new(x, -r * c, r * s)
            }
            SurfaceShape::RoundVault { spring_a, spring_b, x0, x1, spring_r, rise_m, theta0, theta1 } => {
                let th = theta0 + (theta1 - theta0) * u;
                let x = x0 + (x1 - x0) * v;
                let r = spring_r - super::arch_height(x - (spring_a + spring_b) / 2.0, spring_b - spring_a, rise_m);
                let (s, c) = det_math::sin_cos(th);
                DVec3::new(x, -r * c, r * s)
            }
            SurfaceShape::FrontGlass { x, r_in, r_out, bow_m, theta0, theta1 } => {
                let r = r_in + (r_out - r_in) * v;
                let (s, c) = det_math::sin_cos(theta0 + (theta1 - theta0) * u);
                DVec3::new(x - super::arch_height(r - (r_in + r_out) / 2.0, r_out - r_in, bow_m), -r * c, r * s)
            }
            SurfaceShape::Leaning { x, r0, r1, d0, d1, film, theta0, theta1 } => {
                super::mast::leaning_point(x + d0 + (d1 - d0) * v, r0 + (r1 - r0) * v, theta0 + (theta1 - theta0) * u, film)
            }
            SurfaceShape::Ball { x, r, from, to, theta0, theta1 } => super::mast::ball_point(x, r, from + (to - from) * v, theta0 + (theta1 - theta0) * u).0,
            SurfaceShape::Flat { x0, x1, r0, r1, up } => {
                let r = r0 + (r1 - r0) * v;
                DVec3::new(x0 + (x1 - x0) * u, if up { r } else { -r }, 0.0)
            }
            // Evaluated by the shell, which holds the walls (`Shell::bound`, `Shell::patch_mesh`).
            SurfaceShape::Walls { .. } => DVec3::ZERO,
            // A run of members: its outermost radius (the shell bounds and builds it).
            SurfaceShape::Members { x0, x1, theta0, theta1, member, .. } => {
                let th = theta0 + (theta1 - theta0) * u;
                let r = member.radii().1;
                let (s, c) = det_math::sin_cos(th);
                DVec3::new(x0 + (x1 - x0) * v, -r * c, r * s)
            }
        }
    }

    /// Its place at (u, v) in metres on the surface, for texture coordinates (`UV_WRAP_M`): what a
    /// pattern laid on it measures. One rule a shape, so faces side by side on one plane or cylinder
    /// (the pieces `resolve_coplanar_faces` leaves) agree where they meet:
    /// - a cylinder or a roof whose vaults run along the axis: round it (angle times radius), and
    ///   along the axis (x);
    /// - a roof whose vaults run round the ring: along the axis first, then round it, so the
    ///   glass's lines that stand for its bars (looks.ron's second way) lie under its bars, which
    ///   here run along the axis;
    /// - the glass front wall: up it from the grass first, then round it at the grass, so the glass's
    ///   lines that stand for its bars lie under its bars, as a turned roof's do;
    /// - a cone: round it at its middle radius, and along its slope from where x0 would put it;
    /// - a leaning plate: its own plane's two directions, a rim round it and across its thickness;
    /// - a ball: round it at its widest, and along it from dead ahead;
    /// - a disc or annulus, and a half cut's face: its plane's own two directions;
    /// - a cap's opening walls: each quad's own sides (`Shell::patch_mesh`).
    pub fn metric(&self, u: f64, v: f64) -> (f64, f64) {
        match self.shape {
            SurfaceShape::Revolved { x0, r0, x1, r1, theta0, theta1 } => {
                let th = theta0 + (theta1 - theta0) * u;
                if (x1 - x0).abs() < 1e-9 {
                    let p = self.point(u, v);
                    return (p.z, p.y);
                }
                if (r1 - r0).abs() < 1e-9 {
                    return (th * r0, x0 + (x1 - x0) * v);
                }
                let len = ((x1 - x0) * (x1 - x0) + (r1 - r0) * (r1 - r0)).sqrt();
                (th * (r0 + r1) / 2.0, x0 + len * v)
            }
            SurfaceShape::Vaults { x0, x1, spring_r, count, first, last, .. } => {
                let vault_f = first as f64 + (last - first) as f64 * u;
                (vault_f / count as f64 * TAU * spring_r, x0 + (x1 - x0) * v)
            }
            SurfaceShape::RoundVault { x0, x1, spring_r, theta0, theta1, .. } => (x0 + (x1 - x0) * v, (theta0 + (theta1 - theta0) * u) * spring_r),
            SurfaceShape::FrontGlass { r_in, r_out, theta0, theta1, .. } => ((r_out - r_in) * (1.0 - v), (theta0 + (theta1 - theta0) * u) * r_out),
            SurfaceShape::Leaning { r0, r1, d0, d1, film, theta0, theta1, .. } => {
                let th = theta0 + (theta1 - theta0) * u;
                if (r1 - r0).abs() < 1e-9 {
                    return (th * r0, d0 + (d1 - d0) * v);
                }
                let (s, c) = det_math::sin_cos(th - film);
                let r = r0 + (r1 - r0) * v;
                (r * s, r * c * SQRT_2)
            }
            SurfaceShape::Ball { r, from, to, theta0, theta1, .. } => ((theta0 + (theta1 - theta0) * u) * r, (from + (to - from) * v) * r),
            SurfaceShape::Flat { .. } => {
                let p = self.point(u, v);
                (p.x, p.y)
            }
            SurfaceShape::Walls { .. } => (0.0, 0.0),
            SurfaceShape::Members { x0, x1, theta0, theta1, member, .. } => ((theta0 + (theta1 - theta0) * u) * member.radii().1, x0 + (x1 - x0) * v),
        }
    }

    /// The shape's own normal at (u, v) (before `facing`): outward from the axis for a cylinder or
    /// a roof, toward the bow (-x) for the glass front wall, out of a ball, its face's way for a
    /// leaning plate and away from the axis for its rim, +x for a disc, +z for a flat cut face, corner 0-1 across corner 0-3 for a quad.
    pub(crate) fn shape_normal(&self, u: f64, v: f64) -> DVec3 {
        match self.shape {
            // Exact for the solids of revolution (a disc's middle has no neighbours to difference).
            SurfaceShape::Revolved { x0, r0, x1, r1, theta0, theta1 } => {
                let (dx, dr) = (x1 - x0, r1 - r0);
                if dx.abs() < 1e-9 {
                    return DVec3::X;
                }
                let len = (dx * dx + dr * dr).sqrt();
                let (nx, nr) = (-dr / len * dx.signum(), dx.abs() / len);
                let (s, c) = det_math::sin_cos(theta0 + (theta1 - theta0) * u);
                DVec3::new(nx, -nr * c, nr * s)
            }
            SurfaceShape::Leaning { r0, r1, film, theta0, theta1, .. } => {
                if (r1 - r0).abs() >= 1e-9 {
                    return super::mast::leaning_normal(film);
                }
                let (s, c) = det_math::sin_cos(theta0 + (theta1 - theta0) * u);
                DVec3::new(0.0, -c, s)
            }
            SurfaceShape::Ball { x, r, from, to, theta0, theta1 } => super::mast::ball_point(x, r, from + (to - from) * v, theta0 + (theta1 - theta0) * u).1,
            SurfaceShape::Flat { .. } => DVec3::Z,
            SurfaceShape::Walls { .. } => DVec3::X,
            SurfaceShape::Members { theta0, theta1, .. } => {
                let (s, c) = det_math::sin_cos(theta0 + (theta1 - theta0) * u);
                DVec3::new(0.0, -c, s)
            }
            // Away from its arch's centre, which stands inside the ring.
            SurfaceShape::FrontGlass { r_in, r_out, bow_m, theta0, theta1, .. } => {
                let rho = sizing::vault_radius(r_out - r_in, bow_m);
                let y = (r_out - r_in) * (v - 0.5);
                let (s, c) = det_math::sin_cos(theta0 + (theta1 - theta0) * u);
                let out = y / rho;
                DVec3::new(-(1.0 - out * out).max(0.0).sqrt(), -out * c, out * s)
            }
            SurfaceShape::Vaults { .. } | SurfaceShape::RoundVault { .. } => {
                let e = 1e-4;
                let p = self.point(u, v);
                let du = self.point((u + e).min(1.0), v) - self.point((u - e).max(0.0), v);
                let dv = self.point(u, (v + e).min(1.0)) - self.point(u, (v - e).max(0.0));
                let n = du.cross(dv).normalize_or_zero();
                let out = DVec3::new(0.0, p.y, p.z).normalize_or_zero();
                if n.dot(out) < 0.0 { -n } else { n }
            }
        }
    }

    /// The u values a patch from u0 to u1 is built with: `grid` steps, and on a roof every gutter
    /// inside it as well (the crease), and on the floor every joint of its plates.
    fn columns(&self, u0: f64, u1: f64, grid: u32) -> Vec<f64> {
        if let Some((floor, ta, tb)) = self.joints(u0, u1, grid) {
            let mut at: Vec<f64> = vec![u0];
            at.extend(floor.joints(ta, tb).map(|t| u0 + (u1 - u0) * (t - ta) / (tb - ta)).filter(|u| *u > u0 + 1e-12 && *u < u1 - 1e-12));
            at.push(u1);
            let per = (grid as usize / (at.len() - 1)).max(1);
            let mut out: Vec<f64> = at.windows(2).flat_map(|w| (0..per).map(move |i| w[0] + (w[1] - w[0]) * i as f64 / per as f64)).collect();
            out.push(u1);
            return out;
        }
        match self.shape {
            SurfaceShape::Vaults { first, last, .. } => {
                let n = (last - first) as f64;
                let (a, b) = (u0 * n, u1 * n);
                let mut cuts: Vec<f64> = vec![a];
                let mut k = a.floor() + 1.0;
                while k < b - 1e-9 {
                    cuts.push(k);
                    k += 1.0;
                }
                cuts.push(b);
                let pieces = cuts.len() - 1;
                let per = (grid as usize / pieces).max(2);
                let mut out = Vec::new();
                for w in cuts.windows(2) {
                    for i in 0..per {
                        out.push((w[0] + (w[1] - w[0]) * i as f64 / per as f64) / n);
                    }
                }
                out.push(u1);
                out
            }
            _ => (0..=grid).map(|i| u0 + (u1 - u0) * i as f64 / grid as f64).collect(),
        }
    }

    /// How far a patch from (u0, v0) to (u1, v1) built with `grid` lines strays from the surface.
    fn error(&self, u0: f64, v0: f64, u1: f64, v1: f64, grid: u32) -> f64 {
        // The flat floor with a line on every joint is the floor itself.
        if self.ground.is_some_and(|g| g.on == [true; 2]) && self.joints(u0, u1, grid).is_some() {
            return 0.0;
        }
        self.bow(u0, v0, u1, v1, grid)
    }

    /// The same for lines that are `grid` even steps apart, wherever the floor's joints are.
    fn bow(&self, u0: f64, v0: f64, u1: f64, v1: f64, grid: u32) -> f64 {
        match self.shape {
            SurfaceShape::Revolved { r0, r1, theta0, theta1, .. } => {
                let step = (theta1 - theta0) * (u1 - u0) / grid as f64;
                r0.max(r1) * (1.0 - det_math::cos(step / 2.0)) + self.ground.map_or(0.0, |g| g.floor.most_rise_m())
            }
            SurfaceShape::Vaults { spring_r, rise_m, count, first, last, .. } => {
                let span = TAU * spring_r / count as f64;
                let rho = sizing::vault_radius(span, rise_m).min(spring_r);
                let vaults = (last - first) as f64 * (u1 - u0);
                let pieces = vaults.ceil().max(1.0);
                let per = (grid as f64 / pieces).floor().max(2.0);
                let seg = span * vaults.min(1.0) / per;
                rho * (1.0 - det_math::cos((seg / (2.0 * rho)).min(PI / 2.0)))
            }
            // Its bow round, as a cylinder's, and its arch's along the axis, each step's chord.
            SurfaceShape::RoundVault { spring_a, spring_b, x0, x1, spring_r, rise_m, theta0, theta1 } => {
                let round = spring_r * (1.0 - det_math::cos((theta1 - theta0) * (u1 - u0) / grid as f64 / 2.0));
                let rho = sizing::vault_radius(spring_b - spring_a, rise_m);
                let seg = (x1 - x0) * (v1 - v0) / grid as f64;
                round + rho * (1.0 - det_math::cos((seg / (2.0 * rho)).min(PI / 2.0)))
            }
            // Its bow round at the grass, and its arch's up it, each step's chord.
            SurfaceShape::FrontGlass { r_in, r_out, bow_m, theta0, theta1, .. } => {
                let round = r_out * (1.0 - det_math::cos((theta1 - theta0) * (u1 - u0) / grid as f64 / 2.0));
                let rho = sizing::vault_radius(r_out - r_in, bow_m);
                let seg = (r_out - r_in) * (v1 - v0) / grid as f64;
                round + rho * (1.0 - det_math::cos((seg / (2.0 * rho)).min(PI / 2.0)))
            }
            // Its rim's bow round, stretched by its lean.
            SurfaceShape::Leaning { r0, r1, theta0, theta1, .. } => SQRT_2 * r0.max(r1) * (1.0 - det_math::cos((theta1 - theta0) * (u1 - u0) / grid as f64 / 2.0)),
            SurfaceShape::Ball { r, from, to, theta0, theta1, .. } => {
                let (round, over) = ((theta1 - theta0) * (u1 - u0) / grid as f64, (to - from) * (v1 - v0) / grid as f64);
                r * (2.0 - det_math::cos(round / 2.0) - det_math::cos(over / 2.0))
            }
            SurfaceShape::Flat { .. } | SurfaceShape::Walls { .. } => 0.0,
            // How far its patch's sides bow from straight lines round, its bound's padding.
            SurfaceShape::Members { theta0, theta1, member, .. } => {
                let step = (theta1 - theta0) * (u1 - u0) / grid as f64;
                member.radii().1 * (1.0 - det_math::cos(step / 2.0))
            }
        }
    }
}

/// Where the plan's parts overlap (the radiators on an end cap's face, the cap over the layers' ends,
/// the bearing inside the cap, two layers that touch), their faces lie on one another, and drawn as
/// they are they fight for the same pixels. Each shared plane or cylinder is settled exactly, piece
/// by piece along it:
/// - **Faces pointing both ways:** two solids touch there, so neither face can be seen; both go.
/// - **Faces pointing the same way:** the part later in the plan shows, as the Maps page paints it
///   over the earlier ones, and the others are cut back around it.
///
/// The half cut's faces, all in one plane, are settled the same way across and along.
fn resolve_coplanar_faces(surfaces: Vec<ShellSurface>) -> Vec<ShellSurface> {
    use std::collections::HashMap;
    const EPS: f64 = 1e-6;
    let mm = |v: f64| (v * 1000.0).round() as i64;
    // Which face shows on a piece, of those covering it: the latest part, the first face of it.
    let latest = |on: &mut dyn Iterator<Item = usize>| on.max_by_key(|&i| (surfaces[i].part, std::cmp::Reverse(i)));
    // The lines: discs by their plane, cylinders by their radius, each within its turn.
    let mut lines: HashMap<(bool, i64, i64, i64), Vec<usize>> = HashMap::new();
    let mut flats: HashMap<bool, Vec<usize>> = HashMap::new();
    for (i, surf) in surfaces.iter().enumerate() {
        match surf.shape {
            SurfaceShape::Revolved { x0, x1, theta0, theta1, .. } if (x1 - x0).abs() < EPS => {
                lines.entry((true, mm(x0), mm(theta0), mm(theta1))).or_default().push(i);
            }
            SurfaceShape::Revolved { x0, r0, x1, r1, theta0, theta1 } if (r1 - r0).abs() < EPS && (x1 - x0).abs() >= EPS => {
                lines.entry((false, mm(r0), mm(theta0), mm(theta1))).or_default().push(i);
            }
            SurfaceShape::Flat { up, .. } => flats.entry(up).or_default().push(i),
            _ => {}
        }
    }
    let mut pieces: Vec<Option<Vec<ShellSurface>>> = (0..surfaces.len()).map(|_| None).collect();
    for list in lines.values().filter(|l| l.len() > 1) {
        // Each face's stretch along its line: a disc's radii, a cylinder's x.
        let span = |i: usize| match surfaces[i].shape {
            SurfaceShape::Revolved { x0, r0, x1, r1, .. } if (x1 - x0).abs() < EPS => (r0.min(r1), r0.max(r1)),
            SurfaceShape::Revolved { x0, x1, .. } => (x0.min(x1), x0.max(x1)),
            _ => (0.0, 0.0),
        };
        let mut marks: Vec<f64> = list.iter().flat_map(|&i| {
            let (lo, hi) = span(i);
            [lo, hi]
        }).collect();
        marks.sort_by(f64::total_cmp);
        marks.dedup_by(|b, a| (*b - *a).abs() < EPS);
        let mut won: HashMap<usize, Vec<(f64, f64)>> = HashMap::new();
        for w in marks.windows(2) {
            let (lo, hi) = (w[0], w[1]);
            let on: Vec<usize> = list.iter().copied().filter(|&i| {
                let (p, q) = span(i);
                p <= lo + EPS && q >= hi - EPS
            }).collect();
            let fore = latest(&mut on.iter().copied().filter(|&i| surfaces[i].facing > 0.0));
            let back = latest(&mut on.iter().copied().filter(|&i| surfaces[i].facing < 0.0));
            if let (Some(i), None) | (None, Some(i)) = (fore, back) {
                won.entry(i).or_default().push((lo, hi));
            }
        }
        for &i in list {
            let runs = merge_runs(won.remove(&i).unwrap_or_default());
            let (lo, hi) = span(i);
            if runs.len() == 1 && (runs[0].0 - lo).abs() < EPS && (runs[0].1 - hi).abs() < EPS {
                continue;
            }
            let surf = &surfaces[i];
            let SurfaceShape::Revolved { x0, r0, x1, theta0, theta1, .. } = surf.shape else { continue };
            let disc = (x1 - x0).abs() < EPS;
            pieces[i] = Some(runs.into_iter().map(|(a, b)| {
                let ends = if disc { (x0, a, x0, b) } else { (a, r0, b, r0) };
                ShellSurface::revolved(surf.part, &surf.kind, ends, (theta0, theta1), surf.facing, surf.face, surf.own_depth_m)
            }).collect());
        }
    }
    for list in flats.values().filter(|l| l.len() > 1) {
        let rect = |i: usize| match surfaces[i].shape {
            SurfaceShape::Flat { x0, x1, r0, r1, .. } => (x0.min(x1), x0.max(x1), r0.min(r1), r0.max(r1)),
            _ => (0.0, 0.0, 0.0, 0.0),
        };
        let marks = |f: &dyn Fn((f64, f64, f64, f64)) -> [f64; 2]| {
            let mut m: Vec<f64> = list.iter().flat_map(|&i| f(rect(i))).collect();
            m.sort_by(f64::total_cmp);
            m.dedup_by(|b, a| (*b - *a).abs() < EPS);
            m
        };
        let xs = marks(&|r| [r.0, r.1]);
        let rs = marks(&|r| [r.2, r.3]);
        // The face showing in each cell of the grid the faces' edges make, row by row out from the axis.
        let (nx, nr) = (xs.len().saturating_sub(1), rs.len().saturating_sub(1));
        let mut cell = vec![None; nx * nr];
        for jr in 0..nr {
            for jx in 0..nx {
                cell[jr * nx + jx] = latest(&mut list.iter().copied().filter(|&i| {
                    let (x0, x1, r0, r1) = rect(i);
                    x0 <= xs[jx] + EPS && x1 >= xs[jx + 1] - EPS && r0 <= rs[jr] + EPS && r1 >= rs[jr + 1] - EPS
                }));
            }
        }
        // Runs along each row, stacked into rectangles while the row above repeats them.
        let mut open: HashMap<(usize, usize, usize), usize> = HashMap::new();
        let mut won: HashMap<usize, Vec<(f64, f64, f64, f64)>> = HashMap::new();
        for jr in 0..=nr {
            let mut row: Vec<(usize, usize, usize)> = Vec::new();
            if jr < nr {
                let mut jx = 0;
                while jx < nx {
                    let Some(w) = cell[jr * nx + jx] else {
                        jx += 1;
                        continue;
                    };
                    let start = jx;
                    while jx < nx && cell[jr * nx + jx] == Some(w) {
                        jx += 1;
                    }
                    row.push((w, start, jx));
                }
            }
            let mut next = HashMap::new();
            for run in &row {
                next.insert(*run, open.remove(run).unwrap_or(jr));
            }
            for ((w, a, b), r_from) in open.drain() {
                won.entry(w).or_default().push((xs[a], xs[b], rs[r_from], rs[jr]));
            }
            open = next;
        }
        for &i in list {
            let mut rects = won.remove(&i).unwrap_or_default();
            let (x0, x1, r0, r1) = rect(i);
            if rects.len() == 1 && [rects[0].0 - x0, rects[0].1 - x1, rects[0].2 - r0, rects[0].3 - r1].iter().all(|d| d.abs() < EPS) {
                continue;
            }
            rects.sort_by(|a, b| (a.2, a.0).partial_cmp(&(b.2, b.0)).unwrap_or(std::cmp::Ordering::Equal));
            let surf = &surfaces[i];
            let SurfaceShape::Flat { up, .. } = surf.shape else { continue };
            pieces[i] = Some(rects.into_iter().map(|r| ShellSurface::flat(surf.part, &surf.kind, r, up, surf.face, surf.own_depth_m)).collect());
        }
    }
    let mut out = Vec::with_capacity(surfaces.len());
    for (surf, piece) in surfaces.into_iter().zip(pieces) {
        match piece {
            None => out.push(surf),
            Some(p) => out.extend(p),
        }
    }
    out
}

/// Touching stretches joined: sorted, and each that starts where the last ended folded into it.
fn merge_runs(mut runs: Vec<(f64, f64)>) -> Vec<(f64, f64)> {
    runs.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<(f64, f64)> = Vec::with_capacity(runs.len());
    for (a, b) in runs {
        match out.last_mut() {
            Some(last) if (a - last.1).abs() < 1e-6 => last.1 = b,
            _ => out.push((a, b)),
        }
    }
    out
}

/// The spoke lifts' openings through their end caps (the module's CUTS): for every drum end, one
/// square a lift, the lift's width, its inner side just outside the bearing ring, at each lift's
/// angle, through the cap and the cap's shield. Marks each opening on the discs it passes through
/// and adds its four side walls through each plate. Openings the cutaway takes away (not wholly
/// inside `theta` range) are left out.
fn lift_openings(plan: &ShipPlan, surfaces: &mut Vec<ShellSurface>, walls: &mut Vec<Quad>, (t0, t1): (f64, f64)) -> Vec<Cut> {
    /// How far out from the bearing's middle its ring reaches (parts.rs: the bearing is 2 m either side).
    const BEARING_HALF_M: f64 = 2.0;
    let mut cuts = Vec::new();
    for lifts in plan.parts.iter().filter(|p| p.role == "spoke_lifts") {
        let Shape::BarsAround { r_in: bearing, count, width_m: w, .. } = lifts.shape else { continue };
        let end = lifts.id.trim_end_matches(".spoke_lifts");
        let r_mid = bearing + BEARING_HALF_M + w / 2.0;
        for (pi, cap) in plan.parts.iter().enumerate().filter(|(_, p)| p.id.starts_with(end) && (p.role == "end_cap" || p.role == "end_cap_shield")) {
            let Shape::Ring { x0, x1, r_in, r_out } = cap.shape else { continue };
            if r_mid - w / 2.0 < r_in || r_mid + w / 2.0 > r_out {
                continue;
            }
            let discs: Vec<usize> = surfaces.iter().enumerate().filter(|(_, s)| s.part == pi && s.disc_x().is_some()).map(|(i, _)| i).collect();
            if discs.is_empty() {
                continue;
            }
            let first_wall = walls.len();
            for k in 0..count {
                let theta = k as f64 / count as f64 * TAU;
                // Half the opening's width as an angle at its middle, so a cut the cutaway's edge
                // crosses is left out rather than drawn half.
                let half = (w / 2.0 / r_mid).min(PI);
                if theta - half < t0 || theta + half > t1 {
                    continue;
                }
                let (s, c) = det_math::sin_cos(theta);
                let cut = Cut { mid: (-r_mid * c, r_mid * s), out: (-c, s), w, h: w, from: None };
                let ci = cuts.len();
                cuts.push(cut);
                for &d in &discs {
                    surfaces[d].cuts.push(ci);
                }
                // The four side walls, each facing into the opening.
                let cs = cut.corners();
                let ((cy, cz), _, _) = cut.frame();
                for j in 0..4 {
                    let (a, b) = (cs[j], cs[(j + 1) % 4]);
                    let p = [DVec3::new(x0, a.0, a.1), DVec3::new(x0, b.0, b.1), DVec3::new(x1, b.0, b.1), DVec3::new(x1, a.0, a.1)];
                    // Corners in the order that faces the wall into the opening.
                    let own = (p[1] - p[0]).cross(p[3] - p[0]);
                    let toward = DVec3::new((x0 + x1) / 2.0, cy, cz) - (p[0] + p[2]) / 2.0;
                    walls.push(Quad::flat(if own.dot(toward) >= 0.0 { p } else { [p[0], p[3], p[2], p[1]] }));
                }
            }
            if walls.len() > first_wall {
                surfaces.push(ShellSurface {
                    part: pi,
                    kind: cap.kind.clone(),
                    shape: SurfaceShape::Walls { first: first_wall, last: walls.len() },
                    facing: 1.0,
                    face: Face::Side,
                    two_sided: false,
                    roots_u: 1,
                    roots_v: 1,
                    cuts: Vec::new(),
                    own_depth_m: x1 - x0,
                    at: DVec3::ZERO,
                    whole_uv: false,
                    ship: 0,
                    ground: None,
                });
            }
        }
    }
    cuts
}

/// Lay the rings' floors flat: every cylinder and disc edge from the grass (and the paving on it) down
/// to the underside's floor, its plates in place of its circle.
fn lay_floors(plan: &ShipPlan, surfaces: &mut [ShellSurface]) {
    for ring in &plan.rings {
        let Some(floor) = Floor::new(ring, ring.x0) else { continue };
        let lowest = plan.parts.iter().filter(|p| p.role == "floor_zone").find_map(|p| match p.shape {
            Shape::Ring { x0, r_in, .. } if (x0 - ring.x0).abs() < 1e-6 => Some(r_in),
            _ => None,
        });
        let (from, to) = (ring.radius_m - super::PATH_DEPTH_M - 1e-6, lowest.unwrap_or(ring.radius_m) + 1e-6);
        for s in surfaces.iter_mut() {
            let SurfaceShape::Revolved { x0, r0, x1, r1, .. } = s.shape else { continue };
            let on = [r0, r1].map(|r| r >= from && r <= to);
            if x0 >= ring.x0 - 1e-6 && x1 <= ring.x1 + 1e-6 && on.contains(&true) {
                s.ground = Some(Ground { floor, on });
            }
        }
    }
}

/// How far in from the gutters a roof is, `vault_f` vaults round (a fraction across one vault),
/// for vaults that are circular arches spanning a vault's width at the gutters' radius.
fn vault_height(vault_f: f64, spring_r: f64, rise: f64, count: u64) -> f64 {
    let span = TAU * spring_r / count as f64;
    super::arch_height((vault_f - vault_f.floor() - 0.5) * span, span, rise)
}

/// The span a patch's texture coordinates start again after, metres (the materials look, goal 2,
/// 2026-12-18). Each vertex carries its place on its surface in metres (`ShellSurface::metric`),
/// less a whole number of these chosen once a patch (from its middle), so the coordinates stay
/// small enough for f32 to hold to a fraction of a millimetre (a 1,000,000-home ship's hull is about
/// 49 km round) and two patches side by side differ by whole spans only. A pattern whose sizes
/// divide 3,000 m (0.5, 1, 1.5, 2, 2.4, 2.5, 3, 4, 5, 6, 8, 10, 12 m) runs on across patches without
/// a seam; data/ship/looks.ron says so beside its sizes.
pub const UV_WRAP_M: f64 = 3000.0;

impl Shell {
    /// The shell of `plan`, cut as asked.
    pub fn of(plan: &ShipPlan, cut: Cutaway, grid: u32) -> Self {
        Self::of_without(plan, cut, grid, &|_| false)
    }

    /// The shell of `plan` with the parts whose role `leave_out` names left out as if they were not
    /// there: no faces of their own, and their neighbours' faces against them kept (the materials
    /// look leaves out air, data/ship/looks.ron's `Void`, so a cut shows the space under the homes
    /// empty with the deck's underside above it, not a painted slab).
    pub fn of_without(plan: &ShipPlan, cut: Cutaway, grid: u32, leave_out: &dyn Fn(&str) -> bool) -> Self {
        Self::of_drawn(plan, cut, grid, leave_out, &|_| None, 0.0)
    }

    /// The shell of `plan` without the parts `leave_out` names (as `of_without`), and with the
    /// parts whose role `members` gives a number for drawn as members (data/ship/drums.ron's `members`),
    /// a patch of them fine once each side is at most `member_side_per_width` times their width. The number
    /// is how many times further off than their width alone would have them they are drawn.
    pub fn of_drawn(plan: &ShipPlan, cut: Cutaway, grid: u32, leave_out: &dyn Fn(&str) -> bool, members: &dyn Fn(&str) -> Option<f64>, member_side_per_width: f64) -> Self {
        let (t0, t1) = match cut {
            Cutaway::Half => (PI, TAU),
            _ => (0.0, TAU),
        };
        let clip_x1 = |x1: f64| match cut {
            Cutaway::Across { x } => x1.min(x),
            _ => x1,
        };
        let mut surfaces = Vec::new();
        let solid = |i: usize, kind: &str, x0: f64, whole_x1: f64, r_in: f64, r_out: f64, surfaces: &mut Vec<ShellSurface>| {
            let x1 = clip_x1(whole_x1);
            if x1 <= x0 + 1e-6 || r_out <= r_in + 1e-6 {
                return;
            }
            let depth = (x1 - x0).min(r_out - r_in);
            // The far end is the across cut's face where the cut shortened the part.
            let far = if x1 < whole_x1 - 1e-9 { Face::Cut } else { Face::Side };
            if r_in > 1e-3 {
                surfaces.push(ShellSurface::revolved(i, kind, (x0, r_in, x1, r_in), (t0, t1), -1.0, Face::Inner, depth));
            }
            surfaces.push(ShellSurface::revolved(i, kind, (x0, r_out, x1, r_out), (t0, t1), 1.0, Face::Outer, depth));
            surfaces.push(ShellSurface::revolved(i, kind, (x0, r_in, x0, r_out), (t0, t1), -1.0, Face::Side, depth));
            surfaces.push(ShellSurface::revolved(i, kind, (x1, r_in, x1, r_out), (t0, t1), 1.0, far, depth));
            if cut == Cutaway::Half {
                for up in [true, false] {
                    surfaces.push(ShellSurface::flat(i, kind, (x0, x1, r_in, r_out), up, Face::Cut, depth));
                }
            }
        };
        for (i, part) in plan.parts.iter().enumerate() {
            if leave_out(part.role) {
                continue;
            }
            match part.shape {
                Shape::Ring { x0, x1, r_in, r_out } => solid(i, &part.kind, x0, x1, r_in, r_out, &mut surfaces),
                Shape::Cells { ring, r_in, r_out } => {
                    if let Some(rp) = plan.rings.get(ring) {
                        let first = surfaces.len();
                        solid(i, &part.kind, rp.x0, rp.x1, r_in, r_out, &mut surfaces);
                        // The homes' band is where people stand, inside it on its floor, so its
                        // floor faces the axis and is seen from above. Facing out, as a solid's
                        // faces do, it met the deck's top face to face, both went as a touching
                        // pair, and a person on the floor looking down saw through the ship to the
                        // stars (the zone view from the floor, 2026-12-18 and 12-19 captures).
                        // Facing the axis it lies on the deck's top the same way, and shows over it
                        // as the later part.
                        for surf in &mut surfaces[first..] {
                            if surf.face == Face::Outer {
                                surf.facing = -1.0;
                            }
                        }
                    }
                }
                Shape::Underside { ring, hangar_m, hangars, r_in, r_out } => {
                    if let Some(rp) = plan.rings.get(ring) {
                        for (a, b) in rp.grid.underside_bands(hangar_m, hangars) {
                            solid(i, &part.kind, rp.x0 + a, rp.x0 + b, r_in, r_out, &mut surfaces);
                        }
                    }
                }
                Shape::Vaults { x0, x1, spring_r, rise_m, layout: layout @ VaultLayout::Round { .. } } => {
                    // Vaults that run round the ring: each its own surface round the cut's turn,
                    // from where it springs to where it springs again along the axis (an across cut
                    // stops one short and leaves out those past it).
                    let springs = layout.springs_along().unwrap_or_default();
                    let x1 = clip_x1(x1);
                    for w in springs.windows(2) {
                        let (a, b) = (w[0].max(x0), w[1].min(x1));
                        if b <= a + 1e-6 {
                            continue;
                        }
                        surfaces.push(ShellSurface {
                            part: i,
                            kind: part.kind.clone(),
                            shape: SurfaceShape::RoundVault { spring_a: w[0], spring_b: w[1], x0: a, x1: b, spring_r, rise_m, theta0: t0, theta1: t1 },
                            facing: -1.0,
                            face: Face::Outer,
                            two_sided: true,
                            roots_u: count_for(spring_r * (t1 - t0), ROOT_M, 1, 64),
                            roots_v: count_for(b - a, ROOT_M, 1, 64),
                            cuts: Vec::new(),
                            own_depth_m: 0.0,
                            at: DVec3::ZERO,
                            whole_uv: false,
                            ship: 0,
                            ground: None,
                        });
                    }
                }
                Shape::Vaults { x0, x1, spring_r, rise_m, layout: VaultLayout::Along { count } } => {
                    let x1 = clip_x1(x1);
                    if x1 <= x0 || count == 0 {
                        continue;
                    }
                    // The vaults the cut leaves: the whole ones round from theta t0 to t1 (one the
                    // cut's edge crosses is cut away).
                    let lo = (t0 / TAU * count as f64 - 1e-9).ceil().max(0.0) as u64;
                    let hi = ((t1 / TAU * count as f64 + 1e-9).floor() as u64).min(count);
                    // About a root's width of vaults to a root.
                    let per_root = ((ROOT_M / (TAU * spring_r / count as f64)).round() as u64).max(1);
                    let mut first = lo;
                    while first < hi {
                        let last = (first + per_root).min(hi);
                        let roots_v = count_for(x1 - x0, ROOT_M, 1, 64);
                        surfaces.push(ShellSurface {
                            part: i,
                            kind: part.kind.clone(),
                            shape: SurfaceShape::Vaults { x0, x1, spring_r, rise_m, count, first, last },
                            facing: -1.0,
                            face: Face::Outer,
                            two_sided: true,
                            roots_u: 1,
                            roots_v,
                            cuts: Vec::new(),
                            own_depth_m: 0.0,
                            at: DVec3::ZERO,
                            whole_uv: false,
                            ship: 0,
                            ground: None,
                        });
                        first = last;
                    }
                }
                Shape::FrontGlass { x, r_in, r_out, bow_m } => {
                    // An across cut aft of it leaves it whole; one ahead of it takes it away.
                    if clip_x1(x) < x - 1e-9 || r_out <= r_in {
                        continue;
                    }
                    surfaces.push(ShellSurface {
                        part: i,
                        kind: part.kind.clone(),
                        shape: SurfaceShape::FrontGlass { x, r_in, r_out, bow_m, theta0: t0, theta1: t1 },
                        facing: 1.0,
                        face: Face::Side,
                        two_sided: true,
                        roots_u: count_for(r_out * (t1 - t0), ROOT_M, 1, 64),
                        roots_v: 1,
                        cuts: Vec::new(),
                        own_depth_m: 0.0,
                        at: DVec3::ZERO,
                        whole_uv: false,
                        ship: 0,
                        ground: None,
                    });
                }
                // The mast's own shapes, ahead of every ring (mast.rs). An across cut aft of one leaves it
                // whole; one it would cross takes it away.
                Shape::Cone { x0, x1, r0, r1, wall_m } => {
                    if clip_x1(x1) >= x1 - 1e-9 {
                        surfaces.push(ShellSurface::revolved(i, &part.kind, (x0, r0, x1, r1), (t0, t1), 1.0, Face::Outer, wall_m));
                    }
                }
                Shape::Leaning { x, r_in, r_out, thick_m, film } => {
                    if clip_x1(x + r_out) < x + r_out - 1e-9 {
                        continue;
                    }
                    // Its face, its back, and its two rims. The face looks aft, toward the ring.
                    for (r0, r1, d0, d1, facing, face) in [
                        (r_in, r_out, 0.0, 0.0, 1.0, Face::Inner),
                        (r_in, r_out, -thick_m, -thick_m, -1.0, Face::Outer),
                        (r_out, r_out, -thick_m, 0.0, 1.0, Face::Side),
                        (r_in, r_in, -thick_m, 0.0, -1.0, Face::Side),
                    ] {
                        let mut s = ShellSurface::revolved(i, &part.kind, (x, r0, x, r1), (t0, t1), facing, face, thick_m);
                        s.shape = SurfaceShape::Leaning { x, r0, r1, d0, d1, film, theta0: t0, theta1: t1 };
                        s.roots_v = 1;
                        surfaces.push(s);
                    }
                }
                Shape::Ball { x, radius_m, from, to } => {
                    if clip_x1(x + radius_m) < x + radius_m - 1e-9 {
                        continue;
                    }
                    // Seen from inside and out.
                    let mut s = ShellSurface::revolved(i, &part.kind, (x, radius_m, x, radius_m), (t0, t1), 1.0, Face::Side, 0.05);
                    s.shape = SurfaceShape::Ball { x, r: radius_m, from, to, theta0: t0, theta1: t1 };
                    s.two_sided = true;
                    surfaces.push(s);
                }
                // The struts and the disc's fittings are faces of their own, added with the openings' walls below.
                Shape::Struts { .. } | Shape::Fittings { .. } => {}
                // Members (rung 4: drawn below when drums.ron names their role), paths and cores
                // (rung 2).
                Shape::BallBars { .. } | Shape::FrontBars { .. } | Shape::RingsAlong { .. } | Shape::BarsAround { .. } | Shape::UnderPaths { .. } | Shape::Posts { .. } | Shape::Arches { .. } | Shape::CellCores { .. } => {}
            }
        }
        let mut surfaces = resolve_coplanar_faces(surfaces);
        lay_floors(plan, &mut surfaces);
        let mut walls = Vec::new();
        let cuts = lift_openings(plan, &mut surfaces, &mut walls, (t0, t1));
        // The struts of the mast's mirror and what stands on the disc's back: faces that need no splitting,
        // drawn as an opening's walls are. An across cut ahead of one takes it away.
        for (i, part) in plan.parts.iter().enumerate() {
            let (aft, r_out, deep_m, faces) = match part.shape {
                _ if leave_out(part.role) => continue,
                Shape::Struts { x, r_out, width_m, .. } => (x + r_out, r_out, width_m, super::mast::strut_sides(&part.shape, (t0, t1)).into_iter().map(Quad::flat).collect()),
                Shape::Fittings { x, out_m, .. } => (x, out_m, 1.0, super::fittings::quads(&part.shape, (t0, t1))),
                _ => continue,
            };
            if clip_x1(aft) < aft - 1e-9 {
                continue;
            }
            let first = walls.len();
            walls.extend(faces);
            if walls.len() > first {
                let mut s = ShellSurface::revolved(i, &part.kind, (aft, r_out, aft, r_out), (t0, t1), 1.0, Face::Side, deep_m);
                s.shape = SurfaceShape::Walls { first, last: walls.len() };
                s.roots_u = 1;
                s.roots_v = 1;
                surfaces.push(s);
            }
        }
        // The members, after the faces are settled: they are no faces and hide none.
        for (i, part) in plan.parts.iter().enumerate() {
            let Some(sooner) = members(part.role).filter(|_| !leave_out(part.role)) else { continue };
            let (member, x0, whole_x1) = match part.shape {
                Shape::Arches { first_m, pitch_m, count, width_m, depth_m, round, gap_m, spring_r, rise_m, layout } => {
                    if count == 0 {
                        continue;
                    }
                    let member = Member::Arches { first_m, pitch_m, count, width_m, depth_m, round, gap_m, spring_r, rise_m, layout };
                    match layout {
                        VaultLayout::Along { .. } => (member, first_m, first_m + pitch_m * (count - 1) as f64 + width_m),
                        // Each runs the roof's whole length, from edge wall to edge wall.
                        VaultLayout::Round { x0, x1, .. } => (member, x0, x1),
                    }
                }
                Shape::RingsAlong { x0, pitch_m, count, width_m, r_in, r_out } => {
                    if count == 0 {
                        continue;
                    }
                    (Member::Rings { x0, pitch_m, count, width_m, r_in, r_out }, x0, x0 + pitch_m * (count - 1) as f64 + width_m)
                }
                Shape::FrontBars { x, r_in, r_out, bow_m, pitch_m, count, width_m, gap_m } => {
                    (Member::FrontBars { x, r_in, r_out, bow_m, pitch_m, count, width_m, gap_m }, x - bow_m, x)
                }
                Shape::BallBars { x, radius_m, to, cuts, width_m } => {
                    let half = width_m / 2.0;
                    (Member::BallBars { x, r: radius_m, to, cuts, width_m }, x - radius_m - half, x - radius_m * det_math::cos(to) + half)
                }
                Shape::BarsAround { x0, x1, r_in, r_out, count, width_m } => (Member::Bars { count, width_m, r_in, r_out }, x0, x1),
                Shape::Posts { x0, pitch_m, count_along, count_around, phase, width_m, r_in, r_out } => {
                    if count_along == 0 {
                        continue;
                    }
                    (Member::Posts { x0, pitch_m, count_along, count_around, phase, width_m, r_in, r_out }, x0 - width_m / 2.0, x0 + pitch_m * (count_along - 1) as f64 + width_m / 2.0)
                }
                _ => continue,
            };
            let x1 = clip_x1(whole_x1);
            if x1 <= x0 + 1e-6 || member.width_m() <= 0.0 {
                continue;
            }
            let r = member.radii().1;
            let roots_u = count_for(r * (t1 - t0), ROOT_M, 1, 64);
            let roots_v = count_for(x1 - x0, ROOT_M, 1, 64);
            surfaces.push(ShellSurface {
                part: i,
                kind: part.kind.clone(),
                shape: SurfaceShape::Members { x0, x1, theta0: t0, theta1: t1, side_m: member.width_m() * member_side_per_width.max(1.0), error_m: member.width_m() * sooner, member },
                facing: 1.0,
                face: Face::Outer,
                two_sided: false,
                roots_u,
                roots_v,
                cuts: Vec::new(),
                own_depth_m: member.width_m(),
                at: DVec3::ZERO,
                whole_uv: false,
                ship: 0,
                ground: None,
            });
        }
        let mut roots = Vec::new();
        for (s, surf) in surfaces.iter().enumerate() {
            for ru in 0..surf.roots_u {
                for rv in 0..surf.roots_v {
                    roots.push((s as u32, ru, rv));
                }
            }
        }
        Self { surfaces, roots, grid: grid.max(2), cuts, walls, ships: 1 }
    }

    /// A shell of no ships, to `append` ships to.
    pub fn empty(grid: u32) -> Self {
        Self { surfaces: Vec::new(), roots: Vec::new(), grid: grid.max(2), cuts: Vec::new(), walls: Vec::new(), ships: 0 }
    }

    /// Stand every ship of it at `at` in the ship frame (its ring frame moved by `at`).
    pub fn place(&mut self, at: DVec3) {
        for surf in &mut self.surfaces {
            surf.at = at;
        }
    }

    /// Open the first ship's decks where `walls` (ship metres: `floor` laid flat, `shafts::tall_walls`)
    /// close a shaft off all the way through one (shafts.rs says the rule), so a lift's shaft or a stair
    /// shows no grass and no steel across it. Every cylinder of the deck there is cut, its top and its
    /// underside, and what lies on them.
    pub fn open_shafts(&mut self, plan: &ShipPlan, floor: &Floor, walls: &[TallWall]) {
        for deck in plan.parts.iter().filter(|p| p.role == "deck") {
            let Shape::Ring { x0, x1, r_in, r_out } = deck.shape else { continue };
            // The deck's top and its underside, under the ways.
            let (top, under) = (-super::LEVEL_M, -super::LEVEL_M - (r_out - r_in));
            let inside = |x: f64| (x0..=x1).contains(&(x + floor.origin_x));
            let through: Vec<TallWall> = walls.iter().filter(|w| inside(w.a.0) && inside(w.b.0) && w.y0 <= under && w.y1 >= top).copied().collect();
            for (xa, za, xb, zb) in closed_off(&through) {
                let nth = self.cuts.len();
                let (mid, plate) = ((za + zb) / 2.0, floor.plate_at((za + zb) / 2.0));
                self.cuts.push(Cut { mid: ((xa + xb) / 2.0, mid), out: (1.0, 0.0), w: zb - za, h: xb - xa, from: Some(floor.pose(plate).back()) });
                for surf in self.surfaces.iter_mut().filter(|s| s.ship == 0) {
                    let SurfaceShape::Revolved { x0: from, r0, x1: to, r1, .. } = surf.shape else { continue };
                    let (xa, xb) = (xa + floor.origin_x, xb + floor.origin_x);
                    if surf.disc_x().is_none() && (r0 - r1).abs() < 1e-9 && r0 > r_in - 1e-6 && r0 < r_out + 1e-6 && from < xb && to > xa {
                        surf.cuts.push(nth);
                    }
                }
            }
        }
    }

    /// Add another shell's ships after this one's: one patch tree draws them all (the lineup of
    /// every size, data/ship/drums.ron's `lineup`).
    pub fn append(&mut self, other: Shell) {
        let (s0, c0, w0, k0) = (self.surfaces.len() as u32, self.cuts.len(), self.walls.len(), self.ships);
        self.roots.extend(other.roots.iter().map(|&(s, u, v)| (s + s0, u, v)));
        self.cuts.extend(other.cuts);
        self.walls.extend(other.walls);
        self.surfaces.extend(other.surfaces.into_iter().map(|mut surf| {
            surf.cuts.iter_mut().for_each(|c| *c += c0);
            if let SurfaceShape::Walls { ref mut first, ref mut last } = surf.shape {
                *first += w0;
                *last += w0;
            }
            surf.ship += k0;
            surf
        }));
        self.ships += other.ships;
    }

    /// A key for surface `s` made from everything that shapes its patches (its shape, kind, facing,
    /// roots, openings and the grid): two shells' surfaces with one key build the same patches.
    pub fn surface_key(&self, s: usize) -> u64 {
        use std::hash::{Hash, Hasher};
        let surf = &self.surfaces[s];
        let mut h = std::collections::hash_map::DefaultHasher::new();
        // The Debug form holds every field, the f64s to their last bit.
        format!("{surf:?}").hash(&mut h);
        for &c in &surf.cuts {
            format!("{:?}", self.cuts[c]).hash(&mut h);
        }
        if let SurfaceShape::Walls { first, last } = surf.shape {
            format!("{:?}", &self.walls[first..last]).hash(&mut h);
        }
        self.grid.hash(&mut h);
        h.finish()
    }

    /// Every surface's key, in order.
    pub fn surface_keys(&self) -> Vec<u64> {
        (0..self.surfaces.len()).map(|s| self.surface_key(s)).collect()
    }

    /// Every root by (its surface's key, across, along): how a patch of an older shell finds its
    /// root in this one (with the older shell's `surface_keys`).
    pub fn roots_by_key(&self) -> std::collections::HashMap<(u64, u32, u32), u32> {
        let keys = self.surface_keys();
        self.roots.iter().enumerate().map(|(i, &(s, ru, rv))| ((keys[s as usize], ru, rv), i as u32)).collect()
    }

    /// The (surface, u0, v0, u1, v1) a patch covers.
    pub fn patch_rect(&self, key: &PatchKey) -> Option<(usize, f64, f64, f64, f64)> {
        let &(s, ru, rv) = self.roots.get(key.root as usize)?;
        let surf = &self.surfaces[s as usize];
        let (pu, pv, du, dv) = surf.root_rect(key);
        let (nu, nv) = (surf.roots_u as f64, surf.roots_v as f64);
        let u0 = (ru as f64 + pu) / nu;
        let v0 = (rv as f64 + pv) / nv;
        Some((s as usize, u0, v0, u0 + du / nu, v0 + dv / nv))
    }

    /// How far from the eye the members of surface `s` are drawn, metres (None for any other surface),
    /// with `px_per_rad` pixels a radian and patches split at `split_px`: every patch with a piece of
    /// one nearer than this is built (`surface_patches::select`), so they can fade out by here
    /// and no patch's edge ever shows.
    pub fn members_reach_m(&self, s: usize, px_per_rad: f64, split_px: f64) -> Option<f64> {
        match self.surfaces[s].shape {
            SurfaceShape::Members { error_m, .. } => Some(error_m * px_per_rad / split_px.max(1e-6)),
            _ => None,
        }
    }

    /// Whether a patch of a run of members is fine enough to draw them: each side at most its
    /// surface's `side_m` (None for any other surface).
    fn members_fine(&self, s: usize, u0: f64, v0: f64, u1: f64, v1: f64) -> Option<bool> {
        let SurfaceShape::Members { x0, x1, theta0, theta1, side_m, member, .. } = self.surfaces[s].shape else { return None };
        let round = (theta1 - theta0) * (u1 - u0) * member.radii().1;
        let along = (x1 - x0) * (v1 - v0);
        Some(round <= side_m * (1.0 + 1e-9) && along <= side_m * (1.0 + 1e-9))
    }

    /// One patch's mesh: f32 offsets from its anchor (ring frame, f64), its triangles front-facing
    /// the surface's way (both ways for a two-sided one), with a skirt.
    pub fn patch_mesh(&self, key: &PatchKey) -> Option<PatchMesh> {
        let (s, u0, v0, u1, v1) = self.patch_rect(key)?;
        let surf = &self.surfaces[s];
        // The anchor is in the ship frame; the mesh is built in its ship's ring frame, from the
        // anchor moved back into it (the same f32 offsets either way).
        let (world_anchor, _) = self.bound(key);
        let anchor = world_anchor - surf.at;
        if let SurfaceShape::Members { x0, x1, theta0, theta1, member, .. } = surf.shape {
            // The members inside it once it is fine; nothing before (the glass's own lines carry
            // them from afar).
            let (ta, tb) = (theta0 + (theta1 - theta0) * u0, theta0 + (theta1 - theta0) * u1);
            let (xa, xb) = (x0 + (x1 - x0) * v0, x0 + (x1 - x0) * v1);
            let mid = (ta + tb) / 2.0 * member.radii().1;
            let mut mesh = MemberMesh { anchor, off: (mid / UV_WRAP_M).floor() * UV_WRAP_M, vertices: Vec::new(), indices: Vec::new() };
            if self.members_fine(s, u0, v0, u1, v1) == Some(true) {
                member.build(&mut mesh, (ta, tb, u1 >= 1.0 - 1e-12), (xa, xb, v1 >= 1.0 - 1e-12), (x0, x1));
            }
            return Some(PatchMesh { anchor: world_anchor, kind: surf.kind.clone(), surface: s, vertices: mesh.vertices, indices: mesh.indices });
        }
        if let SurfaceShape::Walls { first, last } = surf.shape {
            // Each face two triangles, seen from the side its corners go round (their order).
            let mut vertices = Vec::with_capacity((last - first) * 4);
            let mut indices = Vec::with_capacity((last - first) * 6);
            for Quad { at: p, normals } in &self.walls[first..last] {
                let base = vertices.len() as u32;
                // Texture coordinates in metres along the wall's own two sides.
                let (w, h) = ((p[1] - p[0]).length(), (p[3] - p[0]).length());
                for (k, q) in p.iter().enumerate() {
                    vertices.push(vertex(*q - anchor, normals[k], (k == 1 || k == 2) as u8 as f64 * w, (k >= 2) as u8 as f64 * h));
                }
                indices.extend_from_slice(&[base, base + 1, base + 2, base, base + 2, base + 3]);
            }
            return Some(PatchMesh { anchor: world_anchor, kind: surf.kind.clone(), surface: s, vertices, indices });
        }
        let us = surf.columns(u0, u1, self.grid);
        let vs: Vec<f64> = (0..=self.grid).map(|i| v0 + (v1 - v0) * i as f64 / self.grid as f64).collect();
        let (cols, rows) = (us.len(), vs.len());
        let skirt = (surf.error(u0, v0, u1, v1, self.grid) * 2.0).max(0.02);
        let mut vertices = Vec::with_capacity(cols * rows + 2 * (cols + rows));
        let mut normals = Vec::with_capacity(cols * rows);
        let mut points = Vec::with_capacity(cols * rows);
        // Texture coordinates: metres on the surface, less whole `UV_WRAP_M` spans chosen from the
        // patch's middle, worked in f64 (each vertex's own, never an f32 u stretched over a hull).
        let (mid_s, mid_t) = surf.metric((u0 + u1) / 2.0, (v0 + v1) / 2.0);
        let off = if surf.whole_uv { (0.0, 0.0) } else { ((mid_s / UV_WRAP_M).floor() * UV_WRAP_M, (mid_t / UV_WRAP_M).floor() * UV_WRAP_M) };
        let uvm = |u: f64, v: f64| {
            let (s, t) = surf.metric(u, v);
            (s - off.0, t - off.1)
        };
        let mut uvs = Vec::with_capacity(cols * rows);
        for &v in &vs {
            for &u in &us {
                let p = surf.point(u, v);
                let n = surf.shape_normal(u, v) * surf.facing;
                let (s, t) = uvm(u, v);
                points.push(p);
                normals.push(n);
                uvs.push((s, t));
                vertices.push(vertex(p - anchor, n, s, t));
            }
        }
        let mut indices: Vec<u32> = Vec::with_capacity((cols - 1) * (rows - 1) * 6);
        // Wind the triangles so each faces the surface's front (counter-clockwise seen from it).
        let at = |c: usize, r: usize| (r * cols + c) as u32;
        let quad = |a: u32, b: u32, c: u32, d: u32, indices: &mut Vec<u32>, flip: bool| {
            if flip {
                indices.extend_from_slice(&[a, c, b, a, d, c]);
            } else {
                indices.extend_from_slice(&[a, b, c, a, c, d]);
            }
        };
        // Which way the grid winds, from a cell in the middle (a disc's middle row is one point).
        let (mc, mr) = ((cols - 1) / 2, (rows - 1) / 2);
        let (pa, pb, pc) = (points[mr * cols + mc], points[mr * cols + mc + 1], points[(mr + 1) * cols + mc]);
        let face = (pb - pa).cross(pc - pa);
        let flip = face.dot(normals[mr * cols + mc]) < 0.0;
        // The openings this surface has that reach into this patch.
        let box_of = |all: &mut dyn Iterator<Item = (f64, f64)>| all.fold(((f64::MAX, f64::MAX), (f64::MIN, f64::MIN)), |(l, h), (y, z)| ((l.0.min(y), l.1.min(z)), (h.0.max(y), h.1.max(z))));
        let cuts: Vec<&Cut> = surf
            .cuts
            .iter()
            .map(|&c| &self.cuts[c])
            .filter(|cut| {
                let (lo, hi) = box_of(&mut points.iter().filter(|p| cut.reaches(**p)).map(|p| cut.flattened(*p)));
                let (clo, chi) = box_of(&mut cut.corners().into_iter());
                clo.0 <= hi.0 && chi.0 >= lo.0 && clo.1 <= hi.1 && chi.1 >= lo.1
            })
            .collect();
        for r in 0..rows - 1 {
            for c in 0..cols - 1 {
                if cuts.is_empty() {
                    quad(at(c, r), at(c + 1, r), at(c + 1, r + 1), at(c, r + 1), &mut indices, flip);
                    continue;
                }
                // Clipped exactly against every opening in the plane it is given in (the module's CUTS).
                let tris = if flip { [[at(c, r), at(c + 1, r + 1), at(c + 1, r)], [at(c, r), at(c, r + 1), at(c + 1, r + 1)]] } else { [[at(c, r), at(c + 1, r), at(c + 1, r + 1)], [at(c, r), at(c + 1, r + 1), at(c, r + 1)]] };
                for t in tris {
                    let corner = |i: u32| {
                        let (cc, rr) = (i as usize % cols, i as usize / cols);
                        ClipPoint { y: 0.0, z: 0.0, at: points[i as usize], u: us[cc], v: vs[rr] }
                    };
                    let mut polys: Vec<Vec<ClipPoint>> = vec![vec![corner(t[0]), corner(t[1]), corner(t[2])]];
                    for cut in cuts.iter().filter(|cut| t.iter().all(|&i| cut.reaches(points[i as usize]))) {
                        let mut next = Vec::new();
                        for mut poly in polys {
                            for q in &mut poly {
                                (q.y, q.z) = cut.flattened(q.at);
                            }
                            // Fan the convex polygon into triangles, each clipped on its own.
                            for k in 1..poly.len() - 1 {
                                next.extend(triangle_less_cut([poly[0], poly[k], poly[k + 1]], cut));
                            }
                        }
                        polys = next;
                    }
                    for poly in polys {
                        let base = vertices.len() as u32;
                        for q in &poly {
                            let (s, t) = uvm(q.u, q.v);
                            vertices.push(vertex(q.at - anchor, surf.shape_normal(q.u, q.v) * surf.facing, s, t));
                        }
                        for k in 1..poly.len() as u32 - 1 {
                            indices.extend_from_slice(&[base, base + k, base + k + 1]);
                        }
                    }
                }
            }
        }
        // The skirt: each edge's points again, pushed back into the surface by `skirt`. On a surface
        // with openings each edge segment is first cut to its pieces outside them, so no skirt
        // crosses a hole.
        let edge = |ring: Vec<usize>, vertices: &mut Vec<Vertex>, indices: &mut Vec<u32>| {
            if !cuts.is_empty() {
                for k in 0..ring.len() - 1 {
                    let (a, b) = (points[ring[k]], points[ring[k + 1]]);
                    let n = normals[ring[k]];
                    let (ua, ub) = (uvs[ring[k]], uvs[ring[k + 1]]);
                    let lerp = |f: f64| (ua.0 + (ub.0 - ua.0) * f, ua.1 + (ub.1 - ua.1) * f);
                    for (ta, tb) in segment_outside(a, b, &cuts) {
                        let (pa, pb) = (a + (b - a) * ta, a + (b - a) * tb);
                        let (qa, qb) = (lerp(ta), lerp(tb));
                        let base = vertices.len() as u32;
                        for (p, q) in [(pa, qa), (pb, qb), (pa - n * skirt, qa), (pb - n * skirt, qb)] {
                            vertices.push(vertex(p - anchor, n, q.0, q.1));
                        }
                        let (a, b, sa, sb) = (base, base + 1, base + 2, base + 3);
                        indices.extend_from_slice(&[a, sb, b, a, sa, sb, a, b, sb, a, sb, sa]);
                    }
                }
                return;
            }
            let base = vertices.len() as u32;
            for &i in &ring {
                let p = points[i] - normals[i] * skirt;
                vertices.push(vertex(p - anchor, normals[i], uvs[i].0, uvs[i].1));
            }
            for k in 0..ring.len() - 1 {
                let (a, b) = (ring[k] as u32, ring[k + 1] as u32);
                let (sa, sb) = (base + k as u32, base + k as u32 + 1);
                indices.extend_from_slice(&[a, sb, b, a, sa, sb, a, b, sb, a, sb, sa]);
            }
        };
        edge((0..cols).collect(), &mut vertices, &mut indices);
        edge((0..cols).map(|c| (rows - 1) * cols + c).collect(), &mut vertices, &mut indices);
        edge((0..rows).map(|r| r * cols).collect(), &mut vertices, &mut indices);
        edge((0..rows).map(|r| r * cols + cols - 1).collect(), &mut vertices, &mut indices);
        if surf.two_sided {
            let n = vertices.len();
            for i in 0..n {
                let mut back = vertices[i];
                back.normal = [-back.normal[0], -back.normal[1], -back.normal[2]];
                vertices.push(back);
            }
            let front = indices.clone();
            for t in front.chunks(3) {
                indices.extend_from_slice(&[t[0] + n as u32, t[2] + n as u32, t[1] + n as u32]);
            }
        }
        Some(PatchMesh { anchor: world_anchor, kind: surf.kind.clone(), surface: s, vertices, indices })
    }
}

fn vertex(offset: DVec3, n: DVec3, u: f64, v: f64) -> Vertex {
    Vertex { position: [offset.x as f32, offset.y as f32, offset.z as f32], normal: [n.x as f32, n.y as f32, n.z as f32], uv: [u as f32, v as f32] }
}

/// One built patch.
#[derive(Debug, Clone)]
pub struct PatchMesh {
    /// Where the offsets are measured from, in the ship frame (its ship placed).
    pub anchor: DVec3,
    /// The zone kind it is drawn in.
    pub kind: String,
    /// Its surface (`Shell::surfaces`): the materials look finds its material from it.
    pub surface: usize,
    /// Each vertex's `uv` is its place on the surface in metres, less whole `UV_WRAP_M` spans.
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl PatchSurface for Shell {
    fn root_count(&self) -> u32 {
        self.roots.len() as u32
    }

    fn bound(&self, key: &PatchKey) -> (DVec3, f64) {
        let Some((s, u0, v0, u1, v1)) = self.patch_rect(key) else { return (DVec3::ZERO, 0.0) };
        let surf = &self.surfaces[s];
        if let SurfaceShape::Walls { first, last } = surf.shape {
            // Every corner of every wall.
            let corners: Vec<DVec3> = self.walls[first..last].iter().flat_map(|q| q.at).map(|p| p + surf.at).collect();
            let c = corners.iter().fold(DVec3::ZERO, |a, p| a + *p) / corners.len().max(1) as f64;
            let r = corners.iter().map(|p| (*p - c).length()).fold(0.0, f64::max);
            return (c, r);
        }
        if let SurfaceShape::Members { x0, x1, theta0, theta1, member, .. } = surf.shape {
            // Its corners and the middle of its turn, at both radii it reaches, padded by its
            // turn's bow and by a member's width (a member on the patch's edge stands half or all
            // of its width past it).
            let (r_lo, r_hi) = member.radii();
            let mut pts = Vec::with_capacity(12);
            for th in [theta0 + (theta1 - theta0) * u0, theta0 + (theta1 - theta0) * (u0 + u1) / 2.0, theta0 + (theta1 - theta0) * u1] {
                let (s, c) = det_math::sin_cos(th);
                for x in [x0 + (x1 - x0) * v0, x0 + (x1 - x0) * v1] {
                    for r in [r_lo, r_hi] {
                        pts.push(DVec3::new(x, -r * c, r * s) + surf.at);
                    }
                }
            }
            let c = pts.iter().fold(DVec3::ZERO, |a, p| a + *p) / pts.len() as f64;
            let r = pts.iter().map(|p| (*p - c).length()).fold(0.0, f64::max);
            return (c, r + surf.error(u0, v0, u1, v1, 2) + member.pad_m());
        }
        // The corners, the edges' middles and the centre, padded by the patch's own curve.
        let mut pts = [DVec3::ZERO; 9];
        for (k, (u, v)) in [(u0, v0), (u1, v0), (u0, v1), (u1, v1), ((u0 + u1) / 2.0, v0), ((u0 + u1) / 2.0, v1), (u0, (v0 + v1) / 2.0), (u1, (v0 + v1) / 2.0), ((u0 + u1) / 2.0, (v0 + v1) / 2.0)].into_iter().enumerate() {
            pts[k] = surf.point(u, v) + surf.at;
        }
        let c = pts.iter().fold(DVec3::ZERO, |a, p| a + *p) / pts.len() as f64;
        let r = pts.iter().map(|p| (*p - c).length()).fold(0.0, f64::max);
        (c, r + surf.bow(u0, v0, u1, v1, 1))
    }

    fn error_m(&self, key: &PatchKey) -> f64 {
        match self.patch_rect(key) {
            // A run of members: their width while the patch is too coarse to draw them, then none.
            Some((s, u0, v0, u1, v1)) => match (self.members_fine(s, u0, v0, u1, v1), self.surfaces[s].shape) {
                (Some(true), _) => 0.0,
                (Some(false), SurfaceShape::Members { error_m, .. }) => error_m,
                _ => self.surfaces[s].error(u0, v0, u1, v1, self.grid),
            },
            None => 0.0,
        }
    }

    /// A run of members splits by its error alone: drawn exactly once fine and not at all before,
    /// its patches gain nothing from splitting for their curve, and the culling of a fine one is
    /// not worth the draws that splitting it on would add. Flat faces drawn whole as one patch never
    /// split at all: a quarter of them would be all of them again (BUG-807).
    fn splits_by_angle(&self, key: &PatchKey) -> bool {
        let one_way = |s: usize| matches!(self.surfaces[s].shape, SurfaceShape::Members { .. } | SurfaceShape::Walls { .. });
        self.patch_rect(key).map(|(s, ..)| !one_way(s)).unwrap_or(true)
    }

    /// A coarse patch of members draws nothing, so the leaf budget does not count it.
    fn draws(&self, key: &PatchKey) -> bool {
        self.patch_rect(key).map(|(s, u0, v0, u1, v1)| self.members_fine(s, u0, v0, u1, v1) != Some(false)).unwrap_or(true)
    }
}

#[cfg(test)]
mod tests {
    use super::super::{generate, GenData};
    use super::*;
    use humanity_core::surface_patches::{select, SelectParams};
    use std::collections::HashSet;

    fn shell_of(id: &str, cut: Cutaway) -> (ShipPlan, Shell) {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let d = GenData::load(&dir).expect("the ship generator's data loads");
        // The master plan's colony modules are the generator tests' fixtures since they left the data.
        let order = crate::ship_gen::tests::colony(id).unwrap_or_else(|| d.orders.iter().find(|(i, _)| i == id).expect("the order is in the repo").1.clone());
        let plan = generate(id, &order, &d.rules, &d.bow);
        let shell = Shell::of(&plan, cut, 16);
        (plan, shell)
    }

    /// No two faces are left lying on one another, in any size or cut: the plan's parts overlap (the
    /// radiators on an end cap's face, the cap over the layers' ends, the bearing inside the cap), and
    /// coplanar faces drawn together fight for the same pixels (seen at the 10,000-home ring's edge,
    /// 2026-12-18). Discs on one plane, cylinders of one radius and the half cut's faces are each
    /// checked pair by pair.
    #[test]
    fn ship_shell_no_two_faces_lie_on_one_another() {
        let span = |s: &ShellSurface| match s.shape {
            SurfaceShape::Revolved { x0, r0, x1, r1, .. } if (x1 - x0).abs() < 1e-9 => Some((true, x0, r0.min(r1), r0.max(r1))),
            SurfaceShape::Revolved { x0, r0, x1, r1, .. } if (r1 - r0).abs() < 1e-9 => Some((false, r0, x0.min(x1), x0.max(x1))),
            _ => None,
        };
        for id in ["sector_car", "drum1_train", "steel_ship", "colony_10k", "colony_100k", "colony_1m"] {
            for cut in [Cutaway::Whole, Cutaway::Half] {
                let (plan, shell) = shell_of(id, cut);
                let n = shell.surfaces.len();
                for i in 0..n {
                    for j in i + 1..n {
                        let (a, b) = (&shell.surfaces[i], &shell.surfaces[j]);
                        if let (Some((da, ka, a0, a1)), Some((db, kb, b0, b1))) = (span(a), span(b)) {
                            let overlap = a1.min(b1) - a0.max(b0);
                            assert!(
                                da != db || (ka - kb).abs() > 1e-3 || overlap <= 1e-3,
                                "{id} {cut:?}: {} and {} lie on one another over {overlap:.3} m ({:?} / {:?})",
                                plan.parts[a.part].id, plan.parts[b.part].id, a.shape, b.shape
                            );
                        }
                        if let (SurfaceShape::Flat { x0, x1, r0, r1, up }, SurfaceShape::Flat { x0: p0, x1: p1, r0: q0, r1: q1, up: up2 }) = (a.shape, b.shape) {
                            let ox = x1.min(p1) - x0.max(p0);
                            let or = r1.min(q1) - r0.max(q0);
                            assert!(
                                up != up2 || ox <= 1e-3 || or <= 1e-3,
                                "{id}: the cut faces of {} and {} overlap ({ox:.3} by {or:.3} m)",
                                plan.parts[a.part].id, plan.parts[b.part].id
                            );
                        }
                    }
                }
            }
        }
    }

    /// Every patch of every surface, built at a middling depth, lies on its true surface: the
    /// floor's cylinder at its radius, a cut face on the plane z = 0, a roof between gutter and crown.
    #[test]
    fn ship_shell_patches_lie_on_their_surfaces() {
        let (plan, shell) = shell_of("colony_1m", Cutaway::Half);
        assert!(!shell.surfaces.is_empty());
        let mut flats = 0;
        for (root, &(s, ..)) in shell.roots.iter().enumerate().step_by(7) {
            let key = PatchKey::root(root as u32).child(1).child(2);
            let mesh = shell.patch_mesh(&key).expect("a patch");
            let surf = &shell.surfaces[s as usize];
            for v in mesh.vertices.iter().take(17 * 17) {
                let p = mesh.anchor + DVec3::new(v.position[0] as f64, v.position[1] as f64, v.position[2] as f64);
                match surf.shape {
                    SurfaceShape::Revolved { x0, r0, x1, r1, .. } if (r0 - r1).abs() < 1e-9 && (x1 - x0) > 0.0 => {
                        // The floor's plates lie in from their circle.
                        let r = (p.y * p.y + p.z * p.z).sqrt() + surf.ground.map_or(0.0, |g| g.floor.rise(p.z.atan2(-p.y)));
                        assert!((r - r0).abs() < 0.01, "{} at {r} not {r0}", plan.parts[surf.part].role);
                    }
                    SurfaceShape::Flat { .. } => {
                        flats += 1;
                        assert!(p.z.abs() < 1e-3);
                    }
                    SurfaceShape::Vaults { spring_r, rise_m, .. } | SurfaceShape::RoundVault { spring_r, rise_m, .. } => {
                        let r = (p.y * p.y + p.z * p.z).sqrt();
                        assert!(r <= spring_r + 0.01 && r >= spring_r - rise_m - 0.01, "a roof point at {r}");
                    }
                    _ => {}
                }
            }
        }
        assert!(flats > 0, "the half cut has cut faces");
    }

    /// The half cut keeps only the -z side; the cut across keeps only what is fore of the cut.
    #[test]
    fn ship_shell_cutaways_take_away_what_they_say() {
        let (_, half) = shell_of("colony_1m", Cutaway::Half);
        let (plan, _) = shell_of("colony_1m", Cutaway::Whole);
        let x_cut = plan.rings[0].x0 + 100.0;
        let (_, across) = shell_of("colony_1m", Cutaway::Across { x: x_cut });
        for s in &half.surfaces {
            for (u, v) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0), (0.3, 0.7)] {
                assert!(s.point(u, v).z <= 1e-6, "a half-cut point on +z");
            }
        }
        for s in &across.surfaces {
            for (u, v) in [(0.0, 0.0), (0.5, 0.5), (1.0, 1.0)] {
                assert!(s.point(u, v).x <= x_cut + 1e-6, "a point past the cut");
            }
        }
    }

    /// Every face of a solid faces out of it: the hull's outer face away from the axis, its inner
    /// face toward it, the fore end cap's outer disc toward -x.
    #[test]
    fn ship_shell_faces_point_out_of_their_solids() {
        let (plan, shell) = shell_of("drum1_train", Cutaway::Whole);
        // Every face of every ring-shaped part still points out of its own solid, the pieces
        // resolve_coplanar_faces cut back included. (The hull itself shows no face on Drum 1: the
        // shield, the underside and the end caps lie on all of it.)
        let mut checked = 0;
        for f in &shell.surfaces {
            let Shape::Ring { x0: hx0, x1: hx1, r_in, r_out } = plan.parts[f.part].shape else { continue };
            let p = f.point(0.3, 0.5);
            let n = f.shape_normal(0.3, 0.5) * f.facing;
            match f.shape {
                SurfaceShape::Revolved { x0, x1, r0, .. } if x1 > x0 => {
                    let out = DVec3::new(0.0, p.y, p.z).normalize();
                    let want = if (r0 - r_out).abs() < 1e-9 { 1.0 } else { -1.0 };
                    assert!((r0 - r_out).abs() < 1e-9 || (r0 - r_in).abs() < 1e-9, "a cylinder off its solid");
                    assert!(n.dot(out) * want > 0.99, "{}: a cylinder faces the wrong way", plan.parts[f.part].id);
                    checked += 1;
                }
                SurfaceShape::Revolved { x0, .. } => {
                    let want = if (x0 - hx0).abs() < 1e-9 { -1.0 } else { 1.0 };
                    assert!((x0 - hx0).abs() < 1e-9 || (x0 - hx1).abs() < 1e-9, "a disc off its solid");
                    assert!(n.x * want > 0.99, "{}: a disc faces the wrong way", plan.parts[f.part].id);
                    checked += 1;
                }
                _ => {}
            }
        }
        assert!(checked > 20, "only {checked} faces checked");
    }

    /// THE FLOOR UNDERFOOT (2026-12-19). A person stands inside the homes' band, on its floor, so
    /// looking down the zone view shows them the band's floor, facing the axis, and nothing at the
    /// floor's radius faces away from them: on the steel ship's first ring, halfway along. Seen red
    /// 2026-12-19 with the band's floor facing out, as a solid's faces do: it met the deck's top face
    /// to face, both went, and no face was left at the floor (the captures from the floor on 12-18
    /// and 12-19 showed the stars below the horizon).
    #[test]
    fn ship_shell_the_floor_underfoot_faces_the_person() {
        let (plan, shell) = shell_of("steel_ship", Cutaway::Whole);
        let ring = &plan.rings[0];
        let (r, x) = (ring.radius_m, (ring.x0 + ring.x1) / 2.0);
        let under: Vec<&ShellSurface> = shell
            .surfaces
            .iter()
            .filter(|s| match s.shape {
                SurfaceShape::Revolved { x0, x1, r0, r1, .. } => (r0 - r).abs() < 1e-6 && (r1 - r).abs() < 1e-6 && x0.min(x1) <= x && x0.max(x1) >= x,
                _ => false,
            })
            .collect();
        let seen: Vec<(&str, f64)> = under.iter().map(|s| (s.kind.as_str(), s.facing)).collect();
        assert!(under.iter().any(|s| s.facing < 0.0 && s.kind == "homes"), "the homes' floor under a person, facing them: {seen:?}");
        assert!(!under.iter().any(|s| s.facing > 0.0), "nothing at the floor faces away from the person: {seen:?}");
    }

    /// The disc's drawn area, in its own plane, over every patch `depth` levels down: only the
    /// triangles lying wholly on the disc (a skirt's leave it), and a check that none of them, and no
    /// skirt's top edge, lies inside an opening.
    fn disc_area(shell: &Shell, s: usize, depth: u8) -> f64 {
        let x = shell.surfaces[s].disc_x().expect("a disc");
        let cuts: Vec<&Cut> = shell.surfaces[s].cuts.iter().map(|&c| &shell.cuts[c]).collect();
        let mut area = 0.0;
        let roots: Vec<u32> = shell.roots.iter().enumerate().filter(|(_, r)| r.0 as usize == s).map(|(i, _)| i as u32).collect();
        let mut keys: Vec<PatchKey> = roots.iter().map(|&r| PatchKey::root(r)).collect();
        for _ in 0..depth {
            keys = keys.iter().flat_map(|k| (0..4).map(move |q| k.child(q))).collect();
        }
        for key in keys {
            let m = shell.patch_mesh(&key).expect("a patch");
            let at = |i: u32| m.anchor + DVec3::new(m.vertices[i as usize].position[0] as f64, m.vertices[i as usize].position[1] as f64, m.vertices[i as usize].position[2] as f64);
            for t in m.indices.chunks(3) {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let on = [a, b, c].iter().filter(|p| (p.x - x).abs() < 1e-4).count();
                if on == 3 {
                    area += 0.5 * ((b.y - a.y) * (c.z - a.z) - (b.z - a.z) * (c.y - a.y)).abs();
                    let (gy, gz) = ((a.y + b.y + c.y) / 3.0, (a.z + b.z + c.z) / 3.0);
                    assert!(!cuts.iter().any(|cut| cut.inside(gy, gz)), "a triangle drawn inside an opening");
                } else {
                    // A skirt's top edge stays out of every opening (its corners may sit on one's side).
                    for p in [a, b, c].iter().filter(|p| (p.x - x).abs() < 1e-4) {
                        let shrunk = cuts.iter().any(|cut| Cut { w: cut.w - 0.01, h: cut.h - 0.01, ..**cut }.inside(p.y, p.z));
                        assert!(!shrunk, "a skirt hangs into an opening");
                    }
                }
            }
        }
        area
    }

    /// WHAT IS DRAWN WHOLE IS DRAWN ONCE (BUG-807). Three dishes stand far apart on the disc's rim as one surface of flat
    /// faces, and its patch is all of them, however deep in the tree. From Main Street it filled more of the view than one
    /// patch may, so it split, and 973 patches each drew all three. From the middle of each such surface and from
    /// three places in the first ring and out past the disc, each is drawn by one patch.
    #[test]
    fn ship_shell_faces_drawn_whole_are_drawn_once() {
        let (plan, shell) = shell_of("steel_ship", Cutaway::Whole);
        let p = SelectParams { split_px: 1.5, keep_split: 0.7, px_per_rad: 1100.0, max_angle_rad: 40f64.to_radians(), max_depth: 22, max_leaves: 2000, max_requests: 48, round_m: 0.0 };
        let whole: Vec<usize> = (0..shell.surfaces.len()).filter(|&s| matches!(shell.surfaces[s].shape, SurfaceShape::Walls { .. })).collect();
        assert!(whole.iter().any(|&s| plan.parts[shell.surfaces[s].part].role == "disc_dish"), "the ship has its dishes");
        let mut eyes: Vec<DVec3> = (0..shell.roots.len()).filter(|&n| whole.contains(&(shell.roots[n].0 as usize))).map(|n| shell.bound(&PatchKey::root(n as u32)).0).collect();
        eyes.extend([DVec3::new(0.0, -2300.0, 0.0), DVec3::new(1500.0, -2300.0, 100.0), DVec3::new(9000.0, 0.0, 0.0)]);
        for eye in eyes {
            let sel = select(&shell, eye, &|_, _| true, &std::collections::HashSet::new(), &|_| true, &p);
            for &s in &whole {
                let drawn = sel.draws.iter().filter(|k| shell.patch_rect(k).is_some_and(|(of, ..)| of == s)).count();
                assert_eq!(drawn, 1, "{} drawn {drawn} times from {eye}", plan.parts[shell.surfaces[s].part].role);
            }
        }
    }

    /// THE LIFT OPENINGS ARE HOLES, EXACTLY (ship-geometry.md rung 1: "spoke-lift openings per cap
    /// as cuts"). On Drum 1's caps, each lift has an opening through the cap and its shield; the
    /// disc drawn with them is the disc drawn without them less exactly their area, at the root and
    /// three levels down (an opening on a root's edge included); nothing is drawn inside one; and each
    /// has its four walls through the plate.
    #[test]
    fn ship_shell_lift_openings_are_exact_holes() {
        let (plan, shell) = shell_of("drum1_train", Cutaway::Whole);
        let Shape::BarsAround { count, .. } = plan.parts.iter().find(|p| p.role == "spoke_lifts").expect("drum 1 has spoke lifts").shape else { unreachable!() };
        assert!(count >= 1 && !shell.cuts.is_empty() && shell.cuts.len() % count as usize == 0, "{} openings for {count} lifts an end", shell.cuts.len());
        assert_eq!(shell.walls.len(), shell.cuts.len() * 4, "four walls an opening");
        let caps = shell.surfaces.iter().filter(|s| matches!(s.shape, SurfaceShape::Walls { .. })).count();
        assert!(caps >= 1 && caps <= shell.cuts.len(), "one wall surface a cap, {caps} for {} openings", shell.cuts.len());
        // A disc whose piece holds its openings whole (a cap's disc may be cut back in pieces
        // round the parts that lie on it, each carrying the cap's openings).
        let holds = |surf: &ShellSurface| match surf.shape {
            SurfaceShape::Revolved { r0, r1, .. } => {
                !surf.cuts.is_empty()
                    && surf.cuts.iter().all(|&c| {
                        let cut = &shell.cuts[c];
                        let r_mid = (cut.mid.0 * cut.mid.0 + cut.mid.1 * cut.mid.1).sqrt();
                        r_mid - cut.h / 2.0 > r0.min(r1) && r_mid + cut.h / 2.0 < r0.max(r1)
                    })
            }
            _ => false,
        };
        let s = shell.surfaces.iter().position(holds).expect("a disc with openings");
        let holes: f64 = shell.surfaces[s].cuts.iter().map(|&c| shell.cuts[c].w * shell.cuts[c].h).sum();
        let mut whole = shell.clone();
        whole.surfaces[s].cuts.clear();
        for depth in [0u8, 3] {
            let (with, without) = (disc_area(&shell, s, depth), disc_area(&whole, s, depth));
            // Within the f32 offsets' rounding over the patch's whole area.
            assert!(((without - with) - holes).abs() < (1e-5 * without).max(1e-3), "depth {depth}: the openings took {} m2, not {holes} m2", without - with);
        }
    }

    /// The area seen from straight above of the patches of surface `s` round (x, z), ship metres:
    /// those four levels down that hold it and their neighbours, up to the far edge of `cut`. A
    /// skirt's two sides cancel. Where the surface has that opening, nothing level may lie inside it.
    fn area_from_above(shell: &Shell, s: usize, cut: &Cut) -> f64 {
        let mut keys: Vec<PatchKey> = shell.roots.iter().enumerate().filter(|(_, r)| r.0 as usize == s).map(|(i, _)| PatchKey::root(i as u32)).collect();
        for _ in 0..6 {
            keys = keys
                .iter()
                .flat_map(|k| (0..4).map(move |q| k.child(q)))
                .filter(|k| {
                    let (c, r) = shell.bound(k);
                    let (x, z) = cut.flattened(c);
                    cut.reaches(c) && (x - cut.mid.0).hypot(z - cut.mid.1) < r + cut.w + cut.h
                })
                .collect();
        }
        assert!(!keys.is_empty(), "patches of surface {s} round the opening");
        let opened = shell.surfaces[s].cuts.iter().any(|&c| shell.cuts[c].mid == cut.mid);
        let mut area = 0.0;
        for key in keys {
            let m = shell.patch_mesh(&key).expect("a patch");
            // On the floor laid flat, where the shaft stands.
            let at = |i: u32| {
                let p = m.vertices[i as usize].position;
                cut.from.expect("a shaft's").point(m.anchor + DVec3::new(p[0] as f64, p[1] as f64, p[2] as f64))
            };
            for t in m.indices.chunks(3) {
                let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                let n = (b - a).cross(c - a);
                area += n.y / 2.0;
                if opened && n.y.abs() > 0.9 * n.length() {
                    let g = (a + b + c) / 3.0;
                    assert!(!Cut { w: cut.w - 0.01, h: cut.h - 0.01, ..*cut }.inside(g.x, g.z), "the deck lies across the shaft at {g}");
                }
            }
        }
        area
    }

    /// A SHAFT THROUGH THE DECK IS OPEN (2026-12-22; shafts.rs): on the world ship as shipped, the
    /// home's lift goes down to its pod through a hole in the deck's top and its underside, exactly
    /// the size its walls close off, and the deck is whole everywhere else, the far side overhead
    /// included. A shaft with a side left open, or one that stops inside the deck, opens nothing.
    ///
    /// Seen red 2026-12-22 with the deck's top alone cut ("its top and its underside: [2286.0] of 2286
    /// and 2291") and with the opening a quarter turned ("2.55 m along by 3.1 m round").
    #[test]
    fn ship_shell_the_deck_is_open_over_the_homes_lift() {
        use crate::ship_gen::shafts::{closed_off, tall_walls};
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let drums = crate::drums::Drums::load(&dir).expect("drums.ron");
        let d = GenData::load(&dir).expect("the ship generator's data");
        // Without its air, as the game draws it: the halls under the deck touch its underside, and a
        // face two parts share is not drawn.
        let (plan, _) = shell_of(&drums.world_ship, Cutaway::Whole);
        let whole = Shell::of_without(&plan, Cutaway::Whole, 16, &|role| role == "underside" || role == "hangars");
        let shared = crate::ring_plots::SharedPlaces::load(&dir).expect("shared places");
        let floor = crate::ring_plots::floor_of(&plan, &d.rules, &shared, &crate::home_cells::Homes::load(&dir).expect("homes.ron")).expect("its floor");
        let ship = crate::ship_structure::ShipStructure::load_and_assemble_shipped(&dir, None).expect("the ship with the home aboard");
        let pod = &ship.zones[ship.home_pod_index().expect("the home's pod")];
        let lift = pod.body.structures.iter().find(|s| s.id == "lift").expect("the pod's lift");
        let (lx, lz) = ((pod.origin.0 + lift.pos.0) as f64, (pod.origin.2 + lift.pos.2) as f64);
        // The pod alone, so the opening is its own whatever stands beside it.
        let walls: Vec<TallWall> = tall_walls(&ship).into_iter().filter(|w| w.y0 < -10.0 && (w.a.0 - lx).abs() < 3.0 && (w.a.1 - lz).abs() < 3.0).collect();
        assert_eq!(walls.len(), 4, "the lift's shaft has four walls: {walls:?}");
        let mut shell = whole.clone();
        shell.open_shafts(&plan, &floor, &walls);
        assert_eq!(shell.cuts.len(), whole.cuts.len() + 1, "one opening");
        let nth = shell.cuts.len() - 1;
        let cut = shell.cuts[nth];
        assert!(cut.inside(lx, lz), "the lift is in its opening");
        // Side by side with the shaft: 3.1 m along the ship, 2.55 m round it, where its walls stand.
        assert!((cut.h - 3.1).abs() < 0.01 && (cut.w - 2.55).abs() < 0.01, "{} m along by {} m round", cut.h, cut.w);
        for w in &walls {
            let (x, z) = ((w.a.0 + w.b.0) / 2.0, (w.a.1 + w.b.1) / 2.0);
            let (dx, dz) = ((x - cut.mid.0).signum() * 0.2, (z - cut.mid.1).signum() * 0.2);
            let (dx, dz) = if (w.a.0 - w.b.0).abs() < 0.01 { (dx, 0.0) } else { (0.0, dz) };
            assert!(cut.inside(x - dx, z - dz) && !cut.inside(x + dx, z + dz), "the opening ends at the wall {w:?}");
        }
        let opened: Vec<usize> = (0..shell.surfaces.len()).filter(|&s| shell.surfaces[s].cuts.contains(&nth)).collect();
        let radii: Vec<f64> = opened.iter().filter_map(|&s| if let SurfaceShape::Revolved { r0, .. } = shell.surfaces[s].shape { Some(r0) } else { None }).collect();
        let Shape::Ring { r_in, r_out, .. } = plan.parts.iter().find(|p| p.role == "deck").expect("a deck").shape else { unreachable!() };
        assert!(radii.iter().any(|r| (r - r_in).abs() < 1e-6) && radii.iter().any(|r| (r - r_out).abs() < 1e-6), "its top and its underside: {radii:?} of {r_in} and {r_out}");
        for &s in &opened {
            let took = area_from_above(&whole, s, &cut).abs() - area_from_above(&shell, s, &cut).abs();
            assert!((took - cut.w * cut.h).abs() < 0.02, "surface {s}: the opening took {took} m2 of {}", cut.w * cut.h);
            assert_ne!(whole.surface_key(s), shell.surface_key(s), "a patch kept from before the opening would still cover it");
        }
        // Overhead, on the far side, the same surfaces are as they were.
        for &s in &opened {
            for (i, _) in shell.roots.iter().enumerate().filter(|(_, r)| r.0 as usize == s) {
                let key = (0..5).fold(PatchKey::root(i as u32), |k, _| k.child(0));
                if whole.bound(&key).0.y > 100.0 {
                    assert_eq!(whole.patch_mesh(&key).map(|m| m.indices.len()), shell.patch_mesh(&key).map(|m| m.indices.len()));
                }
            }
        }
        // Three walls, or four that stop inside the deck.
        let short: Vec<TallWall> = walls.iter().map(|w| TallWall { y1: w.y1 - 3.0, ..*w }).collect();
        for left in [&walls[1..], &short[..]] {
            let mut other = whole.clone();
            other.open_shafts(&plan, &floor, left);
            assert_eq!(other.cuts.len(), whole.cuts.len(), "no opening");
        }
        assert_eq!(closed_off(&walls).len(), 1);
    }

    /// THE DECK IS WHOLE ROUND THE RING, top and underside, whatever shafts go through it: over every plate, on a patch
    /// of any size, a face looks the right way. (A stretch of the halls beside Main Street showed no deck over it, 2027-01-01.)
    #[test]
    fn ship_shell_the_deck_is_whole_round_the_ring() {
        use crate::ship_gen::shafts::tall_walls;
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (plan, _, floor) = crate::ring_plots::world_plan(&dir).expect("the world ship");
        let ship = crate::ring_plots::world_ship(&dir).expect("the world ship as it stands");
        let mut shell = Shell::of_without(&plan, Cutaway::Whole, 16, &|role| role == "underside" || role == "hangars");
        shell.open_shafts(&plan, &floor, &tall_walls(&ship));
        let ring = &plan.rings[0];
        let mut lacks: Vec<String> = Vec::new();
        for (s, surf) in shell.surfaces.iter().enumerate() {
            let SurfaceShape::Revolved { x0, r0, x1, r1, .. } = surf.shape else { continue };
            if plan.parts[surf.part].role != "deck" || surf.disc_x().is_some() || x0 < ring.x0 - 1.0 || x1 > ring.x1 + 1.0 || (r0 - r1).abs() > 1e-9 {
                continue;
            }
            for n in 0..floor.plates() {
                // A little off the middle, where no line of a patch's grid runs.
                let u = ((floor.plate(n).turn + 3.1 / r0) / TAU).rem_euclid(1.0);
                for along in [71.0, -447.0] {
                    let v = (along + floor.origin_x - x0) / (x1 - x0);
                    if !(0.0..1.0).contains(&v) {
                        continue;
                    }
                    let holds = |k: &PatchKey| shell.patch_rect(k).is_some_and(|(of, u0, v0, u1, v1)| of == s && (u0..=u1).contains(&u) && (v0..=v1).contains(&v));
                    let mut key = (0..shell.roots.len() as u32).map(PatchKey::root).find(|k| holds(k)).expect("a root over every place");
                    let p = surf.point(u, v);
                    let out = DVec3::new(0.0, p.y, p.z).normalize();
                    let round = DVec3::X.cross(out);
                    for depth in 0..6 {
                        let m = shell.patch_mesh(&key).expect("a patch");
                        let at = |i: u32| {
                            let q = m.vertices[i as usize].position;
                            let d = m.anchor + DVec3::new(q[0] as f64, q[1] as f64, q[2] as f64) - p;
                            (d.x, d.dot(round))
                        };
                        // Triangles round the place as the face is seen from its front: over 0 the right way, under 0 from behind.
                        let (mut right, mut wrong) = (0, 0);
                        for t in m.indices.chunks(3) {
                            let (a, b, c) = (at(t[0]), at(t[1]), at(t[2]));
                            let turn = |a: (f64, f64), b: (f64, f64)| a.0 * b.1 - a.1 * b.0;
                            let (i, j, k) = (turn(a, b), turn(b, c), turn(c, a));
                            if (i + j + k).abs() < 1e-3 {
                                continue;
                            }
                            // X by `round` is `out` turned over or not: the sign of (X x round) . out.
                            let side = DVec3::X.cross(round).dot(out) * surf.facing;
                            if i > 0.0 && j > 0.0 && k > 0.0 || i < 0.0 && j < 0.0 && k < 0.0 {
                                if i * side > 0.0 { right += 1 } else { wrong += 1 }
                            }
                        }
                        if right == 0 || wrong > 0 {
                            lacks.push(format!("{:?} face, plate {}, x {along}, patch {depth} deep: {right} faces right, {wrong} wrong, {} openings", surf.face, floor.nearest(n), surf.cuts.len()));
                        }
                        key = (0..4).map(|q| key.child(q)).find(|k| holds(k)).expect("a child over every place");
                    }
                }
            }
        }
        assert!(lacks.is_empty(), "{} places lack their deck:\n{}", lacks.len(), lacks.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    }

    /// SHIPS STAND WHERE THEY ARE PUT, AND MANY SHARE ONE TREE (the lineup): a shell placed 20 km off
    /// draws every patch exactly where the unplaced one does, moved by the placement; appended after
    /// another ship, its roots, openings and patches are its own still.
    #[test]
    fn ship_shell_placed_and_appended_ships_keep_their_patches() {
        let (_, a) = shell_of("drum1_train", Cutaway::Whole);
        let at = DVec3::new(1500.0, -250.0, 20_000.0);
        let (_, other) = shell_of("sector_car", Cutaway::Whole);
        let mut row = Shell::empty(a.grid);
        row.append(other.clone());
        let mut placed = a.clone();
        placed.place(at);
        row.append(placed);
        assert_eq!((row.ships, row.roots.len(), row.cuts.len()), (2, other.roots.len() + a.roots.len(), other.cuts.len() + a.cuts.len()));
        let world = |m: &PatchMesh, i: usize| m.anchor + DVec3::new(m.vertices[i].position[0] as f64, m.vertices[i].position[1] as f64, m.vertices[i].position[2] as f64);
        for i in (0..a.roots.len() as u32).step_by(7) {
            let mine = a.patch_mesh(&PatchKey::root(i)).expect("a patch");
            let theirs = row.patch_mesh(&PatchKey::root(i + other.roots.len() as u32)).expect("a patch");
            assert_eq!((mine.vertices.len(), mine.indices.len()), (theirs.vertices.len(), theirs.indices.len()), "root {i} built differently");
            for v in (0..mine.vertices.len()).step_by(13) {
                assert!((world(&theirs, v) - (world(&mine, v) + at)).length() < 1e-3, "root {i} vertex {v} is not where it was, moved");
            }
            let (c0, r0) = a.bound(&PatchKey::root(i));
            let (c1, r1) = row.bound(&PatchKey::root(i + other.roots.len() as u32));
            assert!((c1 - (c0 + at)).length() < 1e-6 && (r1 - r0).abs() < 1e-6);
        }
    }

    /// A SAVE REBUILDS ONLY WHAT IT CHANGED: two shells of one plan give every root the same key,
    /// and a shell of a plan with a thicker shield keeps every root but the shield's.
    #[test]
    fn ship_shell_keys_keep_the_surfaces_a_change_leaves_alone() {
        let (plan, a) = shell_of("colony_10k", Cutaway::Whole);
        let a_keys = a.surface_keys();
        let key_of = |i: u32| {
            let (s, ru, rv) = a.roots[i as usize];
            (a_keys[s as usize], ru, rv)
        };
        let b = Shell::of(&plan, Cutaway::Whole, 16);
        let keys = b.roots_by_key();
        for i in 0..a.roots.len() as u32 {
            assert_eq!(keys.get(&key_of(i)), Some(&i));
        }
        let mut thicker = plan.clone();
        let shield = thicker.parts.iter().position(|p| p.role == "shield").expect("a shield");
        if let Shape::Ring { ref mut r_out, .. } = thicker.parts[shield].shape {
            *r_out += 1.0;
        }
        let c = Shell::of(&thicker, Cutaway::Whole, 16);
        let keys = c.roots_by_key();
        let (mut kept, mut lost) = (0, 0);
        for i in 0..a.roots.len() as u32 {
            let s = a.roots[i as usize].0 as usize;
            match keys.get(&key_of(i)) {
                Some(_) => kept += 1,
                None => {
                    lost += 1;
                    assert_eq!(a.surfaces[s].part, shield, "a root of an unchanged part lost its key");
                }
            }
        }
        assert!(kept > 0 && lost > 0, "kept {kept}, lost {lost}");
    }

    /// From the floor of the million-home ring, everything built: patches near the eye are deep,
    /// the far side shallow, the leaves inside the budget, and the selection quick.
    #[test]
    fn ship_shell_tree_from_the_floor_stays_inside_its_budget() {
        let (plan, shell) = shell_of("colony_1m", Cutaway::Whole);
        let rp = &plan.rings[0];
        let cam = DVec3::new((rp.x0 + rp.x1) / 2.0, -(rp.radius_m - 1.8), 0.0);
        let p = SelectParams { split_px: 1.0, keep_split: 0.7, px_per_rad: 1125.0 / 60f64.to_radians(), max_angle_rad: 0.6, max_depth: 22, max_leaves: 3000, max_requests: 64, round_m: 0.0 };
        let all = |_: &PatchKey| true;
        let start = std::time::Instant::now();
        let sel = select(&shell, cam, &|_, _| true, &HashSet::new(), &all, &p);
        let took = start.elapsed();
        assert!(shell.roots.len() < 1500, "{} roots", shell.roots.len());
        assert!(sel.draws.len() <= 3000, "{} drawn", sel.draws.len());
        let deepest = sel.draws.iter().map(|k| k.depth).max().unwrap_or(0);
        assert!(deepest >= 6, "the floor under the eye is split fine: deepest {deepest}");
        assert!(took.as_millis() < 200, "selection took {took:?}");
    }

    /// THE MATERIALS LOOK'S COORDINATES (goal 2, 2026-12-18): a patch's texture coordinates are
    /// metres on its surface, so a 2.5 m plate is 2.5 m on every ship. Between neighbouring points of
    /// a cylinder, a disc or a cut face the step in uv is the step in space, and near the eye (a
    /// patch four levels down) the coordinates stay within a span or so of zero, where f32 holds a
    /// fraction of a millimetre.
    #[test]
    fn ship_shell_texture_coordinates_are_metres() {
        let mut checked = 0;
        for id in ["drum1_train", "colony_1m"] {
            for cut in [Cutaway::Whole, Cutaway::Half] {
                let (_, shell) = shell_of(id, cut);
                for (root, &(s, ..)) in shell.roots.iter().enumerate().step_by(3) {
                    let surf = &shell.surfaces[s as usize];
                    let exact = match surf.shape {
                        SurfaceShape::Revolved { x0, r0, x1, r1, .. } => (x1 - x0).abs() < 1e-9 || (r1 - r0).abs() < 1e-9,
                        SurfaceShape::Flat { .. } => true,
                        _ => false,
                    };
                    if !exact {
                        continue;
                    }
                    let key = PatchKey::root(root as u32).child(1).child(2).child(0).child(3);
                    let mesh = shell.patch_mesh(&key).expect("a patch");
                    let (_, u0, _, u1, _) = shell.patch_rect(&key).expect("a patch");
                    let cols = surf.columns(u0, u1, shell.grid).len();
                    if cols < 10 || mesh.vertices.len() < cols * 17 {
                        continue;
                    }
                    let pos = |i: usize| {
                        let v = &mesh.vertices[i];
                        DVec3::new(v.position[0] as f64, v.position[1] as f64, v.position[2] as f64)
                    };
                    let uv = |i: usize| (mesh.vertices[i].uv[0] as f64, mesh.vertices[i].uv[1] as f64);
                    // The floor homes stand on is flat plates (2026-12-23): a step round the ring by angle is
                    // longer on a plate the farther it is from the plate's middle, by the tangent squared of the
                    // angle between them (0.5% on this small drum, 0.02% on the 1,000,000-home ring).
                    let plates = surf.ground.map_or(0.0, |g| (27.5 / g.floor.radius_m).powi(2));
                    // Steps round (u) and along (v), at the corner and inside.
                    let inside = 2 * cols + 6;
                    for (a, b) in [(0, 1), (0, cols), (inside, inside + 1), (inside, inside + cols)] {
                        let dp = (pos(b) - pos(a)).length();
                        let (ua, ub) = (uv(a), uv(b));
                        let du = ((ub.0 - ua.0).powi(2) + (ub.1 - ua.1).powi(2)).sqrt();
                        // A chord against its arc on a cylinder: the arc is a hair longer.
                        assert!((du - dp).abs() <= dp * (1e-3 + plates) + 2e-3, "{id} {cut:?} surface {s}: {du} m in uv for {dp} m");
                        checked += 1;
                    }
                    let reach = shell.bound(&key).1;
                    for v in &mesh.vertices {
                        let far = v.uv[0].abs().max(v.uv[1].abs()) as f64;
                        assert!(far <= UV_WRAP_M + 2.0 * reach + 1.0, "{id} surface {s}: uv {:?} is far from zero", v.uv);
                    }
                }
            }
        }
        assert!(checked > 100, "{checked} steps checked");
    }

    /// Two patches side by side agree on their shared edge's texture coordinates to whole spans
    /// (`UV_WRAP_M`), so a pattern whose sizes divide the span runs on without a seam. The roots of
    /// the 1,000,000-home ship's hull and its other cylinders, kilometres round each, are checked
    /// edge to edge, and some pairs must differ by a span (the coordinates started again between
    /// them), or the wrap was never tried.
    #[test]
    fn ship_shell_patches_side_by_side_agree_on_texture() {
        let (_, shell) = shell_of("colony_1m", Cutaway::Whole);
        let (mut pairs, mut wrapped) = (0, 0);
        for (i, &(s, ru, rv)) in shell.roots.iter().enumerate() {
            let surf = &shell.surfaces[s as usize];
            let SurfaceShape::Revolved { x0, r0, x1, r1, .. } = surf.shape else { continue };
            if (r1 - r0).abs() > 1e-9 || (x1 - x0).abs() < 1e-9 {
                continue;
            }
            let Some(j) = shell.roots.iter().position(|&(s2, ru2, rv2)| s2 == s && ru2 == ru + 1 && rv2 == rv) else { continue };
            let a = shell.patch_mesh(&PatchKey::root(i as u32)).expect("a patch");
            let b = shell.patch_mesh(&PatchKey::root(j as u32)).expect("a patch");
            let at = |m: &PatchMesh, k: usize| {
                let v = &m.vertices[k];
                m.anchor + DVec3::new(v.position[0] as f64, v.position[1] as f64, v.position[2] as f64)
            };
            // The grid's last column of a against the first of b.
            for row in 0..17 {
                let (ka, kb) = (row * 17 + 16, row * 17);
                assert!((at(&a, ka) - at(&b, kb)).length() < 0.05, "roots {i} and {j} meet");
                let d = (a.vertices[ka].uv[0] - b.vertices[kb].uv[0]) as f64;
                let spans = (d / UV_WRAP_M).round();
                assert!((d - spans * UV_WRAP_M).abs() < 0.01, "roots {i} and {j}: {d} m apart in uv round");
                assert!((a.vertices[ka].uv[1] - b.vertices[kb].uv[1]).abs() < 0.01, "roots {i} and {j} along");
                if spans != 0.0 {
                    wrapped += 1;
                }
                pairs += 1;
            }
        }
        assert!(pairs > 100, "{pairs} pairs");
        assert!(wrapped > 0, "no pair of patches started their coordinates again between them");
    }

    /// The materials look leaves the air out (`Shell::of_without`): no face of its own, and the deck's
    /// underside and the floor zone's top, which touched it, are kept. The underside's air is the
    /// hangars and the strips between them (master plan 1.12, 2026-12-19).
    #[test]
    fn ship_shell_left_out_parts_leave_their_neighbours_faces() {
        let (plan, whole) = shell_of("colony_1m", Cutaway::Half);
        let air = |role: &str| role == "underside" || role == "hangars";
        let without = Shell::of_without(&plan, Cutaway::Half, 16, &air);
        let role_of = |sh: &Shell| sh.surfaces.iter().map(|s| plan.parts[s.part].role).collect::<Vec<_>>();
        assert!(role_of(&whole).contains(&"underside") && role_of(&whole).contains(&"hangars"));
        assert!(!role_of(&without).iter().any(|r| air(r)));
        let faces = |sh: &Shell, role: &str| sh.surfaces.iter().filter(|s| plan.parts[s.part].role == role).count();
        assert!(faces(&without, "deck") > faces(&whole, "deck"), "the deck's underside is kept");
        assert!(faces(&without, "floor_zone") > faces(&whole, "floor_zone"), "the floor zone's top is kept");
    }

    /// The shell with the roof's members drawn, as data/ship/drums.ron draws them.
    fn members_of(id: &str, cut: Cutaway) -> (ShipPlan, Shell) {
        let (plan, _) = shell_of(id, cut);
        let roles = ["roof_ribs", "gutters", "roof_columns", "roof_arches", "front_bars"];
        let shell = Shell::of_drawn(&plan, cut, 16, &|_| false, &|role| roles.contains(&role).then_some(1.0), 256.0);
        (plan, shell)
    }

    /// The first fine patch of surface `s` (one that draws its members) holding the point (u, v) of
    /// the surface, walking down from its root.
    fn fine_patch_at(shell: &Shell, s: usize, u: f64, v: f64) -> PatchKey {
        let surf = &shell.surfaces[s];
        let (nu, nv) = (surf.roots_u as f64, surf.roots_v as f64);
        let (ru, rv) = (((u * nu).floor() as u32).min(surf.roots_u - 1), ((v * nv).floor() as u32).min(surf.roots_v - 1));
        let root = shell.roots.iter().position(|&r| r == (s as u32, ru, rv)).expect("the surface's root") as u32;
        let mut key = PatchKey::root(root);
        while shell.error_m(&key) > 0.0 {
            assert!(key.depth < 30, "the patch never comes fine");
            key = (0..4u8)
                .map(|q| key.child(q))
                .find(|k| {
                    let (_, u0, v0, u1, v1) = shell.patch_rect(k).expect("a child");
                    let inside = |x: f64, a: f64, b: f64| x >= a && (x < b || (b >= 1.0 && x <= 1.0));
                    inside(u, u0, u1) && inside(v, v0, v1)
                })
                .expect("a child holds the point");
        }
        key
    }

    /// LONG THIN SURFACES SPLIT ALONG THEIR LENGTH (2026-12-22). An edge wall is 30 m tall and 14 km
    /// round, a glass front's bars 4.5 m deep: split both ways at every level, their patches near the
    /// eye were slivers, hundreds across the thin way. So a patch splits into four along the longer
    /// way until it is under four times as long as it is wide, then into quarters. Whatever the
    /// surface, a patch's four children still tile it exactly, and none is ever longer for its
    /// width than its parent or than four to one.
    #[test]
    fn ship_shell_long_thin_surfaces_split_along_their_length() {
        let (plan, shell) = members_of("steel_ship", Cutaway::Whole);
        let mut thinnest: f64 = 1.0;
        // A share of a surface, 0 to 1, is right to the last bits of an f64: a surface of three roots
        // (the spine) is cut in thirds, which no f64 holds exactly.
        const HAIR: f64 = 1e-12;
        for root in 0..shell.roots.len() as u32 {
            let role = plan.parts[shell.surfaces[shell.roots[root as usize].0 as usize].part].role;
            let shape = |k: &PatchKey| {
                let (s, u0, v0, u1, v1) = shell.patch_rect(k).expect("a patch");
                let (lu, lv) = shell.surfaces[s].sides_m();
                let (a, b) = (lu * (u1 - u0), lv * (v1 - v0));
                a.max(b) / a.min(b)
            };
            let mut key = PatchKey::root(root);
            thinnest = thinnest.max(shape(&key));
            for level in 0..9u8 {
                let (_, u0, v0, u1, v1) = shell.patch_rect(&key).expect("a patch");
                let kids: Vec<_> = (0..4).map(|q| shell.patch_rect(&key.child(q)).expect("a child")).collect();
                let area: f64 = kids.iter().map(|&(_, a, b, c, d)| (c - a) * (d - b)).sum();
                let whole = (u1 - u0) * (v1 - v0);
                assert!((area - whole).abs() <= HAIR, "{role} level {level}: the children cover {area} of their parent's {whole}");
                assert!(kids.iter().all(|&(_, a, b, c, d)| a >= u0 - HAIR && b >= v0 - HAIR && c <= u1 + HAIR && d <= v1 + HAIR), "{role} level {level}: and stay inside it");
                let apart = |i: usize, j: usize| {
                    let ((_, a, b, c, d), (_, e, f, g, h)) = (kids[i], kids[j]);
                    c <= e + HAIR || g <= a + HAIR || d <= f + HAIR || h <= b + HAIR
                };
                assert!((0..4).all(|i| (0..i).all(|j| apart(i, j))), "{role} level {level}: no two overlap");
                let child = key.child((root as u8).wrapping_add(level.wrapping_mul(7)) & 3);
                assert!(shape(&child) <= shape(&key).max(4.0) * (1.0 + 1e-9), "{role} level {level}: {} to one", shape(&child));
                assert!(shape(&child) < 4.0 * (1.0 + 1e-9) || shape(&child) < shape(&key) / 3.9, "{role} level {level}: still {} to one", shape(&child));
                key = child;
            }
        }
        assert!(thinnest > 1000.0, "the steel ship has surfaces a thousand times longer than wide ({thinnest})");
    }

    /// THE GLASS FRONT'S BARS (master plan 1.21, question 40): each upright bar of the first ring's
    /// front wall stands outside its glass, following the bow from the wall's top to the grass, so
    /// every point of it lies between `gap_m` and `gap_m + width_m` outside the glass's arch; and the
    /// glass draws its own line where each stands. The panes face out to the bow and meet the ring
    /// at its fore end, top and bottom.
    #[test]
    fn ship_shell_front_bars_follow_their_glass() {
        let (plan, shell) = members_of("steel_ship", Cutaway::Whole);
        let find = |role: &str| shell.surfaces.iter().position(|q| plan.parts[q.part].role == role).unwrap_or_else(|| panic!("no {role}"));
        let glass = &shell.surfaces[find("front_glass")];
        let s = find("front_bars");
        let SurfaceShape::Members { member: Member::FrontBars { x, r_in, r_out, bow_m, pitch_m, count, width_m, gap_m }, .. } = shell.surfaces[s].shape else { panic!("bars") };
        let fore = plan.rings[0].x0;
        let r = |p: DVec3| (p.y * p.y + p.z * p.z).sqrt();
        for (v, want_x, want_r) in [(0.0, fore, r_in), (0.5, fore - bow_m, (r_in + r_out) / 2.0), (1.0, fore, r_out)] {
            let p = glass.point(0.3, v);
            assert!((p.x - want_x).abs() < 1e-6 && (r(p) - want_r).abs() < 1e-6, "the glass at {v}: {p:?}");
            let n = glass.shape_normal(0.3, v) * glass.facing;
            assert!(n.x < -0.8 && (n.length() - 1.0).abs() < 1e-9, "its normal at {v}: {n:?}");
        }
        assert_eq!((x, r_out), (fore, plan.rings[0].radius_m));
        // Its lines: 2 m apart round at the grass from straight down, as its bars.
        assert!((glass.metric(0.25, 1.0).1 - TAU / 4.0 * r_out).abs() < 1e-6 && glass.metric(0.25, 1.0).0.abs() < 1e-9);
        // Every bar in one patch, top to bottom.
        let rho = sizing::vault_radius(r_out - r_in, bow_m);
        let (cx, cr) = (x - bow_m + rho, (r_in + r_out) / 2.0);
        let mesh = shell.patch_mesh(&fine_patch_at(&shell, s, 0.1, 0.5)).expect("a patch");
        assert!(!mesh.indices.is_empty(), "a fine patch draws its bars");
        let (mut lo, mut hi, mut bars) = (f64::MAX, 0.0f64, HashSet::new());
        for q in &mesh.vertices {
            let p = at(&mesh, q);
            let off = ((p.x - cx).powi(2) + (r(p) - cr).powi(2)).sqrt() - rho;
            assert!(off > gap_m - ARCH_TOL_M - 1e-3 && off < gap_m + width_m + 1e-3, "{off} m outside the glass");
            (lo, hi) = (lo.min(r(p)), hi.max(r(p)));
            let round = p.z.atan2(-p.y).rem_euclid(TAU) * r_out / pitch_m;
            assert!((round - round.round()).abs() * pitch_m < width_m / 2.0 * 1.02 + 1e-3, "a bar on its multiple of the pitch");
            bars.insert(round.round() as u64);
        }
        assert!(lo < r_in + 0.2 && hi > r_out - 0.2, "from {lo} to {hi}, the wall's whole height");
        assert!(bars.len() >= 5 && bars.iter().all(|b| *b < count), "{} bars in it", bars.len());
    }

    /// The point a member patch's vertex stands at, ring frame.
    fn at(mesh: &PatchMesh, v: &Vertex) -> DVec3 {
        mesh.anchor + DVec3::new(v.position[0] as f64, v.position[1] as f64, v.position[2] as f64)
    }

    /// THE ROOF'S RIBS (rung 4, 2026-12-18; master plan 3.21.3): every rib is an arch over its vault on
    /// the glass's axis side, the panes hanging under it, so every point of a rib lies between `gap_m`
    /// and `gap_m + depth_m` from the glass and nearer the axis than the glass is, from the gutter's
    /// side to the crown (its last metre runs into the gutter beam); and each rib is centred on a
    /// whole multiple of its pitch along the axis, where the glass draws its own line
    /// (data/ship/looks.ron). Since question 39 (2026-12-20) a rib is a round bar: every point lies
    /// on the circle half its width round its centre line. Before rung 4 a rib was a flat ring from
    /// the crown's radius to the gutters', standing clear of the glass everywhere but at the crown.
    #[test]
    fn ship_shell_roof_ribs_arch_over_each_vault_on_its_glass() {
        let (plan, shell) = members_of("colony_1m", Cutaway::Whole);
        let s = shell.surfaces.iter().position(|q| plan.parts[q.part].role == "roof_ribs").expect("the band has ribs");
        let SurfaceShape::Members { member: Member::Arches { pitch_m, width_m, depth_m, round, gap_m, spring_r, rise_m, layout: VaultLayout::Along { count: vaults }, .. }, .. } = shell.surfaces[s].shape else {
            panic!("the ribs are arches")
        };
        assert!(round && depth_m == width_m, "the ribs are round bars");
        let glass = |th: f64| spring_r - vault_height(th / TAU * vaults as f64, spring_r, rise_m, vaults);
        let vault = TAU / vaults as f64;
        // Patches round the first vault's gutter, its quarter and its crown, halfway along.
        let mut seen_gutter = false;
        let mut seen_crown = false;
        for f in [0.02, 0.25, 0.5] {
            let key = fine_patch_at(&shell, s, f * vault / TAU, 0.5);
            let mesh = shell.patch_mesh(&key).expect("a patch");
            assert!(!mesh.indices.is_empty(), "a fine patch draws its ribs");
            assert!(mesh.vertices.len() < 20_000, "{} vertices in one patch", mesh.vertices.len());
            for v in &mesh.vertices {
                let p = at(&mesh, v);
                let r = (p.y * p.y + p.z * p.z).sqrt();
                let th = p.z.atan2(-p.y).rem_euclid(TAU);
                // Metres round from the nearest gutter: within its half width a rib's end is inside the
                // gutter beam, where two vaults' glass meets in a valley and the next vault's glass is
                // the nearer.
                let into = (th / vault).fract();
                let from_gutter = into.min(1.0 - into) * vault * spring_r;
                seen_gutter |= from_gutter < 2.0;
                seen_crown |= (into - 0.5).abs() < 0.01;
                if from_gutter < 1.0 {
                    continue;
                }
                assert!(r < glass(th), "a rib at theta {th} stands on the axis side of the glass: r {r}, glass {}", glass(th));
                // Its distance from the arch in its own plane across the axis.
                let mut d = f64::MAX;
                for k in -2000..=2000 {
                    let t = th + k as f64 * 1e-6;
                    let g = glass(t);
                    d = d.min(((p.y + g * t.cos()).powi(2) + (p.z - g * t.sin()).powi(2)).sqrt());
                }
                assert!(d > gap_m - ARCH_TOL_M - 0.005 && d < gap_m + depth_m + 0.005, "a rib point {d} m from the glass, not {gap_m} to {}", gap_m + depth_m);
                // On its circle: half its width from the centre line, which stands half its width
                // beyond the gap on a whole pitch along the axis.
                let off = (p.x / pitch_m - (p.x / pitch_m).round()) * pitch_m;
                let rad = width_m / 2.0;
                let from_centre = ((d - gap_m - rad).powi(2) + off * off).sqrt();
                assert!((from_centre - rad).abs() < ARCH_TOL_M + 0.005, "a rib point at x {} is {from_centre} m from its centre line, not {rad}", p.x);
            }
        }
        assert!(seen_gutter && seen_crown, "the ribs reach from the gutter to the crown");
    }

    /// THE ROOF'S GUTTERS AND COLUMNS (rung 4; master plan 3.21.3): a gutter over every valley, 30 m
    /// up, carried on columns every 21 m along each cross path, so the columns stand on the paths and
    /// never on a home. Every run round the axis stands where a cross path runs; each column reaches
    /// from the gutter's foot to the floor; a fine patch of columns draws only columns, every point
    /// within a column's half diagonal of its line out from the axis and between the gutter and the floor.
    #[test]
    fn ship_shell_roof_gutters_stand_on_columns_over_the_cross_paths() {
        let (plan, shell) = members_of("colony_1m", Cutaway::Whole);
        let rp = &plan.rings[0];
        let shape = |role: &str| plan.parts.iter().find(|q| q.id.starts_with("car0.ring0") && q.role == role).map(|q| q.shape.clone()).unwrap_or_else(|| panic!("ring 0 has {role}"));
        let Shape::BarsAround { count: paths, .. } = shape("cross_paths") else { panic!("cross paths are bars") };
        let Shape::BarsAround { count: gutters, r_out: gutter_foot, .. } = shape("gutters") else { panic!("gutters are bars") };
        let Shape::Posts { count_around, pitch_m, width_m, r_in, r_out, .. } = shape("roof_columns") else { panic!("columns are posts") };
        assert_eq!(paths % gutters, 0, "every gutter over a cross path: {paths} paths, {gutters} gutters");
        assert_eq!(count_around, gutters, "a row of columns under every gutter");
        assert_eq!(pitch_m, 21.0);
        assert_eq!(r_in, gutter_foot, "the columns hold the gutters up");
        assert_eq!(r_out, rp.radius_m, "the columns stand on the floor");
        assert!((rp.radius_m - gutter_foot - 30.0).abs() < 1e-9, "the gutters 30 m up");
        let s = shell.surfaces.iter().position(|q| plan.parts[q.part].role == "roof_columns" && plan.parts[q.part].id.starts_with("car0.ring0")).expect("drawn");
        let key = fine_patch_at(&shell, s, 0.0, 0.5);
        let mesh = shell.patch_mesh(&key).expect("a patch");
        assert!(!mesh.indices.is_empty(), "a fine patch of columns draws them");
        let step = TAU / count_around as f64;
        for v in &mesh.vertices {
            let p = at(&mesh, v);
            let r = (p.y * p.y + p.z * p.z).sqrt();
            assert!(r > r_in - 1e-3 && r < r_out + 1e-3, "a column point at r {r}");
            let th = p.z.atan2(-p.y);
            let line = (th / step).round() * step;
            let off = r * (th - line).sin();
            assert!(off.abs() <= width_m / 2.0 * 1.0001 + 1e-4, "a column point {off} m round from its line");
        }
    }

    /// The steel ship's ring 0's part with this role, its index and shape.
    fn ring0_part(plan: &ShipPlan, role: &str) -> (usize, Shape) {
        let i = plan.parts.iter().position(|q| q.id.starts_with("car0.ring0") && q.role == role).unwrap_or_else(|| panic!("ring 0 has {role}"));
        (i, plan.parts[i].shape.clone())
    }

    /// THE VAULTS TURNED ROUND THE RING (master plan 1.21, question 40; the operator, 2026-12-20: "I
    /// guess we can see how it looks this way."): the steel ship runs its vaults round the ring, so
    /// its roof is one surface a vault, each springing where the last ends, from edge wall to edge
    /// wall, and every point of its glass stands where its arch puts it: at the gutters' radius
    /// where it springs, the crown's at its middle, all round the ring.
    #[test]
    fn ship_shell_turned_vaults_arch_along_the_axis_between_their_valleys() {
        let (plan, shell) = shell_of("steel_ship", Cutaway::Whole);
        let (roof, shape) = ring0_part(&plan, "roof");
        let Shape::Vaults { spring_r, rise_m, layout, .. } = shape else { panic!("the roof is vaults") };
        let springs = layout.springs_along().expect("the steel ship's vaults run round the ring");
        let vaults: Vec<&ShellSurface> = shell.surfaces.iter().filter(|s| s.part == roof).collect();
        assert_eq!(vaults.len(), springs.len() - 1, "one surface a vault");
        for (k, s) in vaults.iter().enumerate() {
            let SurfaceShape::RoundVault { spring_a, spring_b, x0, x1, .. } = s.shape else { panic!("a turned vault") };
            assert_eq!((spring_a, spring_b, x0, x1), (springs[k], springs[k + 1], springs[k], springs[k + 1]));
            for u in [0.0, 0.3, 0.9] {
                let r = |v: f64| {
                    let p = s.point(u, v);
                    (p.y * p.y + p.z * p.z).sqrt()
                };
                assert!((r(0.0) - spring_r).abs() < 1e-6 && (r(1.0) - spring_r).abs() < 1e-6, "springing at the gutters");
                assert!((r(0.5) - (spring_r - rise_m)).abs() < 1e-6, "the crown at the middle, not {}", r(0.5));
            }
        }
        // Every patch's grid on the glass where the layout's arch puts it.
        let mut checked = 0;
        for (root, &(s, ..)) in shell.roots.iter().enumerate() {
            if shell.surfaces[s as usize].part != roof {
                continue;
            }
            let mesh = shell.patch_mesh(&PatchKey::root(root as u32).child(1).child(2)).expect("a patch");
            for v in mesh.vertices.iter().take(17 * 17) {
                let p = at(&mesh, v);
                let r = (p.y * p.y + p.z * p.z).sqrt();
                let glass = spring_r - layout.height(spring_r, rise_m, p.z.atan2(-p.y), p.x);
                assert!((r - glass).abs() < 0.01, "a roof point at r {r}, its arch at {glass}");
                checked += 1;
            }
        }
        assert!(checked > 0);
    }

    /// THE TURNED ROOF'S RIBS (master plan 1.21): where the vaults run round the ring, every rib
    /// runs along the axis at its own angle round, a round bar arching over every vault on the
    /// glass's axis side. Every point of one lies on its circle, half its width round its centre
    /// line, which stands the panes' gap and half its width off the glass toward the axis, at a
    /// whole multiple of 2 m round at the gutters' radius (where the glass draws its bar lines, its
    /// metric's second way). Within a metre of a valley a rib's end is inside the gutter, as along.
    #[test]
    fn ship_shell_turned_ribs_run_along_the_axis_on_their_glass() {
        let (plan, shell) = members_of("steel_ship", Cutaway::Whole);
        let s = shell.surfaces.iter().position(|q| plan.parts[q.part].role == "roof_ribs" && plan.parts[q.part].id.starts_with("car0.ring0")).expect("ring 0 has ribs");
        let SurfaceShape::Members { x0: run_x0, x1: run_x1, member: Member::Arches { first_m, pitch_m, width_m, gap_m, spring_r, rise_m, round, layout, .. }, .. } = shell.surfaces[s].shape else {
            panic!("the ribs are arches")
        };
        assert!(round, "the ribs are round bars");
        assert_eq!(pitch_m, 2.0);
        let springs = layout.springs_along().expect("they run round the ring");
        let rad = width_m / 2.0;
        let (mut seen_valley, mut seen_crown) = (false, false);
        // Patches by the second vault's valley, a quarter in and at its middle, a little way round.
        let (va, vb) = (springs[1], springs[2]);
        for f in [0.002, 0.25, 0.5] {
            let x = va + (vb - va) * f;
            let key = fine_patch_at(&shell, s, 0.01, (x - run_x0) / (run_x1 - run_x0));
            let mesh = shell.patch_mesh(&key).expect("a patch");
            assert!(!mesh.indices.is_empty(), "a fine patch draws its ribs");
            assert!(mesh.vertices.len() < 20_000, "{} vertices in one patch", mesh.vertices.len());
            for v in &mesh.vertices {
                let p = at(&mesh, v);
                let th = p.z.atan2(-p.y).rem_euclid(TAU);
                // Its rib, at the nearest whole multiple of the pitch round, and that rib's plane.
                let j = ((th * spring_r - first_m - rad) / pitch_m).round();
                let tc = (first_m + rad + j * pitch_m) / spring_r;
                assert!(((tc * spring_r / pitch_m) - (tc * spring_r / pitch_m).round()).abs() < 1e-9, "a rib on a whole multiple of 2 m round");
                let (d, w) = (DVec3::new(0.0, -tc.cos(), tc.sin()), DVec3::new(0.0, tc.sin(), tc.cos()));
                let (across, out) = (p.dot(w), p.dot(d));
                let w2 = springs.windows(2).find(|q| p.x <= q[1]).expect("between the edge walls");
                let from_valley = (p.x - w2[0]).min(w2[1] - p.x);
                seen_valley |= from_valley < 2.0;
                // The bar is drawn in straight pieces about 5.6 m long (ARCH_TOL_M on a 194 m
                // radius), so a point lies within half of one of the crown.
                seen_crown |= (p.x - (w2[0] + w2[1]) / 2.0).abs() < 3.0;
                if from_valley < 1.0 {
                    continue;
                }
                // The vault's arch is part of a circle in the rib's plane (x along, out from the
                // axis), centred beyond its springing line; a rib point lies outside it, toward the
                // axis, the gap and its own width off it.
                let rho = sizing::vault_radius(w2[1] - w2[0], rise_m);
                let centre = ((w2[0] + w2[1]) / 2.0, spring_r + rho - rise_m);
                let off_glass = ((p.x - centre.0).powi(2) + (out - centre.1).powi(2)).sqrt() - rho;
                assert!(out < spring_r - layout.height(spring_r, rise_m, tc, p.x), "a rib point at x {} stands on the axis side of the glass", p.x);
                let from_centre = ((off_glass - gap_m - rad).powi(2) + across * across).sqrt();
                assert!((from_centre - rad).abs() < ARCH_TOL_M + 0.005, "a rib point at x {} is {from_centre} m from its centre line, not {rad}", p.x);
            }
        }
        assert!(seen_valley && seen_crown, "the ribs reach from the valley to the crown");
    }

    /// THE TURNED ROOF'S GUTTERS AND COLUMNS (master plan 1.21): where the vaults run round the
    /// ring, a gutter rings the ship over the middle of every third street, 30 m up, on columns 2 m
    /// square about every 21 m round, standing in that 6 m street and so never on a home; a deep
    /// arch stands at each column's angle. A fine patch of gutter draws its ring's piece, every point
    /// between the gutter's top and foot and inside its 2 m.
    #[test]
    fn ship_shell_turned_gutters_ring_the_ship_over_every_third_street() {
        let (plan, shell) = members_of("steel_ship", Cutaway::Whole);
        let rp = &plan.rings[0];
        let Shape::RingsAlong { x0: sx0, pitch_m: sp, count: streets, width_m: sw, .. } = ring0_part(&plan, "round_paths").1 else { panic!("streets are rings") };
        let (gi, gutters) = ring0_part(&plan, "gutters");
        let Shape::RingsAlong { x0: gx0, pitch_m: gp, count: gn, width_m: gw, r_in: g_in, r_out: g_out } = gutters else { panic!("the gutters ring the ship") };
        let Shape::Posts { x0: cx0, pitch_m: cp, count_along, count_around, phase, width_m: cw, r_in, r_out } = ring0_part(&plan, "roof_columns").1 else { panic!("columns are posts") };
        let Shape::Arches { first_m, pitch_m: ap, count: an, width_m: aw, round: false, .. } = ring0_part(&plan, "roof_arches").1 else { panic!("the deep arches are boxes") };
        assert!(gn > 0 && (count_along, cp) == (gn, gp) && (gx0 + gw / 2.0 - cx0).abs() < 1e-9, "a row of columns under every gutter");
        assert_eq!(gp, 3.0 * sp, "every third street");
        for j in 0..gn {
            let k = (cx0 + j as f64 * cp - sx0 - sw / 2.0) / sp;
            let kk = k.round() as u64;
            assert!((k - k.round()).abs() < 1e-9 && kk % 3 == 0 && kk > 0 && kk + 1 < streets, "valley {j} over the middle of street {k}");
        }
        assert!(cw <= sw, "a column fits in its street");
        assert_eq!(r_in, g_out, "the columns hold the gutters up");
        assert_eq!(r_out, rp.radius_m, "the columns stand on the floor");
        assert!((rp.radius_m - g_out - 30.0).abs() < 1e-9, "the gutters 30 m up");
        // As near 21 m apart as keeps them out of every home's berth and gate: 28.5 m, eight a
        // block (sizing::round_columns).
        let round_gap = TAU * rp.radius_m / count_around as f64;
        assert!((round_gap - 28.5).abs() < 0.05, "columns {round_gap} m apart round the floor");
        assert_eq!(an, count_around, "a deep arch over each column");
        assert!((ap * an as f64 - TAU * g_out).abs() < 1e-6 && (first_m + aw / 2.0 - phase * g_out).abs() < 1e-9, "the arches at the columns' angles");
        let s = shell.surfaces.iter().position(|q| q.part == gi).expect("the gutters are drawn");
        let mesh = shell.patch_mesh(&fine_patch_at(&shell, s, 0.3, 0.0)).expect("a patch");
        assert!(!mesh.indices.is_empty(), "a fine patch of gutter draws its ring");
        for v in &mesh.vertices {
            let p = at(&mesh, v);
            let r = (p.y * p.y + p.z * p.z).sqrt();
            assert!(r > g_in - 1e-3 && r < g_out + 1e-3, "a gutter point at r {r}");
            let into = p.x - gx0 - ((p.x - gx0) / gp).floor() * gp;
            assert!(into > -1e-3 && into < gw + 1e-3, "a gutter point {into} m into its ring");
        }
    }

    /// MEMBERS SPLIT BY THEIR ERROR ALONE (rung 4): seen from the floor, the members near the eye are
    /// drawn from fine patches and the far ones' patches are never split for their size on screen;
    /// a coarse patch of members builds nothing and the leaf budget does not count it. The floor's
    /// tree fills its budget with or without members, so the members take from the rest of the
    /// tree exactly the draws they make and no more.
    #[test]
    fn ship_shell_members_draw_near_the_eye_inside_the_budget() {
        let (plan, with) = members_of("colony_1m", Cutaway::Whole);
        let (_, without) = shell_of("colony_1m", Cutaway::Whole);
        let rp = &plan.rings[0];
        let cam = DVec3::new((rp.x0 + rp.x1) / 2.0, -(rp.radius_m - 1.8), 0.0);
        let p = SelectParams { split_px: 1.5, keep_split: 0.7, px_per_rad: 1125.0 / 60f64.to_radians(), max_angle_rad: 40f64.to_radians(), max_depth: 22, max_leaves: 2000, max_requests: 64, round_m: 0.0 };
        let all = |_: &PatchKey| true;
        let a = select(&without, cam, &|_, _| true, &HashSet::new(), &all, &p);
        let b = select(&with, cam, &|_, _| true, &HashSet::new(), &all, &p);
        let member = |sh: &Shell, k: &PatchKey| sh.patch_rect(k).is_some_and(|(s, ..)| matches!(sh.surfaces[s].shape, SurfaceShape::Members { .. }));
        let drawn: Vec<&PatchKey> = b.draws.iter().filter(|k| member(&with, k)).collect();
        let fine = drawn.iter().filter(|k| with.draws(k)).count();
        let rest = b.draws.len() - drawn.len();
        // The worst screen error among the rest's leaves, in pixels, with and without the members.
        let worst = |sh: &Shell, keys: &mut dyn Iterator<Item = &PatchKey>| {
            keys.filter(|k| !member(sh, k)).map(|k| {
                let (c, r) = sh.bound(k);
                sh.error_m(k) / ((c - cam).length() - r).max(1.0) * p.px_per_rad
            }).fold(0.0, f64::max)
        };
        eprintln!(
            "floor tree: {} leaves without members, {} with ({} of members, {fine} of them drawing); the rest's worst error {:.2} px without, {:.2} px with",
            a.draws.len(), b.draws.len(), drawn.len(), worst(&without, &mut a.draws.iter()), worst(&with, &mut b.draws.iter())
        );
        assert!(a.draws.len() + 3 > p.max_leaves, "the floor's tree fills its budget without members: {}", a.draws.len());
        assert!(fine > 0, "members near the eye are drawn");
        assert!(fine < 400, "{fine} member draws");
        assert!(rest + fine <= p.max_leaves, "the draws stay inside the budget: {rest} + {fine}");
        assert!(rest + fine + 3 > p.max_leaves, "the members' empty patches take none of it: {rest} + {fine}");
        let coarse = with.roots.iter().position(|&(s, ..)| matches!(with.surfaces[s as usize].shape, SurfaceShape::Members { .. })).expect("a root of members") as u32;
        let root = PatchKey::root(coarse);
        assert!(with.error_m(&root) > 0.0 && with.patch_mesh(&root).expect("a patch").indices.is_empty(), "a coarse patch of members builds nothing");
    }
}
