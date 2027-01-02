//! SINGLE HAIRS UP CLOSE (2026-12-25, docs/design/bodies-from-bones.md, "Single hairs up close"; the operator: "Hair is
//! also a big one."). A head of hair is some 700 strips with a picture of hairs on
//! them, which is right from across a room and paper from half a metre. For whoever stands close the graphics card
//! draws every strip as single hairs instead, each a thin ribbon that turns to the eye
//! (assets/shaders/strands_vs.wgsl, src/renderer/strands.rs). The hairs follow the strips as they are skinned, so
//! whatever moves the hair moves them.
//!
//! Here: a head's strips cut into runs, the pieces the graphics card draws a hair by. How much of the hair is single
//! hairs at a distance, and how many, is `humanity_core::hair_recipe::Single`'s.

use humanity_core::hair_recipe::Single;

use crate::hair::Hair;

/// How many pieces of a strip one run covers (strands_vs.wgsl `STRAND_PIECES`), but for tight coils.
pub const RUN_PIECES: u32 = 4;
/// Where a run begins and how long it is are in parts of a piece this small (strands_vs.wgsl `STRAND_PART`).
pub const PART: u32 = 128;
/// How many straight bits a run is, and how many a tight coil's turn has at the least.
const RUN_BITS: f32 = 8.0;
const TURN_BITS: f32 = 6.0;
/// The most runs a head of hair may have: room for the most pieces there can be (`hair::MOST`) and each strip's last,
/// shorter run. And a person: their lashes (`lashes`) and brows (`brows`) too, one run a strip.
pub const MOST_HAIR_RUNS: usize = 6144;
pub const MOST_RUNS: usize = MOST_HAIR_RUNS + (humanity_core::hair_recipe::Lashes::MOST_STRIPS + humanity_core::hair_recipe::Brows::MOST_STRIPS) as usize;
const BLUNT: u32 = 1 << 8;
const SPRINGS_AT: u32 = 12;

/// Which of a person's hairs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Which {
    Head,
    Lashes,
    Brows,
}

/// A person's hair, their lashes or their brows, as the graphics card draws them hair by hair.
#[derive(Debug, Clone, PartialEq)]
pub struct Strands {
    pub which: Which,
    /// The primitive of their mesh that holds the strips, and is what one sees from further off: it goes as the hairs come.
    pub primitive: usize,
    /// It has tight coils: the hairs come over its strips, which stay and fill what lies further in.
    pub springs: bool,
    /// The runs, their first points counted within that primitive.
    pub runs: Vec<Run>,
    /// How wide a strip is, metres, on the average.
    pub wide_m: f32,
}

/// A run, as strands_vs.wgsl reads it: the strip's first point; where it begins, in `PART`s of a piece, and the strip's
/// pieces (<< 16); the strip's number, which every chance is drawn from; and how full of hairs it is (0 to 255), whether it
/// ends blunt (256), how many tight coils lie side by side in it (<< 12) and how long the run is, in `PART`s (<< 16).
pub type Run = [u32; 4];

