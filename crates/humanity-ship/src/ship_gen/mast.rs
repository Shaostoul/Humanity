//! THE BOW MAST (master plan 1.26, 2026-12-23; gen_rules.ron's `mast`): what an order whose head is
//! `Head::Mast` carries on the end of its spine, ahead of its first ring's open end. A cone narrows the
//! spine to a still tube. The tube goes through the middle of the mirror that turns a star's light
//! down the axis to the crops, holds the far pole of the jump field, and ends in the observatory: a
//! ball of glass, four fifths of it clear, the rest steel inside the tube's end.
//!
//! Lengths ahead of the ring are positive in the rules and run toward -x in the ring's frame
//! (shell.rs, "THE RING'S FRAME").
//!
//! THE MIRROR LEANS 45 DEGREES. The light comes from a film beside the bow, straight across the axis,
//! and leaves along it, so the mirror's face looks halfway between the two. A plane at 45 degrees to
//! the axis is one where a point `r` out, `a` round from the film's side, stands `r cos a` further
//! ahead than its middle: seen along the axis its rim is a circle, and so is its hole.
//!
//! THE BALL'S PANES are triangles, each edge of a twenty-sided solid cut in `cuts`, with the middle of
//! one big face dead ahead, so (for 10 cuts) a whole pane is there and not a joint. Squares would crowd
//! their bars together dead ahead, where people look most.
//!
//! Not yet: the mirror turns with the ring it is seen from (the ship's still parts do not turn against
//! the rings yet, which only a part that is not round shows).

use std::f64::consts::{PI, TAU};

use glam::DVec3;
use crate::det_math;
use serde::{Deserialize, Serialize};

use super::Shape;

/// The bow mast's sizes (gen_rules.ron's `mast` says what each is), metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MastRules {
    pub cone_m: f64,
    pub radius_m: f64,
    pub wall_m: f64,
    pub tip_m: f64,
    pub mirror: MirrorRules,
    pub pole: PoleRules,
    pub dome: DomeRules,
}

/// The mirror that turns the light down the axis, its collar and its struts.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MirrorRules {
    pub middle_m: f64,
    pub radius_m: f64,
    pub hole_m: f64,
    pub thick_m: f64,
    pub film_deg: f64,
    pub collar_m: f64,
    pub collar_long_m: f64,
    pub struts: u64,
    pub strut_m: f64,
}

/// The jump field's far pole.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PoleRules {
    pub from_m: f64,
    pub to_m: f64,
    pub radius_m: f64,
}

/// The observatory's ball of glass.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DomeRules {
    pub radius_m: f64,
    pub cuts: u64,
    pub bar_m: f64,
}

impl MastRules {
    /// Err when the sizes cannot make a mast.
    pub fn check(&self) -> Result<(), String> {
        let (m, p, d) = (&self.mirror, &self.pole, &self.dome);
        let wants = [
            (self.wall_m > 0.0 && self.radius_m > self.wall_m, "its wall does not fit in its radius"),
            (self.cone_m > 0.0 && self.tip_m > self.cone_m, "its tip is not ahead of its cone"),
            (m.thick_m > 0.0 && m.strut_m > 0.0 && m.collar_m > 0.0 && m.collar_long_m > 0.0, "the mirror, its collar and its struts need a size"),
            (m.hole_m > self.radius_m + m.collar_m && m.radius_m > m.hole_m, "the mirror's hole does not go round the mast's collar"),
            (m.middle_m - m.radius_m >= 0.0, "the mirror reaches back into the ring"),
            (m.struts <= 64, "over 64 struts"),
            (p.to_m > p.from_m && p.radius_m > self.radius_m && p.from_m >= self.cone_m && p.to_m <= self.tip_m, "the pole does not stand round the mast"),
            (d.radius_m > self.radius_m && d.bar_m > 0.0 && (1..=64).contains(&d.cuts), "the dome is not wider than the mast, or its cuts are not 1 to 64"),
        ];
        match wants.iter().find(|w| !w.0) {
            Some((_, why)) => Err(format!("mast: {why}")),
            None => Ok(()),
        }
    }

