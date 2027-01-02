//! humanity-art: pictures worked out from recipes (docs/design/surface-marks.md; its card is
//! docs/crates/humanity-art.md). A recipe in data/art/ and nothing else goes in, and the same picture
//! comes out on every computer, so nothing has to be sent and nothing is downloaded.
//!
//! Begun 2026-12-24 with what a hand draws with chalk or a spray can (`drawing`): data/art/drawings.ron and, for the
//! words in them, data/art/letters.ron. Since 2027-01-01 also the papers on the notice boards (`boards`): data/art/papers.ron and
//! data/art/boards.ron.
//!
//! WHAT IT IS NOT: no graphics card, no window, no files. The engine reads the files, works the pictures
//! out on another core and lays them on the streets (`engine::street_art`, `renderer::surface_art`).

pub mod boards;
pub mod cloth;
pub mod drawing;

/// A picture: rows of dots from the lower left corner, `wide` to a row. A dot is a color (linear red, green and
/// blue) and how much of what lies under it that color covers on average, all 0 to 1.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub wide: usize,
    pub high: usize,
    /// How wide a dot is, metres.
    pub dot_m: f32,
    pub dots: Vec<[f32; 4]>,
}

impl Picture {
    /// With nothing on it yet.
    pub fn empty((wide_m, high_m): (f32, f32), dot_m: f32) -> Self {
        let dots = |m: f32| ((m / dot_m).round() as usize).max(1);
        let (wide, high) = (dots(wide_m), dots(high_m));
        Self { wide, high, dot_m, dots: vec![[0.0; 4]; wide * high] }
    }

    /// How wide and how high it is, metres.
    pub fn size_m(&self) -> (f32, f32) {
        (self.wide as f32 * self.dot_m, self.high as f32 * self.dot_m)
    }
}

/// A number from 0 to 1 for a whole number; `k` tells one row of them from the next.
fn dice(i: i32, k: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B) ^ 0x51ED_270B;
    h = (h ^ (h >> 16)).wrapping_mul(0x7FEB_352D);
    h = (h ^ (h >> 15)).wrapping_mul(0x846C_A68B);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

/// A soft line through such numbers, 0 to 1.
fn noise(x: f32, k: u32) -> f32 {
    let i = x.floor();
    let t = x - i;
    let (a, b) = (dice(i as i32, k), dice(i as i32 + 1, k));
    a + (b - a) * t * t * (3.0 - 2.0 * t)
}
