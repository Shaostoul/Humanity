//! ONE LIMITED PICTURE DECODE for every picture that comes from other people or from the network
//! (2026-11-30, docs/BUGS.md BUG-442). The image crate's default limits let one decode ask for
//! 512 MiB, and the PNG decoder inflates a colour-profile chunk (iCCP) while it reads the header,
//! before any size check: a 509 KB, 64x64 PNG took 533 MiB just to say how big it was (the critic's
//! measurement, 2026-11-30). A cheap phone's system kills the app long before that.
//!
//! So every such decode goes through here:
//! - only the kinds people send and pages show are read (JPEG, PNG, WebP, GIF): the other decoders
//!   the app carries for its own files (EXR, HDR, TIFF, DDS and the rest) never see a stranger's bytes;
//! - a PNG is stripped first with the metadata allow-list ([`crate::strip_metadata`]), so its iCCP and
//!   text chunks (the compressed ones are the bombs) never reach the decoder at all, and a PNG that
//!   does not read to its IEND is refused;
//! - the header read AND the decode both run under [`limits`]: [`MAX_DECODE_BYTES`] and [`MAX_SIDE`]
//!   (the one larger budget, [`OWN_PHOTO_DECODE_BYTES`], is only for the person's own photo being
//!   made smaller, through the `_within` functions).
//!
//! It lives in humanity-protocol, beside the strip it uses, because it is the crate both halves of
//! the program share: the relay (a video's poster picture, src/relay/poster.rs) and the native app
//! (chat posters, link pictures, live viewers, covers) compile it, and `image` is already one of its
//! dependencies.

use std::borrow::Cow;
use std::io::Cursor;

use image::{DynamicImage, ImageDecoder, ImageError, ImageFormat, ImageReader, Limits};

/// The most memory one decode may ask for: 64 MiB. Why this number: a phone with 2 GB of memory
/// leaves the app in front a few hundred megabytes, and the caller usually makes an RGBA copy for
/// the screen (a third more again), so one decode stays well under a quarter of that. It still fits
/// what phones send: a 12-megapixel photo (the default output of almost every phone camera, the
/// "50 MP" ones included, which combine pixels into 12.5 MP) decodes to 36 MiB; a 1080 x 2400
/// screenshot to 10 MiB. Refused: anything over about 22 megapixels of colour, or 16 of colour with
/// transparency, such as a full-resolution 50 MP photo (the app says it cannot show it; the file
/// itself can still be saved).
pub const MAX_DECODE_BYTES: u64 = 64 * 1024 * 1024;

/// The most memory one decode of the person's OWN photo may ask for, while the chat makes its
/// phone-size copy (src/gui/pages/chat/attach_shrink.rs): 160 MiB, which holds a 50-megapixel photo
/// at 3 bytes a pixel (150 MB). Only for a file the person picked on their own device; a picture
/// from anyone else stays at [`MAX_DECODE_BYTES`]. With the file itself (at most 40 MB,
/// attach_shrink.rs `READ_MAX`) and the 1600-pixel copy (about 20 MB), one picture peaks near
/// 220 MB, which a phone with 2 GB of memory still has room for. (2026-11-30: the chat's own decode
/// helper, src/gui/widgets/picture_decode.rs, folded in here so there is one.)
pub const OWN_PHOTO_DECODE_BYTES: u64 = 160 * 1024 * 1024;

/// The longest side a picture may have, in pixels (a header claiming more is refused before any
/// pixel is made).
pub const MAX_SIDE: u32 = 16_384;

/// Why a picture was not decoded.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PictureError {
    /// Not a JPEG, PNG, WebP or GIF.
    NotAPicture,
    /// It would need more memory than [`MAX_DECODE_BYTES`], or a side longer than [`MAX_SIDE`].
    TooBig,
    /// A kind we read, but its bytes do not decode (the decoder's own words).
    Unreadable(String),
}

impl std::fmt::Display for PictureError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            PictureError::NotAPicture => write!(f, "not a JPEG, PNG, WebP or GIF picture"),
            PictureError::TooBig => write!(f, "too large to open safely on this device"),
            PictureError::Unreadable(why) => write!(f, "the picture does not read: {why}"),
        }
    }
}

impl std::error::Error for PictureError {}

