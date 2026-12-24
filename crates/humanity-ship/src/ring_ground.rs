//! WHAT THE GROUND ROUND YOU SENDS UP (ship generator rung 3f, 2026-12-22,
//! docs/design/ship-generator.md section 9): the colour of a ring's floor and of what stands on it,
//! place by place, for the light in the shade (`ring_shade`).
//!
//! WHY. A surface turned away from the sunline is lit mostly by the ground in front of it. The whole
//! floor's average is a garden's, and paving sends back over four times as much, so a dark column on a
//! paved square, lit by the average, stood black beside ground as bright as day.
//!
//! WHERE IT COMES FROM. The pictures from above (`plot_bake`) of every plot, park and commons, a few
//! metres to a texel, and one like them of each place that stands as itself (a street, a hall, the
//! square). What nothing covers is the floor's own grass and soil. Nothing is listed by hand: pave a
//! garden, and its walls stand lighter.
//!
//! WHAT THE RENDERER GETS (`GroundWindow`): the `SIDE` x `SIDE` squares of `STEP_M` round the eye, each
//! the ground's colour there over the whole floor's average, so 1 is the light it had before. The
//! squares stay where they are on the floor and wrap round the window as the eye moves: only the ones
//! it comes to are worked out.

use std::collections::{BTreeMap, BTreeSet};

use crate::plot_bake::Level;
use crate::plot_floor::{Picture, PlotFloor};

/// The window: this many squares a side, each this many metres. LOCKSTEP with `RING_GROUND_SIDE` in
/// assets/shaders/pbr/80-fragment-shared.wgsl (the step rides in the table's head).
pub const SIDE: i64 = 64;
pub const STEP_M: f64 = 4.0;
/// The most a square can send up, in averages of the floor: white paint beside a garden is 6.
pub const MOST: f32 = 8.0;
/// The coarsest picture kept, texels a side: 2 x 3.4 m of a plot each.
const SEEN_PX: u32 = 16;

/// One picture from above, coarse, in linear colour: x along the ship's axis, z round the ring.
#[derive(Debug, Clone, PartialEq)]
pub struct Seen {
    px: usize,
    rgb: Vec<[f32; 3]>,
}

impl Seen {
    /// From a bake's levels, the finest of `SEEN_PX` texels a side or fewer; None without one.
    pub fn of(levels: &[Level]) -> Option<Seen> {
        let l = levels.iter().find(|l| l.px <= SEEN_PX)?;
        // The bake keeps the square root of the linear colour.
        let rgb = l.colour.chunks_exact(4).map(|c| [c[0], c[1], c[2]].map(|v| f32::from(v) / 255.0).map(|v| v * v)).collect();
        Some(Seen { px: l.px as usize, rgb })
    }

    /// The colour at a share of the way along and round, 0 to 1.
    fn at(&self, along: f64, round: f64) -> [f32; 3] {
        let i = |v: f64| ((v * self.px as f64).max(0.0) as usize).min(self.px - 1);
        self.rgb.get(i(round) * self.px + i(along)).copied().unwrap_or([0.0; 3])
    }
}

/// A place that stands as itself on the floor: from `at` (metres round from the floor's lowest point,
/// and along from the ring's fore end), `size` the same two ways, and what it looks like from above.
#[derive(Debug, Clone, PartialEq)]
pub struct Place {
    pub at: [f64; 2],
    pub size: [f64; 2],
    pub seen: Seen,
}

/// One ring's ground.
#[derive(Debug, Clone, PartialEq)]
pub struct RingGround {
    /// The table that says which picture each cell shows, and where the ring starts in the plan.
    pub floor: PlotFloor,
    pub x0: f64,
    /// All the way round the floor, metres.
    pub round_m: f64,
    /// Each picture the table names.
    pub pictures: Vec<Option<Seen>>,
    /// The picture that stands for each park, drawn as itself.
    pub drawn: BTreeMap<(u64, u64), usize>,
    pub places: Vec<Place>,
    /// The floor's own colour, its streets', and what the whole floor sends up on average.
    pub bare: [f32; 3],
    pub paving: [f32; 3],
    pub mean: [f32; 3],
}

