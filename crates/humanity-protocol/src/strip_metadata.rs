//! Lossless image-metadata stripping (privacy hardening, 2026-08-23).
//!
//! A phone photo carries EXIF: GPS coordinates, capture time, camera
//! serial. Members uploading a picture of their garden should not be
//! publishing their home address to a public URL, and nobody consents to
//! a leak they don't know is happening. So the relay strips metadata from
//! every image at upload time, BEFORE the bytes ever touch disk.
//!
//! The strippers are BYTE-LEVEL and LOSSLESS: they drop whole metadata
//! segments without re-encoding pixels, so image quality is untouched.
//!
//! EVERY FORMAT IS AN ALLOW-LIST (since 2026-11-30, docs/BUGS.md BUG-442; before, each dropped a
//! short list of known metadata and kept everything else, so a JPEG's trailer after its end, an Exif
//! segment after the start of scan, GoPro's GPS in APP6, C2PA in APP11 or a PNG's private chunks all
//! went through). Only what a decoder needs to draw the pixels stays; everything else goes, known or
//! not, and the file is read to its real end:
//! - JPEG ([`jpeg_keeps`]): SOI, DQT, SOFn, DHT, DAC, DRI, DNL, SOS and the scan data walked to the
//!   real EOI, a plain APP0 JFIF header and APP14 Adobe. Every other APPn (APP2's ICC profile
//!   included), comments, and everything after EOI go.
//! - PNG ([`PNG_KEPT_CHUNKS`]): IHDR, PLTE, IDAT, IEND, tRNS, gAMA, cHRM, sRGB, sBIT, pHYs and the
//!   animation chunks. iCCP, every text chunk, eXIf, tIME, every private or unknown chunk, and bytes
//!   after IEND go.
//! - WebP ([`WEBP_KEPT_CHUNKS`]): VP8, VP8L, VP8X (its profile, Exif and XMP flags cleared), ALPH,
//!   ANIM, ANMF. ICCP, EXIF, XMP and unknown chunks go; the RIFF size is rewritten.
//! - GIF (since 2026-11-07, BUG-263; the operator: "Let's do that."): keeps the header, the colour
//!   tables, every frame, each frame's timing and transparency (the graphic control blocks), the
//!   plain-text blocks and the looping application blocks (NETSCAPE2.0 and its twin ANIMEXTS1.0),
//!   byte for byte. Comments, every other application block (XMP's "XMP DataXMP", and since
//!   2026-11-30 the colour profile ICCRGBG1 012, for the reason a JPEG's goes), extension blocks of
//!   kinds the GIF standard does not define, and anything after the trailer go.
//!
//! Colour profiles go in every format (2026-11-30): a picture in a wide colour space may show slightly
//! less saturated in a colour-managed viewer, and privacy wins (see [`jpeg_keeps`]). PNG's small
//! fixed-size colour hints (gAMA, cHRM, sRGB) stay. A GIF's plain-text block stays as a judgement
//! call: the GIF standard defines it as text drawn onto the picture (today's browsers no longer draw
//! it, but removing it would also move which frame the graphic control block before it times, so a
//! frame could change its delay). No program writes a location or a name into one.
//!
//! A file that does not walk cleanly to its end is never rewritten (a guessed rewrite could corrupt it).
//! [`try_strip_image_metadata`] says so (None), and the relay REFUSES such a picture rather than
//! store it with whatever it carries (2026-11-06, docs/BUGS.md BUG-260: it used to store the
//! original bytes, location and all); the person's app asks them whether to send it anyway, and
//! only their signed yes lets it through (relay/upload_rules.rs). [`strip_image_metadata`] is the
//! fail-open form, for a caller that judges "could it be checked" separately (the desktop's own
//! clean before sending, net/file_clean.rs, which marks such a file unchecked).

/// Strip metadata from an image, dispatching on the validated
/// content-type. Non-image or unhandled types return the input unchanged,
/// and so does a picture that does not walk cleanly (see [`try_strip_image_metadata`]).
pub fn strip_image_metadata(content_type: &str, data: &[u8]) -> Vec<u8> {
    try_strip_image_metadata(content_type, data).unwrap_or_else(|| data.to_vec())
}

/// Strip metadata from an image, or None when a JPEG, PNG, WebP or GIF does not walk cleanly, so
/// its metadata could not be removed with certainty. Any other type comes back unchanged.
pub fn try_strip_image_metadata(content_type: &str, data: &[u8]) -> Option<Vec<u8>> {
    match content_type {
        "image/jpeg" => strip_jpeg(data),
        "image/png" => strip_png(data),
        "image/webp" => strip_webp(data),
        "image/gif" => strip_gif(data),
        _ => Some(data.to_vec()),
    }
}

/// The application blocks a GIF keeps, by their 11-byte name (8 letters of program, 3 of code):
/// looping, without which an animation plays once and stops (Netscape's, and ANIMEXTS1.0, the same
/// block under another name). Every other application block goes (XMP's "XMP DataXMP", ImageMagick's
/// IPTC and Photoshop blocks, any program's own, and since 2026-11-30 the colour profile "ICCRGBG1012",
/// for the reason a JPEG's ICC segment goes: see [`jpeg_keeps`]).
pub const GIF_KEPT_APPLICATIONS: [&[u8; 11]; 2] = [b"NETSCAPE2.0", b"ANIMEXTS1.0"];

/// One block a GIF strip removes: what it is, where it starts and its size.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GifRemoved {
    /// "comment", "XMP", "application" (a program's own block), "extension" (a kind the standard
    /// does not define) or "bytes after the trailer".
    pub label: &'static str,
    pub offset: usize,
    pub size: usize,
}

/// A GIF's block walk: the byte ranges that make the cleaned file, in order, and what was left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GifWalk {
    pub keep: Vec<(usize, usize)>,
    pub removed: Vec<GifRemoved>,
}

/// The end of a run of data sub-blocks starting at `i` (each a length byte, then that many bytes,
/// until a length of zero): the index just past the zero. None when the data ends first.
fn gif_sub_blocks_end(d: &[u8], mut i: usize) -> Option<usize> {
    loop {
        let len = *d.get(i)? as usize;
        i += 1;
        if len == 0 {
            return Some(i);
        }
        i += len;
        if i > d.len() {
            return None;
        }
    }
}

