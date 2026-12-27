//! THE BIG LEAVES' NUMBERS FOR A FRAME: from the files of the ship (humanity_ship's leaves_and_armor/) and how the leaves stand, the
//! lines the shader puts a leaf's corners on, its colors, and which leaves are in view how finely. The renderer
//! (renderer/big_leaves.rs) knows only these numbers and nothing of the ship.

use glam::{DVec3, Mat4};
use humanity_ship::floor::Pose;
use humanity_ship::leaves_and_armor::{LeavesAndArmor, Stands};

use crate::renderer::big_leaves::{BigLeaves, Leaf, Line, Told, ALL_LINES, CROWNS, GLASS, LEVELS, LINES, PIECES, SLEEVE};
use crate::renderer::camera::Camera;
use crate::renderer::light::{luminance, LUX_PER_UNIT};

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
    /// How many of the wing's layers are drawn (leaf_wing.wgsl): 0 Simplified, 1 Detailed, 2 Full.
    pub layers: u8,
}

fn four(c: [f32; 3], w: f32) -> [f32; 4] {
    [c[0], c[1], c[2], w]
}

/// This frame's leaves, as many of them as are in view. Call before the scene is drawn. `half_pixel`: how many metres half a
/// pixel is for each metre of distance.
pub(crate) fn fill(b: &mut BigLeaves, camera: &Camera, half_pixel: f64, s: &Stand) {
    let (flower, look) = (&s.parts.flower, &s.parts.look);
    let crowns = flower.crowns.len().min(look.leaves.len()).min(s.crowns.len()).min(CROWNS);
    b.leaves.clear();
    b.levels = Default::default();
    (b.keels, b.all) = (0..0, 0..0);

    let last = std::mem::replace(&mut b.lines, vec![Line::default(); ALL_LINES]);
    let mut told = Told::default();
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
            // Where the drawing counts its columns the stem and the last tip count as the blade beside them.
            let counted = flower.wide_m(crown, row.along.clamp(0.12 * long, 0.998 * long)) / 2.0;
            let k = crown * LINES + i;
            let before = last.get(k).map_or((now, [half, curl]), |l| (l.now, [l.size[0], l.size[1]]));
            b.lines[k] = Line {
                now,
                before: before.0,
                size: [half, curl, row.along as f32, cells as f32],
                film: [before.1[0], before.1[1], row.whole_half_m as f32, 0.0],
                keel: [deep as f32, flower.keel_half_m(crown, row.along) as f32, flower.keel_bays(crown, row.along) as f32, counted as f32],
            };
        }
        for i in 0..SLEEVE {
            let share = i as f64 / (SLEEVE - 1) as f64;
            let on = flower.arc(crown, flower.keel.sleeve_m[crown] * share, stands.turn_deg);
            let (sin, cos) = humanity_core::det_math::sin_cos(on.lean);
            let (now, k) = ([(s.ring_x + on.x) as f32, on.r as f32, sin as f32, cos as f32], CROWNS * LINES + crown * SLEEVE + i);
            b.lines[k] = Line { now, before: last.get(k).map_or(now, |l| l.now), keel: [SLEEVE_DEEP_M, SLEEVE_HALF_M, SLEEVE_BANDS * share, 0.0].map(|v| v as f32), ..Default::default() };
        }
        told.crowns[crown].out = [stands.out_m as f32, look.numbers.on_leaf.tall * flower.crowns[crown].wide_m as f32, 0.0, 0.0];
        let (l, all) = (&look.leaves[crown], look.shares.iter().take(GLASS).sum::<f32>().max(f32::MIN_POSITIVE));
        let mut sum = 0.0;
        for (k, to) in told.crowns[crown].glass.iter_mut().enumerate() {
            sum += look.shares.get(k).copied().unwrap_or(0.0) / all;
            let c = l.glass.get(k).copied().unwrap_or_default();
            *to = [c.0, c.1, c.2, sum];
        }
        let glows = [l.glows.0, l.glows.1, l.glows.2];
        let field = flower.film.field_m.get(crown).copied().unwrap_or(640.0) as f32;
        told.crowns[crown].afar = four(look.from_afar(crown), field);
        told.crowns[crown].glows = four(glows.map(|v| v / luminance(glows).max(1.0e-3)), long as f32);
        lines.push(rows);
    }
    let (stripes, numbers, film) = (&look.stripes.moves, &look.numbers, &flower.film);
    let rgb = |c: humanity_ship::leaves_and_armor::Color| [c.0, c.1, c.2];
    told.now = Mat4::from_rotation_translation(s.to_render.turn.as_quat(), s.to_render.off.as_vec3()).to_cols_array_2d();
    told.before = told.now;
    told.lets = [look.film_lets_through, look.cells_let_through, s.lit, look.glow_cd_m2(s.lit) / LUX_PER_UNIT];
    // The clock is wrapped at a whole number of waves: an f32 of seconds since 1970 stands still.
    let clock = s.clock_s.rem_euclid(look.waves.every_s * 1000.0);
    told.waves = [look.waves.every_s as f32, look.waves.long_m as f32, look.waves.least as f32, clock as f32];
    told.film = [film.pane_m as f32, film.strong_tape_m as f32, film.strip_m as f32, look.glow.clear_m as f32];
    told.parts = [film.field_wide_m as f32, flower.keel.tube_m as f32, stripes.wide_m as f32, stripes.pair_m as f32];
    told.stripe_a = four(rgb(stripes.colors.0), 0.0);
    told.stripe_b = four(rgb(stripes.colors.1), numbers.on_leaf.at);
    told.number = four(rgb(numbers.color), numbers.up_deg.to_radians() as f32);
    told.through = [look.straight_on, look.keeps_white, 0.0, 0.0];
    let wing = &look.wing;
    let part = |every_s: f64| (s.clock_s / every_s).rem_euclid(1.0) as f32;
    told.wing = [
        [wing.scales_m.0, wing.scales_m.1, wing.scales_m.2, wing.leans_deg.to_radians()],
        [wing.skin_nm.0, wing.skin_nm.1, wing.skin, f32::from(s.layers)],
        four(rgb(wing.gold), wing.veins_m),
        [wing.panels.wide_m, wing.panels.long_m, wing.panels.wave_m, 0.0],
        [part(wing.pulse_s), part(wing.panels.wave_s), 0.0, numbers.on_leaf.cloud],
    ];
    b.told = Some(told);

    // Which are in view, how near, and so how fine.
    let view = camera.view_projection_matrix().transpose();
    let planes = [view.w_axis + view.x_axis, view.w_axis - view.x_axis, view.w_axis + view.y_axis, view.w_axis - view.y_axis, view.w_axis];
    let eye = camera.position.as_dvec3();
    let mut found: Vec<(usize, bool, Leaf, f64)> = Vec::new();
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
            let far = (off - ball).max(1.0);
            let level = LEVELS.iter().rposition(|(_, off)| *off <= far * half_pixel).unwrap_or(0);
            found.push((level, far < KEEL_TO_M, place(LEVELS[level].0), off));
        }
    }
    // The nearest first: of a leaf behind another the graphics card then works out no light.
    found.sort_by(|a, b| a.3.total_cmp(&b.3));
    for level in 0..LEVELS.len() {
        let first = b.leaves.len() as u32;
        b.leaves.extend(found.iter().filter(|f| f.0 == level).map(|f| f.2));
        b.levels[level] = first..b.leaves.len() as u32;
    }
    let first = b.leaves.len() as u32;
    b.leaves.extend(found.iter().filter(|f| f.1).map(|f| f.2));
    b.keels = first..b.leaves.len() as u32;
    b.all = b.keels.end..b.keels.end + every.len() as u32;
    b.leaves.extend(every);
}

#[cfg(all(test, feature = "native"))]
#[path = "big_leaves_fill_tests.rs"]
pub(super) mod tests;
