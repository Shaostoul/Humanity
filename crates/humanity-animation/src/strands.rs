//! SINGLE HAIRS UP CLOSE (2026-12-25, docs/design/bodies-from-bones.md, "Single hairs up close"; the operator: "Hair is
//! also a big one."). A head of hair is some 700 strips with a picture of hairs on
//! them, which is right from across a room and paper from half a metre. For whoever stands close the graphics card
//! draws every strip as single hairs instead, each a thin ribbon that turns to the eye
//! (assets/shaders/strands_vs.wgsl, src/renderer/strands.rs). The hairs follow the strips as they are skinned, so
//! whatever moves the hair moves them.
//!
//! Here: a head's strips cut into runs, the pieces the graphics card draws a hair by. How much of the hair is single
//! hairs at a distance, and how many, is `humanity_core::hair_recipe::Single`'s.

use crate::hair::Hair;

/// How many pieces of a strip one run covers (strands_vs.wgsl `STRAND_PIECES`).
pub const RUN_PIECES: u32 = 4;
/// The most runs a head of hair may have: room for the most pieces there can be (`hair::MOST`) and each strip's last,
/// shorter run. And a person: their lashes (`lashes`) too, one run a strip.
pub const MOST_HAIR_RUNS: usize = 4096;
pub const MOST_RUNS: usize = MOST_HAIR_RUNS + humanity_core::hair_recipe::Lashes::MOST_STRIPS as usize;
const COILS: u32 = 1 << 8;
const BLUNT: u32 = 1 << 9;

/// A person's hair, or their lashes, as the graphics card draws them hair by hair.
#[derive(Debug, Clone, PartialEq)]
pub struct Strands {
    pub lashes: bool,
    /// The primitive of their mesh that holds the strips, and is what one sees from further off: it goes as the hairs come.
    pub primitive: usize,
    /// The runs, their first points counted within that primitive.
    pub runs: Vec<Run>,
    /// How wide a strip is, metres, on the average.
    pub wide_m: f32,
}

/// A run, as strands_vs.wgsl reads it (`StrandRun`): the strip's first point; the piece it begins at, and the
/// strip's pieces (<< 16); the strip's number, which every chance is drawn from; and how full of hairs it is (0 to 255),
/// whether it is of coils and whether it ends blunt.
pub type Run = [u32; 4];

/// The runs of a head's hair but for its coat. `full` says how full of hairs each column of the picture is; the hair's
/// points stand in `primitive` from its point `from` on.
pub fn strands(hair: &Hair, full: &[f32], primitive: usize, from: usize) -> Strands {
    let mut runs = Vec::new();
    let (mut wide, mut n) = (0.0, 0usize);
    for (seed, s) in hair.strips.iter().filter(|s| !s.coat && s.pieces > 0).enumerate() {
        let kind = (full.get(s.column as usize).copied().unwrap_or(1.0).clamp(0.0, 1.0) * 255.0).round() as u32 | if s.coils { COILS } else { 0 } | if s.blunt { BLUNT } else { 0 };
        runs.extend((0..s.pieces).step_by(RUN_PIECES as usize).map(|piece| [from as u32 + s.first, piece | s.pieces << 16, seed as u32, kind]));
        let ring = (s.first + 2 * (s.pieces / 2)) as usize;
        wide += hair.points[ring].at.distance(hair.points[ring + 1].at);
        n += 1;
    }
    runs.truncate(MOST_HAIR_RUNS);
    Strands { lashes: false, primitive, runs, wide_m: wide / n.max(1) as f32 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hair::{HairPoint, HairStrip};
    use glam::Vec3;

    /// EVERY PIECE OF EVERY STRIP IS IN ONE RUN, and the coat in none: a piece left out is a gap in every hair, one
    /// drawn twice costs its hairs twice.
    #[test]
    fn runs_cover_every_strip_once() {
        let strip = |first, pieces, coat| HairStrip { first, pieces, column: 1, coat, coils: pieces > 9, blunt: false };
        let hair = Hair {
            points: (0..80).map(|i| HairPoint { at: Vec3::new((i % 2) as f32 * 0.02, 0.0, i as f32 * 0.01), out: Vec3::Y, uv: [0.0; 2] }).collect(),
            triangles: Vec::new(),
            strips: vec![strip(0, 4, false), strip(10, 5, false), strip(22, 11, false), strip(46, 3, true)],
        };
        assert_eq!(strands(&hair, &[1.0, 0.5], 7, 100).runs[1][0], 110, "behind what stands before it");
        let s = strands(&hair, &[1.0, 0.5], 7, 0);
        let mut seen: Vec<(u32, u32)> = s.runs.iter().flat_map(|&[first, at, _, _]| ((at & 0xffff)..(at >> 16).min((at & 0xffff) + RUN_PIECES)).map(move |p| (first, p))).collect();
        seen.sort_unstable();
        let want: Vec<(u32, u32)> = [(0, 4), (10, 5), (22, 11)].iter().flat_map(|&(first, n)| (0..n).map(move |p| (first, p))).collect();
        assert_eq!(seen, want);
        assert!(s.runs.iter().all(|r| r[3] & 255 == 128 && (r[3] & COILS != 0) == (r[0] == 22)));
        // (The two points of a ring lie 2 cm apart across and 1 cm along.)
        assert!((s.wide_m - 0.0005_f32.sqrt()).abs() < 1.0e-6, "{}", s.wide_m);
    }
}