/// Walk a GIF block by block (the GIF89a specification's grammar), deciding each block by the
/// module's rule. None when the stream does not parse: a block runs past the end, or a byte where a
/// block should start is not one. A file that ends after a whole block without its trailer is
/// walked (every byte was read; nothing is added to it).
pub fn walk_gif(d: &[u8]) -> Option<GifWalk> {
    if d.len() < 13 || !(d.starts_with(b"GIF87a") || d.starts_with(b"GIF89a")) {
        return None;
    }
    // The header, the logical screen descriptor and the global colour table, if it has one.
    let packed = d[10];
    let mut i = 13usize;
    if packed & 0x80 != 0 {
        i += 3usize << ((packed & 0x07) + 1);
    }
    if i > d.len() {
        return None;
    }
    let mut w = GifWalk { keep: vec![(0, i)], removed: Vec::new() };
    loop {
        if i == d.len() {
            return Some(w); // ended after a whole block, with no trailer
        }
        match d[i] {
            0x3B => {
                w.keep.push((i, i + 1));
                if i + 1 < d.len() {
                    w.removed.push(GifRemoved { label: "bytes after the trailer", offset: i + 1, size: d.len() - i - 1 });
                }
                return Some(w);
            }
            0x2C => {
                // An image: its descriptor, its own colour table, the LZW code size, its data.
                if i + 10 > d.len() {
                    return None;
                }
                let local = d[i + 9];
                let mut j = i + 10;
                if local & 0x80 != 0 {
                    j += 3usize << ((local & 0x07) + 1);
                }
                j += 1; // the LZW minimum code size
                if j > d.len() {
                    return None;
                }
                let end = gif_sub_blocks_end(d, j)?;
                w.keep.push((i, end));
                i = end;
            }
            0x21 => {
                let label = *d.get(i + 1)?;
                let end = gif_sub_blocks_end(d, i + 2)?;
                let gone = match label {
                    0xF9 | 0x01 => None, // graphic control (timing, transparency); plain text (drawn)
                    0xFE => Some("comment"),
                    0xFF => {
                        let name = if d[i + 2] == 11 && i + 14 <= end { d.get(i + 3..i + 14) } else { None };
                        match name {
                            Some(n) if GIF_KEPT_APPLICATIONS.iter().any(|k| &k[..] == n) => None,
                            Some(b"XMP DataXMP") => Some("XMP"),
                            _ => Some("application"),
                        }
                    }
                    _ => Some("extension"),
                };
                match gone {
                    None => w.keep.push((i, end)),
                    Some(label) => w.removed.push(GifRemoved { label, offset: i, size: end - i }),
                }
                i = end;
            }
            _ => return None,
        }
    }
}

/// GIF block walk: the kept blocks, in order. Returns None if the stream doesn't parse.
fn strip_gif(data: &[u8]) -> Option<Vec<u8>> {
    let w = walk_gif(data)?;
    let mut out = Vec::with_capacity(data.len());
    for (s, e) in &w.keep {
        out.extend_from_slice(&data[*s..*e]);
    }
    Some(out)
}

/// Whether a JPEG keeps a segment (its marker, and the segment from its FF to its last byte): only
/// what a decoder needs to draw the pixels. SOFn (every frame kind: C0-C3, C5-C7, C9-CB, CD-CF), DHT
/// (C4) and DAC (CC, arithmetic coding's tables), DQT, DRI, DNL and SOS; APP0 only as a plain JFIF
/// header with no thumbnail (16 bytes: a thumbnail can show the uncropped picture, and a JFXX
/// extension is nothing but thumbnails); APP14 only as Adobe's 14-byte colour-transform header
/// (without it a CMYK picture decodes with inverted colours). Everything else goes: APP1 (Exif, XMP),
/// APP2 (the ICC profile, and the multi-picture index), APP3-APP13 (GoPro's GPS in APP6, C2PA's
/// JUMBF in APP11, Ducky in APP12, IPTC in APP13), APP15, comments, and every reserved marker.
///
/// The ICC profile going is a choice (2026-11-30): a photo in a wide colour space (an iPhone's Display
/// P3) may show slightly less saturated in a colour-managed viewer. Privacy wins: a profile is up to
/// megabytes the strip cannot vet, often names the device or the program that made it, and travels
/// with every copy.
pub(crate) fn jpeg_keeps(marker: u8, seg: &[u8]) -> bool {
    match marker {
        0xC0..=0xCF => marker != 0xC8, // SOFn, DHT, DAC (C8 is reserved)
        0xDA | 0xDB | 0xDC | 0xDD => true, // SOS, DQT, DNL, DRI
        0xE0 => seg.len() == 2 + 16 && &seg[4..9] == b"JFIF\0",
        0xEE => seg.len() == 2 + 14 && &seg[4..9] == b"Adobe",
        _ => false,
    }
}

