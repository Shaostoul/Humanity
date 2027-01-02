//! THE NUMBERS OF THE SHIP'S OUTSIDE FOR A FRAME: from the files of the ship (humanity_ship's leaves_and_armor/), how its rings,
//! its leaves and its armor stand, and where its star is. The renderer (renderer/ship_outside.rs) knows only these numbers and
//! nothing of the ship.

use std::f64::consts::PI;

use glam::{DVec3, Mat4, Vec3};
use humanity_core::det_math::{powf, sin_cos};
use humanity_ship::floor::Pose;
use humanity_ship::leaves_and_armor::{Beat, Color, Hangs, HullWear, LeavesAndArmor, ShipEdges, Stands, SKIN_OFF_M};

use crate::engine::big_leaves_fill::even;
use crate::engine::ship_paint;
use crate::renderer::camera::Camera;
use crate::renderer::light::LUX_PER_UNIT;
use crate::renderer::player_suns::black_body;
use crate::renderer::ship_paint::Paint;
use crate::renderer::ship_outside::{PetalLine, ShipOutside, Told, DRUMS, LETTERS, PARTS, PETAL_LINES, PETAL_ROWS, STROKES};

/// How large a lamp is, metres.
const LAMP_M: f32 = 1.2;

/// How the ship stands this frame.
pub(crate) struct Stand<'a> {
    pub parts: &'a LeavesAndArmor,
    pub ship: &'a ShipEdges,
    /// The plan in render space: of what stands still, and then of each drum.
    pub to_render: &'a [Pose],
    /// How each crown of leaves stands (`Flower::opened`), and how far the armor is shut, 0 to 1.
    pub leaves: &'a [Stands],
    pub shut: f64,
    /// How much of the star is seen from here, 0 to 1, and the way to it in render space.
    pub lit: f32,
    pub star: Vec3,
    /// The clock of the glow's waves and of the flashes, seconds.
    pub clock_s: f64,
    /// Lamps that flash burn steadily: "reduce motion".
    pub steady: bool,
    /// How finely bare metal is drawn (ship_metal.wgsl): 0 Simplified, 1 Detailed, 2 Full.
    pub layers: u8,
    /// The paint on its plates; None for what the file says it wears (outside_look.ron `wears`).
    pub paint: Option<&'a Paint>,
    /// What stands on its hull.
    pub name: &'a str,
}

/// What the pieces and the lamps of the last frame were made for.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct MadeFor {
    ship: ShipEdges,
    leaves: Vec<Stands>,
    shut: f64,
}

fn four(c: Color, w: f64) -> [f32; 4] {
    [c.0, c.1, c.2, w as f32]
}

fn part(hangs: Hangs) -> usize {
    match hangs {
        Hangs::Drum(n) => n + 1,
        _ => 0,
    }
}

