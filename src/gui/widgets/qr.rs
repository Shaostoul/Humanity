//! A QR code as an egui texture (moved here 2026-11-30 from pages/settings.rs, whose device link
//! drew the app's only one, so My code (chat/people/my_code.rs) draws its code the same way).
//!
//! Black on white with the standard four-module quiet zone: a QR must be high-contrast to scan,
//! whatever the app's theme, so these are not theme tokens. The matrix is the `qrcode` crate's
//! (MIT or Apache-2.0, already a dependency for the device link; THIRD-PARTY-NOTICES lists it).

/// Pixels per module in the texture: drawn with NEAREST filtering, so it stays sharp at any size.
const SCALE: usize = 6;
/// The standard quiet zone, in modules.
const QUIET: usize = 4;

/// A texture named `name` showing `payload` as a QR code, or None when it is too long for any QR
/// version (no link or device payload this app makes ever is).
pub(crate) fn texture(ctx: &egui::Context, name: &str, payload: &str) -> Option<egui::TextureHandle> {
    let image = image(payload)?;
    Some(ctx.load_texture(name, image, egui::TextureOptions::NEAREST))
}

/// The QR code of `payload` as an image (black modules on white, quiet zone included).
pub(crate) fn image(payload: &str) -> Option<egui::ColorImage> {
    let code = qrcode::QrCode::new(payload.as_bytes()).ok()?;
    let width = code.width();
    let colors = code.to_colors();
    let side = (width + QUIET * 2) * SCALE;
    let mut pixels = vec![egui::Color32::WHITE; side * side];
    for my in 0..width {
        for mx in 0..width {
            // Color::select(dark, light) gives the first value for a dark module.
            if colors[my * width + mx].select(true, false) {
                let x0 = (mx + QUIET) * SCALE;
                let y0 = (my + QUIET) * SCALE;
                for dy in 0..SCALE {
                    let row = (y0 + dy) * side + x0;
                    for px in &mut pixels[row..row + SCALE] {
                        *px = egui::Color32::BLACK;
                    }
                }
            }
        }
    }
    Some(egui::ColorImage { size: [side, side], pixels })
}

/// The number of modules across `payload`'s QR code, quiet zone left out (a test's measure of how
/// dense the code a phone's camera must read is).
#[cfg(test)]
pub(crate) fn modules(payload: &str) -> Option<usize> {
    Some(qrcode::QrCode::new(payload.as_bytes()).ok()?.width())
}