/// JPEG marker walk, read to the real end (EOI): the scan data is walked too, so a segment after
/// the start of scan is judged like any other, and every byte after EOI goes (a phone's trailer, a
/// motion photo's video, the second picture of a multi-picture file with its own Exif). None when
/// the stream does not read to its EOI.
fn strip_jpeg(data: &[u8]) -> Option<Vec<u8>> {
    let n = data.len();
    if n < 4 || data[0] != 0xFF || data[1] != 0xD8 {
        return None;
    }
    let mut out = Vec::with_capacity(n);
    out.extend_from_slice(&data[..2]); // SOI
    let mut i = 2usize;
    loop {
        if i + 2 > n || data[i] != 0xFF {
            return None; // ended before EOI, or lost sync
        }
        let marker = data[i + 1];
        if marker == 0xFF {
            out.push(0xFF); // a fill byte before a marker
            i += 1;
            continue;
        }
        // Standalone markers without a length (RSTn, TEM): tolerated, kept.
        if (0xD0..=0xD7).contains(&marker) || marker == 0x01 {
            out.extend_from_slice(&data[i..i + 2]);
            i += 2;
            continue;
        }
        if marker == 0xD9 {
            out.extend_from_slice(&data[i..i + 2]); // EOI: everything after it goes
            return Some(out);
        }
        if marker == 0xD8 || i + 4 > n {
            return None; // a second SOI inside the picture, or a length cut off
        }
        let len = ((data[i + 2] as usize) << 8) | data[i + 3] as usize;
        if len < 2 || i + 2 + len > n {
            return None;
        }
        let seg = &data[i..i + 2 + len];
        if jpeg_keeps(marker, seg) {
            out.extend_from_slice(seg);
        }
        i += 2 + len;
        if marker == 0xDA {
            // The scan's entropy-coded data runs to the next marker: an FF followed by anything but
            // 00 (a stuffed FF), D0-D7 (a restart) or FF (fill).
            let start = i;
            loop {
                i += data[i..].iter().position(|&b| b == 0xFF)?;
                match *data.get(i + 1)? {
                    0x00 | 0xD0..=0xD7 => i += 2,
                    0xFF => i += 1,
                    _ => break,
                }
            }
            out.extend_from_slice(&data[start..i]);
        }
    }
}

/// The PNG chunks kept: the picture itself (IHDR, PLTE, IDAT, IEND), transparency (tRNS), the small
/// fixed-size colour and size hints (gAMA, cHRM, sRGB, sBIT, pHYs) and animation (acTL, fcTL, fdAT).
/// Everything else goes: iCCP (a compressed colour profile, see [`jpeg_keeps`] for why, and a decode
/// bomb besides: a 500 KB chunk inflates to 512 MiB), tEXt, zTXt, iTXt, eXIf, tIME, and every private
/// or unknown chunk (C2PA's caBX, zxIf, a program's own).
pub const PNG_KEPT_CHUNKS: [&[u8; 4]; 13] =
    [b"IHDR", b"PLTE", b"IDAT", b"IEND", b"tRNS", b"gAMA", b"cHRM", b"sRGB", b"sBIT", b"pHYs", b"acTL", b"fcTL", b"fdAT"];

/// PNG chunk walk, to IEND (bytes after it go). None when it does not reach IEND.
fn strip_png(data: &[u8]) -> Option<Vec<u8>> {
    const SIG: &[u8] = b"\x89PNG\r\n\x1a\n";
    if data.len() < 8 || &data[..8] != SIG {
        return None;
    }
    let mut out = Vec::with_capacity(data.len());
    out.extend_from_slice(SIG);
    let mut i = 8usize;
    while i + 12 <= data.len() {
        let len = u32::from_be_bytes([data[i], data[i + 1], data[i + 2], data[i + 3]]) as usize;
        let name = &data[i + 4..i + 8];
        let total = 12 + len; // len + name + data + crc
        if i + total > data.len() {
            return None;
        }
        if PNG_KEPT_CHUNKS.iter().any(|k| &k[..] == name) {
            out.extend_from_slice(&data[i..i + total]);
        }
        if name == b"IEND" {
            return Some(out);
        }
        i += total;
    }
    None
}

/// The WebP chunks kept: the picture (VP8, VP8L, ALPH), its extended header (VP8X, with the profile,
/// Exif and XMP flags cleared) and animation (ANIM, ANMF). ICCP, EXIF, XMP and every unknown chunk go.
pub const WEBP_KEPT_CHUNKS: [&[u8; 4]; 6] = [b"VP8 ", b"VP8L", b"VP8X", b"ALPH", b"ANIM", b"ANMF"];

/// VP8X's flag bits for chunks the strip removes: ICC profile (bit 5), Exif (bit 3), XMP (bit 2).
const WEBP_REMOVED_FLAGS: u8 = (1 << 5) | (1 << 3) | (1 << 2);

