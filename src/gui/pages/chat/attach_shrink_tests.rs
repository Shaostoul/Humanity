// Child of chat/attach_shrink.rs (#[path]): pictures at phone size, with real pictures made here
// and a real phone's Exif segment (the describe fixtures' jpeg-phone.jpg, which says where it was
// taken) put inside them.

use super::*;
use humanity_protocol::describe_metadata::describe;

fn fixture(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests/fixtures/describe").join(name)).unwrap()
}

/// A real JPEG `w` x `h`: a gradient with grain, so it is the size a photo is, not a few bytes.
pub(crate) fn photo(w: u32, h: u32) -> Vec<u8> {
    let img = image::RgbImage::from_fn(w, h, |x, y| {
        let grain = ((x.wrapping_mul(2_654_435_761) ^ y.wrapping_mul(40_503)) >> 13) as u8 & 31;
        image::Rgb([(x * 200 / w.max(1)) as u8 + grain, (y * 200 / h.max(1)) as u8 + grain, 90 + grain])
    });
    let mut out = std::io::Cursor::new(Vec::new());
    image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 95).encode_image(&img).unwrap();
    out.into_inner()
}

/// The Exif segment (APP1, its marker and length included) of a JPEG.
fn app1_of(jpeg: &[u8]) -> Vec<u8> {
    let mut i = 2;
    while i + 4 <= jpeg.len() && jpeg[i] == 0xFF {
        let len = u16::from_be_bytes([jpeg[i + 2], jpeg[i + 3]]) as usize;
        if jpeg[i + 1] == 0xE1 {
            return jpeg[i..i + 2 + len].to_vec();
        }
        i += 2 + len;
    }
    panic!("no Exif segment");
}

/// `jpeg` with `segment` put just after its start.
fn with_segment(jpeg: &[u8], segment: &[u8]) -> Vec<u8> {
    let mut out = jpeg[..2].to_vec();
    out.extend_from_slice(segment);
    out.extend_from_slice(&jpeg[2..]);
    out
}

