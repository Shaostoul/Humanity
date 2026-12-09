//! TIFF and DNG metadata removal, in place (the privacy review, 2026-12-08: TIFF, DNG and camera
//! raw files were sent with where and when they were taken and the camera's serial number, and
//! nothing said so).
//!
//! A TIFF file is a header and a chain of IFDs ("image file directories"): each a count, then that
//! many 12-byte entries (a tag number, a type, a count, and the value itself or where it is), then
//! where the next IFD starts. The picture's own facts (its size, how its pixels are packed and
//! where they are) are entries; so are the camera's make and model, when it was taken, and a
//! pointer to the GPS IFD, which holds where. A DNG (a camera raw file in Adobe's open format, as
//! phones and many cameras write) is a TIFF file with a few more tags, its raw pixels in SubIFDs.
//!
//! HOW, in plain words. Nothing moves: the pixels stay exactly where they are. In each IFD the
//! entries to remove are taken out and the ones kept are written again from the IFD's start, in
//! their order, with the new count and the same pointer to the next IFD after them; the bytes the
//! removed entries leave at the IFD's end, and the values they pointed to, become zeros. Every
//! reader finds a smaller, valid IFD.
//!
//! What is removed, from IFD0, every IFD in its chain, each SubIFD and the Exif IFD:
//! - the GPS IFD (where it was taken): its pointer entry, and the whole IFD and its values zeroed;
//! - when it was taken and changed: DateTime, DateTimeOriginal, DateTimeDigitized, the three
//!   OffsetTime tags and the three SubSecTime tags;
//! - who and which one: the body's and the lens's serial numbers, the DNG CameraSerialNumber, the
//!   camera owner's name, the image's unique id, the DNG RawDataUniqueID, the artist, the
//!   copyright, the computer and the program that made it, the lens's make and model;
//! - text and packed details: the description, the user comment, the five Windows XP text tags,
//!   XMP, IPTC, Photoshop's block, DNGPrivateData (a maker's own notes, copied), the original raw
//!   file's name and its data;
//! - and, except in another maker's raw file (`keep_maker_data`), the make, the model and the
//!   maker's notes. A DNG keeps UniqueCameraModel, which its specification requires (it names the
//!   model, never the one camera). A raw file in a maker's own format (NEF, CR2, ARW and the rest)
//!   needs its maker's notes and its make and model to be decoded, so they stay, and the caller
//!   says it could not be cleaned all the way.
//!
//! Not proven clean, said in `stopped_early`: a BigTIFF (not read), an IFD that runs past the end
//! of the file, a chain longer than any real file has, and a file still holding "Exif" or an XMP
//! packet anywhere after the clean (a preview picture inside it may carry its own details). It
//! never writes outside the data and never panics on any input.

/// The most IFDs one call reads (a DNG has a handful; the cap stops a crafted loop).
const MAX_IFDS: usize = 64;

/// The tags removed from every file.
const REMOVED: [u16; 34] = [
    0x0132, 0x9003, 0x9004, 0x9010, 0x9011, 0x9012, 0x9290, 0x9291, 0x9292, // when
    0xA431, 0xA435, 0xC62F, 0xA430, 0xA420, 0xC65D, 0x013B, 0x8298, 0x013C, 0x0131, 0xA433, 0xA434, // who, which one
    0x010E, 0x9286, 0x9C9B, 0x9C9C, 0x9C9D, 0x9C9E, 0x9C9F, 0x02BC, 0x83BB, 0x8649, 0xC634, 0xC68B, 0xC68C, // text, packed details
];
/// The tags removed unless the file is another maker's raw file: the make, the model, the maker's
/// notes.
const REMOVED_UNLESS_RAW: [u16; 3] = [0x010F, 0x0110, 0x927C];

/// The GPS IFD's pointer, the Exif IFD's, and the SubIFDs'.
const GPS_IFD: u16 = 0x8825;
const EXIF_IFD: u16 = 0x8769;
const SUB_IFDS: u16 = 0x014A;

/// The size of one value of each TIFF type (1 BYTE ... 13 IFD), 0 for an unknown type.
const UNIT: [u64; 14] = [0, 1, 1, 2, 4, 8, 1, 1, 2, 4, 8, 4, 8, 4];

/// What the strip did.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct TiffStrip {
    /// A TIFF header was found and its first IFD read.
    pub walked: bool,
    /// The file has a DNGVersion tag: a DNG.
    pub dng: bool,
    /// Each tag taken out, in the order they were met (the GPS IFD's pointer as 0x8825).
    pub tags_removed: Vec<u16>,
    /// One plain sentence for each place the clean could not vouch for.
    pub stopped_early: Vec<String>,
}

