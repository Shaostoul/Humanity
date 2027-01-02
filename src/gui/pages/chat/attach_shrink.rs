//! Pictures at phone size (2026-11-30, docs/design/chat-data-saving.md; gap C7 of
//! docs/design/mobile-pilot.md). A phone camera's photo is 3 to 8 MB; sent as it is, it costs the
//! sender that much prepaid data, and every friend who opens it the same again. So before a picture
//! leaves, the attach step makes a new one at phone size and shows what it will send, with "Send
//! the original" for the person who wants the full picture.
//!
//! THE SIZE, AND WHY: at most [`LONG_SIDE`] pixels on its longest side, as a JPEG at quality
//! [`QUALITY`]. Phone screens are about 720 to 1440 pixels across, so 1600 is still sharp on any of
//! them with room to zoom a little; quality 80 is where a JPEG's blocks are hard to see while the
//! file is a small part of a camera's (a 4000 x 3000 photo of 4 MB comes out near 300 KB). A
//! picture with see-through parts (a PNG sticker or drawing) stays a PNG so the see-through parts
//! stay see-through.
//!
//! WHAT IS LEFT ALONE: anything that is not a still JPEG, PNG or WebP (an animated GIF, PNG or
//! WebP would lose its movement; a HEIC this app cannot decode; every file that is not a picture);
//! a picture already within [`LONG_SIDE`] whose new copy would not save a quarter of it (each new
//! JPEG loses a little, so it is not done for nothing); a picture bigger than [`READ_MAX`] on disk
//! or [`PIXELS_MAX`] in pixels (a cheap phone's memory). Those go as they always did, cleaned.
//!
//! HIDDEN DETAILS: the new picture is drawn from the pixels alone, so nothing that rode in the
//! original (where it was taken, the camera, the time) goes with it. The camera's "this way up"
//! mark is applied to the pixels first, so a photo taken sideways arrives the right way up.
//!
//! Runs on the attach step's worker (attach_step.rs `Looking::of_picked`), never on the frame.

use humanity_protocol::describe_metadata;
use image::{DynamicImage, ImageDecoder};

/// The longest side of a picture sent at phone size, in pixels.
pub(crate) const LONG_SIDE: u32 = 1600;
/// The JPEG quality a picture is sent at (1 to 100).
pub(crate) const QUALITY: u8 = 80;
/// A picture bigger than this on disk is not read to be made smaller: it goes as it is (or is
/// refused for its size, as before). Bigger than any phone camera's photo.
pub(crate) const READ_MAX: u64 = 40 * 1024 * 1024;
/// A picture of more pixels than this is not decoded (about 50 megapixels, 150 MB of memory once
/// decoded at 3 bytes a pixel; one with see-through parts or 16-bit colour takes more and is held
/// to the bytes budget `OWN_PHOTO_DECODE_BYTES` of humanity_protocol::picture_decode, which says the
/// whole budget for a 2 GB phone).
pub(crate) const PIXELS_MAX: u64 = 50_000_000;

/// A picture made at phone size: what goes instead of the original.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Shrunk {
    pub bytes: Vec<u8>,
    /// The name it goes under: the original's, with `.jpg` (or `.png`) for its new kind.
    pub name: String,
    pub mime: &'static str,
    pub width: u32,
    pub height: u32,
    /// The original's size on disk and in pixels (after its "this way up" mark).
    pub was_len: u64,
    pub was_width: u32,
    pub was_height: u32,
}

/// Could a file named `name` of `len` bytes be made smaller ([`shrink`] may still say no once it
/// reads it)? Decided from the name alone, before anything is read, so a picked picture over the
/// size limit is let through to the attach step, where its phone-size copy is checked instead.
pub(crate) fn may_shrink(name: &str, len: u64) -> bool {
    len <= READ_MAX && matches!(describe_metadata::claimed_kind(name), Some("jpeg" | "png" | "webp"))
}

/// The picture `bytes` (named `name`) at phone size, or None when it is left as it is (see the
/// module's words). Its bytes are what they say they are, never what the name says.
pub(crate) fn shrink(bytes: &[u8], name: &str) -> Option<Shrunk> {
    shrink_to(bytes, name, LONG_SIDE, false)
}

