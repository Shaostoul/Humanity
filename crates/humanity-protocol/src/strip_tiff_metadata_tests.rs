//! Tests for strip_tiff_metadata.rs. Every file is built byte by byte here; no real person's
//! file is used.

use super::*;

/// A value as an entry holds it: inline (four bytes or fewer) or written elsewhere.
enum Val {
    Inline([u8; 4]),
    Data(Vec<u8>),
}

/// A little-endian TIFF built piece by piece: `put` appends bytes and says where they went.
struct Tiff {
    b: Vec<u8>,
}

impl Tiff {
    fn new() -> Self {
        Tiff { b: b"II*\0\0\0\0\0".to_vec() }
    }
    fn put(&mut self, bytes: &[u8]) -> u32 {
        let at = self.b.len() as u32;
        self.b.extend_from_slice(bytes);
        if self.b.len() % 2 == 1 {
            self.b.push(0);
        }
        at
    }
    /// An IFD with these entries (tag, type, count, value), sorted as written; returns where it is.
    fn ifd(&mut self, entries: Vec<(u16, u16, u32, Val)>, next: u32) -> u32 {
        let mut placed = Vec::new();
        for (tag, ty, n, v) in entries {
            let field = match v {
                Val::Inline(x) => x,
                Val::Data(d) => self.put(&d).to_le_bytes(),
            };
            placed.push((tag, ty, n, field));
        }
        let at = self.b.len() as u32;
        self.b.extend_from_slice(&(placed.len() as u16).to_le_bytes());
        for (tag, ty, n, field) in placed {
            self.b.extend_from_slice(&tag.to_le_bytes());
            self.b.extend_from_slice(&ty.to_le_bytes());
            self.b.extend_from_slice(&n.to_le_bytes());
            self.b.extend_from_slice(&field);
        }
        self.b.extend_from_slice(&next.to_le_bytes());
        at
    }
    fn first(mut self, ifd0: u32) -> Vec<u8> {
        self.b[4..8].copy_from_slice(&ifd0.to_le_bytes());
        self.b
    }
}

fn short(v: u16) -> Val {
    let x = v.to_le_bytes();
    Val::Inline([x[0], x[1], 0, 0])
}
fn long(v: u32) -> Val {
    Val::Inline(v.to_le_bytes())
}
fn ascii(s: &str) -> (u32, Val) {
    let mut d = s.as_bytes().to_vec();
    d.push(0);
    let n = d.len() as u32;
    if d.len() <= 4 {
        d.resize(4, 0);
        (n, Val::Inline([d[0], d[1], d[2], d[3]]))
    } else {
        (n, Val::Data(d))
    }
}
fn rationals(v: &[(u32, u32)]) -> Val {
    Val::Data(v.iter().flat_map(|(a, b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes())).collect())
}

/// The pixels: never ASCII letters, so no text can be read out of them by accident.
const PIXELS: [u8; 16] = [0x81, 0x92, 0xA3, 0xB4, 0xC5, 0xD6, 0xE7, 0xF8, 0x89, 0x9A, 0xAB, 0xBC, 0xCD, 0xDE, 0xEF, 0xF0];
/// Where the test pictures were "taken", as the GPS IFD's degrees, minutes and seconds.
const LAT: [(u32, u32); 3] = [(37, 1), (20, 1), (564, 100)];
const LON: [(u32, u32); 3] = [(122, 1), (0, 1), (3240, 100)];