/// An Exif segment holding only the camera's "this way up" mark (`orientation`, 1 to 8).
fn orientation_segment(orientation: u16) -> Vec<u8> {
    let mut tiff = b"MM\0\x2a\0\0\0\x08".to_vec();
    tiff.extend_from_slice(&1u16.to_be_bytes()); // one entry
    tiff.extend_from_slice(&0x0112u16.to_be_bytes()); // Orientation
    tiff.extend_from_slice(&3u16.to_be_bytes()); // SHORT
    tiff.extend_from_slice(&1u32.to_be_bytes());
    tiff.extend_from_slice(&orientation.to_be_bytes());
    tiff.extend_from_slice(&[0, 0]);
    tiff.extend_from_slice(&0u32.to_be_bytes()); // no next directory
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend_from_slice(&tiff);
    let mut seg = vec![0xFF, 0xE1];
    seg.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
    seg.extend_from_slice(&payload);
    seg
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// A PHONE PHOTO GOES AT PHONE SIZE, AND WITHOUT WHERE IT WAS TAKEN. A 4000 x 3000 JPEG carrying a
/// real phone's Exif segment (where it was taken, the camera) comes back 1600 x 1200, a JPEG, a
/// small part of the original's size, with no Exif segment at all and nothing for the describe to
/// say; its name says .jpg.
///
/// Seen red 2026-11-30 with the new picture's bytes replaced by the original's (`bytes: out` as
/// `bytes: bytes.to_vec()`): "the location tag is gone" failed, the Exif segment was still there.
#[test]
fn a_phone_photo_goes_at_phone_size_without_where_it_was_taken() {
    let exif = app1_of(&fixture("jpeg-phone.jpg"));
    let original = with_segment(&photo(4000, 3000), &exif);
    assert!(!describe(&original, "IMG_0001.JPG").details.is_empty(), "test setup: the original says where it was taken");
    let s = shrink(&original, "IMG_0001.JPG").expect("a phone photo is made smaller");
    assert_eq!((s.width, s.height), (1600, 1200), "its longest side is 1600");
    assert_eq!((s.was_width, s.was_height, s.was_len), (4000, 3000, original.len() as u64));
    assert_eq!(s.mime, "image/jpeg");
    assert_eq!(s.name, "IMG_0001.jpg");
    assert!(!contains(&s.bytes, b"Exif"), "the location tag is gone: no Exif segment");
    assert!(describe(&s.bytes, &s.name).details.is_empty(), "nothing hidden for the describe to say");
    assert!(s.bytes.len() * 4 < original.len(), "a small part of the original: {} of {}", s.bytes.len(), original.len());
    let back = image::load_from_memory(&s.bytes).expect("a picture that opens");
    assert_eq!((back.width(), back.height()), (1600, 1200));
}

/// A PHOTO TAKEN SIDEWAYS ARRIVES THE RIGHT WAY UP. The camera's mark says "turn it a quarter":
/// the new picture's pixels are turned, so a 3000 x 2000 photo marked so comes back standing up,
/// 1067 x 1600 (the mark itself is gone with the rest of its hidden details).
///
/// Seen red 2026-11-30 with `apply_orientation` taken out: "the original, turned as its mark
/// says" failed, (3000, 2000): lying down.
#[test]
fn a_photo_taken_sideways_arrives_the_right_way_up() {
    let original = with_segment(&photo(3000, 2000), &orientation_segment(6));
    let s = shrink(&original, "side.jpg").expect("made smaller");
    assert_eq!((s.was_width, s.was_height), (2000, 3000), "the original, turned as its mark says");
    assert_eq!(s.height, 1600);
    assert!(s.width < s.height, "standing up: {} x {}", s.width, s.height);
}

/// WHAT IS LEFT ALONE: a file that is not a picture (a PDF), a GIF (it may move), bytes named like a
/// picture that are not one, and a picture already within phone size whose new copy would save
/// little. A PNG with see-through parts stays a PNG (its see-through parts kept).
///
/// Seen red 2026-11-30 with the "saves a quarter" rule taken out: "a small picture is left as it
/// is" failed (an 800 x 600 JPEG was made again for nothing).
#[test]
fn what_is_left_alone() {
    assert_eq!(shrink(b"%PDF-1.7\n1 0 obj\n<<>>\nendobj\n", "notes.pdf"), None, "not a picture");
    assert_eq!(shrink(&fixture("gif.gif"), "wave.gif"), None, "a GIF may move");
    assert_eq!(shrink(b"not a picture at all", "photo.jpg"), None, "named like a picture, but not one");
    let small = {
        let img = image::RgbImage::from_fn(800, 600, |x, y| image::Rgb([(x / 4) as u8, (y / 3) as u8, 60]));
        let mut out = std::io::Cursor::new(Vec::new());
        image::codecs::jpeg::JpegEncoder::new_with_quality(&mut out, 80).encode_image(&img).unwrap();
        out.into_inner()
    };
    assert_eq!(shrink(&small, "small.jpg"), None, "a small picture is left as it is");
    let sticker = {
        let img = image::RgbaImage::from_fn(2400, 2400, |x, y| image::Rgba([200, (x % 256) as u8, (y % 256) as u8, if x < 1200 { 0 } else { 255 }]));
        let mut out = std::io::Cursor::new(Vec::new());
        img.write_to(&mut out, image::ImageFormat::Png).unwrap();
        out.into_inner()
    };
    let s = shrink(&sticker, "sticker.png").expect("a big PNG is made smaller");
    assert_eq!((s.mime, s.name.as_str(), s.width), ("image/png", "sticker.png", 1600), "see-through parts: still a PNG");
    let back = image::load_from_memory(&s.bytes).unwrap().to_rgba8();
    assert_eq!(back.get_pixel(10, 10).0[3], 0, "and still see-through");
}

/// Before anything is read, the name and size say whether a picked file may be made smaller (so a
/// picture over the size limit reaches the attach step): a JPEG, PNG or WebP within READ_MAX.
#[test]
fn which_files_may_be_made_smaller() {
    assert!(may_shrink("IMG_0001.JPG", 7 * 1024 * 1024));
    assert!(may_shrink("screen.png", 1));
    assert!(may_shrink("a.webp", 1));
    assert!(!may_shrink("a.jpg", READ_MAX + 1), "too big to read");
    assert!(!may_shrink("wave.gif", 1), "a GIF may move");
    assert!(!may_shrink("report.pdf", 1));
    assert!(!may_shrink("IMG_0002.HEIC", 1), "this app cannot decode a HEIC");
}

/// THROUGH THE CHAT'S ATTACH STEP AND ITS UPLOAD: a phone photo picked for a direct message, over
/// the private limit, is made at phone size on the step's worker, and what the recipient decrypts
/// is the 1600-pixel picture with no Exif segment, named .jpg; "Send the original" sends the file
/// as picked instead (cleaned, its full size).
///
/// Seen red 2026-11-30 with `job_to_send` ignoring the phone-size copy: the upload was refused for
/// its size ("over the 1048576 limit").
#[test]
fn a_photo_sent_in_a_dm_arrives_at_phone_size_without_where_it_was_taken() {
    use super::super::attach_send::{run, AttachJob, Destination};
    use super::super::attach_step::{job_to_send, Looking, Step};
    let original = with_segment(&photo(4000, 3000), &app1_of(&fixture("jpeg-phone.jpg")));
    let dir = humanity_core::test_temp::dir("shrink-step");
    let path = dir.join("IMG_0001.JPG");
    std::fs::write(&path, &original).unwrap();
    let step = |original_too: bool| {
        let mut looking = Looking::of_picked(path.clone(), "IMG_0001.JPG".into());
        for _ in 0..800 {
            if !looking.poll() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(looking.shrunk.is_some(), "the step's worker made it at phone size");
        let job = AttachJob {
            server: "https://chat.example".into(),
            token: "tok".into(),
            filename: "IMG_0001.JPG".into(),
            mime: "image/jpeg".into(),
            body: super::super::attach_body::Body::File { path: path.clone(), len: original.len() as u64 },
            share: false,
            to: Destination::DirectMessage,
            limit: if original_too { 64 * 1024 * 1024 } else { 1024 * 1024 },
            clean: true,
            allow_unchecked: false,
        };
        Step { job, looking, remove: true, channel: "dm:ben".into(), opened: std::time::Instant::now(), direct: None, original: original_too }
    };
    let sent = |job| {
        let mut seen = None;
        let marker = run(job, |_, _, up| {
            seen = Some(up);
            Ok("/uploads/x".to_string())
        })
        .expect("sent");
        let att = crate::net::dm_pq::parse_file_marker(&marker).expect("a marker");
        (crate::net::dm_pq::decrypt_attachment(&seen.unwrap().bytes, &att.k, &att.n).unwrap(), att)
    };
    let (plain, att) = sent(job_to_send(step(false), false));
    assert!(!contains(&plain, b"Exif"), "the recipient's copy has no Exif segment");
    let back = image::load_from_memory(&plain).unwrap();
    assert_eq!((back.width(), back.height()), (1600, 1200));
    assert_eq!((att.name.as_str(), att.mime.as_str()), ("IMG_0001.jpg", "image/jpeg"));
    let (plain, _) = sent(job_to_send(step(true), false));
    let back = image::load_from_memory(&plain).unwrap();
    assert_eq!((back.width(), back.height()), (4000, 3000), "Send the original: full size");
    assert!(describe(&plain, "x.jpg").details.is_empty(), "and still cleaned");
}

/// A counting allocator for this test binary: the most memory one thread held at once while it was
/// on (2026-11-30, for the picture bomb below; the music crate's tests count allocations the same
/// way, crates/humanity-music/src/tests_audio.rs). Off, it only reads a thread-local flag.
mod counting {
    use std::alloc::{GlobalAlloc, Layout, System};
    use std::cell::Cell;

    pub struct Counting;

    thread_local! {
        static ON: Cell<bool> = const { Cell::new(false) };
        static LIVE: Cell<isize> = const { Cell::new(0) };
        static PEAK: Cell<isize> = const { Cell::new(0) };
    }

    fn add(n: isize) {
        let _ = ON.try_with(|on| {
            if on.get() {
                let _ = LIVE.try_with(|l| {
                    let v = l.get() + n;
                    l.set(v);
                    let _ = PEAK.try_with(|p| p.set(p.get().max(v)));
                });
            }
        });
    }

    unsafe impl GlobalAlloc for Counting {
        unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
            add(layout.size() as isize);
            unsafe { System.alloc(layout) }
        }
        unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
            add(layout.size() as isize);
            unsafe { System.alloc_zeroed(layout) }
        }
        unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
            add(-(layout.size() as isize));
            unsafe { System.dealloc(ptr, layout) }
        }
        unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new: usize) -> *mut u8 {
            add(new as isize - layout.size() as isize);
            unsafe { System.realloc(ptr, layout, new) }
        }
    }

    #[global_allocator]
    static A: Counting = Counting;

    /// The most memory `f` held at once on this thread, in bytes.
    pub fn peak(f: impl FnOnce()) -> isize {
        LIVE.with(|l| l.set(0));
        PEAK.with(|p| p.set(0));
        ON.with(|o| o.set(true));
        f();
        ON.with(|o| o.set(false));
        PEAK.with(|p| p.get())
    }
}