    /// How far ahead of the ring the ball's middle stands: where it is as wide as the mast, it sits on
    /// the mast's end.
    pub fn dome_middle_m(&self) -> f64 {
        let (r, half) = (self.dome.radius_m, self.radius_m);
        self.tip_m + (r * r - half * half).max(0.0).sqrt()
    }

    /// How far round the ball from dead ahead its glass goes, radians: to where it meets the mast.
    pub fn dome_cut(&self) -> f64 {
        PI - det_math::asin((self.radius_m / self.dome.radius_m).min(1.0))
    }

    /// How far ahead of the ring the whole of it reaches, its bars standing `panes_m` off the glass.
    pub fn reach_m(&self, panes_m: f64) -> f64 {
        self.dome_middle_m() + self.dome.radius_m + panes_m + self.dome.bar_m
    }

    /// Its parts, each its role, its zone kind and its shape, for a ring whose open end is at `x` and
    /// a spine `spine_r` out from the axis.
    pub(super) fn parts(&self, x: f64, spine_r: f64, panes_m: f64) -> Vec<(&'static str, &'static str, Shape)> {
        let (m, p, d) = (&self.mirror, &self.pole, &self.dome);
        let tube = |from_m: f64, to_m: f64, r_in: f64, r_out: f64| Shape::Ring { x0: x - to_m, x1: x - from_m, r_in, r_out };
        let (ball, cut) = (x - self.dome_middle_m(), self.dome_cut());
        let film = m.film_deg.to_radians();
        vec![
            ("mast_cone", "still", Shape::Cone { x0: x - self.cone_m, x1: x, r0: self.radius_m, r1: spine_r, wall_m: self.wall_m }),
            ("mast", "still", tube(self.cone_m, self.tip_m, self.radius_m - self.wall_m, self.radius_m)),
            ("mirror_collar", "still", tube(m.middle_m - m.collar_long_m / 2.0, m.middle_m + m.collar_long_m / 2.0, self.radius_m, self.radius_m + m.collar_m)),
            ("mirror_struts", "still", Shape::Struts { x: x - m.middle_m, r_in: self.radius_m, r_out: m.hole_m, count: m.struts, width_m: m.strut_m, thick_m: m.thick_m, film }),
            ("turning_mirror", "still", Shape::Leaning { x: x - m.middle_m, r_in: m.hole_m, r_out: m.radius_m, thick_m: m.thick_m, film }),
            ("jump_pole", "still", tube(p.from_m, p.to_m, self.radius_m, p.radius_m)),
            ("observatory_base", "still", Shape::Ball { x: ball, radius_m: d.radius_m, from: cut, to: PI }),
            ("observatory", "hull", Shape::Ball { x: ball, radius_m: d.radius_m, from: 0.0, to: cut }),
            ("observatory_bars", "structure", Shape::BallBars { x: ball, radius_m: d.radius_m + panes_m + d.bar_m / 2.0, to: cut, cuts: d.cuts, width_m: d.bar_m }),
        ]
    }
}

/// Out from the axis at `theta` (the ring's frame: 0 is straight down).
fn out(theta: f64) -> DVec3 {
    let (s, c) = det_math::sin_cos(theta);
    DVec3::new(0.0, -c, s)
}

/// A point of a leaning plate whose middle is at `x` on the axis, `r` out and `theta` round, the film
/// at `film` round.
pub(super) fn leaning_point(x: f64, r: f64, theta: f64, film: f64) -> DVec3 {
    DVec3::X * (x - r * det_math::cos(theta - film)) + out(theta) * r
}

/// The way a leaning plate's face looks: halfway between the film and aft along the axis.
pub(super) fn leaning_normal(film: f64) -> DVec3 {
    (DVec3::X + out(film)).normalize()
}