impl TiffStrip {
    /// Something was removed.
    pub fn changed(&self) -> bool {
        !self.tags_removed.is_empty()
    }

    /// Every place this module knows to look was looked at, and nothing it knows of is left.
    pub fn complete(&self) -> bool {
        self.walked && self.stopped_early.is_empty()
    }
}

/// True when these first bytes start a TIFF file (either byte order, classic or BigTIFF).
pub fn is_tiff(b: &[u8]) -> bool {
    b.len() >= 4 && (&b[..4] == b"II*\0" || &b[..4] == b"MM\0*" || &b[..4] == b"II+\0" || &b[..4] == b"MM\0+")
}

/// Which kind of IFD an entry sits in.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Main,
    Exif,
}

/// One IFD as read: where it is, its entries, and which of them go.
struct Ifd {
    at: usize,
    count: usize,
    /// For each entry: its 12 bytes' position, and whether it goes.
    entries: Vec<(usize, bool)>,
}

struct Reader<'a> {
    b: &'a [u8],
    little: bool,
}

impl Reader<'_> {
    fn u16(&self, i: usize) -> Option<u64> {
        let x = self.b.get(i..i.checked_add(2)?)?;
        Some(if self.little { u16::from_le_bytes([x[0], x[1]]) } else { u16::from_be_bytes([x[0], x[1]]) } as u64)
    }
    fn u32(&self, i: usize) -> Option<u64> {
        let x = self.b.get(i..i.checked_add(4)?)?;
        let a = [x[0], x[1], x[2], x[3]];
        Some(if self.little { u32::from_le_bytes(a) } else { u32::from_be_bytes(a) } as u64)
    }
    /// Where an entry's value is and how long, when it lies inside the data; for a value of four
    /// bytes or fewer, inside the entry itself.
    fn value(&self, e: usize) -> Option<(usize, usize)> {
        let ty = self.u16(e + 2)? as usize;
        let n = self.u32(e + 4)?;
        let len = UNIT.get(ty).copied().unwrap_or(0).checked_mul(n)?;
        if len <= 4 {
            return Some((e + 8, len as usize));
        }
        let at = self.u32(e + 8)? as usize;
        let end = at.checked_add(len as usize)?;
        (end <= self.b.len()).then_some((at, len as usize))
    }
}