/// A 1 x 1 PNG whose colour profile (`iCCP`) is `unpacked` bytes of zeros, packed: the review's
/// bomb, made the way scratchpad/pngbomb/gen.js made bomb600.png (there a 619,747-byte file whose
/// profile unpacks to 600 MB), here by image's own encoder.
fn profile_bomb(unpacked: usize) -> Vec<u8> {
    use image::ImageEncoder;
    let mut out = Vec::new();
    let mut enc = image::codecs::png::PngEncoder::new(&mut out);
    enc.set_icc_profile(vec![0u8; unpacked]).unwrap();
    enc.write_image(&[10, 20, 30], 1, 1, image::ExtendedColorType::Rgb8).unwrap();
    out
}

/// A PNG CRAFTED TO UNPACK HUGE COSTS NO MEMORY TO SPEAK OF (2026-11-30 review, finding 3). Its
/// colour profile unpacks to 16 MB from a file of about 16 KB, a thousand times its size (the
/// review's 600 KB file reached 1.1 GB, enough to end the app on a phone). Made at phone size
/// (attach_shrink.rs), opened as a received picture (image_cache.rs) and as a video's poster, the
/// app holds well under 1 MB at once, measured by the allocator, not by what it was told.
///
/// Seen red 2026-11-30 against the pictures as merged (b81e0e848): "made at phone size: held
/// 17356024 bytes at once for a 16403 byte file" (`moves` opened it with `PngDecoder::new`, no
/// limits at all, and the profile was unpacked whole). The red run stopped there; the poster and
/// the received picture then decoded with image's default limits (512 MB), which bound the
/// profile only by those 512 MB.
#[test]
fn a_png_crafted_to_unpack_huge_costs_no_memory_to_speak_of() {
    let bomb = profile_bomb(16 << 20);
    assert!(bomb.len() < 64 * 1024, "small on disk: {} bytes", bomb.len());
    const MOST: isize = 1 << 20;
    let held = counting::peak(|| {
        let _ = shrink(&bomb, "sticker.png");
    });
    assert!(held < MOST, "made at phone size: held {held} bytes at once for a {} byte file", bomb.len());
    let held = counting::peak(|| {
        let _ = super::super::video_poster::decode_poster(&bomb);
    });
    assert!(held < MOST, "opened as a video's poster: held {held} bytes at once");
    let ctx = crate::gui::headless::context();
    let mut cache = crate::gui::widgets::image_cache::ImageCache::new();
    let held = counting::peak(|| {
        let _ = cache.insert_for_test(&ctx, "bomb", &bomb);
    });
    assert!(held < MOST, "opened as a received picture: held {held} bytes at once");
}