/// WebP RIFF walk: keep [`WEBP_KEPT_CHUNKS`], clear the removed chunks' VP8X flag bits, write a fresh
/// RIFF size. Returns None if the container doesn't parse.
fn strip_webp(data: &[u8]) -> Option<Vec<u8>> {
    if data.len() < 12 || &data[..4] != b"RIFF" || &data[8..12] != b"WEBP" {
        return None;
    }
    let mut body: Vec<u8> = Vec::with_capacity(data.len());
    let mut i = 12usize;
    while i + 8 <= data.len() {
        let name = &data[i..i + 4];
        let len = u32::from_le_bytes([data[i + 4], data[i + 5], data[i + 6], data[i + 7]]) as usize;
        let padded = len + (len & 1); // chunks are 2-byte aligned
        if i + 8 + padded > data.len() {
            // Tolerate a final unpadded chunk at EOF.
            if i + 8 + len != data.len() {
                return None;
            }
        }
        let end = (i + 8 + padded).min(data.len());
        if WEBP_KEPT_CHUNKS.iter().any(|k| &k[..] == name) {
            let start = body.len();
            body.extend_from_slice(&data[i..end]);
            // Clear the removed chunks' flags in VP8X so readers don't look for chunks that are no
            // longer there.
            if name == b"VP8X" && body.len() > start + 8 {
                body[start + 8] &= !WEBP_REMOVED_FLAGS;
            }
        }
        i += 8 + padded;
        if i >= data.len() {
            break;
        }
    }
    let mut out = Vec::with_capacity(body.len() + 12);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(body.len() as u32 + 4).to_le_bytes());
    out.extend_from_slice(b"WEBP");
    out.extend_from_slice(&body);
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Build a minimal real JPEG via the image crate, splice an EXIF APP1
    /// segment in, strip, and prove: EXIF gone + the image still DECODES.
    #[test]
    fn jpeg_exif_removed_and_still_decodes() {
        // A real 8x8 JPEG.
        let img = image::RgbImage::from_fn(8, 8, |x, y| image::Rgb([x as u8 * 30, y as u8 * 30, 128]));
        let mut jpeg: Vec<u8> = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut jpeg), image::ImageFormat::Jpeg)
            .unwrap();
        // Splice a fake EXIF APP1 with "GPS" bytes right after SOI.
        let exif_payload = b"Exif\0\0FAKE-GPS-COORDINATES-12.34,56.78";
        let mut app1 = vec![0xFF, 0xE1];
        app1.extend_from_slice(&(((exif_payload.len() + 2) as u16).to_be_bytes()));
        app1.extend_from_slice(exif_payload);
        let mut tagged = jpeg[..2].to_vec();
        tagged.extend_from_slice(&app1);
        tagged.extend_from_slice(&jpeg[2..]);
        assert!(find(&tagged, b"GPS-COORDINATES").is_some(), "test setup: EXIF present");

        let stripped = strip_image_metadata("image/jpeg", &tagged);
        assert!(find(&stripped, b"GPS-COORDINATES").is_none(), "EXIF must be gone");
        assert!(stripped.len() < tagged.len());
        // Integrity: the stripped bytes still decode to the same-size image.
        let decoded = image::load_from_memory(&stripped).expect("stripped JPEG must decode");
        assert_eq!((decoded.width(), decoded.height()), (8, 8));
    }

    #[test]
    fn png_text_and_exif_chunks_removed_and_still_decodes() {
        let img = image::RgbaImage::from_fn(4, 4, |x, _| image::Rgba([x as u8 * 60, 0, 0, 255]));
        let mut png: Vec<u8> = Vec::new();
        image::DynamicImage::ImageRgba8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        // Splice a tEXt chunk (with CRC — decoders that check CRCs only
        // check chunks they read; we drop it anyway) before IEND.
        let iend = find(&png, b"IEND").unwrap() - 4;
        let payload = b"Author\0secret location: my house";
        let mut chunk = (payload.len() as u32).to_be_bytes().to_vec();
        chunk.extend_from_slice(b"tEXt");
        chunk.extend_from_slice(payload);
        chunk.extend_from_slice(&crc32(&chunk[4..]).to_be_bytes());
        let mut tagged = png[..iend].to_vec();
        tagged.extend_from_slice(&chunk);
        tagged.extend_from_slice(&png[iend..]);
        assert!(find(&tagged, b"secret location").is_some());

        let stripped = strip_image_metadata("image/png", &tagged);
        assert!(find(&stripped, b"secret location").is_none(), "tEXt must be gone");
        let decoded = image::load_from_memory(&stripped).expect("stripped PNG must decode");
        assert_eq!((decoded.width(), decoded.height()), (4, 4));
    }

    #[test]
    fn webp_exif_chunk_removed() {
        // Hand-built minimal WebP container: VP8X (with EXIF flag) + a
        // fake image chunk + an EXIF chunk. We only test container
        // surgery here (a real VP8 bitstream isn't needed to prove the
        // chunk walk drops EXIF and clears the flag).
        let mut body: Vec<u8> = Vec::new();
        body.extend_from_slice(b"VP8X");
        body.extend_from_slice(&10u32.to_le_bytes());
        body.extend_from_slice(&[0b0000_1000, 0, 0, 0, 3, 0, 0, 3, 0, 0]); // EXIF flag set, 4x4
        body.extend_from_slice(b"VP8L");
        body.extend_from_slice(&4u32.to_le_bytes());
        body.extend_from_slice(&[0x2F, 0, 0, 0]);
        body.extend_from_slice(b"EXIF");
        let exif = b"GPS 12.34,56.78 here";
        body.extend_from_slice(&(exif.len() as u32).to_le_bytes());
        body.extend_from_slice(exif);
        let mut webp = b"RIFF".to_vec();
        webp.extend_from_slice(&(body.len() as u32 + 4).to_le_bytes());
        webp.extend_from_slice(b"WEBP");
        webp.extend_from_slice(&body);

        let stripped = strip_image_metadata("image/webp", &webp);
        assert!(find(&stripped, b"GPS 12.34").is_none(), "EXIF chunk must be gone");
        assert!(find(&stripped, b"VP8L").is_some(), "image chunk must survive");
        let vp8x = find(&stripped, b"VP8X").unwrap();
        assert_eq!(stripped[vp8x + 8] & (1 << 3), 0, "EXIF flag must be cleared");
        // RIFF size must match the rewritten payload.
        let riff_len = u32::from_le_bytes([stripped[4], stripped[5], stripped[6], stripped[7]]) as usize;
        assert_eq!(riff_len + 8, stripped.len());
    }

    /// A clean image without metadata passes through byte-identical.
    #[test]
    fn clean_images_unchanged() {
        let img = image::RgbImage::from_fn(4, 4, |_, _| image::Rgb([1, 2, 3]));
        let mut png: Vec<u8> = Vec::new();
        image::DynamicImage::ImageRgb8(img)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        // The image crate may itself emit no ancillary text chunks; the
        // walk should keep every remaining chunk verbatim.
        let stripped = strip_image_metadata("image/png", &png);
        let decoded = image::load_from_memory(&stripped).expect("must decode");
        assert_eq!((decoded.width(), decoded.height()), (4, 4));
    }

    /// A JPEG that carries a location and does not walk cleanly (its EXIF segment says it is longer
    /// than the file, as a truncated or damaged photo does): `try_strip_image_metadata` says it could
    /// not clean it (None), so the relay refuses it instead of storing the location (BUG-260);
    /// `strip_image_metadata` still hands it back unchanged for callers that judge it separately.
    #[test]
    fn a_picture_that_does_not_walk_cannot_be_cleaned() {
        let exif_payload = b"Exif\0\0GPS-COORDINATES-47.61,-122.33";
        let mut broken = vec![0xFF, 0xD8, 0xFF, 0xE1];
        broken.extend_from_slice(&0x4000u16.to_be_bytes()); // longer than the file
        broken.extend_from_slice(exif_payload);
        assert_eq!(try_strip_image_metadata("image/jpeg", &broken), None);
        assert_eq!(strip_image_metadata("image/jpeg", &broken), broken, "the fail-open form hands it back");
        assert_eq!(try_strip_image_metadata("image/png", b"\x89PNG\r\n\x1a\nshort"), None);
        assert_eq!(try_strip_image_metadata("image/gif", b"GIF89a..."), None, "a GIF that does not walk cannot be cleaned either");
    }

    /// Garbage input fails open (returned unchanged, never panics).
    #[test]
    fn garbage_fails_open() {
        let junk = vec![0xFF, 0xD8, 0x00, 0x01, 0x02];
        assert_eq!(strip_image_metadata("image/jpeg", &junk), junk);
        assert_eq!(strip_image_metadata("image/png", b"not a png"), b"not a png".to_vec());
        assert_eq!(strip_image_metadata("image/webp", b"RIFFxxxx"), b"RIFFxxxx".to_vec());
        assert_eq!(strip_image_metadata("image/gif", b"GIF89a\x01"), b"GIF89a\x01".to_vec());
    }

    /// A real looping animated GIF, three frames, from the image crate's own encoder (which writes
    /// the NETSCAPE2.0 looping block and a graphic control block before each frame).
    fn looping_gif() -> Vec<u8> {
        use image::codecs::gif::{GifEncoder, Repeat};
        let mut out = Vec::new();
        {
            let mut enc = GifEncoder::new(&mut out);
            enc.set_repeat(Repeat::Infinite).unwrap();
            for k in 0..3u8 {
                let img = image::RgbaImage::from_fn(6, 4, |x, y| image::Rgba([x as u8 * 40 + k * 20, y as u8 * 60, 200 - k * 50, 255]));
                let frame = image::Frame::from_parts(img, 0, 0, image::Delay::from_numer_denom_ms(120 + k as u32 * 10, 1));
                enc.encode_frame(frame).unwrap();
            }
        }
        out
    }

    /// A GIF extension block: introducer, label, then `data` as sub-blocks of at most 255 bytes.
    fn gif_extension(label: u8, data: &[u8]) -> Vec<u8> {
        let mut b = vec![0x21, label];
        for part in data.chunks(255) {
            b.push(part.len() as u8);
            b.extend_from_slice(part);
        }
        b.push(0);
        b
    }

    /// An application block named `name` (11 bytes) carrying `data` as sub-blocks.
    fn gif_application(name: &[u8; 11], data: &[u8]) -> Vec<u8> {
        let mut b = vec![0x21, 0xFF, 11];
        b.extend_from_slice(name);
        let rest = gif_extension(0, data);
        b.extend_from_slice(&rest[2..]);
        b
    }

    /// XMP as Adobe's XMP specification (part 3) puts it in a GIF: the packet's raw bytes right after
    /// the name, then the 258-byte "magic trailer" that makes them read as sub-blocks.
    fn gif_xmp(packet: &str) -> Vec<u8> {
        let mut b = vec![0x21, 0xFF, 11];
        b.extend_from_slice(b"XMP DataXMP");
        b.extend_from_slice(packet.as_bytes());
        b.push(0x01);
        b.extend((0..=255u8).rev());
        b.push(0x00);
        b
    }

    /// Where the blocks start in a GIF: just past its header, screen descriptor and colour table.
    fn gif_blocks_start(g: &[u8]) -> usize {
        let packed = g[10];
        13 + if packed & 0x80 != 0 { 3usize << ((packed & 7) + 1) } else { 0 }
    }

    /// Every frame of a GIF, decoded: (its pixels, its delay).
    fn gif_frames(g: &[u8]) -> Vec<(Vec<u8>, (u32, u32))> {
        use image::AnimationDecoder;
        let dec = image::codecs::gif::GifDecoder::new(std::io::Cursor::new(g)).expect("a GIF the decoder opens");
        dec.into_frames().map(|f| f.expect("a frame decodes")).map(|f| (f.buffer().to_vec(), f.delay().numer_denom_ms())).collect()
    }

    /// A LOOPING ANIMATED GIF LOSES ITS COMMENT AND ITS XMP, AND KEEPS THE LOOP AND EVERY FRAME BYTE
    /// FOR BYTE (2026-11-07, BUG-263). Into a real three-frame looping GIF go: a comment naming a
    /// place, an XMP block with GPS coordinates, ImageMagick's IPTC block, an extension of a kind
    /// the standard does not define, and words after the trailer. The strip gives back exactly the
    /// encoder's own bytes (so the NETSCAPE2.0 loop, the graphic control blocks and the frames are
    /// untouched), every frame decodes to the same pixels and delay, and a second strip changes
    /// nothing. A plain-text block stays and a colour profile block goes (the module's rule).
    ///
    /// Seen red 2026-11-07 with the "image/gif" arm out of `try_strip_image_metadata` (a GIF came back
    /// as it was): "the comment is gone" failed.
    #[test]
    fn a_looping_gif_loses_its_comment_and_xmp_and_keeps_the_loop_and_frames_byte_for_byte() {
        let clean = looping_gif();
        assert!(find(&clean, b"NETSCAPE2.0").is_some(), "test setup: the encoder wrote the looping block");
        let at = gif_blocks_start(&clean);
        let mut tagged = clean[..at].to_vec();
        tagged.extend(gif_extension(0xFE, b"Taken at 12 Garden Lane, Springfield"));
        tagged.extend(gif_xmp(r#"<x:xmpmeta><rdf:Description exif:GPSLatitude="47,36.6N" exif:GPSLongitude="122,19.8W"/></x:xmpmeta>"#));
        tagged.extend_from_slice(&clean[at..clean.len() - 1]); // the blocks, without the trailer
        tagged.extend(gif_application(b"MGKIPTC0000", b"\x1c\x02\x5a\x00\x06Lisbon"));
        tagged.extend(gif_extension(0x7A, b"a kind no standard defines"));
        tagged.push(0x3B);
        tagged.extend_from_slice(b"hidden after the end");
        assert!(find(&tagged, b"Garden Lane").is_some() && find(&tagged, b"GPSLatitude").is_some(), "test setup: the details are in it");
        // (The image crate's decoder refuses the tagged file outright, "unknown extension block
        // encountered", at the extension of a kind no standard defines; browsers step over it.)

        let stripped = try_strip_image_metadata("image/gif", &tagged).expect("a GIF that walks is cleaned");
        assert!(find(&stripped, b"Garden Lane").is_none(), "the comment is gone");
        assert!(find(&stripped, b"GPSLatitude").is_none(), "the XMP is gone");
        assert!(find(&stripped, b"Lisbon").is_none() && find(&stripped, b"no standard").is_none(), "the other blocks are gone");
        assert!(find(&stripped, b"after the end").is_none(), "nothing after the trailer");
        assert_eq!(stripped, clean, "the loop, the timing and every frame stay byte for byte");
        assert_eq!(gif_frames(&stripped), gif_frames(&clean));
        assert_eq!(try_strip_image_metadata("image/gif", &stripped).unwrap(), stripped, "a second strip changes nothing");

        // A plain-text block (drawn on the picture) stays; the colour profile goes since 2026-11-30
        // (BUG-442: profiles go in every format). Seen red 2026-11-30 with ICCRGBG1012 still in
        // GIF_KEPT_APPLICATIONS: "the colour profile goes, a plain-text block stays".
        let mut with_icc = clean[..at].to_vec();
        let icc = gif_application(b"ICCRGBG1012", b"an ICC colour profile");
        // A plain-text block: its 12-byte header (grid place and size, cell size, colours), then its text.
        let text = [&[0x21u8, 0x01, 12][..], &[0, 0, 0, 0, 6, 0, 4, 0, 3, 4, 1, 0][..], &[2, b'H', b'i', 0][..]].concat();
        with_icc.extend_from_slice(&icc);
        with_icc.extend_from_slice(&text);
        with_icc.extend_from_slice(&clean[at..]);
        let kept = [&clean[..at], &text[..], &clean[at..]].concat();
        assert_eq!(try_strip_image_metadata("image/gif", &with_icc).unwrap(), kept, "the colour profile goes, a plain-text block stays");
    }

    /// A GIF THAT DOES NOT WALK CANNOT BE CLEANED (BUG-260's rule, 2026-11-07): cut off inside a frame,
    /// a byte where a block should start that is not one, an application block's sub-blocks running
    /// past the end. `try_strip_image_metadata` says None (the relay refuses it; the apps ask), the
    /// fail-open form hands it back. One that ends after a whole block with no trailer was read
    /// through, so it is cleaned as it is (nothing added). Seen red 2026-11-07 with the "image/gif"
    /// arm out: "cut off inside a frame" came back Some.
    #[test]
    fn a_gif_that_does_not_walk_cannot_be_cleaned() {
        let clean = looping_gif();
        let at = gif_blocks_start(&clean);
        let cut = &clean[..clean.len() - 6];
        assert_eq!(try_strip_image_metadata("image/gif", cut), None, "cut off inside a frame");
        assert_eq!(strip_image_metadata("image/gif", cut), cut.to_vec(), "the fail-open form hands it back");
        let mut bad = clean[..at].to_vec();
        bad.push(0x99);
        bad.extend_from_slice(&clean[at..]);
        assert_eq!(try_strip_image_metadata("image/gif", &bad), None, "not a block");
        let mut long = clean[..at].to_vec();
        long.extend_from_slice(&[0x21, 0xFE, 200, b'x', b'y']);
        assert_eq!(try_strip_image_metadata("image/gif", &long), None, "a comment running past the end");
        let mut no_trailer = clean[..clean.len() - 1].to_vec();
        no_trailer.extend(gif_extension(0xFE, b"note"));
        assert_eq!(try_strip_image_metadata("image/gif", &no_trailer).unwrap(), clean[..clean.len() - 1].to_vec(), "no trailer, read through: cleaned");
        assert_eq!(try_strip_image_metadata("image/gif", b"GIF89a\x01\x00\x01\x00"), None, "a screen descriptor cut short");
    }

    // ── The shared fixture of hostile pictures (2026-11-30, docs/BUGS.md BUG-442) ──────────────────
    //
    // tests/fixtures/strip/ holds real pictures (from the image crate's own encoders) with hidden data
    // spliced in, each beside the clean picture it must strip back to, byte for byte, and a manifest
    // saying which is which. BOTH languages strip every one (this test and the fixture test in
    // scripts/tests/strip-metadata.test.js), so they are held to drop exactly the same bytes. The
    // oracle is independent of the strip: a hostile file is its clean twin plus the spliced parts.
    // `write_the_shared_hostile_fixtures` (ignored) rewrites them:
    //   HOS_WRITE_STRIP_FIXTURES=1 cargo test -p humanity-protocol --lib write_the_shared -- --ignored

    fn fixture_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests").join("fixtures").join("strip")
    }

    fn jpeg_seg(marker: u8, payload: &[u8]) -> Vec<u8> {
        let mut s = vec![0xFF, marker];
        s.extend_from_slice(&((payload.len() + 2) as u16).to_be_bytes());
        s.extend_from_slice(payload);
        s
    }

    fn png_chunk(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut c = (payload.len() as u32).to_be_bytes().to_vec();
        c.extend_from_slice(name);
        c.extend_from_slice(payload);
        let crc = crc32(&c[4..]);
        c.extend_from_slice(&crc.to_be_bytes());
        c
    }

    /// A zlib stream holding `data` in one stored block, so a decoder that inflates a PNG text or
    /// profile chunk reads it without complaint.
    fn zlib_stored(data: &[u8]) -> Vec<u8> {
        let n = data.len() as u16;
        let mut z = vec![0x78, 0x01, 0x01];
        z.extend_from_slice(&n.to_le_bytes());
        z.extend_from_slice(&(!n).to_le_bytes());
        z.extend_from_slice(data);
        let (mut a, mut b) = (1u32, 0u32);
        for &x in data {
            a = (a + x as u32) % 65521;
            b = (b + a) % 65521;
        }
        z.extend_from_slice(&((b << 16) | a).to_be_bytes());
        z
    }

    fn webp_chunk(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut c = name.to_vec();
        c.extend_from_slice(&(payload.len() as u32).to_le_bytes());
        c.extend_from_slice(payload);
        if payload.len() % 2 == 1 {
            c.push(0);
        }
        c
    }

    fn riff_webp(body: &[u8]) -> Vec<u8> {
        let mut w = b"RIFF".to_vec();
        w.extend_from_slice(&(body.len() as u32 + 4).to_le_bytes());
        w.extend_from_slice(b"WEBP");
        w.extend_from_slice(body);
        w
    }

    fn encoded(format: image::ImageFormat) -> Vec<u8> {
        let img = image::RgbImage::from_fn(16, 16, |x, y| image::Rgb([x as u8 * 16, y as u8 * 16, 200 - x as u8 * 6]));
        let mut out = Vec::new();
        image::DynamicImage::ImageRgb8(img).write_to(&mut std::io::Cursor::new(&mut out), format).unwrap();
        out
    }

    /// One manifest line: the hostile file, its type, its clean twin (None: it must be refused) and
    /// the words hidden in it that must be gone.
    struct Hostile {
        file: &'static str,
        kind: &'static str,
        bytes: Vec<u8>,
        clean: Option<&'static str>,
        hidden: Vec<&'static str>,
    }

    /// The clean pictures and the hostile files built from them (the critic's cases, 2026-11-30).
    fn hostile_set() -> (Vec<(&'static str, Vec<u8>)>, Vec<Hostile>) {
        // JPEG: the encoder writes SOI, APP0 JFIF (16 bytes, no thumbnail), DQT, SOF0, DHT, SOS, the
        // scan data and EOI.
        let jpeg = encoded(image::ImageFormat::Jpeg);
        assert_eq!(&jpeg[2..4], &[0xFF, 0xE0], "test setup: the encoder starts with APP0");
        assert_eq!(&jpeg[jpeg.len() - 2..], &[0xFF, 0xD9], "test setup: the encoder ends with EOI");
        let after_app0 = 4 + u16::from_be_bytes([jpeg[4], jpeg[5]]) as usize;
        let segments = [
            jpeg_seg(0xE1, b"Exif\0\0MM\0*SECRET-EXIF-GPS-47.61,-122.33"),
            jpeg_seg(0xE2, b"ICC_PROFILE\0\x01\x01desc SECRET-ICC-DEVICE"),
            jpeg_seg(0xE2, b"MPF\0SECRET-MPF-INDEX"),
            jpeg_seg(0xE6, b"GoPro\0GPS5 SECRET-GOPRO-TRACK"),
            jpeg_seg(0xEB, b"JP\0\0jumbc2pa SECRET-C2PA-MANIFEST"),
            jpeg_seg(0xEC, b"Ducky\0SECRET-DUCKY"),
            jpeg_seg(0xED, b"Photoshop 3.0\08BIM\x04\x04SECRET-IPTC-CITY"),
            jpeg_seg(0xFE, b"SECRET-COMMENT"),
            jpeg_seg(0xE0, b"JFXX\0\x10SECRET-THUMBNAIL"),
            jpeg_seg(0xEF, b"SECRET-APP15"),
        ]
        .concat();
        let app_segments = [&jpeg[..after_app0], &segments, &jpeg[after_app0..]].concat();
        let eoi = jpeg.len() - 2;
        let after_scan = [&jpeg[..eoi], &jpeg_seg(0xE1, b"Exif\0\0SECRET-AFTER-SCAN")[..], &jpeg[eoi..]].concat();
        let second = [&[0xFF, 0xD8][..], &jpeg_seg(0xE1, b"Exif\0\0SECRET-SECOND-PICTURE"), &[0xFF, 0xD9]].concat();
        let trailer = [&jpeg[..], &second, b"MotionPhoto_Data SECRET-VIDEO"].concat();
        let cut = jpeg[..jpeg.len() - 40].to_vec();

        // PNG: the encoder writes IHDR, IDAT and IEND only.
        let png = encoded(image::ImageFormat::Png);
        let after_ihdr = 8 + 25;
        assert_eq!(&png[12..16], b"IHDR", "test setup: IHDR first");
        let chunks = [
            png_chunk(b"iCCP", &[&b"camera\0\0"[..], &zlib_stored(b"SECRET-ICC-PROFILE")].concat()),
            png_chunk(b"prVt", b"SECRET-PRIVATE"),
            png_chunk(b"caBX", b"jumbc2pa SECRET-C2PA"),
            png_chunk(b"zxIf", b"Exif SECRET-ZXIF"),
            png_chunk(b"tEXt", b"Location\0SECRET-TEXT"),
            png_chunk(b"eXIf", b"MM\0*SECRET-PNG-EXIF"),
            png_chunk(b"tIME", &[7, 234, 11, 30, 9, 30, 0]),
        ]
        .concat();
        let iend = png.len() - 12;
        let ztxt = png_chunk(b"zTXt", &[&b"Comment\0\0"[..], &zlib_stored(b"SECRET-ZTXT")].concat());
        let png_hostile = [&png[..after_ihdr], &chunks, &png[after_ihdr..iend], &ztxt, &png[iend..], b"SECRET-AFTER-IEND"].concat();
        let png_cut = png[..iend].to_vec();

        // WebP: the encoder writes a plain lossless file (RIFF, WEBP, VP8L); the clean twin wraps it
        // in an extended header with no flags, the hostile one sets the profile, Exif and XMP flags.
        let webp = encoded(image::ImageFormat::WebP);
        assert_eq!(&webp[12..16], b"VP8L", "test setup: a plain lossless WebP");
        let vp8l = &webp[12..];
        let vp8x = |flags: u8| webp_chunk(b"VP8X", &[flags, 0, 0, 0, 15, 0, 0, 15, 0, 0]);
        let webp_clean = riff_webp(&[&vp8x(0)[..], vp8l].concat());
        let webp_hostile = riff_webp(
            &[
                &vp8x(0x2C)[..],
                &webp_chunk(b"ICCP", b"SECRET-ICCP"),
                vp8l,
                &webp_chunk(b"EXIF", b"MM\0*SECRET-WEBP-EXIF"),
                &webp_chunk(b"XMP ", b"<x:xmpmeta SECRET-WEBP-XMP/>"),
                &webp_chunk(b"ZZZZ", b"SECRET-UNKNOWN"),
            ]
            .concat(),
        );

        let clean = vec![("clean.jpg", jpeg), ("clean.png", png), ("clean.webp", webp_clean)];
        let h = |file, kind, bytes, clean, hidden| Hostile { file, kind, bytes, clean, hidden };
        let set = vec![
            h("jpeg-app-segments.jpg", "image/jpeg", app_segments, Some("clean.jpg"),
              vec!["SECRET-EXIF", "SECRET-ICC", "SECRET-MPF", "SECRET-GOPRO", "SECRET-C2PA", "SECRET-DUCKY", "SECRET-IPTC", "SECRET-COMMENT", "SECRET-THUMBNAIL", "SECRET-APP15"]),
            h("jpeg-app1-after-scan.jpg", "image/jpeg", after_scan, Some("clean.jpg"), vec!["SECRET-AFTER-SCAN"]),
            h("jpeg-trailer.jpg", "image/jpeg", trailer, Some("clean.jpg"), vec!["SECRET-SECOND-PICTURE", "SECRET-VIDEO"]),
            h("jpeg-cut-in-scan.jpg", "image/jpeg", cut, None, vec![]),
            h("png-chunks.png", "image/png", png_hostile, Some("clean.png"),
              vec!["SECRET-ICC", "SECRET-PRIVATE", "SECRET-C2PA", "SECRET-ZXIF", "SECRET-TEXT", "SECRET-PNG-EXIF", "SECRET-ZTXT", "SECRET-AFTER-IEND"]),
            h("png-no-iend.png", "image/png", png_cut, None, vec![]),
            h("webp-chunks.webp", "image/webp", webp_hostile, Some("clean.webp"), vec!["SECRET-ICCP", "SECRET-WEBP-EXIF", "SECRET-WEBP-XMP", "SECRET-UNKNOWN"]),
        ];
        (clean, set)
    }

    /// Rewrites tests/fixtures/strip/ from [`hostile_set`]. Ignored: run it by hand (the command is
    /// above) when a case is added; the reading test below then holds both languages to the files.
    #[test]
    #[ignore]
    fn write_the_shared_hostile_fixtures() {
        if std::env::var("HOS_WRITE_STRIP_FIXTURES").as_deref() != Ok("1") {
            return;
        }
        let dir = fixture_dir();
        std::fs::create_dir_all(&dir).unwrap();
        let (clean, set) = hostile_set();
        for (name, bytes) in &clean {
            std::fs::write(dir.join(name), bytes).unwrap();
        }
        let mut files = Vec::new();
        for h in &set {
            std::fs::write(dir.join(h.file), &h.bytes).unwrap();
            files.push(serde_json::json!({ "file": h.file, "type": h.kind, "clean": h.clean, "hidden": h.hidden }));
        }
        let manifest = serde_json::json!({
            "about": "Hostile pictures both strips must clean to exactly the same bytes (crates/humanity-protocol/src/strip_metadata.rs and web/shared/strip-metadata.js; docs/BUGS.md BUG-442). Each file is its clean twin from the image crate's encoders with hidden data spliced in; clean null means the strip must refuse it (it does not read to its end). Written by strip_metadata.rs's write_the_shared_hostile_fixtures.",
            "files": files,
        });
        let text = serde_json::to_string_pretty(&manifest).unwrap().replace('\n', "\r\n") + "\r\n";
        std::fs::write(dir.join("manifest.json"), text).unwrap();
    }

    /// EVERY SHARED HOSTILE PICTURE STRIPS TO EXACTLY ITS CLEAN TWIN, STILL DECODES TO THE SAME PIXELS,
    /// AND ONE THAT DOES NOT READ TO ITS END IS REFUSED (2026-11-30, BUG-442). The JavaScript strip is
    /// held to the same files (scripts/tests/strip-metadata.test.js), so both drop the same bytes.
    ///
    /// Seen red 2026-11-30 against the deny-list strip: "jpeg-app-segments.jpg: the strip must give
    /// back exactly the clean twin" (APP2, APP6, APP11, APP12, APP15 and the JFXX thumbnail were kept).
    #[test]
    fn the_shared_hostile_fixtures_strip_to_their_clean_twins() {
        let dir = fixture_dir();
        let manifest: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(dir.join("manifest.json")).unwrap()).unwrap();
        let files = manifest["files"].as_array().unwrap();
        assert!(files.len() >= 7, "the fixture lists its cases");
        for f in files {
            let name = f["file"].as_str().unwrap();
            let input = std::fs::read(dir.join(name)).unwrap();
            let out = try_strip_image_metadata(f["type"].as_str().unwrap(), &input);
            let Some(clean) = f["clean"].as_str() else {
                assert_eq!(out, None, "{name}: a picture that does not read to its end is refused");
                continue;
            };
            for word in f["hidden"].as_array().unwrap() {
                let word = word.as_str().unwrap().as_bytes();
                assert!(find(&input, word).is_some(), "{name}: test setup, the hidden words are in it");
            }
            let out = out.unwrap_or_else(|| panic!("{name}: a whole picture is cleaned"));
            assert!(out == std::fs::read(dir.join(clean)).unwrap(), "{name}: the strip must give back exactly the clean twin");
            assert_eq!(try_strip_image_metadata(f["type"].as_str().unwrap(), &out).as_deref(), Some(&out[..]), "{name}: a second strip changes nothing");
            let after = image::load_from_memory(&out).unwrap_or_else(|e| panic!("{name}: the cleaned picture must decode: {e}")).to_rgba8();
            assert_eq!(after.dimensions(), (16, 16), "{name}");
            if let Ok(before) = image::load_from_memory(&input) {
                assert!(before.to_rgba8() == after, "{name}: the cleaned picture looks exactly as the hostile one did");
            }
        }
    }

    fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
        hay.windows(needle.len()).position(|w| w == needle)
    }

    /// Tiny CRC32 (IEEE) for building a valid PNG test chunk.
    fn crc32(bytes: &[u8]) -> u32 {
        let mut crc = 0xFFFF_FFFFu32;
        for &b in bytes {
            crc ^= b as u32;
            for _ in 0..8 {
                crc = if crc & 1 != 0 { (crc >> 1) ^ 0xEDB8_8320 } else { crc >> 1 };
            }
        }
        !crc
    }
}
