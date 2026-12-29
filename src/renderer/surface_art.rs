//! PICTURES THAT LIE ON A SURFACE, the graphics half (2026-12-24, docs/design/surface-marks.md): what
//! crates/humanity-art draws, laid out as the shader reads it (assets/shaders/pbr/87-art.wgsl). They lie at the end of
//! the marks' own buffer (surface_marks.rs), so they take no texture place; the marks before them are made again every
//! frame, these only when they were drawn again.
//!
//! BUDGET (stated before it was built): 4 MB of video memory and 0.05 ms with 30 drawings in reach; nothing where none is.

use humanity_art::Picture;

use super::surface_marks::ART_BYTES;

/// The most pictures there can be: a row of the buffer each, before the dots.
pub const PICTURES: usize = 64;
/// How many times each lies there again at half the size (the shader's ART_HALVED).
const HALVED: usize = 5;

/// A dot as the shader's `art_dot` reads it: the square roots of the color, so that dark ones keep their steps.
fn dot(d: [f32; 4]) -> u32 {
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u32;
    byte(d[0].sqrt()) | byte(d[1].sqrt()) << 8 | byte(d[2].sqrt()) << 16 | byte(d[3]) << 24
}

/// The same picture at half the size: each dot the four it stands for, what lies past the edge being empty.
fn halved(p: &Picture) -> Picture {
    let mut out = Picture { wide: p.wide.div_ceil(2), high: p.high.div_ceil(2), dot_m: p.dot_m * 2.0, dots: Vec::new() };
    for y in 0..out.high {
        for x in 0..out.wide {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(a, b)| (2 * x + a, 2 * y + b)).map(|(x, y)| if x < p.wide && y < p.high { p.dots[y * p.wide + x] } else { [0.0; 4] });
            let all: f32 = four.iter().map(|d| d[3]).sum();
            let color = |c: usize| four.iter().map(|d| d[c] * d[3]).sum::<f32>() / all.max(1.0e-6);
            out.dots.push([color(0), color(1), color(2), all / 4.0]);
        }
    }
    out
}

/// The rows of the buffer after the marks', for these pictures, or why they do not fit.
pub fn pack(pictures: &[Picture]) -> Result<Vec<[u32; 4]>, String> {
    if pictures.len() > PICTURES {
        return Err(format!("{} pictures: there may be {PICTURES}", pictures.len()));
    }
    let mut heads = vec![[0u32; 4]; PICTURES];
    let mut dots: Vec<u32> = Vec::new();
    for (head, p) in heads.iter_mut().zip(pictures) {
        *head = [(PICTURES * 4 + dots.len()) as u32, p.wide as u32, p.high as u32, p.dot_m.to_bits()];
        let mut at = p.clone();
        for k in 0..=HALVED {
            if k > 0 {
                at = halved(&at);
            }
            dots.extend(at.dots.iter().map(|d| dot(*d)));
        }
    }
    let rows: Vec<[u32; 4]> = heads.into_iter().chain(dots.chunks(4).map(|c| std::array::from_fn(|i| c.get(i).copied().unwrap_or(0)))).collect();
    match rows.len() as u64 * 16 {
        all if all > ART_BYTES => Err(format!("the pictures take {all} bytes of {ART_BYTES}: draw fewer, smaller or coarser ones")),
        _ => Ok(rows),
    }
}

#[cfg(test)]
#[path = "surface_art_tests.rs"]
mod tests;