/// A point of a ball round `x` on the axis, `from_ahead` radians round it from dead ahead (-x) and
/// `theta` round the axis, and the way out of the ball there.
pub(super) fn ball_point(x: f64, r: f64, from_ahead: f64, theta: f64) -> (DVec3, DVec3) {
    let (s, c) = det_math::sin_cos(from_ahead);
    let n = DVec3::X * -c + out(theta) * s;
    (DVec3::X * x + n * r, n)
}

/// The struts' four long sides each, flat quads facing out of them (their ends stand in the collar and
/// the mirror's frame), for the struts from `t0` to `t1` round: evenly round, none at the film.
pub(super) fn strut_sides(shape: &Shape, (t0, t1): (f64, f64)) -> Vec<[DVec3; 4]> {
    let Shape::Struts { x, r_in, r_out, count, width_m, thick_m, film } = *shape else { return Vec::new() };
    let face = leaning_normal(film);
    let mut quads = Vec::with_capacity(count as usize * 4);
    for k in 0..count {
        let th = (film + (k as f64 + 0.5) / count as f64 * TAU).rem_euclid(TAU);
        if th < t0 || th > t1 {
            continue;
        }
        // Its middle line runs in the middle of the mirror's thickness.
        let back = DVec3::X * (-thick_m / 2.0);
        let (a, b) = (leaning_point(x, r_in, th, film) + back, leaning_point(x, r_out, th, film) + back);
        let side = (b - a).cross(face).normalize_or_zero();
        let half = width_m / 2.0;
        for (o, w) in [(face, side), (-face, side), (side, face), (-side, face)] {
            let (o, w) = (o * half, w * half);
            let q = [a + o - w, b + o - w, b + o + w, a + o + w];
            let faces_out = (q[1] - q[0]).cross(q[3] - q[0]).dot(o) >= 0.0;
            quads.push(if faces_out { q } else { [q[0], q[3], q[2], q[1]] });
        }
    }
    quads
}

/// Every edge of a ball of triangles, as the ways out from its middle to its two ends: each edge of a
/// twenty-sided solid cut in `cuts`, the middle of one of its faces dead ahead (-x). Each edge once.
pub(super) fn ball_edges(cuts: u64) -> Vec<(DVec3, DVec3)> {
    let g = (1.0 + 5.0f64.sqrt()) / 2.0;
    let mut corners = Vec::with_capacity(12);
    for a in [-1.0, 1.0] {
        for b in [-g, g] {
            corners.extend([DVec3::new(0.0, a, b), DVec3::new(a, b, 0.0), DVec3::new(b, 0.0, a)].map(DVec3::normalize));
        }
    }
    // Neighbours are the pairs nearest each other, and a face is three of them.
    let near = (0..12).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| corners[i].distance(corners[j])).fold(f64::MAX, f64::min) * 1.01;
    let joined = |i: usize, j: usize| corners[i].distance(corners[j]) < near;
    let mut faces = Vec::with_capacity(20);
    for i in 0..12 {
        for j in 0..i {
            for k in 0..j {
                if joined(i, j) && joined(j, k) && joined(i, k) {
                    faces.push([corners[i], corners[j], corners[k]]);
                }
            }
        }
    }
    // Turned so the first face's middle is dead ahead.
    let first = faces[0];
    let ahead = (first[0] + first[1] + first[2]).normalize();
    let up = (first[0] - ahead * first[0].dot(ahead)).normalize();
    let side = ahead.cross(up);
    let turned = |p: DVec3| DVec3::new(-p.dot(ahead), p.dot(up), p.dot(side));
    let n = cuts.max(1);
    let mut seen = std::collections::HashSet::new();
    let mut edges = Vec::new();
    for f in &faces {
        let at = |i: u64, j: u64| {
            let (i, j) = (i as f64 / n as f64, j as f64 / n as f64);
            turned((f[0] * (1.0 - i - j) + f[1] * i + f[2] * j).normalize())
        };
        for i in 0..n {
            for j in 0..n - i {
                let (a, b, c) = (at(i, j), at(i + 1, j), at(i, j + 1));
                for (p, q) in [(a, b), (b, c), (c, a)] {
                    // Two faces share the edges along their border.
                    let mid = (p + q) * 5.0e5;
                    if seen.insert([mid.x.round() as i64, mid.y.round() as i64, mid.z.round() as i64]) {
                        edges.push((p, q));
                    }
                }
            }
        }
    }
    edges
}