/// The runs of a head's hair but for its coat; the hair's points stand in `primitive` from its point `from` on. Hair of
/// tight coils has them over the ends of its strips alone, and as many as its turns ask for.
pub fn strands(hair: &Hair, look: &Single, primitive: usize, from: usize) -> Strands {
    let mut runs = Vec::new();
    let springs = hair.strips.iter().any(|s| !s.coat && s.springs > 0);
    // A head's hairs are counted for its middle strip (`Strand::hairs`): a narrower one gets fewer, as many for its width.
    // (With as many as the others, up to 64 hairs lay in the 2 mm of a stub: solid dabs at the nape, seen 2026-12-26.)
    let width = |s: &crate::hair::HairStrip| {
        let ring = (s.first + 2 * (s.pieces / 2)) as usize;
        hair.points[ring].at.distance(hair.points[ring + 1].at)
    };
    let (wide, n) = hair.strips.iter().filter(|s| !s.coat && s.pieces > 0).fold((0.0, 0usize), |(w, n), s| (w + width(s), n + 1));
    let wide_m = wide / n.max(1) as f32;
    for (seed, s) in hair.strips.iter().filter(|s| !s.coat && s.pieces > 0).enumerate() {
        let full = look.full.get(s.column as usize).copied().unwrap_or(1.0).clamp(0.0, 1.0) * s.full;
        let full = if s.springs == 0 { full * (width(s) / wide_m.max(1.0e-6)).min(1.0) } else { full };
        let kind = (full * 255.0).round() as u32 | if s.blunt { BLUNT } else { 0 } | s.springs.min(15) << SPRINGS_AT;
        let mut run = |a: u32, b: u32| {
            if b > a {
                runs.push([from as u32 + s.first, a | s.pieces << 16, seed as u32, kind | (b - a) << 16]);
            }
        };
        if s.springs == 0 {
            (0..s.pieces).step_by(RUN_PIECES as usize).for_each(|piece| run(piece * PART, (piece + RUN_PIECES) * PART));
        } else {
            // From here on the picture's height, to its end, in even parts.
            let down = |piece: u32| hair.points[(s.first + piece * 2) as usize].uv[1];
            let starts = (1.0 - look.springs.tip_mm / look.springs.tall_mm).max(down(0));
            let many = ((1.0 - starts) * look.springs.turns * TURN_BITS / RUN_BITS).ceil().max(1.0) as u32;
            let at = |v: f32| {
                let piece = (0..s.pieces - 1).find(|&k| down(k + 1) >= v).unwrap_or(s.pieces - 1);
                let share = (v - down(piece)) / (down(piece + 1) - down(piece)).max(1.0e-6);
                ((piece as f32 + share.clamp(0.0, 1.0)) * PART as f32).round() as u32
            };
            let ends: Vec<u32> = (0..=many).map(|k| at(starts + (1.0 - starts) * k as f32 / many as f32)).collect();
            ends.windows(2).for_each(|w| run(w[0], w[1]));
        }
    }
    runs.truncate(MOST_HAIR_RUNS);
    Strands { which: Which::Head, primitive, springs, runs, wide_m }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hair::{HairPoint, HairStrip};
    use glam::Vec3;

    fn look() -> Single {
        humanity_core::hair_recipe::HairRecipe::parse(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"))).unwrap().single
    }

    /// EVERY PIECE OF EVERY STRIP IS IN ONE RUN, and the coat in none: a piece left out is a gap in every hair, one
    /// drawn twice costs its hairs twice.
    #[test]
    fn runs_cover_every_strip_once() {
        let strip = |first, pieces, coat| HairStrip { full: 1.0, first, pieces, column: 5, coat, springs: 0, blunt: false, stands: 0.0 };
        let hair = Hair {
            points: (0..80).map(|i| HairPoint { at: Vec3::new((i % 2) as f32 * 0.02, 0.0, i as f32 * 0.01), out: Vec3::Y, uv: [0.0; 2] }).collect(),
            triangles: Vec::new(),
            strips: vec![strip(0, 4, false), strip(10, 5, false), strip(22, 11, false), strip(46, 3, true)],
            lines: Vec::new(),
        };
        let look = look();
        assert_eq!(look.full[5], 0.5, "the loose waves are half full");
        assert_eq!(strands(&hair, &look, 7, 100).runs[1][0], 110, "behind what stands before it");
        let s = strands(&hair, &look, 7, 0);
        let mut seen: Vec<(u32, u32)> = s.runs.iter().flat_map(|&[first, at, _, w]| ((at & 0xffff) / PART..(at >> 16).min(((at & 0xffff) + (w >> 16)) / PART)).map(move |p| (first, p))).collect();
        seen.sort_unstable();
        let want: Vec<(u32, u32)> = [(0, 4), (10, 5), (22, 11)].iter().flat_map(|&(first, n)| (0..n).map(move |p| (first, p))).collect();
        assert_eq!(seen, want);
        // (All as wide as the middle one, so as full as their column: a half of 255 lies between two whole numbers.)
        assert!(!s.springs && s.runs.iter().all(|r| matches!(r[3] & 0xffff, 127 | 128) && r[3] >> 16 == RUN_PIECES * PART));
        // (The two points of a ring lie 2 cm apart across and 1 cm along.)
        assert!((s.wide_m - 0.0005_f32.sqrt()).abs() < 1.0e-6, "{}", s.wide_m);
    }

    /// TIGHT COILS HAVE RUNS OVER THE LAST CENTIMETRES OF A STRIP, one after another without a gap, each turn of a spring in
    /// at least six straight bits: fewer, and it is a zigzag. A strip shorter than that has them all along it.
    #[test]
    fn tight_coils_have_runs_over_their_ends() {
        let look = look();
        let (tip, tall) = (look.springs.tip_mm, look.springs.tall_mm);
        // Two strips of the picture's own length and of 2 cm, their pieces uneven.
        for (long, pieces) in [(tall, 9u32), (20.0, 2)] {
            let down = |k: u32| 1.0 - long / tall * (1.0 - (k as f32 / pieces as f32).powf(1.3));
            let hair = Hair {
                points: (0..2 * (pieces + 1)).map(|i| HairPoint { at: Vec3::new((i % 2) as f32 * 0.026, 0.0, down(i / 2) * tall * 0.001), out: Vec3::Y, uv: [0.0, down(i / 2)] }).collect(),
                triangles: Vec::new(),
                strips: vec![HairStrip { full: 1.0, first: 0, pieces, column: look.springs.from, coat: false, springs: 5, blunt: true, stands: 1.0 }],
                lines: Vec::new(),
            };
            let s = strands(&hair, &look, 0, 0);
            assert!(s.springs && s.runs.iter().all(|r| r[3] >> SPRINGS_AT & 15 == 5 && r[3] & BLUNT != 0));
            let spans: Vec<(u32, u32)> = s.runs.iter().map(|r| (r[1] & 0xffff, (r[1] & 0xffff) + (r[3] >> 16))).collect();
            assert!(spans.windows(2).all(|w| w[0].1 == w[1].0), "{spans:?}");
            assert_eq!(spans[spans.len() - 1].1, pieces * PART, "to the strip's end");
            let mm = |at: u32| {
                let (k, share) = ((at / PART).min(pieces - 1), at as f32 / PART as f32);
                (down(k) + (down(k + 1) - down(k)) * (share - k as f32)) * tall
            };
            assert!((tall - mm(spans[0].0) - tip.min(long)).abs() < 0.3, "they begin {} mm from the end", tall - mm(spans[0].0));
            let turn = tall / look.springs.turns;
            for &(a, b) in &spans {
                let bits = RUN_BITS * turn / (mm(b) - mm(a));
                assert!((TURN_BITS * 0.97..TURN_BITS * 3.0).contains(&bits), "{bits} bits a turn in {spans:?}");
            }
        }
    }
}