/// A 4x4 grey picture taken with a camera that wrote everything: make, model, program, time,
/// artist, an Exif IFD (exposure, when, the body's serial number, the maker's notes) and a GPS IFD.
/// `dng`: also DNGVersion, UniqueCameraModel and CameraSerialNumber. `extra_pixels`: what the
/// pixel bytes hold (for a test that hides a preview's details in them).
fn camera_tiff(dng: bool, pixels: &[u8]) -> Vec<u8> {
    let mut t = Tiff::new();
    let strip = t.put(pixels);
    let (lat_ref_n, lat_ref) = ascii("N");
    let (lon_ref_n, lon_ref) = ascii("W");
    let gps = t.ifd(
        vec![
            (0x0000, 1, 4, Val::Inline([2, 3, 0, 0])),
            (0x0001, 2, lat_ref_n, lat_ref),
            (0x0002, 5, 3, rationals(&LAT)),
            (0x0003, 2, lon_ref_n, lon_ref),
            (0x0004, 5, 3, rationals(&LON)),
        ],
        0,
    );
    let (when_n, when) = ascii("2026:06:01 14:30:00");
    let (serial_n, serial) = ascii("SN-0042-SECRET");
    let exif = t.ifd(
        vec![
            (0x829A, 5, 1, rationals(&[(1, 250)])),
            (0x9003, 2, when_n, when),
            (0x927C, 7, 24, Val::Data(b"MAKERNOTE-serial-777777\0".to_vec())),
            (0xA431, 2, serial_n, serial),
        ],
        0,
    );
    let (make_n, make) = ascii("Canon");
    let (model_n, model) = ascii("Canon EOS R5");
    let (sw_n, sw) = ascii("Firmware 1.8.1");
    let (dt_n, dt) = ascii("2026:06:01 14:30:00");
    let (artist_n, artist) = ascii("Ann Example");
    let mut entries = vec![
        (0x0100, 3, 1, short(4)),
        (0x0101, 3, 1, short(4)),
        (0x0102, 3, 1, short(8)),
        (0x0103, 3, 1, short(1)),
        (0x0106, 3, 1, short(1)),
        (0x010F, 2, make_n, make),
        (0x0110, 2, model_n, model),
        (0x0111, 4, 1, long(strip)),
        (0x0115, 3, 1, short(1)),
        (0x0116, 3, 1, short(4)),
        (0x0117, 4, 1, long(pixels.len() as u32)),
        (0x0131, 2, sw_n, sw),
        (0x0132, 2, dt_n, dt),
        (0x013B, 2, artist_n, artist),
        (0x8769, 4, 1, long(exif)),
        (0x8825, 4, 1, long(gps)),
    ];
    if dng {
        let (ucm_n, ucm) = ascii("Canon EOS R5");
        let (csn_n, csn) = ascii("DNG-SERIAL-31337");
        entries.push((0xC612, 1, 4, Val::Inline([1, 4, 0, 0])));
        entries.push((0xC614, 2, ucm_n, ucm));
        entries.push((0xC62F, 2, csn_n, csn));
    }
    let ifd0 = t.ifd(entries, 0);
    t.first(ifd0)
}

