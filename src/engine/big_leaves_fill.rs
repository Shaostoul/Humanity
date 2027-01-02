//! THE BIG LEAVES' NUMBERS FOR A FRAME: from the files of the ship (humanity_ship's leaves_and_armor/) and how the leaves stand, the
//! lines the shader puts a leaf's corners on, its colors, and which leaves are in view how finely. The renderer
//! (renderer/big_leaves.rs) knows only these numbers and nothing of the ship.

use glam::{DVec3, Mat4};
use humanity_ship::floor::Pose;
use humanity_ship::leaves_and_armor::{Color, LeavesAndArmor, PetalsWear, Stands};

use crate::renderer::big_leaves::{BigLeaves, Leaf, Line, Told, ALL_LINES, CROWNS, LEVELS, LINES, PIECES, SLEEVE};
use crate::renderer::camera::Camera;
use crate::renderer::light::{luminance, LUX_PER_UNIT};
use crate::renderer::ship_paint::Paint;

/// How wide and deep a sleeve is, metres (study: flower.js), and its bands.
const SLEEVE_HALF_M: f64 = 42.0;
const SLEEVE_DEEP_M: f64 = 154.0;
const SLEEVE_BANDS: f64 = 8.0;
/// From how far away its whole keel is less than a hundredth of a pixel's shade, metres.
const KEEL_TO_M: f64 = 60_000.0;

/// How the leaves stand this frame.
pub(crate) struct Stand<'a> {
    pub parts: &'a LeavesAndArmor,
    /// How far aft the middle of their still ring is in the plan, and the plan of what does not turn in render space.
    pub ring_x: f64,
    pub to_render: Pose,
    /// How each crown stands (`Flower::opened`).
    pub crowns: &'a [Stands],
    /// How much of the star is seen from here, 0 to 1: a planet may stand before it.
    pub lit: f32,
    /// The clock of the glow's waves, seconds.
    pub clock_s: f64,
    /// How many layers are drawn (leaf_film.wgsl, leaf_wing.wgsl): 0 Simplified, 1 Detailed, 2 Full.
    pub layers: u8,
    /// The paint the ship wears; None for what the file says it wears (outside_look.ron `wears`).
    pub paint: Option<&'a Paint>,
}

fn four(c: [f32; 3], w: f32) -> [f32; 4] {
    [c[0], c[1], c[2], w]
}

fn rgb(c: Color) -> [f32; 3] {
    [c.0, c.1, c.2]
}

/// A color as bright as white is.
pub(crate) fn even(c: Color) -> Color {
    let bright = luminance(rgb(c)).max(1.0e-3);
    (c.0 / bright, c.1 / bright, c.2 / bright)
}