/// `edge` as far as it runs within `to` radians of dead ahead (None when it is all past it).
pub(super) fn edge_ahead((a, b): (DVec3, DVec3), to: f64) -> Option<(DVec3, DVec3)> {
    let least = det_math::cos(to);
    let inside = |p: DVec3| -p.x >= least - 1e-12;
    match (inside(a), inside(b)) {
        (true, true) => Some((a, b)),
        (false, false) => None,
        (first, _) => {
            // From the end inside toward the other, halved until it stands on the cut.
            let (p, q) = if first { (a, b) } else { (b, a) };
            let (mut lo, mut hi) = (0.0, 1.0);
            for _ in 0..40 {
                let mid = (lo + hi) / 2.0;
                if inside((p + (q - p) * mid).normalize()) { lo = mid } else { hi = mid }
            }
            Some((p, (p + (q - p) * lo).normalize()))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::shell::{Cutaway, Shell, SurfaceShape};
    use super::super::{generate, GenData, GenRules, Head, Refusal, ShipPlan, Tail};
    use super::*;
    use humanity_core::surface_patches::PatchKey;

    fn data() -> GenData {
        GenData::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")).expect("the ship generator's data loads")
    }

    fn steel_ship(d: &GenData) -> ShipPlan {
        let order = &d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship's order").1;
        generate("steel_ship", order, &d.rules, &d.bow)
    }

    fn shape<'a>(p: &'a ShipPlan, role: &str) -> &'a Shape {
        &p.parts.iter().find(|q| q.role == role).unwrap_or_else(|| panic!("the ship has its {role}")).shape
    }

    /// MASTER PLAN 1.26's TABLE, in metres ahead of the bow ring's open end: the cone 0 to 60 from the
    /// spine's 300 m across to the mast's 40, the mast to 785, the mirror 100 to 700, the pole 700 to
    /// 720, the ball 775 to 825 with its middle at 800, its glass 785 to 825. It is all still parts, and
    /// it does not count in the ship's length without its head.
    #[test]
    fn mast_stands_as_the_master_plan_lays_it_out() {
        let d = data();
        let p = steel_ship(&d);
        assert!(p.refusals.is_empty(), "{:?}", p.refusals);
        let open_end = p.rings[0].x0;
        let ahead = |s: &Shape| {
            let (a, b, r) = super::super::parts::shape_extent(s, &p.rings);
            ((open_end - b).round(), (open_end - a).round(), (r * 1e3).round() / 1e3)
        };
        assert_eq!(ahead(shape(&p, "mast_cone")), (0.0, 60.0, 150.0));
        assert_eq!(ahead(shape(&p, "mast")), (60.0, 785.0, 20.0));
        let (near, far, r) = ahead(shape(&p, "turning_mirror"));
        assert_eq!((near, far, r), (100.0, 701.0, 300.0), "100 to 700 and its own thickness");
        assert_eq!(ahead(shape(&p, "jump_pole")), (700.0, 720.0, 30.0));
        assert_eq!(ahead(shape(&p, "observatory")), (785.0, 825.0, 25.0));
        assert_eq!(ahead(shape(&p, "observatory_base")), (775.0, 785.0, 20.0));
        assert!((d.rules.mast.dome_middle_m() - 800.0).abs() < 1e-9);
        // The ship begins at the tip of the ball's bars.
        assert!(p.extent().0.abs() < 1e-9 && (open_end - d.rules.mast.reach_m(d.rules.structure.roof_panes_m)).abs() < 1e-9);
        // To the tips of the disc's cooling blades, 435 m behind its plate.
        assert_eq!(p.figures.length_without_head_m.round(), 5950.0);
        assert_eq!(p.figures.ship_length_m.round(), 6770.0);
    }

    /// THE MIRROR TURNS THE LIGHT: a ray straight across the axis from the film leaves straight aft
    /// along it, whichever way round the film stands. It is an ellipse 600 by 849 m with a hole 300 by
    /// 424 that the mast goes through, its near edge on the side away from the film, and its face is
    /// the one the ring sees.
    #[test]
    fn mast_mirror_turns_light_from_the_film_down_the_axis() {
        for film in [0.0, 1.0, PI / 2.0, 4.0] {
            let n = leaning_normal(film);
            let ray = -out(film);
            let turned = ray - n * 2.0 * ray.dot(n);
            assert!((turned - DVec3::X).length() < 1e-12, "a ray from the film at {film} leaves along {turned}");
            // The plate is flat, across its face.
            for k in 0..12 {
                let p = leaning_point(0.0, 300.0, k as f64 / 12.0 * TAU, film);
                assert!(p.dot(n).abs() < 1e-9, "{p} is off the plate");
            }
            let across = |t: f64| (leaning_point(0.0, 300.0, film + t, film) - leaning_point(0.0, 300.0, film + t + PI, film)).length().round();
            assert_eq!((across(0.0), across(PI / 2.0)), (849.0, 600.0));
            assert!((leaning_point(0.0, 300.0, film + PI, film).x - 300.0).abs() < 1e-9, "nearest the ring on the side away from the film");
        }
    }

    /// THE BALL'S PANES: 2,000 triangles on the whole ball (10 cuts), so 3,000 edges, 2.4 to 3.3 m long
    /// at 25 m; dead ahead is the middle of a pane, as far from its three nearest bars; and the edges
    /// kept end where the ball meets the mast.
    #[test]
    fn mast_dome_is_even_triangles_with_a_whole_pane_dead_ahead() {
        let edges = ball_edges(10);
        assert_eq!(edges.len(), 3000);
        let lengths = edges.iter().map(|(a, b)| a.distance(*b) * 25.0);
        let (lo, hi) = lengths.fold((f64::MAX, 0.0f64), |(l, h), m| (l.min(m), h.max(m)));
        assert!(lo > 2.3 && hi < 3.4, "{lo} to {hi} m");
        // How far each bar passes from dead ahead.
        let mut off: Vec<f64> = edges.iter().map(|(a, b)| {
            let t = ((-DVec3::X - *a).dot(*b - *a) / (*b - *a).length_squared()).clamp(0.0, 1.0);
            (*a + (*b - *a) * t).distance(-DVec3::X) * 25.0
        }).collect();
        off.sort_by(f64::total_cmp);
        assert!(off[0] > 0.6 && (off[2] - off[0]).abs() < 1e-6 && off[3] > off[2] + 0.5, "the nearest bars: {:?}", &off[..4]);
        let to = data().rules.mast.dome_cut();
        let kept: Vec<_> = edges.iter().filter_map(|e| edge_ahead(*e, to)).collect();
        assert!((2300..2600).contains(&kept.len()), "{} bars", kept.len());
        assert!(kept.iter().all(|(a, b)| -a.x >= det_math::cos(to) - 1e-9 && -b.x >= det_math::cos(to) - 1e-9), "none reaches past the glass");
        assert!(kept.iter().any(|(_, b)| (-b.x - det_math::cos(to)).abs() < 1e-9), "those the cut crosses end on it");
    }

    /// WHAT IS DRAWN: every bar of the dome once and none twice, however finely its patches are split,
    /// the mirror's bright face toward the ring and its back away from it, and the ball's glass and its
    /// base meeting where the mast ends.
    #[test]
    fn mast_is_drawn_whole() {
        let d = data();
        let p = steel_ship(&d);
        let shell = Shell::of_drawn(&p, Cutaway::Whole, 16, &|_| false, &|role| (role == "observatory_bars").then_some(1.0), 256.0);
        let of = |role: &str| -> Vec<usize> { (0..shell.surfaces.len()).filter(|&s| p.parts[shell.surfaces[s].part].role == role).collect() };
        // The bars, two pieces of eight sides each.
        let s = of("observatory_bars")[0];
        let root = shell.roots.iter().position(|r| r.0 as usize == s).expect("a root") as u32;
        let mut pieces = 0;
        let mut open = vec![PatchKey::root(root)];
        let mut patches = 0;
        while let Some(k) = open.pop() {
            let mesh = shell.patch_mesh(&k).expect("a patch");
            if mesh.vertices.is_empty() && k.depth < 6 {
                open.extend((0..4).map(|c| k.child(c)));
                continue;
            }
            patches += 1;
            pieces += mesh.indices.len() / 6;
        }
        let bars = ball_edges(10).iter().filter(|e| edge_ahead(**e, d.rules.mast.dome_cut()).is_some()).count();
        assert!(patches > 4, "the ball's bars come in patches: {patches}");
        assert!(pieces % 8 == 0 && (bars * 8..=bars * 16).contains(&pieces), "{pieces} sides for {bars} bars");
        // The mirror's two faces and its two rims.
        let faces: Vec<f64> = of("turning_mirror").iter().filter(|&&s| matches!(shell.surfaces[s].shape, SurfaceShape::Leaning { r0, r1, .. } if r1 > r0)).map(|&s| shell.surfaces[s].facing).collect();
        assert_eq!((of("turning_mirror").len(), faces.len(), faces.iter().sum::<f64>()), (4, 2, 0.0), "a face each way and two rims");
        // The struts: four, each four sides, from the mast's collar to the mirror's hole.
        let struts = of("mirror_struts");
        assert_eq!(struts.len(), 1);
        assert_eq!(shell.patch_mesh(&PatchKey::root(shell.roots.iter().position(|r| r.0 as usize == struts[0]).unwrap() as u32)).unwrap().indices.len(), 4 * 4 * 6);
        // Every strut's foot stands inside the collar.
        let Shape::Ring { x0, x1, r_out, .. } = *shape(&p, "mirror_collar") else { panic!("the collar is a ring") };
        let SurfaceShape::Walls { first, last } = shell.surfaces[struts[0]].shape else { panic!("the struts are flat sides") };
        for q in shell.walls[first..last].iter().flat_map(|w| w.at) {
            let r = (q.y * q.y + q.z * q.z).sqrt();
            assert!(r > 100.0 || (r < r_out && q.x > x0 && q.x < x1), "a strut's foot at {q}, {r} m out, is outside the collar");
        }
        let (glass, base) = (shell.surfaces[of("observatory")[0]].point(0.3, 1.0), shell.surfaces[of("observatory_base")[0]].point(0.3, 0.0));
        assert!((glass - base).length() < 1e-9 && ((glass.y * glass.y + glass.z * glass.z).sqrt() - 20.0).abs() < 1e-9, "they meet at the mast's end");
    }

    /// The mast stands on the spine: a ship with none is refused, in so many words, and shows no mast;
    /// and sizes that cannot make one are refused when the rules are read.
    #[test]
    fn mast_needs_a_spine_and_sizes_that_fit() {
        let d = data();
        let mut o = d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship").1.clone();
        assert_eq!(o.head, Head::Mast);
        o.tail = Tail::None;
        let p = generate("no_disc", &o, &d.rules, &d.bow);
        assert!(p.refusals.iter().any(|r| matches!(r, Refusal::MastNeedsASpine { .. })), "{:?}", p.refusals);
        assert!(!p.parts.iter().any(|q| q.id.starts_with("head.")), "and no mast is drawn");
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(super::super::RULES_FILE)).expect("the rules");
        let wide = text.replace("hole_m: 150.0", "hole_m: 21.0");
        assert_ne!(wide, text, "the rules hold the mirror's hole");
        assert!(GenRules::from_ron(&wide).unwrap_err().contains("mast:"), "a hole the mast does not fit through is refused");
    }
}