/// This frame's outside. Call before the scene is drawn. `half_pixel`: how many metres half a pixel is for each metre of distance;
/// `made`: what the last frame's pieces were made for, None makes them again.
pub(crate) fn fill(o: &mut ShipOutside, made: &mut Option<MadeFor>, camera: &Camera, half_pixel: f64, s: &Stand) {
    let (look, ship) = (&s.parts.look, s.ship);
    if ship.drums.is_empty() || ship.drums.len() > DRUMS || s.to_render.len() <= ship.drums.len() {
        return o.none();
    }
    let made_for = MadeFor { ship: ship.clone(), leaves: s.leaves.to_vec(), shut: s.shut };
    if made.as_ref() != Some(&made_for) {
        pieces(o, s);
        *made = Some(made_for);
    }

    let mut told = Told::default();
    for part in 0..PARTS {
        let pose = s.to_render.get(part).unwrap_or(&s.to_render[0]);
        told.now[part] = Mat4::from_rotation_translation(pose.turn.as_quat(), pose.off.as_vec3()).to_cols_array_2d();
    }
    told.before = told.now;
    let view = camera.view_matrix().transpose();
    (told.right, told.up) = (view.x_axis.truncate().extend(0.0).to_array(), view.y_axis.truncate().extend(0.0).to_array());
    let beats = if s.steady { -1.0 } else { s.clock_s.rem_euclid(Beat::CLOCK_S) };
    told.lit = [s.lit, look.glow_cd_m2(s.lit) / LUX_PER_UNIT, beats as f32, half_pixel as f32];
    // The clock is wrapped at a whole number of waves, as the leaves' is.
    let clock = s.clock_s.rem_euclid(look.waves.every_s * 1000.0);
    told.waves = [look.waves.every_s, look.waves.long_m, look.waves.least, clock].map(|v| v as f32);
    let (first, last) = (ship.drums[0].0, ship.drums[ship.drums.len() - 1].1);
    let stations = [first, (first + last) / 2.0, last];
    told.stations = [stations[0] as f32, stations[1] as f32, stations[2] as f32, 0.0];
    told.leaf_light = leaf_light(s, stations);
    for (to, (a, b)) in told.drums.iter_mut().zip(&ship.drums) {
        *to = [*a as f32, *b as f32, ship.blocks as f32, 0.0];
    }

    let (hull, moves, still, numbers, armor) = (&look.hull, &look.stripes.moves, &look.stripes.still, &look.numbers, &look.armor);
    told.sizes = [(ship.hull_r + SKIN_OFF_M) as f32, hull.stripes.wide_m, hull.stripes.pair_m, still.pairs as f32];
    told.paint = four(hull.paint, f64::from(hull.panels.along));
    told.paint_too = four(hull.paint_too, f64::from(hull.panels.around));
    told.frame = four(hull.frame, f64::from(hull.panels.gap_m));
    told.band = four(hull.band, hull.names.strip_m);
    told.gold = four(hull.gold, f64::from(hull.seams.wide_m));
    told.glows = four(even(hull.glows), f64::from(hull.seams.apart_m));
    told.marks = [hull.block_numbers.wide_m, hull.block_numbers.tall_m, hull.panels.number_m, hull.names.tall_m as f32];
    let (strokes, letters) = s.parts.letters.line(s.name);
    for (to, (first, n)) in told.letters.iter_mut().zip(&letters) {
        // What there is no room for is left out, never read from beside it.
        let n = (*n).min((STROKES as u32).saturating_sub(*first));
        *to = [*first as f32, n as f32, 0.0, 0.0];
    }
    told.name = [hull.names.times as f32, letters.len().min(LETTERS) as f32, s.parts.letters.next, s.parts.letters.broad];
    o.strokes = strokes;
    o.strokes.resize(STROKES, [0.0; 4]);
    told.more = [hull.seams.share, numbers.on_petal.tall_m, numbers.on_petal.at, armor.veins as f32];
    (told.stripe_a, told.stripe_b) = (four(moves.colors.0, 0.0), four(moves.colors.1, 0.0));
    (told.still_a, told.still_b) = (four(still.colors.0, 0.0), four(still.colors.1, 0.0));
    told.number = four(numbers.color, 0.0);
    (told.petal_foot, told.petal_point, told.petal_rim) = (four(armor.foot, 0.0), four(armor.point, 0.0), four(armor.rim, 0.0));
    told.petal_glows = four(even(armor.glows), f64::from(look.glow.half_m));
    let (m, frames, long) = (&look.natural.metal, &look.natural.armor, s.parts.armor.scale(ship.blocks));
    o.paint = s.paint.map(|p| Box::new(*p));
    told.bare = [
        four(m.steel, if s.paint.is_some() { 2.0 } else if look.wears.hull == HullWear::Natural { 1.0 } else { 0.0 }),
        four(m.aluminum, f64::from(s.layers)),
        four(even(m.lights), f64::from(m.differs)),
        [m.rough.0, m.rough.1, m.warps, 0.0],
        [m.plates_m.0, m.plates_m.1, m.blocks_m.0, m.blocks_m.1],
        [m.welds.seam_m, m.welds.colors_m, m.block_welds.seam_m, m.block_welds.colors_m],
        [m.hull_lights.lamps_every_m, m.hull_lights.lamp_m, m.hull_lights.pool_m, m.hull_lights.lit],
        [m.hull_lights.windows_m.0 / 2.0, m.hull_lights.windows_m.1 / 2.0, m.hull_lights.windows_every_m, 0.0],
        [frames.ribs_m * long, frames.beams_m * long, frames.deep_m * long, frames.main_deep_m * long].map(|v| v as f32),
        [s.parts.armor.steel_m, frames.begins_m * long, frames.sign_m * long, numbers.up_deg.to_radians()].map(|v| v as f32),
    ];
    for f in &s.parts.lamps.floods {
        if let Some(r) = f.ring(ship, s.parts) {
            told.floods[r.drum] = [
                [r.x, r.r, r.first, r.step].map(|v| v as f32),
                four(of_light(f.kelvin as f32, f.lx as f32 * floods_burn(s) / LUX_PER_UNIT), f.far_end),
                [f.half_deg.to_radians() as f32, 0.0, 0.0, 0.0],
            ];
        }
    }
    o.told = Some(told);
    petals(o, s);
}

