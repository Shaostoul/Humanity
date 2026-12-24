//! THE EDGES OF THE FLAT PLACES ON A RING'S CURVED DECK (ship generator rung 3, 2026-12-22,
//! docs/design/ship-generator.md section 9): the walls that hold them up, and the verge beside a street.
//!
//! WHY. The places that stand as themselves (plots, streets, halls) are level, each at the height of its
//! highest corner, and the deck curves up under them: their edges stand up to a metre over it. With
//! nothing there you looked in under a garden, and between a street and the homes along it, where
//! their front walks cross a metre of verge, there was a metre-deep slot.
//!
//! WHAT STANDS THERE NOW. Under every edge a wall goes down to the deck, unless a place at least as high
//! goes on past it. The verge is a strip of lawn a little lower than the street. Nothing is listed: the
//! walls are where the places are, and go when a place moves or goes.

use glam::DVec3;

use crate::ring_plots::{SPINE_ID, VERGE_M};
use crate::ship_structure::ShipStructure;
use humanity_core::vertex::Vertex;

/// A level place in the ship's frame, metres: its corners along the axis (x) and round the ring (z),
/// and the height of its floor.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Flat {
    pub x: [f64; 2],
    pub z: [f64; 2],
    pub y: f64,
    /// A strip of lawn between a street and what stands along it, which needs a top of its own.
    pub verge: bool,
}

/// How far a verge lies under the walks that cross it, metres.
const VERGE_LOW_M: f64 = 0.03;
/// A wall goes this far into the deck, and starts this far under its floor's top and inside its edge, so
/// neither lies in one plane with what it meets, metres.
const INTO_DECK_M: f64 = 0.1;
const UNDER_M: f64 = 0.004;
/// The longest a piece of wall is that runs round the ring, metres: its foot follows the deck within
/// 1 mm.
const PIECE_M: f64 = 4.0;
/// Two places this near one another, or this near in height, meet, metres.
const MEET_M: f64 = 0.05;

/// The level places of the ring `ship` (`ring_plots::world_ship`) stands on, and the verges between them: of
/// the homes, those that stand as themselves (`ShipStructure::standing_plots`), since a copy lies on the
/// curved deck. What stands under the deck (the home pods) is none of them.
pub fn flats(ship: &ShipStructure) -> Vec<Flat> {
    let mut out: Vec<Flat> = Vec::new();
    let mut add = |f: Flat| {
        if !out.contains(&f) {
            out.push(f);
        }
    };
    let flat = |o: (f32, f32, f32), along: f32, round: f32| {
        let (x, y, z) = (f64::from(o.0), f64::from(o.1), f64::from(o.2));
        Flat { x: [x, x + f64::from(along)], z: [z, z + f64::from(round)], y, verge: false }
    };
    for p in ship.standing_plots() {
        add(flat(p.origin, p.size.0, p.size.2));
    }
    let verge = f64::from(VERGE_M);
    for zone in ship.zones.iter().filter(|z| !z.is_home_pod()) {
        // A home's own zone is its plot.
        if ship.plots.iter().any(|p| p.origin == zone.origin) {
            continue;
        }
        let f = flat(zone.origin, zone.body.width, zone.body.depth);
        add(f);
        let y = f.y - VERGE_LOW_M;
        if zone.id == SPINE_ID {
            add(Flat { z: [f.z[0] - verge, f.z[0]], y, verge: true, ..f });
        } else if crate::ring_plots::street_number(&zone.id).is_some() {
            add(Flat { x: [f.x[1], f.x[1] + verge], y, verge: true, ..f });
        }
    }
    out
}

/// The deck the places stand on: its axis along x through (`y`, `z`), and its radius.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Deck {
    pub y: f64,
    pub z: f64,
    pub radius_m: f64,
}

impl Deck {
    /// The deck's height at `z`.
    fn at(&self, z: f64) -> f64 {
        let s = ((z - self.z) / self.radius_m).clamp(-1.0, 1.0);
        self.y - self.radius_m * (1.0 - s * s).sqrt()
    }
}

/// A mesh about its own `anchor` (the ship's frame).
pub type Made = (Vec<Vertex>, Vec<u32>);