impl RingGround {
    /// The colour of what the light falls on `round` metres round the floor from its lowest point and
    /// `along` from the ring's fore end, linear.
    pub fn colour(&self, round: f64, along: f64) -> [f32; 3] {
        let whole = self.round_m.max(1.0);
        // A place near the lowest point is measured from it both ways.
        let near = round - (round / whole).round() * whole;
        for p in &self.places {
            let (r, a) = ((near - p.at[0]) / p.size[0], (along - p.at[1]) / p.size[1]);
            if (0.0..1.0).contains(&r) && (0.0..1.0).contains(&a) {
                return p.seen.at(a, r);
            }
        }
        let (round, x) = (round.rem_euclid(whole), along + self.x0);
        let Some(s) = self.floor.spot(round, x) else { return if self.floor.paved(round, x) { self.paving } else { self.bare } };
        let picture = self.floor.at(s.row, s.col).map(|(n, _)| n).or_else(|| self.drawn.get(&(s.row, s.col)).copied());
        picture.and_then(|n| self.pictures.get(n)?.as_ref()).map_or(self.bare, |p| p.at(s.along, s.around))
    }

    /// One square of the window, packed: the colour of its four quarters over the floor's average.
    fn square(&self, i: [i64; 2]) -> f32 {
        let mut sum = [0.0f32; 3];
        for (a, b) in [(0.25, 0.25), (0.25, 0.75), (0.75, 0.25), (0.75, 0.75)] {
            let c = self.colour((i[0] as f64 + a) * STEP_M, (i[1] as f64 + b) * STEP_M);
            (0..3).for_each(|k| sum[k] += c[k] / 4.0);
        }
        pack([0, 1, 2].map(|k| sum[k] / self.mean[k].max(1e-4)))
    }
}

/// Which picture stands for each drawn cell: the first of its kind the ring shows. `kind` gives a
/// cell's kind of home; None (a hall, the square) is a `Place` of its own.
pub fn stand_ins(drawn: &BTreeSet<(u64, u64)>, pictures: &[Picture], kind: &dyn Fn(u64, u64) -> Option<String>) -> BTreeMap<(u64, u64), usize> {
    drawn
        .iter()
        .filter_map(|&(row, col)| {
            let k = kind(row, col)?;
            Some(((row, col), pictures.iter().position(|(p, _)| *p == k)?))
        })
        .collect()
}

/// Three averages in one number the shader's table can hold: the square root of each over `MOST`, in
/// eight bits, red the lowest. A whole number under 2^24, which an f32 holds exactly. The shader's
/// `ring_ground_square` undoes it.
fn pack(ratio: [f32; 3]) -> f32 {
    let [r, g, b] = ratio.map(|v| ((v / MOST).clamp(0.0, 1.0).sqrt() * 255.0).round() as u32);
    (r | (g << 8) | (b << 16)) as f32
}

/// `pack` undone, as the shader does it.
pub fn unpack(v: f32) -> [f32; 3] {
    let n = v as u32;
    [n & 255, (n >> 8) & 255, n >> 16].map(|c| c as f32 / 255.0).map(|v| v * v * MOST)
}

/// The squares round the eye (the file's header).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct GroundWindow {
    /// `SIDE` x `SIDE`, round first: square `i` of the floor at `i` modulo `SIDE` each way.
    squares: Vec<f32>,
    /// The square the window is round, and which ground it was made from.
    middle: Option<([i64; 2], u64)>,
}

impl GroundWindow {
    /// Bring the window round the eye at `round` and `along` (as `RingGround::colour`), and say where
    /// in it the eye is, in squares from the middle of square 0. `made` names the ground: another
    /// one, or `anew`, works every square out again.
    pub fn follow(&mut self, ground: &RingGround, made: u64, anew: bool, round: f64, along: f64) -> [f32; 2] {
        let at = [round / STEP_M, along / STEP_M];
        let middle = at.map(|v| v.floor() as i64);
        let kept = self.middle.filter(|&(_, from)| from == made && !anew && self.squares.len() == (SIDE * SIDE) as usize).map(|(m, _)| m);
        if kept != Some(middle) {
            self.squares.resize((SIDE * SIDE) as usize, 0.0);
            let within = |i: i64, m: i64| (m - SIDE / 2..m + SIDE / 2).contains(&i);
            for a in middle[1] - SIDE / 2..middle[1] + SIDE / 2 {
                for r in middle[0] - SIDE / 2..middle[0] + SIDE / 2 {
                    if !kept.is_some_and(|m| within(r, m[0]) && within(a, m[1])) {
                        self.squares[(a.rem_euclid(SIDE) * SIDE + r.rem_euclid(SIDE)) as usize] = ground.square([r, a]);
                    }
                }
            }
            self.middle = Some((middle, made));
        }
        at.map(|v| (v - 0.5).rem_euclid(SIDE as f64) as f32)
    }

