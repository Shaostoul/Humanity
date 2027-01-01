//! THE SHIP'S PAINT, the engine's half (docs/design/ship-looks.md): a file of data/ship/paint/ as the numbers the painter on the card reads
//! (renderer/ship_paint.rs, assets/shaders/ship_paint.wgsl).

use humanity_ship::leaves_and_armor::{light_of, Layer, LayerKind, Over, ShipPaint, Way};

use crate::renderer::ship_paint::{self, Paint, LAYERS};

/// In Simplified only what is as large as this is painted, and in Detailed; metres. In Full all of it is.
const LEAST_M: [f32; 3] = [20.0, 0.1, 0.0];

fn light(color: &str) -> [f32; 3] {
    light_of(color).expect("checked as it was read (leaves_and_armor/paint.rs)")
}

fn four(c: [f32; 3], w: f32) -> [f32; 4] {
    [c[0], c[1], c[2], w]
}

/// The numbers of one layer.
fn layer(l: &Layer) -> ship_paint::Layer {
    let colors: Vec<[f32; 3]> = l.colors.iter().map(|c| light(c)).collect();
    let count = colors.len() as f32;
    // From afar it is the mean of its colors, as much of it as is there.
    let mean = [0, 1, 2].map(|i| colors.iter().map(|c| c[i]).sum::<f32>() / count.max(1.0));
    let (high, deep) = match l.kind {
        LayerKind::Points => (l.high.unwrap_or(0.0), l.radius.unwrap_or(0.12)),
        _ => (l.high.unwrap_or(0.0), l.deep.unwrap_or(0.16)),
    };
    let way = match l.way {
        None | Some(Way::Along) => 0.0,
        Some(Way::Across) => 1.0,
        Some(Way::Out) => 2.0,
        Some(Way::Round) => 3.0,
    };
    let follows = if l.kind == LayerKind::Wash { way } else { f32::from(u8::from(l.over == Over::Flower)) };
    let kind = match l.kind {
        LayerKind::Wash => 0.0,
        LayerKind::Cells => 1.0,
        LayerKind::LightNet => 2.0,
        LayerKind::Points => 3.0,
    };
    let mut out = ship_paint::Layer {
        what: [kind, l.size_m, l.amount, l.share],
        finish: [l.finish.rough.unwrap_or(-1.0), l.finish.metal.unwrap_or(-1.0), l.finish.pearl.unwrap_or(-1.0), l.finish.glow],
        own: [l.bent.unwrap_or(0.0), l.loose.unwrap_or(0.9), high, deep],
        more: [l.differs.unwrap_or(0.0), l.shifts.unwrap_or(0.0), l.speed.unwrap_or(1.0), f32::from(l.seed)],
        line: l.line.as_ref().map_or([0.0; 4], |b| four(light(&b.color), 0.5 * b.wide_m)),
        ray: l.rays.as_ref().map_or([0.0; 4], |r| four(light(&r.color), r.count as f32)),
        mouth: four(l.rays.as_ref().map_or([0.0; 3], |r| light(&r.middle)), follows),
        afar: four(mean, if colors.is_empty() { 0.0 } else { l.amount * l.share }),
        ..Default::default()
    };
    for (to, c) in out.colors.iter_mut().zip(&colors) {
        *to = four(*c, 0.0);
    }
    out.colors[0][3] = count;
    out
}

/// The whole paint for the card. `detail`: how finely the ship's outside is drawn (big_leaves.rs `outside_level`).
pub(crate) fn told(paint: &ShipPaint, detail: u8, clock_s: f64) -> Paint {
    let g = &paint.ground;
    let least = LEAST_M[usize::from(detail).min(LEAST_M.len() - 1)];
    let mut out = Paint { ground: four(light(&g.color), g.rough), ..Default::default() };
    let drawn = paint.layers.iter().filter(|l| l.size_m >= least).take(LAYERS);
    let mut count = 0;
    for (to, l) in out.layers.iter_mut().zip(drawn) {
        *to = layer(l);
        count += 1;
    }
    // An f32 of seconds since 1970 stands still: every 4 hours the clock begins again.
    out.all = [g.clear, g.pearl, count as f32, clock_s.rem_euclid(14_400.0) as f32];
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn the_lagoon_reaches_the_card_whole_and_a_simpler_setting_gets_its_large_layers() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let lagoon = ShipPaint::named(&data, "lagoon").expect("it ships");
        let full = told(&lagoon, 2, 86_400.0 * 365.0 + 5.0);
        assert_eq!((full.all[2] as usize, full.all[3]), (lagoon.layers.len(), 5.0));
        assert_eq!(full.layers[0].colors[0][3] as usize, lagoon.layers[0].colors.len());
        let simple = told(&lagoon, 0, 0.0);
        assert!(simple.all[2] >= 3.0 && simple.all[2] < full.all[2]);
        assert!(simple.layers[..simple.all[2] as usize].iter().all(|l| l.what[1] >= 20.0));
        assert_eq!(humanity_ship::leaves_and_armor::MOST_LAYERS, LAYERS);
    }
}