/// How brightly the soft floodlights burn, 1 as their file says. They come up as the star goes: while it shines on the open leaves these light the
/// hull far better. With the leaves put away they burn with the rest of the glow, as many times brighter by day.
fn floods_burn(s: &Stand) -> f32 {
    let open = s.leaves.iter().map(|l| l.film as f32).sum::<f32>() / s.leaves.len().max(1) as f32;
    (1.0 - s.lit * open) * s.parts.look.glow_cd_m2(s.lit) / s.parts.look.glow_cd_m2(0.0)
}

/// So much light of this warmth, linear red, green and blue.
fn of_light(kelvin: f32, much: f32) -> Color {
    let [r, g, b] = black_body(kelvin);
    let of = much / (0.2126 * r + 0.7152 * g + 0.0722 * b);
    (r * of, g * of, b * of)
}

/// The lines across a petal of each row as the lotus stands now.
fn petals(o: &mut ShipOutside, s: &Stand) {
    let (armor, scale) = (&s.parts.armor, s.parts.armor.scale(s.ship.blocks));
    let bow = s.ship.still_rings(s.parts.ring.gap_m).first().copied().unwrap_or(0.0);
    let before = std::mem::replace(&mut o.lines, vec![PetalLine::default(); PETAL_ROWS * PETAL_LINES]);
    for row in 0..armor.rows.len().min(PETAL_ROWS) {
        for i in 0..PETAL_LINES {
            // Closer together toward the point, where it bends in most.
            let along = 0.995 * powf(i as f64 / (PETAL_LINES - 1) as f64, 0.92);
            let l = armor.line(row, along, s.shut);
            let (sin, cos) = sin_cos(l.lean);
            let now = [bow + l.x * scale, l.r * scale, sin, cos].map(|v| v as f32);
            let shape = [l.half_m * scale, l.curl_m * scale, l.over_m * scale, l.stage].map(|v| v as f32);
            let k = row * PETAL_LINES + i;
            let (then, stage) = before.get(k).map_or((now, shape[3]), |b| (b.now, b.shape[3]));
            o.lines[k] = PetalLine { now, before: then, shape, more: [stage, (along * armor.rows[row].long_m * scale) as f32, 0.0, 0.0] };
        }
    }
}

/// The faces round the ship, the posts, the petals' places and the lamps.
fn pieces(o: &mut ShipOutside, s: &Stand) {
    let (parts, ship) = (s.parts, s.ship);
    let xyz = |v: DVec3, w: f64| [v.x, v.y, v.z, w].map(|v| v as f32);
    o.pieces.clear();
    o.pieces.extend(parts.hoops(ship).iter().map(|h| {
        let long = (h.to.0 - h.from.0).hypot(h.to.1 - h.from.1);
        let a = [h.from.0, h.from.1, h.to.0, h.to.1].map(|v| v as f32);
        [a, [0.0; 4], [0.0; 4], [h.kind as u32 as f32, h.drum.map_or(0, |d| d + 1) as f32, long.round() as f32, 0.0]]
    }));
    o.hoops = o.pieces.len() as u32;
    o.pieces.extend(parts.bars(ship, s.shut).iter().map(|b| {
        let round = if b.round { 1.0 } else { 0.0 };
        [xyz(b.a, b.half.0), xyz(b.b, b.half.1), xyz(b.side, round), [b.kind as u32 as f32, 0.0, (b.b - b.a).length().round() as f32, 0.0]]
    }));
    let armor = &parts.armor;
    o.petals.clear();
    for row in 0..armor.rows.len().min(PETAL_ROWS) {
        o.petals.extend((0..armor.petals as usize).map(|petal| {
            let (sin, cos) = sin_cos(armor.theta(row, petal));
            [sin as f32, cos as f32, row as f32, (row * armor.petals as usize + petal) as f32]
        }));
    }
    o.lamps.clear();
    o.lamps.extend(parts.lamps.lamps(ship, parts, s.leaves, s.shut).iter().map(|l| {
        let look = parts.lamps.look(l.kind);
        let (c, cd) = (even(look.color), l.cd as f32 / LUX_PER_UNIT);
        let (from, to) = look.arc_deg.unwrap_or((-180.0, 180.0));
        let arc = [((from + to) / 2.0).to_radians(), ((to - from) / 2.0).to_radians(), look.by_day.unwrap_or(parts.lamps.by_day), 0.0];
        let beat = look.beat.map_or([0.0; 4], |b| [b.every_s, b.lasts_s, b.starts_s(l.hangs), b.brighter()]);
        let size = look.wide_m.map_or(LAMP_M, |w| w as f32);
        [xyz(l.at, part(l.hangs) as f64), [c.0 * cd, c.1 * cd, c.2 * cd, size], arc.map(|v| v as f32), beat.map(|v| v as f32)]
    }));
    o.changed = true;
}

