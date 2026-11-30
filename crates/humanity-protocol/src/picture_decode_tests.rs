//! picture_decode's tests: the crafted pictures from the 2026-11-30 review decode within the budget
//! or are refused, measured by a counting allocator (the most memory the decoding thread held at
//! once), and ordinary pictures still decode to the same pixels.

use super::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

/// Counts the bytes a thread holds while its counting is on, and the most it held at once (the other
/// tests running in parallel are not counted).
struct Counting;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static NOW: Cell<usize> = const { Cell::new(0) };
    static PEAK: Cell<usize> = const { Cell::new(0) };
}

fn grew(n: usize) {
    if ON.with(|o| o.get()) {
        let now = NOW.with(|c| {
            c.set(c.get() + n);
            c.get()
        });
        PEAK.with(|p| p.set(p.get().max(now)));
    }
}

fn shrank(n: usize) {
    if ON.with(|o| o.get()) {
        NOW.with(|c| c.set(c.get().saturating_sub(n)));
    }
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        grew(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        shrank(layout.size());
        unsafe { System.dealloc(ptr, layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new: usize) -> *mut u8 {
        shrank(layout.size());
        grew(new);
        unsafe { System.realloc(ptr, layout, new) }
    }
}

#[global_allocator]
static COUNTING: Counting = Counting;

/// Runs `f` on this thread and gives back its result and the most memory it held at once, in MiB.
fn peak_mib<T>(f: impl FnOnce() -> T) -> (T, usize) {
    NOW.with(|c| c.set(0));
    PEAK.with(|p| p.set(0));
    ON.with(|o| o.set(true));
    let out = f();
    ON.with(|o| o.set(false));
    (out, PEAK.with(|p| p.get()) / (1024 * 1024))
}

fn fixture(dir: &str, name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests").join("fixtures").join(dir).join(name)).unwrap()
}

/// The budget a decode's peak is held to: the decode's own limit plus a little for the decoder's
/// working buffers and the stripped copy of the file.
const BUDGET_MIB: usize = (MAX_DECODE_BYTES / (1024 * 1024)) as usize + 16;

/// THE CRAFTED PNGS FROM THE 2026-11-30 REVIEW DECODE WITHIN THE BUDGET OR ARE REFUSED, NEVER TAKING
/// HUNDREDS OF MEGABYTES (BUG-442). tests/fixtures/picture-bombs/: iccp-bomb.png (509 KB, 64x64, its
/// colour profile inflating to 512 MiB), the same with its header saying 5000x5000, and a
/// 4096x4096 16-bit PNG of zeros (130 KB, 128 MiB of pixels).
///
/// Seen red 2026-11-30 with `decode_picture` and `picture_dimensions` swapped for the image crate's
/// defaults (`image::load_from_memory`, and `ImageReader::new(..).with_guessed_format()?
/// .into_dimensions()`): "iccp-bomb.png: reading its size held 528 MiB at once (budget 80 MiB)".
#[test]
fn the_crafted_pngs_decode_within_the_budget_or_are_refused() {
    for (name, want) in [
        ("iccp-bomb.png", Ok((64, 64))),
        ("iccp-bomb-5000.png", Err(PictureError::TooBig)),
        ("png16-4096-zeros.png", Err(PictureError::TooBig)),
    ] {
        let bytes = fixture("picture-bombs", name);
        let (size, held) = peak_mib(|| picture_dimensions(&bytes));
        assert!(held < BUDGET_MIB, "{name}: reading its size held {held} MiB at once (budget {BUDGET_MIB} MiB)");
        assert!(size.is_ok(), "{name}: its size reads: {size:?}");
        let (got, held) = peak_mib(|| decode_picture(&bytes).map(|img| (img.width(), img.height())));
        assert!(held < BUDGET_MIB, "{name}: decoding it held {held} MiB at once (budget {BUDGET_MIB} MiB)");
        assert_eq!(got, want, "{name}");
    }
}

/// ORDINARY PICTURES STILL DECODE, TO THE SAME PIXELS THE IMAGE CRATE GIVES, and the other kinds
/// the image crate can read are refused (a stranger's bytes never reach the TIFF, BMP or EXR
/// decoders). Seen red 2026-11-30 with the image crate's `load_from_memory` in place of
/// `decode_picture`: "a BMP is refused".
#[test]
fn ordinary_pictures_decode_and_other_kinds_are_refused() {
    for name in ["clean.jpg", "clean.png", "clean.webp"] {
        let bytes = fixture("strip", name);
        let got = decode_picture(&bytes).unwrap_or_else(|e| panic!("{name}: {e}"));
        assert!(got.to_rgba8() == image::load_from_memory(&bytes).unwrap().to_rgba8(), "{name}: the same pixels");
        assert_eq!(picture_dimensions(&bytes), Ok((16, 16)), "{name}");
    }
    let img = image::DynamicImage::ImageRgb8(image::RgbImage::from_fn(8, 8, |x, y| image::Rgb([x as u8 * 30, y as u8 * 30, 9])));
    let encode = |format| {
        let mut out = Vec::new();
        img.write_to(&mut std::io::Cursor::new(&mut out), format).unwrap();
        out
    };
    assert_eq!(decode_picture(&encode(image::ImageFormat::Gif)).map(|i| i.width()), Ok(8), "a GIF decodes");
    assert_eq!(decode_picture(&encode(image::ImageFormat::Bmp)).err(), Some(PictureError::NotAPicture), "a BMP is refused");
    assert_eq!(decode_picture(&encode(image::ImageFormat::Tiff)).err(), Some(PictureError::NotAPicture), "a TIFF is refused");
    assert_eq!(decode_picture(b"not a picture").err(), Some(PictureError::NotAPicture));
    let png = encode(image::ImageFormat::Png);
    assert!(matches!(decode_picture(&png[..png.len() - 12]), Err(PictureError::Unreadable(_))), "a PNG cut before IEND is refused");
}

/// THE LARGER BUDGET IS A PARAMETER, AND ONLY THE PIXELS GET IT (2026-11-30, the fold of the chat's
/// own decode helper). png16-4096-zeros.png needs 128 MiB of pixels: refused under the budget for
/// pictures from others, opened under the person's own photo's 160 MiB. The colour-profile bomb is
/// still stripped first, so the larger budget never lets its profile unpack: decoded under that
/// budget it holds no more than under the small one.
///
/// Seen red 2026-11-30 with `open_decoder_within` reading under `limits()` whatever `max_alloc` it
/// was given: "png16-4096-zeros.png opens under the own-photo budget: Err(TooBig)".
#[test]
fn the_own_photo_budget_is_a_parameter_and_the_bomb_stays_stripped() {
    let big = fixture("picture-bombs", "png16-4096-zeros.png");
    assert_eq!(open_decoder_within(&big, MAX_DECODE_BYTES).err(), Some(PictureError::TooBig), "refused for a picture from others");
    let (dims, held) = peak_mib(|| open_decoder_within(&big, OWN_PHOTO_DECODE_BYTES).map(|d| d.dimensions()));
    assert_eq!(dims, Ok((4096, 4096)), "png16-4096-zeros.png opens under the own-photo budget");
    assert!(held < BUDGET_MIB, "opening it held {held} MiB at once");
    let bomb = fixture("picture-bombs", "iccp-bomb.png");
    let (got, held) = peak_mib(|| decode_picture_within(&bomb, OWN_PHOTO_DECODE_BYTES).map(|img| (img.width(), img.height())));
    assert_eq!(got, Ok((64, 64)), "iccp-bomb.png decodes under the own-photo budget");
    assert!(held < BUDGET_MIB, "iccp-bomb.png under the own-photo budget held {held} MiB at once (budget {BUDGET_MIB} MiB)");
}