/// The limits every picture from other people or the network is read under.
pub fn limits() -> Limits {
    limits_within(MAX_DECODE_BYTES)
}

/// [`limits`] with `max_alloc` bytes as the most one decode may ask for: [`MAX_DECODE_BYTES`] for
/// a picture from anyone else, [`OWN_PHOTO_DECODE_BYTES`] only for the person's own photo.
pub fn limits_within(max_alloc: u64) -> Limits {
    let mut l = Limits::default();
    l.max_image_width = Some(MAX_SIDE);
    l.max_image_height = Some(MAX_SIDE);
    l.max_alloc = Some(max_alloc);
    l
}

/// The bytes a decoder here reads: a PNG stripped with the metadata allow-list (its iCCP and text
/// chunks gone; borrowed when there was nothing to strip), a JPEG, WebP or GIF as it is. For a
/// caller that looks at the file itself before decoding it (attach_shrink.rs asks whether it moves).
pub fn cleaned(bytes: &[u8]) -> Result<Cow<'_, [u8]>, PictureError> {
    match image::guess_format(bytes).map_err(|_| PictureError::NotAPicture)? {
        ImageFormat::Png => {
            let stripped = crate::strip_metadata::try_strip_image_metadata("image/png", bytes)
                .ok_or_else(|| PictureError::Unreadable("its chunks do not read to the end".into()))?;
            Ok(if stripped == bytes { Cow::Borrowed(bytes) } else { Cow::Owned(stripped) })
        }
        ImageFormat::Jpeg | ImageFormat::WebP | ImageFormat::Gif => Ok(Cow::Borrowed(bytes)),
        _ => Err(PictureError::NotAPicture),
    }
}

/// A reader over the [`cleaned`] picture with [`limits_within`] `max_alloc` set.
fn open(bytes: &[u8], max_alloc: u64) -> Result<ImageReader<Cursor<Cow<'_, [u8]>>>, PictureError> {
    let format = image::guess_format(bytes).map_err(|_| PictureError::NotAPicture)?;
    let mut reader = ImageReader::with_format(Cursor::new(cleaned(bytes)?), format);
    reader.limits(limits_within(max_alloc));
    Ok(reader)
}

fn sort(e: ImageError) -> PictureError {
    match e {
        ImageError::Limits(_) => PictureError::TooBig,
        other => PictureError::Unreadable(other.to_string()),
    }
}

/// The picture's width and height, read from its header under [`limits`].
pub fn picture_dimensions(bytes: &[u8]) -> Result<(u32, u32), PictureError> {
    open(bytes, MAX_DECODE_BYTES)?.into_dimensions().map_err(sort)
}

/// The picture opened under [`limits_within`] `max_alloc`, its header read and nothing unpacked
/// yet; [`PictureError::TooBig`] when its pixels would need more than `max_alloc`. For a caller that
/// needs more than the pixels (the photo's "this way up" mark); [`decode_picture_within`] otherwise.
pub fn open_decoder_within(bytes: &[u8], max_alloc: u64) -> Result<impl ImageDecoder + '_, PictureError> {
    let mut decoder = open(bytes, max_alloc)?.into_decoder().map_err(sort)?;
    // What `ImageReader::decode` does: the pixels' buffer is counted against the budget first, so
    // whatever else the decoder allocates gets only what is left.
    let mut left = limits_within(max_alloc);
    left.reserve(decoder.total_bytes()).map_err(sort)?;
    decoder.set_limits(left).map_err(sort)?;
    Ok(decoder)
}

/// The picture decoded under [`limits_within`] `max_alloc` (a GIF's or an animated WebP's first
/// frame): [`MAX_DECODE_BYTES`] for a picture from anyone else, [`OWN_PHOTO_DECODE_BYTES`] only for
/// the person's own photo being made smaller.
pub fn decode_picture_within(bytes: &[u8], max_alloc: u64) -> Result<DynamicImage, PictureError> {
    DynamicImage::from_decoder(open_decoder_within(bytes, max_alloc)?).map_err(sort)
}

/// The picture decoded under [`limits`] (a GIF's or an animated WebP's first frame).
pub fn decode_picture(bytes: &[u8]) -> Result<DynamicImage, PictureError> {
    decode_picture_within(bytes, MAX_DECODE_BYTES)
}

#[cfg(test)]
#[path = "picture_decode_tests.rs"]
mod tests;