/// This frame's leaves, as many of them as are in view. Call before the scene is drawn. `half_pixel`: how many metres half a
/// pixel is for each metre of distance.
pub(crate) fn fill(b: &mut BigLeaves, camera: &Camera, half_pixel: f64, s: &Stand) {
    let (flower, look) = (&s.parts.flower, &s.parts.look);
    let crowns = flower.crowns.len().min(look.leaves.len()).min(s.crowns.len()).min(CROWNS);
    b.leaves.clear();
    b.levels = Default::default();
    b.far_first.clear();
    (b.keels, b.all) = (0..0, 0..0);

    let last = std::mem::replace(&mut b.lines, vec![Line::default(); ALL_LINES]);
    let mut told = Told::default();
    b.paint = s.paint.map(|p| Box::new(*p));
    let bare = s.paint.is_none() && look.wears.petals == PetalsWear::Natural;
    let mut lines = Vec::with_capacity(crowns);
    for crown in 0..crowns {
        let stands = s.crowns[crown];
        let rows: Vec<_> = flower.rows(crown, stands, PIECES).collect();
        let long = flower.crowns[crown].long_m;
        for (i, row) in rows.iter().enumerate() {
            let deep = flower.keel_deep_m(crown, row.along);
            let (sin, cos) = humanity_core::det_math::sin_cos(row.on.lean);
            let now = [(s.ring_x + row.on.x) as f32, row.on.r as f32, sin as f32, cos as f32];
            let (half, curl) = (row.half_m as f32, row.curl_m as f32);
            let cells = (1.0 - (flower.drawn_out(crown, row.along) - flower.film.cells_to_m) / 260.0 - 0.5).clamp(0.0, 1.0);
            let k = crown * LINES + i;
            let before = last.get(k).map_or((now, [half, curl]), |l| (l.now, [l.size[0], l.size[1]]));
            b.lines[k] = Line {
                now,
                before: before.0,
                size: [half, curl, row.along as f32, cells as f32],
                film: [before.1[0], before.1[1], row.whole_half_m as f32, 0.0],
                keel: [deep as f32, flower.keel_half_m(crown, row.along) as f32, flower.keel_bays(crown, row.along) as f32, 0.0],
            };
        }
        for i in 0..SLEEVE {
            let share = i as f64 / (SLEEVE - 1) as f64;
            let on = flower.arc(crown, flower.keel.sleeve_m[crown] * share, stands.turn_deg);
            let (sin, cos) = humanity_core::det_math::sin_cos(on.lean);
            let (now, k) = ([(s.ring_x + on.x) as f32, on.r as f32, sin as f32, cos as f32], CROWNS * LINES + crown * SLEEVE + i);
            b.lines[k] = Line { now, before: last.get(k).map_or(now, |l| l.now), keel: [SLEEVE_DEEP_M, SLEEVE_HALF_M, SLEEVE_BANDS * share, 0.0].map(|v| v as f32), ..Default::default() };
        }
        let (l, wide, blade) = (&look.leaves[crown], flower.crowns[crown].wide_m, flower.blade_from(crown));
        let (window_at, window) = (blade + f64::from(l.number.at) * (long - blade), l.number.window * wide as f32);
        told.crowns[crown].out = [stands.out_m as f32, look.numbers.on_leaf.tall * window, blade as f32, flower.along_at(crown, flower.film.cells_to_m) as f32];
        told.crowns[crown].colors = [four(rgb(l.colors.0), window_at as f32), four(rgb(l.colors.1), window), four(rgb(l.colors.2), l.tips), four(rgb(l.lights), 0.0)];
        let glows = if bare { look.natural.film.lights } else { l.glows };
        told.crowns[crown].glows = four(rgb(even(glows)), long as f32);
        lines.push(rows);
    }
    let (numbers, film) = (&look.numbers, &flower.film);
    told.now = Mat4::from_rotation_translation(s.to_render.turn.as_quat(), s.to_render.off.as_vec3()).to_cols_array_2d();
    told.before = told.now;
    told.lets = [look.film_lets_through, look.cells_let_through, s.lit, look.glow_cd_m2(s.lit) / LUX_PER_UNIT];
    // The clock is wrapped at a whole number of waves: an f32 of seconds since 1970 stands still.
    let clock = s.clock_s.rem_euclid(look.waves.every_s * 1000.0);
    told.waves = [look.waves.every_s as f32, look.waves.long_m as f32, look.waves.least as f32, clock as f32];
    told.film = [film.pane_m as f32, film.strong_tape_m as f32, film.strip_m as f32, look.glow.clear_m as f32];
    // By day the star lights the backs.
    told.parts = [flower.keel.tube_m as f32, look.glow.behind * (1.0 - s.lit), flower.hinge.out_m as f32, 0.0];
    let number = if bare { even(look.natural.film.number_lights) } else { numbers.on_leaf.color };
    told.number = four(rgb(number), 0.0);
    told.through = [look.goes_straight_on(), look.keeps_white, 0.0, 0.0];
    let w = &look.wing;
    told.wing = [
        four(rgb(w.gold), f32::from(s.layers)),
        [w.panes.fan_m, w.panes.long_m, w.panes.fan_from, w.wire_m],
        [w.margin.from, w.margin.light_every_m, w.margin.light_round_m, w.grooves.every_m],
        [w.grooves.steep, w.grooves.leans, w.depth.0, w.depth.1],
        [w.near.scale_m, w.near.ridge_m, w.near.rivet_every_m, w.near.rivet_round_m],
        [w.near.engraved_m, w.gold_from_ship, w.near.shimmer, if s.paint.is_some() { 2.0 } else { f32::from(u8::from(bare)) }],
    ];
    let n = &look.natural.film;
    let folds = &n.folds;
    told.bare = [
        four(rgb(n.film), n.mirrors),
        four(rgb(n.cells), n.haze),
        four(rgb(n.film_back), n.ribs.every_m),
        four(rgb(n.cells_back), n.ribs.tape_m),
        four(rgb(n.film_mirror), n.hem_m),
        four(rgb(n.cells_mirror), n.ribs.tube_m),
        four(rgb(n.carbon), 0.0),
        [folds.across_m.0, folds.across_m.1, folds.across_m.2, folds.longer],
        [folds.steep.0, folds.steep.1, folds.steep.2, folds.billows],
        [film.hair_line_every_m as f32, film.hair_line_m as f32 / 2.0, 0.0, 0.0],
        four(rgb(n.aluminum), 0.0),
    ];
    b.told = Some(told);

    // Which are in view, how near, and so how fine.
    let view = camera.view_projection_matrix().transpose();
    let planes = [view.w_axis + view.x_axis, view.w_axis - view.x_axis, view.w_axis + view.y_axis, view.w_axis - view.y_axis, view.w_axis];
    let eye = camera.seen_from().as_dvec3();
    let mut found: Vec<(usize, bool, Leaf, f64, f64)> = Vec::new();
    // For leaves one sees through, which stands before which. Those of different crowns overlap, and in every position the later crown stands
    // farther toward the bow: seen from the bow it is before the others, seen from the star's side behind them. So all three are taken to be as
    // far off as the middle crown is there, and a crown is worth more than the two or three hundred metres from one leaf to the next.
    let ahead = lines[lines.len() / 2][PIECES / 2].on;
    let crown_m = 0.3 * flower.crowns.iter().map(|c| c.long_m).fold(f64::INFINITY, f64::min);
    let mut every = Vec::new();
    for (crown, rows) in lines.iter().enumerate() {
        let (first, mid, end) = (rows[0].on, rows[PIECES / 2], rows[PIECES].on);
        for leaf in 0..flower.leaves as usize {
            let theta = flower.theta(crown, leaf);
            let (sin, cos) = humanity_core::det_math::sin_cos(theta);
            let place = |every: u32| [sin as f32, cos as f32, crown as f32, (crown * flower.leaves as usize + leaf) as f32, every as f32, 0.0, 0.0, 0.0];
            every.push(place(LEVELS[LEVELS.len() - 1].0));
            let at = |x: f64, r: f64| s.to_render.point(DVec3::new(s.ring_x + x, r * cos, r * sin));
            let middle = at(mid.on.x, mid.on.r);
            let ball = at(first.x, first.r).distance(middle).max(at(end.x, end.r).distance(middle)).max(mid.half_m + mid.curl_m) + 200.0;
            if planes.iter().any(|p| p.dot(middle.as_vec3().extend(1.0)) < -(ball as f32) * p.truncate().length()) {
                continue;
            }
            let off = eye.distance(middle);
            let (tip_x, tip_r) = (end.x - first.x, end.r - first.r);
            // Which way is out of the leaf toward the bow, in the plane it bends in.
            let bow = at(mid.on.x - tip_r, mid.on.r + tip_x) - middle;
            let side = if bow.dot(eye - middle) > 0.0 { 1.0 } else { -1.0 };
            let turn = eye.distance(at(ahead.x, ahead.r)) - side * crown as f64 * crown_m;
            let far = (off - ball).max(1.0);
            let level = LEVELS.iter().rposition(|(_, off)| *off <= far * half_pixel).unwrap_or(0);
            found.push((level, far < KEEL_TO_M, place(LEVELS[level].0), off, turn));
        }
    }
    // The nearest first: of a leaf behind another the graphics card then works out no light.
    found.sort_by(|a, b| a.3.total_cmp(&b.3));
    let mut which = vec![0; found.len()];
    for level in 0..LEVELS.len() {
        let first = b.leaves.len() as u32;
        for (n, f) in found.iter().enumerate().filter(|(_, f)| f.0 == level) {
            which[n] = b.leaves.len() as u32;
            b.leaves.push(f.2);
        }
        b.levels[level] = first..b.leaves.len() as u32;
    }
    let mut far_first: Vec<_> = found.iter().zip(which).collect();
    far_first.sort_by(|(a, _), (b, _)| b.4.total_cmp(&a.4));
    b.far_first.extend(far_first.into_iter().map(|(f, leaf)| (f.0, leaf)));
    let first = b.leaves.len() as u32;
    b.leaves.extend(found.iter().filter(|f| f.1).map(|f| f.2));
    b.keels = first..b.leaves.len() as u32;
    b.all = b.keels.end..b.keels.end + every.len() as u32;
    b.leaves.extend(every);
}

#[cfg(all(test, feature = "native"))]
#[path = "big_leaves_fill_tests.rs"]
pub(super) mod tests;
