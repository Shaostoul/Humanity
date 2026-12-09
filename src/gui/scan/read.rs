//! Reading a QR code out of a camera frame (2026-12-08; the scanner, gui/scan/mod.rs).
//!
//! A frame is brightness only, one byte a pixel, row by row: the Y plane Android's camera hands
//! `Camera.java`, which is all a QR code needs. [`read`] finds and decodes the codes in it with
//! quircs, a pure-Rust port of quirc (the decoder chosen after measuring rqrr, rxing, bardecoder and
//! quircs on our own codes photographed blurred, tilted and in low light:
//! docs/reference/research/2026-12-08-qr-scanning/README.md). No AI model is involved (CLAUDE.md,
//! "AI is optional"): quirc thresholds the picture (Otsu's method), finds the three corner squares,
//! samples the grid through a perspective transform and corrects errors with Reed-Solomon codes.
//!
//! Nothing here keeps anything between frames: every call starts a fresh decoder, so no state from
//! one frame can leak into the next (CLAUDE.md's reuse rule has nothing to switch off here).
//!
//! The scanner never writes what a code says to the log or the screen until the code's purpose has
//! taken it: a device-link code carries a whole account (net/identity.rs `device_link_url`).

/// A camera frame: brightness only, `width * height` bytes, row by row, and the degrees to turn it
/// clockwise to stand upright on the screen as the phone is held now (0, 90, 180 or 270).
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Frame {
    pub width: usize,
    pub height: usize,
    pub rotation: u16,
    pub luma: Vec<u8>,
}

impl std::fmt::Debug for Frame {
    // The pixels stay out of any debug print: a million numbers, and possibly a private code.
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "Frame {}x{} turned {}", self.width, self.height, self.rotation)
    }
}

/// The smallest frame worth reading: a version 1 code (21 modules) at one pixel a module.
const LEAST: usize = 21;
/// The largest side taken, far above the 1280 the camera is asked for: a frame claiming more is
/// a damaged header, not a picture.
const MOST: usize = 8192;

impl Frame {
    /// A frame as `Camera.take` hands it over: width, height and rotation as big-endian ints in its
    /// first 12 bytes, then the brightness. `None` when the header and the length disagree.
    #[cfg(any(target_os = "android", test))]
    pub(crate) fn from_java(mut bytes: Vec<u8>) -> Option<Frame> {
        if bytes.len() < 12 {
            return None;
        }
        let int = |at: usize| i32::from_be_bytes([bytes[at], bytes[at + 1], bytes[at + 2], bytes[at + 3]]);
        let (w, h, r) = (int(0), int(4), int(8));
        let width = usize::try_from(w).ok().filter(|v| (LEAST..=MOST).contains(v))?;
        let height = usize::try_from(h).ok().filter(|v| (LEAST..=MOST).contains(v))?;
        let rotation = match r {
            0 | 90 | 180 | 270 => r as u16,
            _ => 0,
        };
        if bytes.len() != 12 + width * height {
            return None;
        }
        bytes.drain(..12);
        Some(Frame { width, height, rotation, luma: bytes })
    }
}

/// The text of the first QR code in `frame` that decodes, or `None`.
pub(crate) fn read(frame: &Frame) -> Option<String> {
    read_luma(frame.width, frame.height, &frame.luma)
}

/// The text of the first QR code in a `width` x `height` brightness picture that decodes, or
/// `None` (also for a picture whose size and bytes disagree: quircs would panic on one).
pub(crate) fn read_luma(width: usize, height: usize, luma: &[u8]) -> Option<String> {
    if width < LEAST || height < LEAST || width > MOST || height > MOST || luma.len() != width * height {
        return None;
    }
    let mut decoder = quircs::Quirc::default();
    for code in decoder.identify(width, height, luma) {
        let Ok(code) = code else { continue };
        let Ok(data) = code.decode() else { continue };
        if let Ok(text) = String::from_utf8(data.payload) {
            return Some(text);
        }
    }
    None
}

/// The brightness of an RGBA picture (a test's fixture, drawn by the code that draws My code):
/// Rec. 601 luma.
#[cfg(test)]
pub(crate) fn luma_of_rgba(rgba: &[u8]) -> Vec<u8> {
    rgba.chunks_exact(4).map(|p| ((p[0] as u32 * 299 + p[1] as u32 * 587 + p[2] as u32 * 114) / 1000) as u8).collect()
}

/// What the scanner shows of `frame`: grey, turned upright, no larger than `most` pixels on its
/// longer side (each shown pixel the mean of the frame's pixels under it).
pub(crate) fn preview(frame: &Frame, most: usize) -> egui::ColorImage {
    let (w, h) = (frame.width, frame.height);
    let step = w.max(h).div_ceil(most.max(1)).max(1);
    let (sw, sh) = (w / step, h / step);
    let mut small = vec![0u8; sw * sh];
    for y in 0..sh {
        for x in 0..sw {
            let mut sum = 0u32;
            for dy in 0..step {
                let row = (y * step + dy) * w + x * step;
                sum += frame.luma[row..row + step].iter().map(|&v| v as u32).sum::<u32>();
            }
            small[y * sw + x] = (sum / (step * step) as u32) as u8;
        }
    }
    // Turned clockwise by the frame's rotation: (x, y) of the turned picture from the small one.
    let (tw, th) = if frame.rotation % 180 == 90 { (sh, sw) } else { (sw, sh) };
    let mut pixels = Vec::with_capacity(tw * th);
    for y in 0..th {
        for x in 0..tw {
            let (sx, sy) = match frame.rotation {
                90 => (y, sh - 1 - x),
                180 => (sw - 1 - x, sh - 1 - y),
                270 => (sw - 1 - y, x),
                _ => (x, y),
            };
            let v = small[sy * sw + sx];
            pixels.push(egui::Color32::from_gray(v));
        }
    }
    egui::ColorImage::new([tw, th], pixels)
}