    pub fn squares(&self) -> &[f32] {
        &self.squares
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ring 400 m round and 200 m long with no cells: grass, a paved place either side of the lowest
    /// point, its far half along the axis dark.
    fn ground() -> RingGround {
        let paving = Seen { px: 2, rgb: vec![[0.4; 3], [0.1; 3], [0.4; 3], [0.1; 3]] };
        RingGround {
            floor: PlotFloor { width: 1, height: 1, texels: vec![[232, 3, 0, 0]; crate::plot_floor::HEAD] },
            x0: 0.0,
            round_m: 400.0,
            pictures: Vec::new(),
            drawn: BTreeMap::new(),
            places: vec![Place { at: [-20.0, 40.0], size: [40.0, 80.0], seen: paving }],
            bare: [0.05, 0.1, 0.02],
            paving: [0.05, 0.1, 0.02],
            mean: [0.05, 0.1, 0.02],
        }
    }

    /// A PLACE'S PAVING IS WHERE THE PLACE IS, both sides of the floor's lowest point and wherever round
    /// the ring it is asked from, and the grass goes on past its edges.
    #[test]
    fn ring_ground_paving_is_where_it_stands() {
        let g = ground();
        for round in [-19.0, 19.0, 381.0, 419.0] {
            assert_eq!(g.colour(round, 50.0), [0.4; 3], "paved {round} m round");
            assert_eq!(g.colour(round, 110.0), [0.1; 3], "its dark half {round} m round");
        }
        for (round, along) in [(-21.0, 50.0), (21.0, 50.0), (0.0, 39.0), (0.0, 121.0)] {
            assert_eq!(g.colour(round, along), g.bare, "grass at {round}, {along}");
        }
    }

    /// THE WINDOW MOVED IS THE WINDOW MADE THERE, square for square, however the eye went; another
    /// ground works it all out again; and the eye's own square holds what is under it.
    #[test]
    fn ring_ground_the_window_follows_the_eye() {
        let g = ground();
        let mut moved = GroundWindow::default();
        let mut brighter = g.clone();
        (brighter.bare, brighter.paving) = ([0.1; 3], [0.1; 3]);
        for (round, along) in [(3.0, 60.0), (7.0, 60.0), (-13.0, 71.0), (150.0, 90.0), (0.5, 45.0)] {
            let eye = moved.follow(&g, 1, false, round, along);
            let mut fresh = GroundWindow::default();
            assert_eq!(fresh.follow(&g, 1, false, round, along), eye);
            assert_eq!(moved.squares(), fresh.squares(), "the window at {round}, {along}");
            let at = |v: f32| ((v + 0.5) as i64).rem_euclid(SIDE) as usize;
            let under = unpack(moved.squares()[at(eye[1]) * SIDE as usize + at(eye[0])]);
            let want = g.square([(round / STEP_M).floor() as i64, (along / STEP_M).floor() as i64]);
            assert_eq!(under, unpack(want), "under the eye at {round}, {along}");
        }
        let before = moved.squares().to_vec();
        moved.follow(&brighter, 2, false, 0.5, 45.0);
        assert!(moved.squares() != before, "another ground is drawn anew");
    }

    /// PACKED AND BACK: three numbers in one, each within a fortieth of itself or a five-hundredth.
    #[test]
    fn ring_ground_packs_three_colours_in_one_number() {
        for r in [[1.0, 1.0, 1.0], [4.3, 4.1, 6.0], [0.0, 0.3, 8.0], [0.02, 12.0, 0.7]] {
            let back = unpack(pack(r));
            for k in 0..3 {
                let want = r[k].min(MOST);
                assert!((back[k] - want).abs() <= want * 0.025 + 0.002, "{r:?} came back {back:?}");
            }
        }
    }
}