/// Remove where and when the picture was taken and who and which camera took it from the TIFF or
/// DNG held in `data`, in place (the data keeps its length). `keep_maker_data`: the file is
/// another maker's raw format (NEF, CR2, ARW...), whose make, model and maker's notes stay.
pub fn strip_tiff_metadata_in_buffer(data: &mut [u8], keep_maker_data: bool) -> TiffStrip {
    let mut out = TiffStrip::default();
    if data.len() < 8 || !is_tiff(data) {
        return out;
    }
    let little = data[0] == b'I';
    if data[2..4] != [42, 0] && data[2..4] != [0, 42] {
        out.stopped_early.push("a BigTIFF file is not read by this app".to_string());
        return out;
    }

    // Step 1, read only: every IFD, which entries go, and the GPS IFDs to empty.
    let (ifds, gps) = {
        let r = Reader { b: data, little };
        let mut ifds: Vec<Ifd> = Vec::new();
        let mut gps: Vec<usize> = Vec::new();
        let mut queue: Vec<(usize, Kind)> = vec![(r.u32(4).unwrap_or(0) as usize, Kind::Main)];
        let mut seen: Vec<usize> = Vec::new();
        while let Some((at, kind)) = queue.pop() {
            if at == 0 || seen.contains(&at) {
                continue;
            }
            if seen.len() >= MAX_IFDS {
                out.stopped_early.push(format!("stopped after reading {MAX_IFDS} IFDs, more than any real file has"));
                break;
            }
            seen.push(at);
            let Some(count) = r.u16(at) else {
                out.stopped_early.push(format!("the IFD at byte {at} lies past the end of the file"));
                continue;
            };
            let count = count as usize;
            if at + 2 + 12 * count + 4 > data.len() {
                out.stopped_early.push(format!("the IFD at byte {at} runs past the end of the file"));
                continue;
            }
            out.walked = true;
            let mut entries = Vec::with_capacity(count);
            for k in 0..count {
                let e = at + 2 + 12 * k;
                let tag = r.u16(e).unwrap_or(0) as u16;
                if tag == 0xC612 {
                    out.dng = true;
                }
                match tag {
                    EXIF_IFD => queue.push((r.u32(e + 8).unwrap_or(0) as usize, Kind::Exif)),
                    GPS_IFD => gps.push(r.u32(e + 8).unwrap_or(0) as usize),
                    SUB_IFDS if kind == Kind::Main => {
                        if let Some((v, len)) = r.value(e) {
                            for i in (0..len / 4).rev() {
                                queue.push((r.u32(v + 4 * i).unwrap_or(0) as usize, Kind::Main));
                            }
                        }
                    }
                    _ => {}
                }
                let goes = tag == GPS_IFD || REMOVED.contains(&tag) || (!keep_maker_data && REMOVED_UNLESS_RAW.contains(&tag));
                entries.push((e, goes));
            }
            if kind == Kind::Main {
                if let Some(next) = r.u32(at + 2 + 12 * count) {
                    queue.push((next as usize, Kind::Main));
                }
            }
            ifds.push(Ifd { at, count, entries });
        }
        (ifds, gps)
    };

    // What must never be zeroed: every IFD itself, and every value an entry kept points to.
    let r = Reader { b: data, little };
    let mut keep: Vec<(usize, usize)> = ifds.iter().map(|d| (d.at, 2 + 12 * d.count + 4)).collect();
    let mut wipe: Vec<(usize, usize)> = Vec::new();
    for d in &ifds {
        for &(e, goes) in &d.entries {
            if let Some((v, len)) = r.value(e) {
                if v != e + 8 {
                    if goes {
                        wipe.push((v, len));
                    } else {
                        keep.push((v, len));
                    }
                }
            }
        }
    }
    // Each GPS IFD: the whole IFD and every value its entries point to.
    let mut gps_ifds: Vec<(usize, usize)> = Vec::new();
    for &at in &gps {
        // A pointer of 0 points nowhere; one past the end has nothing there to remove.
        let Some(count) = r.u16(at).filter(|_| at != 0) else { continue };
        let size = 2 + 12 * count as usize + 4;
        if at + size > data.len() {
            out.stopped_early.push(format!("the GPS IFD at byte {at} runs past the end of the file"));
            continue;
        }
        gps_ifds.push((at, size));
        for k in 0..count as usize {
            if let Some((v, len)) = r.value(at + 2 + 12 * k) {
                if v != at + 2 + 12 * k + 8 {
                    wipe.push((v, len));
                }
            }
        }
    }
    let tags_removed: Vec<u16> =
        ifds.iter().flat_map(|d| d.entries.iter().filter(|(_, g)| *g).map(|&(e, _)| r.u16(e).unwrap_or(0) as u16)).collect();
    let overlaps = |(a, n): (usize, usize), list: &[(usize, usize)]| list.iter().any(|&(b, m)| a < b + m && b < a + n);

    // Step 2: write. The values of what goes, then the GPS IFDs, then each IFD with what it keeps.
    for &w in &wipe {
        if !overlaps(w, &keep) {
            data[w.0..w.0 + w.1].fill(0);
        }
    }
    for &g in &gps_ifds {
        if !overlaps(g, &keep) {
            data[g.0..g.0 + g.1].fill(0);
        }
    }
    for d in &ifds {
        if !d.entries.iter().any(|(_, g)| *g) {
            continue;
        }
        let kept: Vec<[u8; 12]> = d.entries.iter().filter(|(_, g)| !*g).map(|&(e, _)| data[e..e + 12].try_into().unwrap_or([0; 12])).collect();
        let next: [u8; 4] = data[d.at + 2 + 12 * d.count..d.at + 2 + 12 * d.count + 4].try_into().unwrap_or([0; 4]);
        let n = kept.len() as u16;
        data[d.at..d.at + 2].copy_from_slice(&if little { n.to_le_bytes() } else { n.to_be_bytes() });
        let mut at = d.at + 2;
        for k in &kept {
            data[at..at + 12].copy_from_slice(k);
            at += 12;
        }
        data[at..at + 4].copy_from_slice(&next);
        data[at + 4..d.at + 2 + 12 * d.count + 4].fill(0);
    }
    out.tags_removed = tags_removed;

    // Anything that still says Exif, or holds an XMP packet (a preview picture inside the file),
    // is not vouched for.
    if out.walked && (find(data, b"Exif\0\0") || find(data, b"<x:xmpmeta") || find(data, b"http://ns.adobe.com/xap/1.0/")) {
        out.stopped_early.push("a picture inside the file still carries its own details".to_string());
    }
    out
}

fn find(hay: &[u8], needle: &[u8]) -> bool {
    hay.windows(needle.len()).any(|w| w == needle)
}

#[cfg(test)]
#[path = "strip_tiff_metadata_tests.rs"]
mod tests;