fn contains(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

/// The tags of the IFD at `at` (little-endian), as any TIFF reader reads them.
fn tags_at(b: &[u8], at: usize) -> Vec<u16> {
    let n = u16::from_le_bytes([b[at], b[at + 1]]) as usize;
    (0..n).map(|k| u16::from_le_bytes([b[at + 2 + 12 * k], b[at + 3 + 12 * k]])).collect()
}
fn ifd0(b: &[u8]) -> usize {
    u32::from_le_bytes([b[4], b[5], b[6], b[7]]) as usize
}
/// The value field of `tag` in the IFD at `at`, as a 32-bit number.
fn field(b: &[u8], at: usize, tag: u16) -> Option<usize> {
    let n = u16::from_le_bytes([b[at], b[at + 1]]) as usize;
    (0..n).map(|k| at + 2 + 12 * k).find(|&e| u16::from_le_bytes([b[e], b[e + 1]]) == tag).map(|e| u32::from_le_bytes([b[e + 8], b[e + 9], b[e + 10], b[e + 11]]) as usize)
}

/// A TIFF LEAVES WITHOUT WHERE, WHEN OR WHICH CAMERA, ITS PIXELS UNTOUCHED: the GPS IFD and its
/// pointer go, the times, the make, model, program and artist go from IFD0, the time, the serial
/// number and the maker's notes from the Exif IFD; what the picture needs stays, every IFD still
/// reads, and a second run finds nothing more.
#[test]
fn a_tiff_leaves_without_where_when_or_which_camera() {
    let before = camera_tiff(false, &PIXELS);
    let mut after = before.clone();
    let r = strip_tiff_metadata_in_buffer(&mut after, false);
    assert!(r.walked && r.complete() && r.changed() && !r.dng, "{r:?}");
    assert_eq!(after.len(), before.len(), "nothing moves");
    let gone: [&[u8]; 7] = [b"Canon", b"EOS R5", b"Firmware", b"2026:06:01", b"Ann Example", b"SN-0042", b"MAKERNOTE"];
    for g in gone {
        assert!(!contains(&after, g), "{:?} must be gone", String::from_utf8_lossy(g));
    }
    for (a, b) in LAT.iter().chain(LON.iter()).filter(|(a, _)| *a > 1) {
        let r = [a.to_le_bytes(), b.to_le_bytes()].concat();
        assert!(!contains(&after, &r), "the position must be gone ({a}/{b})");
    }
    assert!(contains(&after, &PIXELS), "the pixels untouched");
    let at0 = ifd0(&after);
    assert_eq!(tags_at(&after, at0), vec![0x0100, 0x0101, 0x0102, 0x0103, 0x0106, 0x0111, 0x0115, 0x0116, 0x0117, 0x8769]);
    let exif = field(&after, at0, 0x8769).expect("the Exif IFD stays");
    assert_eq!(tags_at(&after, exif), vec![0x829A], "only the exposure is left");
    let strip = field(&after, at0, 0x0111).unwrap();
    assert_eq!(&after[strip..strip + 16], &PIXELS, "the strip still points at the pixels");
    let mut again = after.clone();
    let r2 = strip_tiff_metadata_in_buffer(&mut again, false);
    assert!(!r2.changed() && again == after && r2.complete(), "{r2:?}");
}

/// A DNG keeps UniqueCameraModel (its specification requires it) and loses its own serial number
/// with the rest.
#[test]
fn a_dng_keeps_its_unique_camera_model_and_loses_its_serial_number() {
    let before = camera_tiff(true, &PIXELS);
    let mut after = before.clone();
    let r = strip_tiff_metadata_in_buffer(&mut after, false);
    assert!(r.dng && r.complete(), "{r:?}");
    assert!(!contains(&after, b"DNG-SERIAL") && !contains(&after, b"SN-0042"), "both serial numbers gone");
    let at0 = ifd0(&after);
    let tags = tags_at(&after, at0);
    assert!(tags.contains(&0xC612) && tags.contains(&0xC614) && !tags.contains(&0xC62F) && !tags.contains(&0x8825), "{tags:x?}");
    let ucm = field(&after, at0, 0xC614).unwrap();
    assert_eq!(&after[ucm..ucm + 12], b"Canon EOS R5", "UniqueCameraModel kept");
}

/// Another maker's raw file keeps the make, the model and the maker's notes it needs to be
/// decoded; where and when, and the Exif serial number, still go.
#[test]
fn a_makers_raw_file_keeps_what_decoding_needs() {
    let mut after = camera_tiff(false, &PIXELS);
    let r = strip_tiff_metadata_in_buffer(&mut after, true);
    assert!(r.complete(), "{r:?}");
    assert!(contains(&after, b"Canon EOS R5") && contains(&after, b"MAKERNOTE"), "the make, model and maker's notes stay");
    assert!(!contains(&after, b"2026:06:01") && !contains(&after, b"SN-0042") && !contains(&after, b"Firmware"));
    assert!(!tags_at(&after, ifd0(&after)).contains(&0x8825), "no GPS IFD");
}

/// What cannot be vouched for is said: a preview picture inside that still says Exif, an IFD past
/// the end, a BigTIFF (not read, not changed).
#[test]
fn what_cannot_be_vouched_for_is_said() {
    let mut pixels = PIXELS.to_vec();
    pixels.extend_from_slice(b"\xFF\xD8\xFF\xE1\x00\x10Exif\0\0MM");
    let mut b = camera_tiff(false, &pixels);
    let r = strip_tiff_metadata_in_buffer(&mut b, false);
    assert!(r.changed() && !r.complete(), "{r:?}");
    assert!(r.stopped_early[0].contains("still carries"), "{r:?}");

    let mut cut = camera_tiff(false, &PIXELS);
    let at0 = ifd0(&cut);
    cut.truncate(at0 + 20);
    let before = cut.clone();
    let r = strip_tiff_metadata_in_buffer(&mut cut, false);
    assert!(!r.complete() && !r.changed() && cut == before, "{r:?}");

    let mut big = b"II+\0\x08\0\0\0\0\0\0\0\0\0\0\0".to_vec();
    let before = big.clone();
    let r = strip_tiff_metadata_in_buffer(&mut big, false);
    assert!(!r.complete() && big == before, "{r:?}");
}

/// Random and cut-off input never panics and never changes the length.
#[test]
fn random_input_never_panics_or_changes_length() {
    let base = camera_tiff(true, &PIXELS);
    let mut seed = 0x1234_5678_9ABC_DEF0u64;
    let mut next = || {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        seed
    };
    for i in 0..3000 {
        let mut b = base.clone();
        for _ in 0..(next() % 8) {
            let at = (next() % b.len() as u64) as usize;
            b[at] = next() as u8;
        }
        if i % 3 == 0 {
            let keep = (next() % (b.len() as u64 + 1)) as usize;
            b.truncate(keep);
        }
        let len = b.len();
        let r = strip_tiff_metadata_in_buffer(&mut b, i % 2 == 0);
        assert_eq!(b.len(), len, "input {i}");
        let mut again = b.clone();
        let r2 = strip_tiff_metadata_in_buffer(&mut again, i % 2 == 0);
        assert!(!r2.changed() || !r.complete(), "input {i}: a complete clean leaves nothing for a second run: {r2:?}");
    }
}