/// The same with its longest side at most `side`; `always`: a new picture even of a small one (your profile's, so that
/// no hidden detail of the file goes with it).
pub(crate) fn shrink_to(bytes: &[u8], name: &str, side: u32, always: bool) -> Option<Shrunk> {
    use humanity_protocol::picture_decode::{self, OWN_PHOTO_DECODE_BYTES};
    use image::metadata::Orientation;
    let kind = describe_metadata::sniff_kind(bytes);
    if !matches!(kind, "jpeg" | "png" | "webp") || bytes.len() as u64 > READ_MAX {
        return None;
    }
    // Every decode inside the one picture limit (humanity_protocol::picture_decode), with the larger
    // budget of the person's own photo: a PNG stripped to the allow-list first (its packed colour
    // profile and text gone), the sides read from the header before anything is unpacked.
    let cleaned = picture_decode::cleaned(bytes).ok()?;
    if moves(kind, &cleaned) {
        return None; // an animated PNG or WebP: a still copy would lose its movement
    }
    let mut decoder = picture_decode::open_decoder_within(&cleaned, OWN_PHOTO_DECODE_BYTES).ok()?;
    let (w, h) = decoder.dimensions();
    if u64::from(w) * u64::from(h) > PIXELS_MAX {
        return None;
    }
    let orientation = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut img = DynamicImage::from_decoder(decoder).ok()?;
    drop(cleaned);
    let turned = matches!(orientation, Orientation::Rotate90 | Orientation::Rotate270 | Orientation::Rotate90FlipH | Orientation::Rotate270FlipH);
    let (was_width, was_height) = if turned { (h, w) } else { (w, h) };
    // Made small first, then turned "this way up": no second copy at full size. A thumbnail
    // averages the pixels into the small picture directly, with no big buffer between.
    let resized = was_width.max(was_height) > side;
    if resized {
        img = img.thumbnail(side, side);
    }
    img.apply_orientation(orientation);
    let see_through = img.color().has_alpha() && img.to_rgba8().pixels().any(|p| p.0[3] < 255);
    let mut out = std::io::Cursor::new(Vec::new());
    let (ext, mime) = if see_through {
        img.write_to(&mut out, image::ImageFormat::Png).ok()?;
        ("png", "image/png")
    } else {
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, QUALITY).encode_image(&img.to_rgb8()).ok()?;
        ("jpg", "image/jpeg")
    };
    let out = out.into_inner();
    // Within phone size already: only worth a new copy when it saves at least a quarter.
    if !always && !resized && out.len() * 4 > bytes.len() * 3 {
        return None;
    }
    Some(Shrunk {
        name: renamed(name, ext),
        mime,
        width: img.width(),
        height: img.height(),
        was_len: bytes.len() as u64,
        was_width,
        was_height,
        bytes: out,
    })
}

/// An animated PNG or WebP (a still JPEG never moves). Within the decode limits: image 0.25's
/// `PngDecoder::new` has none at all (2026-11-30 review, finding 3).
fn moves(kind: &str, bytes: &[u8]) -> bool {
    let cursor = std::io::Cursor::new(bytes);
    let limits = humanity_protocol::picture_decode::limits_within(humanity_protocol::picture_decode::OWN_PHOTO_DECODE_BYTES);
    match kind {
        "png" => image::codecs::png::PngDecoder::with_limits(cursor, limits).ok().is_none_or(|d| d.is_apng().unwrap_or(true)),
        "webp" => image::codecs::webp::WebPDecoder::new(cursor).ok().is_none_or(|d| d.has_animation()),
        _ => false,
    }
}

/// `name` with its extension replaced by `ext` (or `ext` added when it has none).
fn renamed(name: &str, ext: &str) -> String {
    let stem = match name.rfind('.') {
        Some(dot) if dot > 0 => &name[..dot],
        _ => name,
    };
    format!("{stem}.{ext}")
}

#[cfg(test)]
#[path = "attach_shrink_tests.rs"]
mod tests;
