//! THE SHIP'S PAINT, the engine's half (docs/design/ship-looks.md): a file of data/patterns/ as the numbers the painter on the card reads
//! (renderer/ship_paint.rs, assets/shaders/ship_paint.wgsl).

use humanity_core::patterns::{light_of, Layer, LayerKind, Over, Pattern, Way};

use crate::renderer::ship_paint::{self, Paint, LAYERS};

/// In Simplified only what is as large as this is painted, and in Detailed; metres. In Full all of it is.
const LEAST_M: [f32; 3] = [20.0, 0.1, 0.0];

fn light(color: &str) -> [f32; 3] {
    light_of(color).expect("checked as it was read (leaves_and_armor/paint.rs)")
}

fn four(c: [f32; 3], w: f32) -> [f32; 4] {
    [c[0], c[1], c[2], w]
}

/// What share of their ground round pieces cover, and how light they are on the whole, with the cracks beside them.
const ROUND: (f32, f32) = (0.8, 0.85);

/// The number by which the painter knows a kind of layer; nothing for one it has no way to paint, which is then left out.
/// LOCKSTEP: ship_paint.wgsl `paint_at`.
fn known(kind: LayerKind) -> Option<f32> {
    Some(match kind {
        LayerKind::Wash => 0.0,
        LayerKind::Cells => 1.0,
        LayerKind::LightNet => 2.0,
        LayerKind::Points => 3.0,
        // So far only cloth is made of these (crates/humanity-art/src/cloth.rs).
        LayerKind::Bands | LayerKind::Scales | LayerKind::Leaves | LayerKind::Stars | LayerKind::Brush | LayerKind::Mark => return None,
    })
}

/// The numbers of one layer, whose kind the painter knows by `kind`.
fn layer(l: &Layer, kind: f32) -> ship_paint::Layer {
    let colors: Vec<[f32; 3]> = l.colors.iter().map(|c| light(c)).collect();
    let count = colors.len() as f32;
    // From afar it is the mean of its colors, as much of it as is there.
    let mean = [0, 1, 2].map(|i| colors.iter().map(|c| c[i]).sum::<f32>() / count.max(1.0));
    let (high, deep) = match l.kind {
        LayerKind::Points => (l.high.unwrap_or(0.0), l.radius.unwrap_or(0.12)),
        LayerKind::Cells => (l.high.unwrap_or(0.0), l.round.unwrap_or(0.0)),
        _ => (l.high.unwrap_or(0.0), l.deep.unwrap_or(0.16)),
    };
    let (covers, light_on_it) = if l.round.unwrap_or(0.0) > 0.0 { ROUND } else { (1.0, 1.0) };
    let way = match l.way {
        None | Some(Way::Along) => 0.0,
        Some(Way::Across) => 1.0,
        Some(Way::Out) => 2.0,
        Some(Way::Round) => 3.0,
    };
    let follows = if l.kind == LayerKind::Wash { way } else { f32::from(u8::from(l.over == Over::Flower)) };
    let mut out = ship_paint::Layer {
        what: [kind, l.size_m, l.amount, l.share],
        finish: [l.finish.rough.unwrap_or(-1.0), l.finish.metal.unwrap_or(-1.0), l.finish.pearl.unwrap_or(-1.0), l.finish.glow],
        own: [l.bent.unwrap_or(0.0), l.loose.unwrap_or(0.9), high, deep],
        more: [l.differs.unwrap_or(0.0), l.shifts.unwrap_or(0.0), l.speed.unwrap_or(1.0), f32::from(l.seed)],
        line: l.line.as_ref().map_or([0.0; 4], |b| four(light(&b.color), 0.5 * b.wide_m)),
        ray: l.rays.as_ref().map_or([0.0; 4], |r| four(light(&r.color), r.count as f32)),
        mouth: four(l.rays.as_ref().map_or([0.0; 3], |r| light(&r.middle)), follows),
        afar: four(mean.map(|c| c * light_on_it), if colors.is_empty() { 0.0 } else { l.amount * l.share * covers }),
        ..Default::default()
    };
    for (to, c) in out.colors.iter_mut().zip(&colors) {
        *to = four(*c, 0.0);
    }
    out.colors[0][3] = count;
    (out.colors[3][3], out.colors[4][3]) = (f32::from(l.makes.unwrap_or(0)), f32::from(l.only_on.unwrap_or(0)));
    out.colors[5][3] = l.crack.unwrap_or(0.34);
    if let Some((whole, gone)) = l.reach_m {
        (out.colors[1][3], out.colors[2][3]) = (whole, gone);
    }
    out
}

/// The whole paint for the card. `detail`: how finely the ship's outside is drawn (big_leaves.rs `outside_level`).
pub(crate) fn told(paint: &Pattern, detail: u8, clock_s: f64) -> Paint {
    let g = &paint.ground;
    let least = LEAST_M[usize::from(detail).min(LEAST_M.len() - 1)];
    let mut out = Paint { ground: four(light(&g.color), g.rough), ..Default::default() };
    let drawn = paint.layers.iter().filter(|l| l.size_m >= least).filter_map(|l| Some((l, known(l.kind)?))).take(LAYERS);
    let mut count = 0;
    for (to, (l, kind)) in out.layers.iter_mut().zip(drawn) {
        *to = layer(l, kind);
        count += 1;
    }
    // An f32 of seconds since 1970 stands still: every 4 hours the clock begins again.
    out.all = [g.clear, g.pearl, count as f32, clock_s.rem_euclid(14_400.0) as f32];
    out
}

