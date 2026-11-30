//! Limits on decoding a picture that came from outside the app (2026-11-30 review of the chat's
//! phone-size pictures, finding 3; docs/design/chat-data-saving.md, "Memory"). Child of
//! image_cache.rs (#[path]): the chat's phone-size copy (attach_shrink.rs), a received picture
//! (image_cache.rs `decode_bytes`) and a video's poster (video_poster.rs) decode through here.
//!
//! WHY: a picture file says how big it is, and a decoder believes it. A 600 KB PNG whose colour
//! profile (`iCCP`) is a packed stream of zeros unpacked to 1.1 GB inside image 0.25's
//! `PngDecoder::new` (it means no limits at all: `Limits::no_limits()`), before any check of the
//! picture's size, and a failed allocation ends the app. With image's default limits it still cost
//! 560 MB, half of a cheap phone's memory. So:
//!
//! 1. A PNG loses its packed side chunks before any decoder sees it (`iCCP`, a colour profile;
//!    `zTXt` and `iTXt`, packed text): the copy made from it carries none of them anyway, and a
//!    decoder unpacks them before the picture with only the whole budget as its bound.
//! 2. Every decoder is given [`limits`]: no side over [`SIDE_MAX`], no allocation over
//!    [`DECODE_BUDGET`]. The sides are checked from the header, before anything is unpacked.
//! 3. A picture whose pixels would take more than [`DECODE_BUDGET`] is not decoded at all.
//!
//! THE BUDGET (a 2 GB phone): 160 MB for the decoded pixels, which holds a 50-megapixel photo at 3
//! bytes a pixel (150 MB). With the file itself (at most 40 MB, attach_shrink.rs `READ_MAX`) and the
//! 1600-pixel copy (at most about 20 MB), one picture peaks near 220 MB. A phone with 2 GB of memory
//! keeps several hundred MB for the app in front; a typical 12-megapixel photo takes 36 MB.

use std::borrow::Cow;
use std::io::Cursor;

use image::{DynamicImage, ImageDecoder};

/// The most memory a picture's decoded pixels may take, in bytes (the module's words).
pub(crate) const DECODE_BUDGET: u64 = 160 * 1024 * 1024;

/// The longest side a picture may have to be decoded at all, checked from its header.
pub(crate) const SIDE_MAX: u32 = 16_384;

/// The limits every decoder here is given.
pub(crate) fn limits() -> image::Limits {
    let mut l = image::Limits::default();
    l.max_image_width = Some(SIDE_MAX);
    l.max_image_height = Some(SIDE_MAX);
    l.max_alloc = Some(DECODE_BUDGET);
    l
}

/// `bytes` without a PNG's packed side chunks (`iCCP`, `zTXt`, `iTXt`); the same bytes, borrowed,
/// when it is not a PNG or has none. None when a PNG's chunk list is broken (it is not decoded).
pub(crate) fn without_packed_chunks(bytes: &[u8]) -> Option<Cow<'_, [u8]>> {
    const SIGNATURE: &[u8] = &[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A];
    if !bytes.starts_with(SIGNATURE) {
        return Some(Cow::Borrowed(bytes));
    }
    let packed = |kind: &[u8]| matches!(kind, b"iCCP" | b"zTXt" | b"iTXt");
    let mut chunks = Vec::new();
    let mut i = SIGNATURE.len();
    while i < bytes.len() {
        let len = u32::from_be_bytes(bytes.get(i..i + 4)?.try_into().ok()?) as usize;
        let end = i.checked_add(12)?.checked_add(len)?;
        let kind = bytes.get(i + 4..i + 8)?;
        if end > bytes.len() {
            return None;
        }
        chunks.push((i, end, packed(kind)));
        i = end;
        if kind == b"IEND" {
            break;
        }
    }
    if !chunks.iter().any(|c| c.2) {
        return Some(Cow::Borrowed(bytes));
    }
    let mut out = Vec::with_capacity(bytes.len());
    out.extend_from_slice(SIGNATURE);
    for (start, end, _) in chunks.into_iter().filter(|c| !c.2) {
        out.extend_from_slice(&bytes[start..end]);
    }
    Some(Cow::Owned(out))
}

/// A decoder for `bytes` that has read only the picture's header, inside [`limits`], and whose
/// pixels fit [`DECODE_BUDGET`]; Err in words otherwise. Nothing is unpacked yet.
pub(crate) fn open(bytes: &[u8]) -> Result<impl ImageDecoder + '_, String> {
    let cleaned = without_packed_chunks(bytes).ok_or("a PNG whose chunks are broken")?;
    let mut reader = image::ImageReader::new(Cursor::new(cleaned)).with_guessed_format().map_err(|e| e.to_string())?;
    reader.limits(limits());
    let decoder = reader.into_decoder().map_err(|e| format!("not a picture this app reads ({e})"))?;
    let (w, h) = decoder.dimensions();
    if w == 0 || h == 0 {
        return Err("a picture with no pixels".to_string());
    }
    if decoder.total_bytes() > DECODE_BUDGET {
        return Err(format!("a {w} x {h} picture is too big to open on this device"));
    }
    Ok(decoder)
}

/// `bytes` decoded through [`open`].
pub(crate) fn decode(bytes: &[u8]) -> Result<DynamicImage, String> {
    DynamicImage::from_decoder(open(bytes)?).map_err(|e| format!("decode: {e}"))
}
