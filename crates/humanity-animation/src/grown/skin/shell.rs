//! The plating of a machine, painted: paint on steel with what has happened to it since, or tiles in rows. Or the crystals of
//! living stone, cloudy inside, with the fine lines across them that they grew in. One picture for the whole of it; each of its blocks
//! lies somewhere else on it (`grown::made`).

use glam::{Vec2, Vec3};

use super::look::Shell;
use super::noise::{noise, ridges, rough, smooth};
use super::paint::{Canvas, Painted};

/// How many body sizes the picture is wide and high, over what of it one block can reach.
pub const SHEET: f32 = 1.2;

/// The picture of its plating, `px` wide and high.
pub(crate) fn picture(s: &Shell, px: u32, seed: u64) -> Painted {
    let mut canvas = Canvas::new(px);
    let off = Vec3::new((seed % 97) as f32, (seed / 97 % 89) as f32, 0.5) * 1.37;
    // Two body sizes across; paint is a thousandth of one thick, a gap between two tiles ten times as deep.
    let (over, thick) = (2.0, 0.0012);
    let steep = px as f32 / over * thick;
    for i in 0..(px * px) as usize {
        let p = Vec2::new((i as u32 % px) as f32 + 0.5, (i as u32 / px) as f32 + 0.5) / px as f32 * over;
        let at = p.extend(0.0) + off;
        let grime = s.grime * smooth(-0.15, 0.55, rough(at / 0.32, 4));
        // Long and thin, most of them one way.
        let line = |p: Vec3| smooth(0.955, 0.99, ridges(p, 1));
        let scratch = s.scratches * line(Vec3::new(at.x / 0.03, at.y / 0.4, 1.7)).max(0.7 * line(Vec3::new((at.x + at.y) / 0.05, (at.x - at.y) / 0.5, 9.1))) * smooth(-0.1, 0.4, noise(at / 0.2));
        // Where it was knocked: a few places, and at their edges the finest crumbs.
        let knocked = noise(at / 0.11) * 0.62 + rough(at / 0.035, 3) * 0.38;
        let least = 0.62 - s.chips * 1.1;
        let chip = smooth(least, least + 0.05, knocked);
        // Up the picture is along a crystal: it grew in steps, each a line across it, here and there none for a while.
        let steps = s.lines * (0.6 * noise(Vec3::new(at.x / 0.9, at.y / 0.012, 5.1)) + 0.4 * noise(Vec3::new(at.x / 0.6, at.y / 0.004, 8.3))) * smooth(-0.5, 0.3, noise(at / 0.35 + Vec3::splat(11.0)));
        let veil = s.veils * smooth(-0.2, 0.5, rough(at / 0.16 + Vec3::splat(23.0), 4));
        let (mut high, mut gap, mut own) = (-chip + 1.6 * steps, 0.0_f32, 0.3 * veil + 0.12 * steps - 0.12 * s.veils);
        if s.tiles > 0.0 {
            let row = (p.y / s.tiles).floor();
            let q = Vec2::new(p.x / s.tiles + 0.5 * (row as i32 & 1) as f32, p.y / s.tiles);
            let (cell, f) = (q.floor(), q.fract());
            gap = 1.0 - smooth(0.0, 0.05, f.min(1.0 - f).min_element());
            own += noise(cell.extend(3.3) * 1.7 + 0.37) * 0.16;
            high -= 9.0 * gap;
        }
        let bare = chip * (1.0 - gap);
        let light = (1.0 + own + 0.05 * noise(at / 0.6)) * (1.0 - 0.45 * grime) * (1.0 - 0.75 * gap) + 0.35 * scratch;
        // Under the paint it is dark steel, whatever the paint was.
        let light = light + (0.34 - light) * bare;
        let clean = (s.rough + (0.85 - s.rough) * grime - 0.12 * scratch + 0.08 * steps.abs()).max(0.03);
        canvas.put(i, 0, high, steep, Vec3::splat(light.max(0.02)), 1.0 - 0.6 * gap, clean + (0.42 - clean) * bare);
        canvas.metal(i, (0.85 * bare).max(s.metal * (1.0 - 0.7 * grime)));
    }
    canvas.done(true)
}