/// How much of a layer there is so far out. LOCKSTEP: ship_paint.wgsl `paint_reaches`.
fn reaches(l: &ship_paint::Layer, out_m: f32) -> f32 {
    let (whole, gone) = (l.colors[1][3], l.colors[2][3]);
    if whole == gone {
        return 1.0;
    }
    let t = ((out_m - whole) / (gone - whole)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Its color from very far, `along` a sheet from 0 to 1 and `out_m` metres from the ship's middle line on the flower pressed flat: what a
/// petal throws on the hull. The painter's own sum without its small pieces.
pub(crate) fn from_afar(p: &Paint, along: f64, out_m: f64) -> [f32; 3] {
    let mut c = [p.ground[0], p.ground[1], p.ground[2]];
    let mut grounds = [0.0f32; 4];
    for l in &p.layers[..p.all[2] as usize] {
        let (color, laid) = if l.what[0] == 0.0 {
            // LOCKSTEP: ship_paint.wgsl `paint_wash`, `paint_ramp`.
            let t = match l.mouth[3] as u8 {
                0 => along as f32,
                2 => ((out_m - 2400.0) / 12_500.0) as f32,
                _ => 0.5,
            };
            let q = t.clamp(0.0, 1.0) * (l.colors[0][3] - 1.0);
            let first = (q as usize).min(l.colors[0][3] as usize - 2);
            let share = q - first as f32;
            ([0, 1, 2].map(|i| l.colors[first][i] * (1.0 - share) + l.colors[first + 1][i] * share), l.what[2])
        } else {
            ([l.afar[0], l.afar[1], l.afar[2]], if l.what[0] == 1.0 { l.afar[3] } else { 0.0 })
        };
        let (makes, on) = (l.colors[3][3] as usize, l.colors[4][3]);
        let there = match on.abs() as usize {
            0 => 1.0,
            g if on > 0.0 => grounds[g - 1],
            g => 1.0 - grounds[g - 1],
        };
        let laid = laid * reaches(l, out_m as f32) * there;
        if makes > 0 {
            grounds[makes - 1] = grounds[makes - 1].max(l.what[3] * ROUND.0 * reaches(l, out_m as f32) * there);
        }
        c = [0, 1, 2].map(|i| c[i] * (1.0 - laid) + color[i] * laid);
    }
    c
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::path::Path;

    use humanity_core::patterns::Suits;

    #[test]
    fn the_painter_knows_every_kind_of_layer_a_pattern_for_the_ship_has() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        for name in Pattern::all(&data) {
            let pattern = Pattern::named(&data, &name).unwrap_or_else(|e| panic!("{e}"));
            for l in pattern.layers.iter().filter(|_| pattern.is_for(Suits::Ship)) {
                assert!(known(l.kind).is_some(), "data/patterns/{name}.ron suits the ship, whose painter has no {:?}", l.kind);
            }
        }
    }

    #[test]
    fn the_lagoon_reaches_the_card_whole_and_a_simpler_setting_gets_its_large_layers() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let lagoon = Pattern::named(&data, "lagoon").expect("it ships");
        let full = told(&lagoon, 2, 86_400.0 * 365.0 + 5.0);
        assert_eq!((full.all[2] as usize, full.all[3]), (lagoon.layers.len(), 5.0));
        assert_eq!(full.layers[0].colors[0][3] as usize, lagoon.layers[0].colors.len());
        let simple = told(&lagoon, 0, 0.0);
        assert!(simple.all[2] >= 3.0 && simple.all[2] < full.all[2]);
        assert!(simple.layers[..simple.all[2] as usize].iter().all(|l| l.what[1] >= 20.0));
        assert_eq!(humanity_core::patterns::MOST_LAYERS, LAYERS);
        // White sand at the feet, the open sea at the tips.
        let (foot, tip) = (from_afar(&full, 0.0, 2_400.0), from_afar(&full, 1.0, 15_000.0));
        // The reef needs light: none of it where the water is deep, and all of it in the shallows.
        let reef = full.layers.iter().find(|l| l.what[0] == 1.0 && l.what[1] == 19.0).expect("the heads of coral");
        assert_eq!((reaches(reef, 3_000.0), reaches(reef, 15_000.0), reaches(&full.layers[0], 15_000.0)), (1.0, 0.0, 1.0));
        // Coral stands in its beds only: without a bed there is none, and its color is not in what a petal throws on the hull.
        let (beds, mut none) = (from_afar(&full, 0.2, 4_000.0), full);
        for l in none.layers.iter_mut().filter(|l| l.colors[3][3] == 1.0) {
            (l.what[3], l.afar[3]) = (0.0, 0.0);
        }
        let sand = from_afar(&none, 0.2, 4_000.0);
        assert!(beds[1] < 0.9 * sand[1], "{beds:?} {sand:?}");
        assert!(foot[0] > 0.4 && foot[0] > foot[2] && tip[0] < 0.05 && tip[2] > tip[0], "{foot:?} {tip:?}");
    }
}