/// What light the leaves send to the ship, as a share of the star's, at three places along its middle line: for red, green and blue
/// at each, how it leans (in render space) and how much there is. Each leaf is eight flat pieces that send what does not go straight on
/// evenly to all sides.
fn leaf_light(s: &Stand, stations: [f64; 3]) -> [[f32; 4]; 9] {
    const PIECES: usize = 8;
    let (flower, look, still) = (&s.parts.flower, &s.parts.look, s.to_render[0]);
    let star = still.turn.inverse() * s.star.as_dvec3();
    let ring_x = s.ship.still_rings(s.parts.ring.gap_m).last().copied().unwrap_or(0.0);
    let mut sum = [[DVec3::ZERO; 3]; 3];
    let mut all = [[0.0f64; 3]; 3];
    for crown in 0..flower.crowns.len().min(s.leaves.len()).min(look.leaves.len()) {
        let bare = look.thrown(crown, flower.cells_share(crown) as f32);
        let long_m = flower.crowns[crown].long_m;
        let rows: Vec<_> = flower.rows(crown, s.leaves[crown], PIECES).collect();
        for leaf in 0..flower.leaves as usize {
            let (sin, cos) = sin_cos(flower.theta(crown, leaf));
            let round = |x: f64, r: f64| DVec3::new(x, r * cos, r * sin);
            for w in rows.windows(2) {
                let (dx, dr) = (w[1].on.x - w[0].on.x, w[1].on.r - w[0].on.r);
                let long = dx.hypot(dr);
                if long < 1.0 {
                    continue;
                }
                let out = round(-dr / long, dx / long);
                let area = long * (w[0].half_m + w[1].half_m);
                let at = round(ring_x + (w[0].on.x + w[1].on.x) / 2.0, (w[0].on.r + w[1].on.r) / 2.0);
                let sent = out.dot(star).abs() * area / PI;
                // A painted petal throws its paint's color here, most of it back and the rest through.
                let mid = (w[0].along + w[1].along) / 2.0;
                let color = s.paint.map_or(bare, |p| ship_paint::from_afar(p, mid / long_m, flower.hinge.out_m + mid).map(|c| 0.7 * c));
                for (k, x) in stations.iter().enumerate() {
                    let to = at - DVec3::X * *x;
                    // On the hull one is nearer to some and farther from others; never nearer than it is thick.
                    let far = to.length().max(s.ship.hull_r);
                    let there = sent * out.dot(to).abs() / far / (far * far);
                    for c in 0..3 {
                        let light = there * f64::from(color[c]);
                        sum[k][c] += to / far * light;
                        all[k][c] += light;
                    }
                }
            }
        }
    }
    let mut out = [[0.0; 4]; 9];
    for k in 0..3 {
        for c in 0..3 {
            let leans = still.turn * sum[k][c];
            out[k * 3 + c] = [leans.x, leans.y, leans.z, all[k][c]].map(|v| v as f32);
        }
    }
    out
}

#[cfg(all(test, feature = "native"))]
#[path = "ship_outside_fill_tests.rs"]
mod tests;