/// The walls under the places' edges and the verges' lawns, both about `anchor`, their texture
/// coordinates in metres.
pub fn walls(flats: &[Flat], deck: Deck, anchor: DVec3) -> (Made, Made) {
    let (mut wall, mut lawn): (Made, Made) = Default::default();
    // Whether a place goes on just past a point of an edge, at least as high.
    let goes_on = |of: &Flat, x: f64, z: f64| flats.iter().any(|f| f.y > of.y - MEET_M && x > f.x[0] && x < f.x[1] && z > f.z[0] && z < f.z[1]);
    let quad = |to: &mut Made, corners: [DVec3; 4], normal: DVec3, uv: [[f64; 2]; 4]| {
        let first = to.0.len() as u32;
        for (p, uv) in corners.iter().zip(uv) {
            to.0.push(Vertex { position: (*p - anchor).as_vec3().to_array(), normal: normal.as_vec3().to_array(), uv: [uv[0] as f32, uv[1] as f32] });
        }
        to.1.extend([0, 1, 2, 0, 2, 3].map(|i| first + i));
    };
    // A piece of wall from (x, z) to (x, z), as it runs with its outside on the right hand.
    let mut piece = |f: &Flat, a: [f64; 2], b: [f64; 2]| {
        let (dx, dz) = (b[0] - a[0], b[1] - a[1]);
        let long = (dx * dx + dz * dz).sqrt();
        let normal = DVec3::new(-dz / long, 0.0, dx / long);
        let past = [0.02 * normal.x, 0.02 * normal.z];
        let mid = [(a[0] + b[0]) / 2.0 + past[0], (a[1] + b[1]) / 2.0 + past[1]];
        let top = f.y - UNDER_M;
        let foot = [a, b].map(|p| deck.at(p[1]) - INTO_DECK_M);
        if goes_on(f, mid[0], mid[1]) || top <= foot[0].max(foot[1]) + INTO_DECK_M {
            return;
        }
        let at = |p: [f64; 2], y: f64| DVec3::new(p[0] - normal.x * UNDER_M, y, p[1] - normal.z * UNDER_M);
        let run = |p: [f64; 2]| if dx.abs() > dz.abs() { p[0] } else { p[1] };
        let corners = [at(a, foot[0]), at(b, foot[1]), at(b, top), at(a, top)];
        quad(&mut wall, corners, normal, [[run(a), foot[0]], [run(b), foot[1]], [run(b), top], [run(a), top]]);
    };
    for f in flats {
        let ([x0, x1], [z0, z1]) = (f.x, f.z);
        // Round the place with its outside on the right hand, looking down: every edge in pieces, cut
        // where another place's corner stands on it too.
        for (a, b) in [([x0, z0], [x0, z1]), ([x0, z1], [x1, z1]), ([x1, z1], [x1, z0]), ([x1, z0], [x0, z0])] {
            let k = usize::from(a[0] == b[0]);
            let (lo, hi) = (a[k].min(b[k]), a[k].max(b[k]));
            let mut cuts = vec![lo, hi];
            for g in flats {
                cuts.extend((if k == 0 { g.x } else { g.z }).into_iter().filter(|c| *c > lo && *c < hi));
            }
            if k == 1 {
                let n = ((hi - lo) / PIECE_M).ceil().max(1.0) as usize;
                cuts.extend((1..n).map(|i| lo + (hi - lo) * i as f64 / n as f64));
            }
            cuts.sort_by(f64::total_cmp);
            cuts.dedup_by(|p, q| (*p - *q).abs() < MEET_M);
            if b[k] < a[k] {
                cuts.reverse();
            }
            for w in cuts.windows(2) {
                let point = |v: f64| if k == 0 { [v, a[1]] } else { [a[0], v] };
                piece(f, point(w[0]), point(w[1]));
            }
        }
    }
    for f in flats.iter().filter(|f| f.verge) {
        let c = |x: f64, z: f64| DVec3::new(x, f.y, z);
        let ([x0, x1], [z0, z1]) = (f.x, f.z);
        quad(&mut lawn, [c(x0, z0), c(x0, z1), c(x1, z1), c(x1, z0)], DVec3::Y, [[z0, x0], [z1, x0], [z1, x1], [z0, x1]]);
    }
    (wall, lawn)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A floor 100 m in radius, lowest at z 0, at height 0 there.
    const DECK: Deck = Deck { y: 100.0, z: 0.0, radius_m: 100.0 };

    fn flat(x: [f64; 2], z: [f64; 2], y: f64) -> Flat {
        Flat { x, z, y, verge: false }
    }

    /// Every triangle faces the way its corners' normal says, as the renderer culls the other side.
    fn right_side_out((v, i): &Made) {
        for t in i.chunks_exact(3) {
            let p = [0, 1, 2].map(|k| glam::Vec3::from(v[t[k] as usize].position));
            let n = glam::Vec3::from(v[t[0] as usize].normal);
            assert!((p[1] - p[0]).cross(p[2] - p[0]).dot(n) > 0.0, "a piece at {:?} is inside out", p[0]);
        }
    }

    /// A PLACE BY ITSELF stands on walls all the way round, from just under its floor to just inside the
    /// deck, wherever the deck curves; one lying on the deck needs none.
    #[test]
    fn edge_walls_hold_a_place_up_all_round() {
        let f = flat([0.0, 10.0], [0.0, 20.0], DECK.at(20.0) + 0.1);
        let (made, lawn) = walls(&[f], DECK, DVec3::ZERO);
        right_side_out(&made);
        assert!(lawn.0.is_empty(), "no verge");
        let mut round = 0.0;
        for q in made.0.chunks_exact(4) {
            let (a, b) = (q[0].position, q[1].position);
            round += ((b[0] - a[0]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
            assert!((q[2].position[1] - (f.y - UNDER_M) as f32).abs() < 1e-4, "its top is the floor's edge");
            for p in [a, b] {
                assert!((f64::from(p[1]) - (DECK.at(f64::from(p[2])) - INTO_DECK_M)).abs() < 2e-3, "its foot is in the deck at {p:?}");
            }
        }
        assert!((round - 60.0).abs() < 0.1, "{round} m of wall round a 10 x 20 m place");
        assert!(walls(&[flat([0.0, 10.0], [-1.0, 1.0], DECK.at(1.0))], DECK, DVec3::ZERO).0 .0.is_empty(), "nothing under a place that lies on the deck");
    }

    /// WHERE TWO PLACES MEET there is no wall between them at one height, and one from the higher down
    /// past the lower.
    #[test]
    fn edge_walls_stand_only_where_a_place_ends() {
        let long = |m: &Made| m.0.chunks_exact(4).map(|q| f64::from((q[1].position[0] - q[0].position[0]).hypot(q[1].position[2] - q[0].position[2]))).sum::<f64>();
        let a = flat([0.0, 10.0], [10.0, 20.0], 3.0);
        let level = [a, flat([10.0, 20.0], [10.0, 20.0], 3.0)];
        assert!((long(&walls(&level, DECK, DVec3::ZERO).0) - 60.0).abs() < 0.1, "the wall between them is gone");
        let lower = [a, flat([10.0, 20.0], [10.0, 20.0], 2.5)];
        assert!((long(&walls(&lower, DECK, DVec3::ZERO).0) - 70.0).abs() < 0.1, "the higher one keeps its wall");
        // Half an edge covered: a wall along the other half.
        let half = [a, flat([10.0, 20.0], [10.0, 15.0], 3.0)];
        assert!((long(&walls(&half, DECK, DVec3::ZERO).0) - (40.0 - 5.0 + 30.0 - 5.0)).abs() < 0.1);
    }

    /// THE LIGHT FROM THE GROUND KNOWS HOW HIGH THE GROUND IS (2026-12-23): the shader takes a spot for
    /// open ground when nothing stands over it `RING_GROUND_M` up from the round deck, so every level
    /// floor on it must lie lower, with room for a garden's beds. At 0.6 m the paving round the columns
    /// hid itself, and they stood black.
    #[test]
    fn edge_walls_hold_no_floor_over_the_shades_open_ground() {
        let shader = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/assets/shaders/pbr/80-fragment-shared.wgsl"));
        let line = shader.lines().find_map(|l| l.strip_prefix("const RING_GROUND_M: f32 = ")).expect("RING_GROUND_M");
        let open_from: f64 = line.trim_end().trim_end_matches(';').parse().expect("metres");
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = crate::ring_plots::world_ship(&dir).expect("the world ship");
        let (plan, _, frame) = crate::ring_plots::world_plan(&dir).expect("its plan");
        let deck = Deck { y: frame.y, z: frame.z, radius_m: plan.rings[0].radius_m };
        let high = flats(&ship).iter().flat_map(|f| f.z.map(|z| f.y - deck.at(z))).fold(0.0, f64::max);
        eprintln!("the highest floor edge is {high:.2} m over the deck, open ground is told from {open_from} m");
        assert!(high > 0.6 && high + 0.3 < open_from, "a floor's edge is {high} m over the deck");
    }

    /// THE SHIPPED SHIP: every home's plot and street stands on walls, a verge runs along every street
    /// and Main Street, and nothing is left open between a street and the homes along it.
    #[test]
    fn edge_walls_close_the_shipped_ships_edges() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = crate::ring_plots::world_ship(&dir).expect("the world ship");
        let (plan, _, frame) = crate::ring_plots::world_plan(&dir).expect("its plan");
        let deck = Deck { y: frame.y, z: frame.z, radius_m: plan.rings[0].radius_m };
        let flats = flats(&ship);
        let streets = ship.zones.iter().filter(|z| crate::ring_plots::street_number(&z.id).is_some()).count();
        assert_eq!(flats.iter().filter(|f| f.verge).count(), streets + 1, "a verge a street, and Main Street's");
        for p in &ship.plots {
            let near = |x: f64, z: f64| flats.iter().any(|f| x > f.x[0] && x < f.x[1] && z > f.z[0] && z < f.z[1]);
            let (x, z) = (f64::from(p.origin.0), f64::from(p.origin.2));
            if crate::ring_plots::shared_cell_plot(&p.id).is_none() {
                assert!((0..20).all(|i| near(x - 0.05 - 0.1 * f64::from(i), z + 20.0)), "{}: open ground between its wall and its street", p.id);
            }
        }
        let (wall, lawn) = walls(&flats, deck, DVec3::ZERO);
        right_side_out(&wall);
        right_side_out(&lawn);
        let tallest = wall.0.chunks_exact(4).map(|q| q[3].position[1] - q[0].position[1]).fold(0.0, f32::max);
        eprintln!("{} places, {} triangles of wall, the tallest {tallest:.2} m", flats.len(), wall.1.len() / 3);
        assert!((0.5..16.0).contains(&tallest), "the tallest wall is {tallest} m");
    }
}
