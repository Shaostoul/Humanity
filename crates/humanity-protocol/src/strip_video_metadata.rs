//! Video metadata removal, in place (privacy hardening, 2026-10-11; WebM, Matroska and the
//! movie headers' dates since the privacy review of 2026-12-08).
//!
//! A phone video carries where it was filmed. Apple phones write the place
//! into QuickTime metadata (a `meta` box inside `moov`, under the key
//! `com.apple.quicktime.location.ISO6709`, beside the make, model and
//! software); Android phones and many cameras write a `©xyz` entry inside
//! `moov/udta`; 3GPP files use a `loci` box inside `udta`; and editing
//! tools put XMP (which can carry GPS) in a top-level `uuid` box. Pictures
//! have been stripped since 2026-08-23 (`strip_metadata.rs`); this module
//! does the same job for MP4, MOV and 3GP video, and for WebM and Matroska.
//!
//! HOW, in plain words. An MP4 file is a row of "boxes" (Apple calls them
//! atoms). Each starts with an 8-byte header: a 4-byte size and a 4-byte
//! name such as `moov` (the movie's index) or `mdat` (the pictures and
//! sound themselves). Some boxes hold other boxes. Cutting a box out would
//! move every byte after it, and the index (`stco`/`co64` inside `moov`)
//! records the exact byte position of every chunk of frames, so when the
//! index comes before the frames, removing anything from it breaks
//! playback. So nothing is removed. Instead each metadata box is
//! NEUTRALISED where it stands: its name is changed to `free` (the
//! standard name for "empty space, skip me") and everything inside it is
//! overwritten with zero bytes. The file keeps its exact size, nothing
//! moves, and every player already skips a `free` box. No re-encoding, so
//! the picture and sound are untouched.
//!
//! What is neutralised in the MP4 family:
//! - every `udta` (user data) and `meta` box directly inside `moov`, and
//!   directly inside each `trak` (one track) in `moov`;
//! - every XMP `uuid` box at the top level, directly inside `moov`, directly
//!   inside each `trak` and directly inside each track's `mdia`;
//! - a top-level `meta` box, but only in a file that also has a `moov`.
//!   A HEIF or AVIF still picture shares this file format and keeps the
//!   picture itself in its top-level `meta`, so a file with no movie in it
//!   is never touched there;
//! - a top-level `prft` box (the wall-clock time a live encoder made a part
//!   of the file).
//!
//! What is set to zero where it stands (2026-12-08), the box keeping its
//! name: the creation and modification times (when it was filmed and last
//! changed) in the movie header `mvhd`, in each track header `tkhd` and in
//! each media header `mdhd` (inside the track's `mdia`), 32-bit or 64-bit
//! by the box's version, only when they are not zero already. A zero time
//! means "not known" to every player; the time scale and the duration that
//! playback needs, beside them, are untouched.
//!
//! What is never touched: `mdat`, the rest of `mvhd`, `tkhd` and `mdhd`,
//! `edts`, `minf` and every other box. The walk reads box headers (and the
//! few bytes of a version and two times) and seeks past everything else, so
//! even a file of many gigabytes costs a few dozen small reads: the work
//! grows with the metadata, not the file.
//!
//! WEBM AND MATROSKA (2026-12-08) are a different format, EBML: a row of
//! elements, each an id, a size and its data. Their dates and names sit in
//! the Segment's `Info` (`DateUTC`, when it was made; a `Title`; the file
//! names `SegmentFilename`, `PrevFilename` and `NextFilename`; and the names
//! of the programs that wrote it, `MuxingApp` and `WritingApp`, which may say
//! the computer or phone) and in `Tags` (where a recording's place and date
//! are written). The optional ones become a `Void` element (EBML's own "skip
//! me") of exactly their length, and the two program names, which the format
//! requires, are blanked to zeros, which read as an empty name; a `CRC-32` in
//! `Info` (no longer right once something in it changed) becomes a Void too.
//! The clusters (the frames) and the tracks are only stepped over. A live
//! recording (a browser's or a phone's) writes its Segment and Clusters with
//! no size; such a Cluster is walked by its children's headers to find
//! where it ends, so `Tags` written after the last one are still found.
//!
//! Broken files. If a box claims a size under 8, or a size that runs past
//! the end of the box holding it (or past the end of the file), the walk
//! stops at that level, keeps everything already neutralised, and says so
//! in `VideoStrip::stopped_early`. Boxes after the broken one at that
//! level cannot be found (nobody can know where the next one starts), so
//! the caller should read a report with `stopped_early` entries as "made
//! better, not proven clean". In WebM an element running past its parent's
//! end is read as far as the data goes (a recording that stopped, a
//! download that did not finish), and said the same way. It never writes
//! outside the file and never panics on any input. This differs from the
//! picture strip, which falls back to the original bytes on trouble: here
//! the original is the leak, and every neutralised box is a strict
//! improvement on it.
//!
//! Neither an MP4 nor a WebM (anything else): the file is never opened for
//! writing and is reported as left untouched; nor is a file with nothing to
//! remove ([`survey_video_file`] says what would be done without writing).

use std::fs::{File, OpenOptions};
use std::io::{self, Cursor, Read, Seek, SeekFrom, Write};
use std::path::Path;

/// The 16-byte id that Adobe's XMP specification gives the `uuid` box
/// carrying XMP in an MP4 file: BE7ACFCB-97A9-42E8-9C71-999491E3AFAC.
pub const XMP_UUID: [u8; 16] = [
    0xBE, 0x7A, 0xCF, 0xCB, 0x97, 0xA9, 0x42, 0xE8, 0x9C, 0x71, 0x99, 0x94, 0x91, 0xE3, 0xAF, 0xAC,
];

/// The first four bytes of every WebM and Matroska file (the EBML magic).
const EBML_MAGIC: [u8; 4] = [0x1A, 0x45, 0xDF, 0xA3];

/// The most box (or element) headers one call will read. A phone video has
/// a few dozen at the levels walked here, a long fragmented stream some tens
/// of thousands, a long live WebM a few hundred thousand (each frame of a
/// Cluster with no size is one). The cap only stops a crafted file made of
/// millions of tiny empty boxes from keeping the relay busy.
const MAX_BOXES: u32 = 1_000_000;

/// Zero bytes are written in pieces of this size, so a big metadata box
/// (cover art, a thumbnail) never needs a big buffer.
const ZERO_CHUNK: usize = 64 * 1024;

/// What kind of file the strip found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VideoKind {
    /// MP4, MOV, 3GP and the rest of the ISO base media family (the file
    /// starts with an `ftyp` box): its boxes were walked.
    Mp4Family,
    /// WebM or Matroska (the file starts with the EBML magic): its elements
    /// were walked.
    Matroska,
    /// Anything else, or too short to tell: left untouched.
    Other,
}

/// One box (or WebM element) that was neutralised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NeutralisedBox {
    /// Where it sat: "moov/udta", "moov/meta", "moov/trak/udta",
    /// "moov/trak/meta", "uuid(xmp)", "moov/uuid(xmp)",
    /// "moov/trak/uuid(xmp)", "moov/trak/mdia/uuid(xmp)", "meta" (a
    /// top-level meta box) or "prft", renamed `free`; in WebM "Info/DateUTC",
    /// "Info/Title", "Info/SegmentFilename", "Info/PrevFilename",
    /// "Info/NextFilename", "Info/CRC-32" or "Tags", made a Void element.
    pub path: String,
    /// Byte position of the box's first byte in the file.
    pub offset: u64,
    /// The box's whole size in bytes, its header included.
    pub size: u64,
}

/// One field set to zero where it stands, its box or element keeping its
/// name and size (2026-12-08).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ZeroedField {
    /// Where it sat: "moov/mvhd", "moov/trak/tkhd" or "moov/trak/mdia/mdhd"
    /// (the creation and modification times), "Info/MuxingApp" or
    /// "Info/WritingApp" (the programs' names).
    pub path: String,
    /// Byte position of its first byte in the file.
    pub offset: u64,
    /// How many bytes were set to zero.
    pub len: u64,
}

/// What `strip_video_metadata_in_place` did to one file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VideoStrip {
    /// What kind of file it was. Only `Mp4Family` and `Matroska` files are
    /// ever changed.
    pub kind: VideoKind,
    /// True when the movie itself was found and walked: a `moov` box in the
    /// MP4 family, a Segment in WebM. False for a still picture in the MP4
    /// format (HEIF, AVIF) and for a file cut off before its movie.
    pub found_moov: bool,
    /// Every box that was renamed `free` and filled with zeros (and every
    /// WebM element made a Void), in file order. Empty when nothing needed
    /// doing.
    pub neutralised: Vec<NeutralisedBox>,
    /// Every field set to zero where it stands, in file order.
    pub fields_zeroed: Vec<ZeroedField>,
    /// How many bytes were overwritten with zeros (box contents and zeroed
    /// fields, not the renamed letters of each header or a Void's header).
    pub bytes_zeroed: u64,
    /// One plain sentence for each place the walk had to stop early
    /// because a box size made no sense. Empty for a well-formed file.
    pub stopped_early: Vec<String>,
}

impl VideoStrip {
    /// The report for a file that was not walked at all.
    fn left_untouched(kind: VideoKind) -> Self {
        VideoStrip { kind, found_moov: false, neutralised: Vec::new(), fields_zeroed: Vec::new(), bytes_zeroed: 0, stopped_early: Vec::new() }
    }

    /// True when at least one box was neutralised or one field zeroed (the
    /// file was changed).
    pub fn changed(&self) -> bool {
        !self.neutralised.is_empty() || !self.fields_zeroed.is_empty()
    }

    /// True when this was a movie whose whole box structure walked cleanly,
    /// so every place this module knows to look was looked at.
    pub fn complete(&self) -> bool {
        matches!(self.kind, VideoKind::Mp4Family | VideoKind::Matroska) && self.found_moov && self.stopped_early.is_empty()
    }

    /// Just the paths of the neutralised boxes, for logs and tests.
    pub fn paths(&self) -> Vec<&str> {
        self.neutralised.iter().map(|b| b.path.as_str()).collect()
    }
}

/// True when these first bytes of a file start an MP4-family file: the
/// first box is an `ftyp` box with a usable size. Eight bytes are enough.
/// (HEIF and AVIF still pictures also start this way; the strip leaves
/// their pictures alone, see the module notes.)
pub fn is_mp4_family(first_bytes: &[u8]) -> bool {
    if first_bytes.len() < 8 || &first_bytes[4..8] != b"ftyp" {
        return false;
    }
    let size = u32::from_be_bytes([first_bytes[0], first_bytes[1], first_bytes[2], first_bytes[3]]);
    // 1 means a 64-bit size follows, 8 or more is an ordinary size. 0 would
    // mean "this ftyp box is the whole file", and 2 to 7 cannot even hold
    // the header, so neither starts a real video.
    size == 1 || size >= 8
}

/// Decide what kind of file these first bytes start.
fn sniff(first_bytes: &[u8]) -> VideoKind {
    if first_bytes.len() >= 4 && first_bytes[..4] == EBML_MAGIC {
        VideoKind::Matroska
    } else if is_mp4_family(first_bytes) {
        VideoKind::Mp4Family
    } else {
        VideoKind::Other
    }
}

/// Remove location and other personal metadata from the MP4, MOV, 3GP,
/// WebM or Matroska file at `path`, in place, without changing its size or
/// re-encoding it. See the module notes for exactly what is done.
///
/// Returns an error only when the file cannot be opened, read or written.
/// The walk runs on a read-only handle first, so a file of another kind, or
/// one with nothing to remove, is never opened for writing at all; a broken
/// one is walked as far as it makes sense and the report says where it
/// stopped.
pub fn strip_video_metadata_in_place(path: &Path) -> io::Result<VideoStrip> {
    let planned = {
        let mut file = File::open(path)?;
        let len = file.metadata()?.len();
        plan(&mut file, len)?
    };
    if planned.plans.is_empty() {
        return Ok(planned.report());
    }
    // Opening for reading and writing never shortens or grows the file.
    let mut file = OpenOptions::new().read(true).write(true).open(path)?;
    // The zeros reach the disk before any header is rewritten (see `apply`).
    let report = apply(&mut file, planned, |f| f.sync_all())?;
    // Make sure every change is on the disk before anyone serves the file.
    file.sync_all()?;
    Ok(report)
}

/// The same work on a video held in memory (an upload not yet written to
/// disk). The buffer keeps its length; it cannot grow.
pub fn strip_video_metadata_in_buffer(data: &mut [u8]) -> io::Result<VideoStrip> {
    let len = data.len() as u64;
    let planned = plan(&mut Cursor::new(&*data), len)?;
    if planned.plans.is_empty() {
        return Ok(planned.report());
    }
    apply(&mut Cursor::new(data), planned, |_| Ok(()))
}

/// What [`strip_video_metadata_in_place`] would do to the file at `path`,
/// without writing a byte (it is opened read-only): the same report, as if
/// the work were done. The desktop's attach step reads a big video this way,
/// and decides by it whether a cleaned copy is needed at all.
pub fn survey_video_file(path: &Path) -> io::Result<VideoStrip> {
    let mut file = File::open(path)?;
    let len = file.metadata()?.len();
    Ok(plan(&mut file, len)?.report())
}

/// Fill `buf` from the reader, stopping early only at the end of the data.
fn read_up_to<R: Read>(reader: &mut R, buf: &mut [u8]) -> io::Result<usize> {
    let mut got = 0;
    while got < buf.len() {
        match reader.read(&mut buf[got..]) {
            Ok(0) => break,
            Ok(n) => got += n,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) => return Err(e),
        }
    }
    Ok(got)
}

/// What one planned change does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Action {
    /// Zero the box's contents, then rename it `free`.
    Free,
    /// Zero the bytes from `body_start` to `end` (`offset` is `body_start`).
    Zero,
    /// Zero the element's data, then write a Void element's header over its
    /// own (and zeros up to where its data began).
    Void,
}

/// One planned change.
pub(crate) struct Plan {
    pub(crate) path: String,
    pub(crate) offset: u64,
    pub(crate) body_start: u64,
    pub(crate) end: u64,
    pub(crate) action: Action,
}

impl Plan {
    fn new(path: String, b: &BoxHeader) -> Self {
        Plan { path, offset: b.start, body_start: b.body_start, end: b.end, action: Action::Free }
    }

    /// The header a Void plan writes over the element's own.
    fn void_header(&self) -> Vec<u8> {
        void_header(self.end - self.offset)
    }

    /// True when the plan lies wholly inside data `len` long and its header
    /// fits where it goes: the second lock on the same door, never write
    /// outside the file.
    fn fits(&self, len: u64) -> bool {
        let inside = self.end <= len && self.offset <= self.body_start && self.body_start <= self.end;
        inside
            && match self.action {
                Action::Free => self.offset + 8 <= self.body_start,
                Action::Zero => self.offset == self.body_start,
                Action::Void => self.end - self.offset >= 2 && self.offset + self.void_header().len() as u64 <= self.body_start,
            }
    }
}

/// The header of a Void element (id 0xEC) that is `total` bytes long in all
/// (at least 2): its id, then the size of the rest in the fewest bytes that
/// can say it. It is never longer than the header of the element it
/// replaces (that one held an id and a size for less data).
fn void_header(total: u64) -> Vec<u8> {
    for w in 1..=8u32 {
        let Some(data) = total.checked_sub(1 + w as u64) else { break };
        if data < (1u64 << (7 * w)) - 1 {
            let v = data | (1u64 << (7 * w));
            let mut h = vec![0xEC];
            h.extend_from_slice(&v.to_be_bytes()[8 - w as usize..]);
            return h;
        }
    }
    vec![0xEC, 0x80]
}

/// The walk's answer: the kind, whether the movie was found, the changes to
/// make (in file order) and where the walk had to stop.
pub(crate) struct Planned {
    pub(crate) kind: VideoKind,
    pub(crate) found_moov: bool,
    pub(crate) plans: Vec<Plan>,
    pub(crate) stopped_early: Vec<String>,
}

impl Planned {
    /// The report the plans make once done (nothing is written here).
    fn report(&self) -> VideoStrip {
        let mut r = VideoStrip { stopped_early: self.stopped_early.clone(), found_moov: self.found_moov, ..VideoStrip::left_untouched(self.kind) };
        for p in &self.plans {
            match p.action {
                Action::Free => {
                    r.bytes_zeroed += p.end - p.body_start;
                    r.neutralised.push(NeutralisedBox { path: p.path.clone(), offset: p.offset, size: p.end - p.offset });
                }
                Action::Zero => {
                    r.bytes_zeroed += p.end - p.body_start;
                    r.fields_zeroed.push(ZeroedField { path: p.path.clone(), offset: p.offset, len: p.end - p.offset });
                }
                Action::Void => {
                    r.bytes_zeroed += p.end - p.offset - p.void_header().len() as u64;
                    r.neutralised.push(NeutralisedBox { path: p.path.clone(), offset: p.offset, size: p.end - p.offset });
                }
            }
        }
        r
    }
}

/// Step 1: walk the box (or element) headers and list what to change.
/// Nothing is written during the walk, so a decision that depends on the
/// whole file (a top-level meta only counts in a file with a movie) can be
/// made before the first byte changes, and a file with nothing to change is
/// never written at all.
pub(crate) fn plan<F: Read + Seek>(f: &mut F, len: u64) -> io::Result<Planned> {
    f.seek(SeekFrom::Start(0))?;
    let mut first = [0u8; 8];
    let got = read_up_to(f, &mut first)?;
    let kind = sniff(&first[..got]);
    if kind == VideoKind::Other {
        return Ok(Planned { kind, found_moov: false, plans: Vec::new(), stopped_early: Vec::new() });
    }
    let mut walk = Walk { f, boxes_read: 0, found_moov: false, plans: Vec::new(), top_meta: Vec::new(), stopped_early: Vec::new() };
    if kind == VideoKind::Mp4Family {
        walk.level(0, len, Level::Top)?;
    } else {
        walk.ebml_top(len)?;
    }
    let Walk { found_moov, mut plans, top_meta, stopped_early, .. } = walk;
    if found_moov {
        plans.extend(top_meta);
    }
    plans.sort_by_key(|p| p.offset);
    // The walk only plans what lies wholly inside the data. This is a second
    // lock on the same door: never write outside the file.
    plans.retain(|p| p.fits(len));
    Ok(Planned { kind, found_moov, plans, stopped_early })
}

/// Steps 2 and 3, on anything that can be written and moved around in: a
/// file on disk, or bytes in memory. `sync` makes what was written so far
/// durable (`File::sync_all` for a file; nothing for memory). It runs
/// between zeroing and renaming: every planned box is zeroed and synced
/// FIRST, and only then renamed `free` (or given a Void's header). In the
/// other order a crash between the two left a box already called `free` with
/// the place still inside it, and a second run skips `free` boxes, so the
/// file would be stored with its location (review, 2026-10-11). In this
/// order a crash leaves a box with its old name and zeros inside, which the
/// next run plans and finishes.
fn apply<F: Write + Seek>(f: &mut F, planned: Planned, mut sync: impl FnMut(&mut F) -> io::Result<()>) -> io::Result<VideoStrip> {
    let report = planned.report();
    for p in &planned.plans {
        write_zeros(f, p.body_start, p.end)?;
    }
    f.flush()?;
    sync(f)?;
    for p in &planned.plans {
        match p.action {
            // The name sits after the 4-byte size, whichever size form is used.
            Action::Free => {
                f.seek(SeekFrom::Start(p.offset + 4))?;
                f.write_all(b"free")?;
            }
            Action::Zero => {}
            Action::Void => {
                let h = p.void_header();
                f.seek(SeekFrom::Start(p.offset))?;
                f.write_all(&h)?;
                write_zeros(f, p.offset + h.len() as u64, p.body_start)?;
            }
        }
    }
    f.flush()?;
    Ok(report)
}

/// Overwrite the bytes from `from` up to (not including) `to` with zeros.
fn write_zeros<F: Write + Seek>(f: &mut F, from: u64, to: u64) -> io::Result<()> {
    static ZEROS: [u8; ZERO_CHUNK] = [0; ZERO_CHUNK];
    f.seek(SeekFrom::Start(from))?;
    let mut left = to - from;
    while left > 0 {
        let n = left.min(ZERO_CHUNK as u64) as usize;
        f.write_all(&ZEROS[..n])?;
        left -= n as u64;
    }
    Ok(())
}

/// Which level of the box tree the walk is on. Only four are ever walked:
/// the top of the file, the inside of `moov`, the inside of each `trak` in
/// `moov`, and the inside of each track's `mdia`. Nothing deeper is read, so
/// the recursion can never go deeper than this however the file is built.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Level {
    Top,
    Moov,
    Trak,
    Mdia,
}

impl Level {
    /// What goes in front of a box name to make its reported path.
    fn prefix(self) -> &'static str {
        match self {
            Level::Top => "",
            Level::Moov => "moov/",
            Level::Trak => "moov/trak/",
            Level::Mdia => "moov/trak/mdia/",
        }
    }

    /// The level in plain words, for the stopped-early sentences.
    fn name(self) -> &'static str {
        match self {
            Level::Top => "the top level of the file",
            Level::Moov => "moov",
            Level::Trak => "a moov/trak",
            Level::Mdia => "a moov/trak/mdia",
        }
    }
}

/// One box header as read from the file.
struct BoxHeader {
    /// The box's 4-letter name.
    name: [u8; 4],
    /// Where the box starts.
    start: u64,
    /// Where its contents start: 8 bytes in, or 16 with a 64-bit size.
    body_start: u64,
    /// The first byte after the box.
    end: u64,
}

/// What reading a header found.
enum Header {
    /// A box that fits inside its level.
    Box(BoxHeader),
    /// Fewer than 8 bytes left at this level: too small to hold a box, so
    /// nothing can hide there. (QuickTime even ends some lists with four
    /// zero bytes.) The level is simply finished.
    NoRoom,
    /// A size that makes no sense. The sentence says why.
    Bad(String),
}

// ── WebM and Matroska (EBML) ─────────────────────────────────────────────

/// The element ids the walk acts on (as written, their length marker kept).
const EBML_HEADER: u32 = 0x1A45_DFA3;
const SEGMENT: u32 = 0x1853_8067;
const CLUSTER: u32 = 0x1F43_B675;
const INFO: u32 = 0x1549_A966;
const TAGS: u32 = 0x1254_C367;
/// The Segment's other children: one of these (or a new EBML header) ends a
/// Cluster that has no size.
const SEGMENT_CHILDREN: [u32; 8] = [0x114D_9B74, INFO, 0x1654_AE6B, CLUSTER, 0x1C53_BB6B, 0x1941_A469, 0x1043_A770, TAGS];

/// The Info children that become a Void, with their names.
const INFO_VOIDED: [(u32, &str); 6] = [
    (0xBF, "CRC-32"),
    (0x4461, "DateUTC"),
    (0x7BA9, "Title"),
    (0x7384, "SegmentFilename"),
    (0x3C_83AB, "PrevFilename"),
    (0x3E_83BB, "NextFilename"),
];
/// The Info children (required ones) whose text is blanked to zeros.
const INFO_BLANKED: [(u32, &str); 2] = [(0x4D80, "MuxingApp"), (0x5741, "WritingApp")];

/// One element header as read from the file.
struct ElHeader {
    id: u32,
    start: u64,
    data_start: u64,
    /// The data's size, or None for "unknown" (all ones).
    size: Option<u64>,
}

/// What reading an element header found.
enum El {
    At(ElHeader),
    /// The level's end was reached exactly.
    End,
    /// An id or a size that makes no sense. The sentence says why.
    Bad(String),
}

/// The walk's state while it reads the box headers.
struct Walk<'a, F> {
    f: &'a mut F,
    boxes_read: u32,
    found_moov: bool,
    /// Changes to make, whatever else the file holds.
    plans: Vec<Plan>,
    /// Top-level meta boxes: neutralised only if the file has a moov.
    top_meta: Vec<Plan>,
    stopped_early: Vec<String>,
}

impl<F: Read + Seek> Walk<'_, F> {
    /// Count one header read; false (said in `stopped_early`) past the cap.
    fn one_more(&mut self) -> bool {
        if self.boxes_read >= MAX_BOXES {
            self.stopped_early.push(format!("stopped after reading {MAX_BOXES} box headers, more than any real video has"));
            return false;
        }
        self.boxes_read += 1;
        true
    }

    /// Walk the boxes lying between `start` and `end` at one level.
    fn level(&mut self, start: u64, end: u64, level: Level) -> io::Result<()> {
        let mut pos = start;
        while pos < end {
            if !self.one_more() {
                return Ok(());
            }
            let b = match self.header(pos, end, level)? {
                Header::Box(b) => b,
                Header::NoRoom => return Ok(()),
                Header::Bad(why) => {
                    // Nobody can know where the next box at this level
                    // starts, so this level ends here. The level above
                    // carries on: its own sizes are still good.
                    self.stopped_early.push(why);
                    return Ok(());
                }
            };

            let path = |name: &str| format!("{}{}", level.prefix(), name);
            match (level, &b.name) {
                // The movie: look inside it.
                (Level::Top, b"moov") => {
                    self.found_moov = true;
                    self.level(b.body_start, b.end, Level::Moov)?;
                }
                // One track, and its media: look inside them too.
                (Level::Moov, b"trak") => self.level(b.body_start, b.end, Level::Trak)?,
                (Level::Trak, b"mdia") => self.level(b.body_start, b.end, Level::Mdia)?,
                // A top-level meta: only if the file turns out to hold a movie.
                (Level::Top, b"meta") => self.top_meta.push(Plan::new(path("meta"), &b)),
                // The wall-clock time a live encoder made this part of the file.
                (Level::Top, b"prft") => self.plans.push(Plan::new(path("prft"), &b)),
                // User data and metadata of the movie and of each track.
                (Level::Moov | Level::Trak, b"udta") => self.plans.push(Plan::new(path("udta"), &b)),
                (Level::Moov | Level::Trak, b"meta") => self.plans.push(Plan::new(path("meta"), &b)),
                // When it was filmed and last changed: the movie's, each
                // track's and each track's media's header.
                (Level::Moov, b"mvhd") | (Level::Trak, b"tkhd") | (Level::Mdia, b"mdhd") => self.times(&b, path(&show_name(&b.name)))?,
                // A uuid box is only ours when it is the XMP one; any other
                // uuid (360-degree video settings, a camera maker's data)
                // may be needed and is left alone.
                (_, b"uuid") => {
                    if self.is_xmp(&b)? {
                        self.plans.push(Plan::new(path("uuid(xmp)"), &b));
                    }
                }
                // Everything else (mdat, edts, minf, free, ...) is stepped
                // over without reading a byte of it.
                _ => {}
            }
            pos = b.end;
        }
        Ok(())
    }

    /// Plan the creation and modification times of a full box (`mvhd`,
    /// `tkhd`, `mdhd`) to be set to zero: after its version and flags, two
    /// 64-bit times when the version is 1, else two 32-bit times. Nothing
    /// when they are zero already, or the box is too short to hold them.
    fn times(&mut self, b: &BoxHeader, path: String) -> io::Result<()> {
        let body = b.end - b.body_start;
        if body < 4 {
            return Ok(());
        }
        let mut version = [0u8; 1];
        self.read_at(b.body_start, &mut version)?;
        let n: u64 = if version[0] == 1 { 16 } else { 8 };
        if body < 4 + n {
            return Ok(());
        }
        let mut times = [0u8; 16];
        let times = &mut times[..n as usize];
        self.read_at(b.body_start + 4, times)?;
        if times.iter().any(|&x| x != 0) {
            let at = b.body_start + 4;
            self.plans.push(Plan { path, offset: at, body_start: at, end: at + n, action: Action::Zero });
        }
        Ok(())
    }

    /// Read the header of the box starting at `pos`, at a level that ends
    /// at `end`, and check that the box fits inside that level.
    fn header(&mut self, pos: u64, end: u64, level: Level) -> io::Result<Header> {
        let room = end - pos;
        if room < 8 {
            return Ok(Header::NoRoom);
        }
        let mut h = [0u8; 8];
        self.read_at(pos, &mut h)?;
        let size32 = u32::from_be_bytes([h[0], h[1], h[2], h[3]]);
        let name = [h[4], h[5], h[6], h[7]];
        // The sentence for a broken size, only built when one is found.
        let bad = |what: String| Header::Bad(format!("in {}, the box '{}' at byte {} {}", level.name(), show_name(&name), pos, what));

        let (header_len, size) = match size32 {
            // Size 0: the box runs to the end of whatever holds it (for a
            // top-level box, the end of the file).
            0 => (8u64, room),
            // Size 1: the real size follows as a 64-bit number.
            1 => {
                if room < 16 {
                    return Ok(bad("says a 64-bit size follows, but the data ends first".to_string()));
                }
                let mut l = [0u8; 8];
                self.read_at(pos + 8, &mut l)?;
                let large = u64::from_be_bytes(l);
                if large < 16 {
                    return Ok(bad(format!("claims a 64-bit size of {large}, smaller than its own header")));
                }
                (16u64, large)
            }
            // 2 to 7 cannot even hold the 8-byte header.
            2..=7 => return Ok(bad(format!("claims a size of {size32}, smaller than its own header"))),
            n => (8u64, n as u64),
        };

        if size > room {
            return Ok(bad(format!("claims {size} bytes, but only {room} are left there")));
        }
        // size <= room, so pos + size cannot pass `end` and cannot overflow.
        Ok(Header::Box(BoxHeader { name, start: pos, body_start: pos + header_len, end: pos + size }))
    }

    /// True when this uuid box carries the XMP id.
    fn is_xmp(&mut self, b: &BoxHeader) -> io::Result<bool> {
        if b.end - b.body_start < 16 {
            return Ok(false); // too small to hold any id at all
        }
        let mut id = [0u8; 16];
        self.read_at(b.body_start, &mut id)?;
        Ok(id == XMP_UUID)
    }

    /// Read exactly `buf.len()` bytes starting at `pos`.
    fn read_at(&mut self, pos: u64, buf: &mut [u8]) -> io::Result<()> {
        self.f.seek(SeekFrom::Start(pos))?;
        self.f.read_exact(buf)
    }

    // ── WebM and Matroska ────────────────────────────────────────────────

    /// Read the header of the element starting at `pos`, at a level (called
    /// `inside` in the sentences) that ends at `end`. Its size is checked
    /// against `end` by [`Walk::el_end`].
    fn el_header(&mut self, pos: u64, end: u64, inside: &str) -> io::Result<El> {
        if pos >= end {
            return Ok(El::End);
        }
        let n = (end - pos).min(12) as usize;
        let mut h = [0u8; 12];
        self.read_at(pos, &mut h[..n])?;
        let bad = |what: &str| El::Bad(format!("in {inside}, the element at byte {pos} {what}"));
        if h[0] == 0 {
            return Ok(bad("starts with a zero byte, which no element id does"));
        }
        let il = h[0].leading_zeros() as usize + 1;
        if il > 4 {
            return Ok(bad("has an id longer than 4 bytes"));
        }
        if il >= n {
            return Ok(bad("is cut off before its size"));
        }
        let id = h[..il].iter().fold(0u32, |a, &x| (a << 8) | x as u32);
        let s0 = h[il];
        if s0 == 0 {
            return Ok(bad("has a size longer than 8 bytes"));
        }
        let sl = s0.leading_zeros() as usize + 1;
        if il + sl > n {
            return Ok(bad("is cut off inside its size"));
        }
        let mut size = (s0 as u64) & ((1u64 << (8 - sl)) - 1);
        for &x in &h[il + 1..il + sl] {
            size = (size << 8) | x as u64;
        }
        let unknown = size == (1u64 << (7 * sl)) - 1;
        Ok(El::At(ElHeader { id, start: pos, data_start: pos + (il + sl) as u64, size: (!unknown).then_some(size) }))
    }

    /// Where an element of known size ends inside a level ending at `end`,
    /// and true when its size runs past that end: then it is read as far as
    /// the data goes, said in `stopped_early`, and the level ends with it.
    fn el_end(&mut self, h: &ElHeader, size: u64, end: u64, inside: &str) -> (u64, bool) {
        let left = end - h.data_start.min(end);
        if size > left {
            self.stopped_early.push(format!("in {inside}, the element 0x{:X} at byte {} claims {size} bytes, but only {left} are left there", h.id, h.start));
            return (end, true);
        }
        (h.data_start + size, false)
    }

    /// The sentence for an element with no size where none is allowed.
    fn no_size(&mut self, h: &ElHeader, inside: &str) {
        self.stopped_early.push(format!("in {inside}, the element 0x{:X} at byte {} has no size, which only a Segment or a Cluster may have", h.id, h.start));
    }

    /// The top level of a WebM: the EBML header (stepped over) and the
    /// Segment (walked), and anything else stepped over.
    fn ebml_top(&mut self, len: u64) -> io::Result<()> {
        let inside = "the top level of the file";
        let mut pos = 0;
        while pos < len {
            if !self.one_more() {
                return Ok(());
            }
            let h = match self.el_header(pos, len, inside)? {
                El::At(h) => h,
                El::End => return Ok(()),
                El::Bad(why) => {
                    self.stopped_early.push(why);
                    return Ok(());
                }
            };
            let (end, cut) = match h.size {
                Some(size) => self.el_end(&h, size, len, inside),
                None if h.id == SEGMENT => (len, false),
                None => {
                    self.no_size(&h, inside);
                    return Ok(());
                }
            };
            if h.id == SEGMENT {
                self.found_moov = true;
                self.ebml_segment(h.data_start, end)?;
            }
            if cut {
                return Ok(());
            }
            pos = end;
        }
        Ok(())
    }

    /// The Segment's children: Info walked, Tags made a Void, a Cluster
    /// with no size walked to find its end, the rest stepped over.
    fn ebml_segment(&mut self, start: u64, end: u64) -> io::Result<()> {
        let inside = "the Segment";
        let mut pos = start;
        while pos < end {
            if !self.one_more() {
                return Ok(());
            }
            let h = match self.el_header(pos, end, inside)? {
                El::At(h) => h,
                El::End => return Ok(()),
                El::Bad(why) => {
                    self.stopped_early.push(why);
                    return Ok(());
                }
            };
            let Some(size) = h.size else {
                if h.id != CLUSTER {
                    self.no_size(&h, inside);
                    return Ok(());
                }
                match self.cluster_end(h.data_start, end)? {
                    Some(e) => {
                        pos = e;
                        continue;
                    }
                    None => return Ok(()),
                }
            };
            let (e, cut) = self.el_end(&h, size, end, inside);
            match h.id {
                INFO => self.ebml_info(h.data_start, e)?,
                TAGS => self.plans.push(Plan { path: "Tags".to_string(), offset: h.start, body_start: h.data_start, end: e, action: Action::Void }),
                _ => {}
            }
            if cut {
                return Ok(());
            }
            pos = e;
        }
        Ok(())
    }

    /// The Segment's Info: the dates, the title and the file names made
    /// Voids, the programs' names blanked, and a CRC-32 made a Void when
    /// anything else in it changes.
    fn ebml_info(&mut self, start: u64, end: u64) -> io::Result<()> {
        let inside = "the Segment's Info";
        let before = self.plans.len();
        let mut crc = None;
        let mut pos = start;
        while pos < end {
            if !self.one_more() {
                break;
            }
            let h = match self.el_header(pos, end, inside)? {
                El::At(h) => h,
                El::End => break,
                El::Bad(why) => {
                    self.stopped_early.push(why);
                    break;
                }
            };
            let Some(size) = h.size else {
                self.no_size(&h, inside);
                break;
            };
            let (e, cut) = self.el_end(&h, size, end, inside);
            if let Some((_, name)) = INFO_VOIDED.iter().find(|(id, _)| *id == h.id) {
                let p = Plan { path: format!("Info/{name}"), offset: h.start, body_start: h.data_start, end: e, action: Action::Void };
                if h.id == 0xBF {
                    crc = Some(p);
                } else {
                    self.plans.push(p);
                }
            } else if let Some((_, name)) = INFO_BLANKED.iter().find(|(id, _)| *id == h.id) {
                if self.has_content(h.data_start, e)? {
                    self.plans.push(Plan { path: format!("Info/{name}"), offset: h.data_start, body_start: h.data_start, end: e, action: Action::Zero });
                }
            }
            if cut {
                break;
            }
            pos = e;
        }
        if self.plans.len() > before {
            self.plans.extend(crc);
        }
        Ok(())
    }

    /// True when any byte from `from` to `to` is not zero (a text longer
    /// than 4 KB counts as holding something without being read).
    fn has_content(&mut self, from: u64, to: u64) -> io::Result<bool> {
        if to - from > 4096 {
            return Ok(true);
        }
        let mut buf = vec![0u8; (to - from) as usize];
        self.read_at(from, &mut buf)?;
        Ok(buf.iter().any(|&x| x != 0))
    }

    /// Where a Cluster with no size, its data starting at `start`, ends: at
    /// the first element that cannot be inside a Cluster (one of the
    /// Segment's own children, or a new EBML header), or at `end`. None
    /// when its children stop making sense (said in `stopped_early`).
    fn cluster_end(&mut self, start: u64, end: u64) -> io::Result<Option<u64>> {
        let inside = "a Cluster";
        let mut pos = start;
        while pos < end {
            if !self.one_more() {
                return Ok(None);
            }
            let h = match self.el_header(pos, end, inside)? {
                El::At(h) => h,
                El::End => break,
                El::Bad(why) => {
                    self.stopped_early.push(why);
                    return Ok(None);
                }
            };
            if h.id == EBML_HEADER || SEGMENT_CHILDREN.contains(&h.id) {
                return Ok(Some(pos));
            }
            let Some(size) = h.size else {
                self.no_size(&h, inside);
                return Ok(None);
            };
            let (e, cut) = self.el_end(&h, size, end, inside);
            if cut {
                return Ok(None);
            }
            pos = e;
        }
        Ok(Some(end))
    }
}

/// A box name made printable for a message: letters, digits and a few
/// marks as they are, anything else as '?'.
fn show_name(name: &[u8; 4]) -> String {
    name.iter().map(|&c| if c.is_ascii_graphic() || c == b' ' { c as char } else { '?' }).collect()
}

#[cfg(test)]
mod tests {
    //! Every file here is built byte by byte in the test; there are no
    //! binary fixtures. Each test was seen failing once against a
    //! deliberately broken copy of the code (then the code was restored);
    //! its doc comment says what that red run showed.

    use super::*;
    use std::ops::Range;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};

    // ---------- building boxes ----------

    /// One box with an ordinary 32-bit size.
    fn bx(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = ((payload.len() + 8) as u32).to_be_bytes().to_vec();
        v.extend_from_slice(name);
        v.extend_from_slice(payload);
        v
    }

    /// One box with the 64-bit size form (size field 1, then 8 more bytes).
    fn bx64(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = 1u32.to_be_bytes().to_vec();
        v.extend_from_slice(name);
        v.extend_from_slice(&((payload.len() + 16) as u64).to_be_bytes());
        v.extend_from_slice(payload);
        v
    }

    /// One box with size 0: "runs to the end of whatever holds me".
    fn bx0(name: &[u8; 4], payload: &[u8]) -> Vec<u8> {
        let mut v = 0u32.to_be_bytes().to_vec();
        v.extend_from_slice(name);
        v.extend_from_slice(payload);
        v
    }

    fn cat(parts: &[Vec<u8>]) -> Vec<u8> {
        parts.concat()
    }

    /// Filler bytes that are never ASCII letters, so no 4-letter box name
    /// can appear inside them by accident.
    fn filler(n: usize, seed: usize) -> Vec<u8> {
        (0..n).map(|i| 0x80 | ((i * 7 + seed * 13) % 128) as u8).collect()
    }

    // ---------- the pieces of a movie ----------

    /// Where the test videos were "filmed": ISO 6709 text, as phones write it.
    const PLACE: &[u8] = b"+37.3349-122.0090+030.000/";

    fn ftyp_qt() -> Vec<u8> {
        bx(b"ftyp", b"qt  \x00\x00\x02\x00qt  ")
    }

    fn ftyp_mp4() -> Vec<u8> {
        bx(b"ftyp", b"isom\x00\x00\x02\x00isomiso2avc1mp41")
    }

    fn mvhd() -> Vec<u8> {
        bx(b"mvhd", &filler(100, 1))
    }

    /// The frames: filler with a decoy "udta" box in the middle, to prove
    /// the walk never looks inside mdat.
    fn frames() -> Vec<u8> {
        cat(&[filler(150, 2), bx(b"udta", b"DECOY-inside-the-frames"), filler(150, 3)])
    }

    /// One video track whose chunk index (`stco`) points at two places in
    /// mdat, plus whatever extra boxes the test wants inside the track.
    fn trak(chunk_offsets: [u32; 2], extra: &[Vec<u8>]) -> Vec<u8> {
        let stco = bx(
            b"stco",
            &cat(&[
                vec![0, 0, 0, 0], // version and flags
                2u32.to_be_bytes().to_vec(),
                chunk_offsets[0].to_be_bytes().to_vec(),
                chunk_offsets[1].to_be_bytes().to_vec(),
            ]),
        );
        let stbl = bx(
            b"stbl",
            &cat(&[bx(b"stsd", &filler(40, 4)), bx(b"stts", &filler(16, 5)), bx(b"stsz", &filler(20, 6)), stco]),
        );
        let minf = bx(b"minf", &cat(&[bx(b"vmhd", &filler(12, 7)), stbl]));
        let mdia = bx(b"mdia", &cat(&[bx(b"mdhd", &filler(24, 8)), bx(b"hdlr", &filler(25, 9)), minf]));
        let edts = bx(b"edts", &bx(b"elst", &filler(20, 10)));
        let tkhd = bx(b"tkhd", &filler(84, 11));
        let mut parts = vec![tkhd, edts, mdia];
        parts.extend_from_slice(extra);
        bx(b"trak", &cat(&parts))
    }

    /// Apple's QuickTime metadata: a `meta` box with a handler, a `keys`
    /// list and an `ilst` of values, the location first.
    fn apple_meta() -> Vec<u8> {
        let hdlr = bx(b"hdlr", &cat(&[vec![0; 8], b"mdta".to_vec(), vec![0; 13]]));
        let key = |k: &[u8]| cat(&[((k.len() + 8) as u32).to_be_bytes().to_vec(), b"mdta".to_vec(), k.to_vec()]);
        let keys = bx(
            b"keys",
            &cat(&[
                vec![0; 4],
                3u32.to_be_bytes().to_vec(),
                key(b"com.apple.quicktime.location.ISO6709"),
                key(b"com.apple.quicktime.make"),
                key(b"com.apple.quicktime.model"),
            ]),
        );
        // Each item is a box named by its key's number, holding a `data` box
        // (type 1 = UTF-8 text, then a locale, then the text).
        let item = |i: u32, text: &[u8]| {
            let data = bx(b"data", &cat(&[1u32.to_be_bytes().to_vec(), vec![0; 4], text.to_vec()]));
            cat(&[((data.len() + 8) as u32).to_be_bytes().to_vec(), i.to_be_bytes().to_vec(), data])
        };
        let ilst = bx(b"ilst", &cat(&[item(1, PLACE), item(2, b"Apple"), item(3, b"iPhone 15 Pro")]));
        bx(b"meta", &cat(&[hdlr, keys, ilst]))
    }

    /// Android's `©xyz` inside `udta`: text length, language code, text.
    fn android_udta() -> Vec<u8> {
        let xyz = bx(
            b"\xA9xyz",
            &cat(&[(PLACE.len() as u16).to_be_bytes().to_vec(), vec![0x15, 0xC7], PLACE.to_vec()]),
        );
        bx(b"udta", &xyz)
    }

    /// 3GPP's `loci` inside `udta`: a named place with its coordinates.
    fn loci_udta() -> Vec<u8> {
        let fixed = |deg: f64| ((deg * 65536.0) as i32).to_be_bytes().to_vec(); // 16.16 fixed point
        let loci = bx(
            b"loci",
            &cat(&[
                vec![0; 4],       // version and flags
                vec![0x15, 0xC7], // language
                b"Grandma's house\0".to_vec(),
                vec![0], // role: shooting location
                fixed(-122.009),
                fixed(37.3349),
                fixed(30.0),
                b"Earth\0".to_vec(),
                b"\0".to_vec(),
            ]),
        );
        bx(b"udta", &loci)
    }

    /// A track-level `meta` box with a marker in it.
    fn track_meta() -> Vec<u8> {
        bx(b"meta", &cat(&[vec![0; 4], bx(b"ilst", b"TRACK-META-camera-serial-123")]))
    }

    /// XMP in a top-level uuid box, with GPS in it.
    fn xmp_uuid() -> Vec<u8> {
        bx(
            b"uuid",
            &cat(&[
                XMP_UUID.to_vec(),
                b"<x:xmpmeta><rdf:Description exif:GPSLatitude=\"37,20.094N\" exif:GPSLongitude=\"122,0.54W\"/></x:xmpmeta>"
                    .to_vec(),
            ]),
        )
    }

    /// Google's 360-degree video uuid: not XMP, needed by players.
    const SPHERICAL_UUID: [u8; 16] =
        [0xFF, 0xCC, 0x82, 0x63, 0xF8, 0x55, 0x4A, 0x93, 0x88, 0x14, 0x58, 0x7A, 0x02, 0x52, 0x1F, 0xDD];

    fn spherical_uuid() -> Vec<u8> {
        bx(b"uuid", &cat(&[SPHERICAL_UUID.to_vec(), b"<GSpherical:Spherical>true</GSpherical:Spherical>".to_vec()]))
    }

    #[derive(Debug, Clone, Copy)]
    enum Layout {
        /// moov before mdat ("fast start", what most Android phones and web
        /// tools write): stco offsets point past moov, so moov must not
        /// change size.
        MoovFirst,
        /// mdat before moov (what iPhones and most cameras write).
        MdatFirst,
    }

    /// What a test movie holds besides the playback boxes.
    #[derive(Default, Clone)]
    struct Extras {
        top: Vec<Vec<u8>>,
        moov: Vec<Vec<u8>>,
        trak: Vec<Vec<u8>>,
        mdat64: bool,
        mdat_size0: bool,
        moov_size0: bool,
    }

    /// Build a whole movie with real chunk offsets pointing into mdat.
    fn movie(layout: Layout, ftyp: Vec<u8>, ex: &Extras) -> Vec<u8> {
        let moov_with = |offsets: [u32; 2]| {
            let mut parts = vec![mvhd(), trak(offsets, &ex.trak)];
            parts.extend(ex.moov.iter().cloned());
            if ex.moov_size0 { bx0(b"moov", &cat(&parts)) } else { bx(b"moov", &cat(&parts)) }
        };
        let mdat = if ex.mdat64 {
            bx64(b"mdat", &frames())
        } else if ex.mdat_size0 {
            bx0(b"mdat", &frames())
        } else {
            bx(b"mdat", &frames())
        };
        let mdat_header = if ex.mdat64 { 16 } else { 8 };
        let mut head = vec![ftyp];
        head.extend(ex.top.iter().cloned());
        let head = cat(&head);
        match layout {
            Layout::MoovFirst => {
                // Build moov once to learn its size, then again with the
                // real offsets (the same size: the numbers are fixed-width).
                let moov_len = moov_with([0, 0]).len();
                let first = (head.len() + moov_len + mdat_header) as u32;
                cat(&[head, moov_with([first, first + 150]), mdat])
            }
            Layout::MdatFirst => {
                let wide = bx(b"wide", &[]);
                let first = (head.len() + wide.len() + mdat_header) as u32;
                cat(&[head, wide, mdat, moov_with([first, first + 150])])
            }
        }
    }

    /// Every kind of metadata this module neutralises, in one movie.
    fn everything() -> Extras {
        Extras {
            top: vec![xmp_uuid(), spherical_uuid()],
            moov: vec![apple_meta(), android_udta()],
            trak: vec![loci_udta(), track_meta()],
            ..Extras::default()
        }
    }

    // ---------- running the strip ----------

    fn temp_path() -> PathBuf {
        static N: AtomicU64 = AtomicU64::new(0);
        std::env::temp_dir().join(format!(
            "hum-strip-video-{}-{}.mp4",
            std::process::id(),
            N.fetch_add(1, Ordering::SeqCst)
        ))
    }

    /// Strip a copy of `bytes` written to a real file, through the public
    /// path API, and read the result back.
    fn strip_file(bytes: &[u8]) -> (Vec<u8>, VideoStrip) {
        let path = temp_path();
        std::fs::write(&path, bytes).unwrap();
        let report = strip_video_metadata_in_place(&path).expect("strip must not fail on a readable file");
        let after = std::fs::read(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        (after, report)
    }

    /// Strip a copy of `bytes` in memory.
    fn strip_mem(bytes: &[u8]) -> (Vec<u8>, VideoStrip) {
        let mut copy = bytes.to_vec();
        let report = strip_video_metadata_in_buffer(&mut copy).expect("strip must not fail in memory");
        (copy, report)
    }

    // ---------- checking the result ----------

    fn contains(hay: &[u8], needle: &[u8]) -> bool {
        hay.windows(needle.len()).any(|w| w == needle)
    }

    fn find(hay: &[u8], needle: &[u8]) -> Option<usize> {
        hay.windows(needle.len()).position(|w| w == needle)
    }

    /// The byte range of the first box with this name (found by its name,
    /// so only use it for names that appear once in the test file).
    fn find_box(buf: &[u8], name: &[u8; 4]) -> Range<usize> {
        let at = find(&buf[4..], name).expect("test setup: box present") + 4;
        let start = at - 4;
        let size32 = u32::from_be_bytes([buf[start], buf[start + 1], buf[start + 2], buf[start + 3]]) as usize;
        let size = match size32 {
            0 => buf.len() - start,
            1 => u64::from_be_bytes(buf[at + 4..at + 12].try_into().unwrap()) as usize,
            n => n,
        };
        start..start + size
    }

    /// The file is the same size, every reported box now says `free` and
    /// holds only zeros (its size field kept; in WebM, a Void element of the
    /// same length holding only zeros), every reported field is zeros, the
    /// zero count matches, and no byte outside a reported box or field
    /// changed.
    fn assert_only_reported_boxes_changed(before: &[u8], after: &[u8], r: &VideoStrip) {
        assert_eq!(before.len(), after.len(), "the size must never change");
        let mut zeroed = 0u64;
        for b in &r.neutralised {
            let (s, e) = (b.offset as usize, (b.offset + b.size) as usize);
            assert!(e <= after.len(), "{} reported past the end", b.path);
            let body = if r.kind == VideoKind::Matroska {
                let h = void_header(b.size);
                assert_eq!(&after[s..s + h.len()], &h[..], "{} must be a Void of its length", b.path);
                s + h.len()
            } else {
                assert_eq!(&after[s + 4..s + 8], b"free", "{} must be renamed free", b.path);
                let body = if before[s..s + 4] == [0, 0, 0, 1] { s + 16 } else { s + 8 };
                assert_eq!(&after[s..s + 4], &before[s..s + 4], "{}: size field kept", b.path);
                assert_eq!(&after[s + 8..body], &before[s + 8..body], "{}: 64-bit size kept", b.path);
                body
            };
            assert!(after[body..e].iter().all(|&x| x == 0), "{} must hold only zeros", b.path);
            zeroed += (e - body) as u64;
        }
        for z in &r.fields_zeroed {
            let (s, e) = (z.offset as usize, (z.offset + z.len) as usize);
            assert!(e <= after.len() && after[s..e].iter().all(|&x| x == 0), "{} must be zeros", z.path);
            zeroed += z.len;
        }
        assert_eq!(zeroed, r.bytes_zeroed, "bytes_zeroed must add up");
        for i in 0..before.len() {
            if before[i] != after[i] {
                let inside = r.neutralised.iter().any(|b| b.offset as usize <= i && i < (b.offset + b.size) as usize)
                    || r.fields_zeroed.iter().any(|z| z.offset as usize <= i && i < (z.offset + z.len) as usize);
                assert!(inside, "byte {i} changed outside every reported box and field");
            }
        }
    }

    /// `before` with the creation and modification times of its `mvhd`,
    /// `tkhd` and `mdhd` set to zero: what the strip makes of those boxes.
    fn with_times_zeroed(before: &[u8]) -> Vec<u8> {
        let mut out = before.to_vec();
        for name in [b"mvhd", b"tkhd", b"mdhd"] {
            if let Some(at) = find(&before[4..], name) {
                let s = at; // the box's start (find ran from byte 4, the name is 4 bytes in)
                let n = if before[s + 8] == 1 { 16 } else { 8 };
                out[s + 12..s + 12 + n].fill(0);
            }
        }
        out
    }

    /// The boxes playback needs are byte-identical (but for the creation
    /// and modification times, which are zeroed), and the chunk offsets
    /// still point at the same frame bytes.
    fn assert_playback_bytes_identical(before: &[u8], after: &[u8]) {
        assert_eq!(before.len(), after.len(), "the size must never change");
        let expected = with_times_zeroed(before);
        for name in [b"ftyp", b"mvhd", b"tkhd", b"edts", b"mdia", b"stco", b"mdat"] {
            let r = find_box(before, name);
            assert_eq!(expected[r.clone()], after[r], "'{}' must be byte-identical but for its times", show_name(name));
        }
        let stco = find_box(before, b"stco");
        let mdat = find_box(before, b"mdat");
        for i in 0..2 {
            let at = stco.start + 16 + 4 * i;
            let off = u32::from_be_bytes(before[at..at + 4].try_into().unwrap()) as usize;
            assert!(mdat.contains(&off), "test setup: chunk offset {off} must point into mdat {mdat:?}");
            assert_eq!(before[off..off + 16], after[off..off + 16], "the frames at chunk offset {off} must not move");
        }
    }

    // ---------- the tests ----------

    /// Seen red: with the `meta` arm for moov removed, the report came back
    /// empty (`[]` where `["moov/meta"]` was expected).
    #[test]
    fn apple_location_in_moov_meta_is_gone() {
        let ex = Extras { moov: vec![apple_meta()], ..Extras::default() };
        let before = movie(Layout::MdatFirst, ftyp_qt(), &ex);
        assert!(contains(&before, b"location.ISO6709") && contains(&before, PLACE), "test setup");

        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/meta"]);
        assert!(!contains(&after, b"location.ISO6709"), "the location key must be gone");
        assert!(!contains(&after, PLACE), "the coordinates must be gone");
        assert!(!contains(&after, b"iPhone 15 Pro"), "the model must be gone");
        assert!(r.complete() && r.kind == VideoKind::Mp4Family);
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// Seen red: with the `udta` arm for moov removed, the report came back
    /// empty (`[]` where `["moov/udta"]` was expected).
    #[test]
    fn android_xyz_in_moov_udta_is_gone() {
        let ex = Extras { moov: vec![android_udta()], ..Extras::default() };
        let before = movie(Layout::MoovFirst, ftyp_mp4(), &ex);
        assert!(contains(&before, b"\xA9xyz") && contains(&before, PLACE), "test setup");

        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/udta"]);
        assert!(!contains(&after, b"\xA9xyz"), "the ©xyz entry must be gone");
        assert!(!contains(&after, PLACE), "the coordinates must be gone");
        assert!(r.complete());
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// A writer that refuses to write the four letters `free`, standing in
    /// for a crash between zeroing a box and renaming it.
    struct CrashAtRename<'a>(Cursor<&'a mut [u8]>);
    impl Read for CrashAtRename<'_> {
        fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
            self.0.read(buf)
        }
    }
    impl Seek for CrashAtRename<'_> {
        fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
            self.0.seek(pos)
        }
    }
    impl Write for CrashAtRename<'_> {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            if buf == b"free" {
                return Err(io::Error::new(io::ErrorKind::Other, "the power went out"));
            }
            self.0.write(buf)
        }
        fn flush(&mut self) -> io::Result<()> {
            self.0.flush()
        }
    }

    /// A CRASH BETWEEN ZEROING AND RENAMING NEVER LEAVES THE PLACE BEHIND
    /// (review, 2026-10-11): when the run dies as it renames the first box,
    /// the coordinates are already gone, the box still has its old name,
    /// and a second run plans it again and finishes. Seen red 2026-10-11 with
    /// the zeroing step skipped before the renames: "the place is gone before
    /// any box is renamed".
    #[test]
    fn a_crash_between_zeroing_and_renaming_leaves_no_place_behind() {
        let ex = Extras { moov: vec![android_udta()], ..Extras::default() };
        let mut data = movie(Layout::MoovFirst, ftyp_mp4(), &ex);
        let len = data.len() as u64;
        // Where the box with the place starts: its own size-and-name header.
        let head = android_udta()[..8].to_vec();
        let at = data.windows(8).position(|w| w == head.as_slice()).expect("test setup: the udta box");
        let synced = std::cell::Cell::new(0);
        let mut crash = CrashAtRename(Cursor::new(&mut data[..]));
        let planned = plan(&mut crash, len).unwrap();
        let crashed = apply(&mut crash, planned, |_| {
            synced.set(synced.get() + 1);
            Ok(())
        });
        assert!(crashed.is_err(), "the stand-in crash happened");
        assert_eq!(synced.get(), 1, "the zeros were made durable before the rename");
        assert!(!contains(&data, PLACE), "the place is gone before any box is renamed");
        assert_eq!(&data[at + 4..at + 8], b"udta", "and the box still has its old name");

        let again = strip_video_metadata_in_buffer(&mut data).unwrap();
        assert_eq!(again.paths(), vec!["moov/udta"], "a second run finishes the job");
        assert_eq!(&data[at + 4..at + 8], b"free", "and renames the box");
    }

    /// Seen red: with the walk no longer stepping into `trak`, the report
    /// came back empty (`[]` where `["moov/trak/udta"]` was expected).
    #[test]
    fn track_udta_location_is_gone() {
        let ex = Extras { trak: vec![loci_udta()], ..Extras::default() };
        let before = movie(Layout::MoovFirst, ftyp_mp4(), &ex);
        assert!(contains(&before, b"Grandma's house"), "test setup");

        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/trak/udta"]);
        assert!(!contains(&after, b"Grandma's house"), "the loci place must be gone");
        assert!(!contains(&after, b"loci"));
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// Seen red: with `is_xmp` answering yes for every uuid box, the report
    /// listed "uuid(xmp)" twice: the 360-degree video box was zeroed too.
    #[test]
    fn xmp_uuid_is_zeroed_and_another_uuid_is_left_alone() {
        let ex = Extras { top: vec![spherical_uuid(), xmp_uuid()], ..Extras::default() };
        let before = movie(Layout::MdatFirst, ftyp_mp4(), &ex);
        let (after, r) = strip_file(&before);

        assert_eq!(r.paths(), vec!["uuid(xmp)"]);
        assert!(!contains(&after, b"GPSLatitude"), "the XMP GPS must be gone");
        assert!(!contains(&after, &XMP_UUID), "the XMP id itself is zeroed with the rest");
        let sph = find(&before, &SPHERICAL_UUID).unwrap() - 8;
        let sph = sph..sph + spherical_uuid().len();
        assert_eq!(before[sph.clone()], after[sph], "the other uuid box must be byte-identical");
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// Seen red: with the zeros written 16 bytes past each box's end, the
    /// XMP box's overrun wiped the start of the 360-degree uuid box right
    /// after it ("the 360 uuid stays" failed).
    #[test]
    fn moov_before_mdat_keeps_every_playback_byte() {
        let before = movie(Layout::MoovFirst, ftyp_mp4(), &everything());
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["uuid(xmp)", "moov/trak/udta", "moov/trak/meta", "moov/meta", "moov/udta"]);
        for gone in [&b"location.ISO6709"[..], PLACE, b"Grandma's house", b"GPSLatitude", b"TRACK-META"] {
            assert!(!contains(&after, gone), "{:?} must be gone", String::from_utf8_lossy(gone));
        }
        assert!(contains(&after, &SPHERICAL_UUID), "the 360 uuid stays");
        assert!(contains(&after, b"DECOY-inside-the-frames"), "mdat is never read or written");
        assert!(r.complete());
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// Seen red: with the same 16-byte overrun, the zeros ran past the last
    /// box of moov at the end of the file and the file grew from 1492 to
    /// 1508 bytes ("the size must never change").
    #[test]
    fn mdat_before_moov_keeps_every_playback_byte() {
        let before = movie(Layout::MdatFirst, ftyp_qt(), &everything());
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["uuid(xmp)", "moov/trak/udta", "moov/trak/meta", "moov/meta", "moov/udta"]);
        for gone in [&b"location.ISO6709"[..], PLACE, b"Grandma's house", b"GPSLatitude", b"TRACK-META"] {
            assert!(!contains(&after, gone), "{:?} must be gone", String::from_utf8_lossy(gone));
        }
        assert!(contains(&after, b"DECOY-inside-the-frames"), "mdat is never read or written");
        assert!(r.complete());
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// Seen red: with a 64-bit box's end computed 8 bytes too far, the walk
    /// landed inside moov's header, never found moov, and the report came
    /// back empty (`[]` where `["moov/udta"]` was expected).
    #[test]
    fn a_64_bit_mdat_is_stepped_over() {
        let ex = Extras { moov: vec![android_udta()], mdat64: true, ..Extras::default() };
        let before = movie(Layout::MdatFirst, ftyp_qt(), &ex);
        assert_eq!(&before[find_box(&before, b"mdat").start..][..4], &[0, 0, 0, 1], "test setup: 64-bit size");

        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/udta"]);
        assert!(!contains(&after, PLACE));
        assert!(contains(&after, b"DECOY-inside-the-frames"), "the decoy inside mdat is never touched");
        assert!(r.complete());
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);
    }

    /// Seen red: with size 0 treated as a broken size, the mdat running to
    /// the end of the file was reported as broken ("the box 'mdat' at byte
    /// 563 size 0") and `complete()` was false.
    #[test]
    fn a_size_zero_last_box_runs_to_the_end_of_the_file() {
        // mdat last with size 0 (a recorder that never went back to fill it in).
        let ex = Extras { moov: vec![android_udta()], mdat_size0: true, ..Extras::default() };
        let before = movie(Layout::MoovFirst, ftyp_mp4(), &ex);
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/udta"]);
        assert!(r.complete(), "{:?}", r.stopped_early);
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);

        // moov last with size 0: its children are walked up to the end.
        let ex = Extras { moov: vec![android_udta()], moov_size0: true, ..Extras::default() };
        let before = movie(Layout::MdatFirst, ftyp_qt(), &ex);
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/udta"]);
        assert!(r.complete(), "{:?}", r.stopped_early);
        assert!(!contains(&after, PLACE));
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_playback_bytes_identical(&before, &after);

        // An XMP uuid last with size 0: zeroed right up to the end.
        let before = cat(&[movie(Layout::MoovFirst, ftyp_mp4(), &Extras::default()), bx0(b"uuid", &xmp_uuid()[8..])]);
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["uuid(xmp)"]);
        assert_eq!(r.neutralised[0].offset + r.neutralised[0].size, before.len() as u64);
        assert!(!contains(&after, b"GPSLatitude"));
        assert_only_reported_boxes_changed(&before, &after, &r);
    }

    /// Seen red: with both the walk's fit check and the write guard
    /// removed, a cut-off moov was walked as if it were whole and the strip
    /// failed with an I/O error (UnexpectedEof) instead of reporting where
    /// it stopped.
    #[test]
    fn truncated_files_never_panic_and_never_write_outside_the_file() {
        for layout in [Layout::MoovFirst, Layout::MdatFirst] {
            let full = movie(layout, ftyp_mp4(), &everything());
            for cut in 0..=full.len() {
                let before = &full[..cut];
                let (after, r) = strip_mem(before);
                assert_only_reported_boxes_changed(before, &after, &r);
                if cut % 37 == 0 {
                    // Now and then through a real file as well: same answer.
                    let (after_file, r_file) = strip_file(before);
                    assert_eq!(after_file, after, "file and memory must agree at cut {cut}");
                    assert_eq!(r_file, r);
                }
            }
            // The whole file is clean and complete.
            assert!(strip_mem(&full).1.complete());
        }
        // A cut inside moov (mdat first): moov claims more than is left, so
        // it is not walked, nothing is written, and the report says so.
        let full = movie(Layout::MdatFirst, ftyp_mp4(), &everything());
        let moov = find_box(&full, b"moov");
        let cut = &full[..moov.start + 40];
        let (after, r) = strip_mem(cut);
        assert_eq!(after[moov.start..], cut[moov.start..], "nothing in the cut-off moov may be written");
        assert_only_reported_boxes_changed(cut, &after, &r);
        assert!(!r.found_moov && !r.complete());
        assert_eq!(r.paths(), vec!["uuid(xmp)"], "only the XMP before the cut is reached");
        assert_eq!(r.stopped_early.len(), 1, "{:?}", r.stopped_early);
    }

    /// Seen red: with one bad size stopping the whole walk (not just its
    /// level), the report held only `["moov/udta"]`: the XMP box after moov
    /// was no longer neutralised.
    #[test]
    fn a_box_running_past_its_parent_stops_only_that_level() {
        // Inside moov: a good udta, then a trak claiming 5000 bytes (far
        // more than moov has left), then an Apple meta the walk cannot reach.
        let bad_trak = cat(&[5000u32.to_be_bytes().to_vec(), b"trak".to_vec(), filler(40, 12)]);
        let moov = bx(b"moov", &cat(&[mvhd(), android_udta(), bad_trak, apple_meta()]));
        let before = cat(&[ftyp_mp4(), moov.clone(), xmp_uuid(), bx(b"mdat", &frames())]);
        let (after, r) = strip_file(&before);

        assert_eq!(r.paths(), vec!["moov/udta", "uuid(xmp)"], "before the bad box, and the next level up, still done");
        assert_eq!(r.stopped_early.len(), 1);
        assert!(r.stopped_early[0].contains("in moov") && r.stopped_early[0].contains("'trak'"), "{}", r.stopped_early[0]);
        assert!(!r.complete());
        // The honest limit: after a broken box nobody can know where the
        // next one starts, so the meta behind it is still there.
        assert!(contains(&after, b"location.ISO6709"));
        assert_only_reported_boxes_changed(&before, &after, &r);
        let mdat = find_box(&before, b"mdat");
        assert_eq!(before[mdat.clone()], after[mdat]);

        // A size under 8 inside a track stops that track only.
        let tiny = cat(&[4u32.to_be_bytes().to_vec(), b"udta".to_vec(), filler(20, 13)]);
        let trak = bx(b"trak", &cat(&[bx(b"tkhd", &filler(84, 14)), tiny]));
        let moov = bx(b"moov", &cat(&[mvhd(), trak, android_udta()]));
        let before = cat(&[ftyp_mp4(), moov, bx(b"mdat", &frames())]);
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["moov/udta"], "the moov level carries on after the broken track");
        assert_eq!(r.stopped_early.len(), 1);
        assert!(r.stopped_early[0].contains("a moov/trak"), "{}", r.stopped_early[0]);
        assert_only_reported_boxes_changed(&before, &after, &r);
    }

    /// Seen red: with every file sniffed as MP4, the read-only WebM file was
    /// opened for writing and the call failed with "Access is denied." Since
    /// WebM is cleaned too (2026-12-08), this holds for a WebM with nothing in
    /// it to remove: it is walked through a read-only handle only.
    #[test]
    fn webm_is_left_untouched_and_never_opened_for_writing() {
        // An EBML header for a WebM file, then bytes that happen to spell
        // MP4 box names, which must not matter.
        let mut webm = vec![0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42, 0x86, 0x81, 0x01];
        webm.extend_from_slice(b"\x42\x82\x84webm");
        webm.extend(cat(&[bx(b"moov", &android_udta()), xmp_uuid()]));

        let path = temp_path();
        std::fs::write(&path, &webm).unwrap();
        let mut perms = std::fs::metadata(&path).unwrap().permissions();
        perms.set_readonly(true);
        std::fs::set_permissions(&path, perms.clone()).unwrap();

        let result = strip_video_metadata_in_place(&path);
        let after = std::fs::read(&path).unwrap();
        perms.set_readonly(false);
        std::fs::set_permissions(&path, perms).unwrap();
        let _ = std::fs::remove_file(&path);

        let r = result.expect("a WebM file must not even be opened for writing");
        assert_eq!(r.kind, VideoKind::Matroska);
        assert!(!r.changed() && !r.complete());
        assert_eq!(after, webm);

        let (after, r) = strip_mem(&webm);
        assert_eq!((r.kind, after), (VideoKind::Matroska, webm));
        let (after, r) = strip_mem(b"just some text, not a video");
        assert_eq!((r.kind, after.as_slice()), (VideoKind::Other, &b"just some text, not a video"[..]));
    }

    /// Seen red: with the "only in a file with a movie" condition removed,
    /// the HEIF picture's own meta box was zeroed (the report was no longer
    /// empty).
    #[test]
    fn a_heif_still_picture_keeps_its_top_level_meta() {
        let meta = bx(b"meta", &cat(&[vec![0; 4], bx(b"hdlr", &filler(25, 15)), bx(b"pitm", &[0, 0, 0, 0, 0, 1])]));
        let before = cat(&[bx(b"ftyp", b"heic\0\0\0\0mif1heic"), meta, bx(b"mdat", &frames())]);
        let (after, r) = strip_file(&before);
        assert_eq!(r.kind, VideoKind::Mp4Family);
        assert!(!r.found_moov && !r.changed() && !r.complete());
        assert_eq!(after, before);

        // In a movie, the same top-level meta is neutralised.
        let before = cat(&[movie(Layout::MoovFirst, ftyp_mp4(), &Extras::default()), bx(b"meta", b"\0\0\0\0TOP-META")]);
        let (after, r) = strip_file(&before);
        assert_eq!(r.paths(), vec!["meta"]);
        assert!(!contains(&after, b"TOP-META"));
    }

    /// Seen red: with the size check dropped, an `ftyp` claiming 4 bytes
    /// counted as an MP4 ("size smaller than a header" failed).
    #[test]
    fn is_mp4_family_reads_the_first_box() {
        assert!(is_mp4_family(&ftyp_mp4()));
        assert!(is_mp4_family(&ftyp_qt()[..8]), "eight bytes are enough");
        assert!(is_mp4_family(&bx64(b"ftyp", b"isom\0\0\0\0")), "a 64-bit size is allowed");
        assert!(!is_mp4_family(&[0x1A, 0x45, 0xDF, 0xA3, 0x9F, 0x42, 0x86, 0x81]), "WebM");
        assert!(!is_mp4_family(b"\xFF\xD8\xFF\xE0\x00\x10JFIF"), "JPEG");
        assert!(!is_mp4_family(&ftyp_mp4()[..7]), "too short to tell");
        assert!(!is_mp4_family(b"\0\0\0\x04ftypisom"), "size smaller than a header");
        assert!(!is_mp4_family(b"\0\0\0\0ftypisom"), "size 0: the whole file is ftyp");
        assert!(!is_mp4_family(&bx(b"moov", &mvhd())), "no ftyp first");
    }

    /// Seen red: with `free` boxes inside moov and trak neutralised again,
    /// the second run reported the four boxes the first run had made there.
    #[test]
    fn running_twice_changes_nothing_more() {
        for layout in [Layout::MoovFirst, Layout::MdatFirst] {
            let before = movie(layout, ftyp_mp4(), &everything());
            let (once, r1) = strip_file(&before);
            assert_eq!(r1.neutralised.len(), 5);
            let (twice, r2) = strip_file(&once);
            assert!(!r2.changed() && r2.bytes_zeroed == 0, "{:?}", r2.paths());
            assert!(r2.complete());
            assert_eq!(twice, once);
        }
    }

    // ---------- fuzz-style ----------

    /// A small fixed-seed random number generator (xorshift64*), so the
    /// "random" files are the same on every run and need no new crate.
    struct Rng(u64);

    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 >> 12;
            self.0 ^= self.0 << 25;
            self.0 ^= self.0 >> 27;
            self.0.wrapping_mul(0x2545_F491_4F6C_DD1D)
        }
        fn below(&mut self, n: u64) -> u64 {
            if n == 0 { 0 } else { self.next() % n }
        }
        fn bytes(&mut self, n: usize) -> Vec<u8> {
            (0..n).map(|_| self.next() as u8).collect()
        }
    }

    const NAMES: [&[u8; 4]; 12] =
        [b"moov", b"trak", b"udta", b"meta", b"uuid", b"mdat", b"free", b"mvhd", b"tkhd", b"ftyp", b"mdia", b"\xA9xyz"];

    /// A random run of boxes, nested up to three deep, with sizes that are
    /// usually right and sometimes 0, 64-bit, or simply wrong.
    fn random_boxes(rng: &mut Rng, depth: u32) -> Vec<u8> {
        let mut out = Vec::new();
        for _ in 0..rng.below(5) {
            let name: [u8; 4] = if rng.below(8) == 0 {
                let b = rng.bytes(4);
                [b[0], b[1], b[2], b[3]]
            } else {
                *NAMES[rng.below(NAMES.len() as u64) as usize]
            };
            let payload = if depth < 3 && matches!(&name, b"moov" | b"trak" | b"udta" | b"meta") && rng.below(4) != 0 {
                random_boxes(rng, depth + 1)
            } else if &name == b"uuid" && rng.below(2) == 0 {
                let n = rng.below(20) as usize;
                cat(&[XMP_UUID.to_vec(), rng.bytes(n)])
            } else {
                let n = rng.below(40) as usize;
                rng.bytes(n)
            };
            match rng.below(10) {
                0 => out.extend(bx0(&name, &payload)),
                1 => {
                    let large = if rng.below(2) == 0 { (payload.len() + 16) as u64 } else { rng.next() >> rng.below(64) };
                    out.extend(1u32.to_be_bytes());
                    out.extend(name);
                    out.extend(large.to_be_bytes());
                    out.extend(payload);
                }
                2 => {
                    let wrong = if rng.below(2) == 0 { rng.below(80) as u32 } else { rng.next() as u32 };
                    out.extend(wrong.to_be_bytes());
                    out.extend(name);
                    out.extend(payload);
                }
                _ => out.extend(bx(&name, &payload)),
            }
        }
        out
    }

    fn random_file(rng: &mut Rng, i: usize) -> Vec<u8> {
        match rng.below(5) {
            // A real WebM (sizes known, or a live recording's), damaged, maybe cut short.
            4 => {
                let mut f = webm(rng.below(2) == 0, rng.below(2) == 0);
                for _ in 0..rng.below(4) {
                    let at = rng.below(f.len() as u64) as usize;
                    f[at] = rng.next() as u8;
                }
                if rng.below(3) == 0 {
                    let keep = rng.below(f.len() as u64 + 1) as usize;
                    f.truncate(keep);
                }
                f
            }
            // Plain noise, sometimes with an ftyp header in front.
            0 => {
                let n = rng.below(200) as usize;
                let noise = rng.bytes(n);
                if rng.below(2) == 0 { cat(&[ftyp_mp4(), noise]) } else { noise }
            }
            // A random box tree behind a real ftyp.
            1 => cat(&[ftyp_mp4(), random_boxes(rng, 0)]),
            // A real movie, damaged: a few bytes changed, maybe cut short.
            _ => {
                let layout = if i % 2 == 0 { Layout::MoovFirst } else { Layout::MdatFirst };
                let mut f = movie(layout, ftyp_mp4(), &everything());
                for _ in 0..rng.below(4) {
                    let at = rng.below(f.len() as u64) as usize;
                    f[at] = rng.next() as u8;
                }
                if rng.below(3) == 0 {
                    let keep = rng.below(f.len() as u64 + 1) as usize;
                    f.truncate(keep);
                }
                f
            }
        }
    }

    /// Seen red: with the zeros written one byte past each box's end, the
    /// in-memory strip failed trying to write past the end of the buffer
    /// (WriteZero) on a box at the very end of a file.
    #[test]
    fn random_inputs_never_panic_or_change_size() {
        let mut rng = Rng(0x5EED_CAFE_F00D_0001);
        let mut walked = 0;
        for i in 0..4000 {
            let before = random_file(&mut rng, i);
            let (after, r) = strip_mem(&before);
            assert_only_reported_boxes_changed(&before, &after, &r);
            if r.kind == VideoKind::Mp4Family {
                walked += 1;
            }
            // Running again finds nothing more to do.
            let (again, r2) = strip_mem(&after);
            assert!(!r2.changed(), "input {i}: second run changed {:?}", r2.paths());
            assert_eq!(again, after, "input {i}");
            // Now and then through a real file: the same answer.
            if i % 64 == 0 {
                let (after_file, r_file) = strip_file(&before);
                assert_eq!(after_file, after, "input {i}: file and memory must agree");
                assert_eq!(r_file, r);
            }
        }
        assert!(walked > 2000, "most inputs should reach the box walk, got {walked}");
    }
    // ---------- when it was filmed (the privacy review, 2026-12-08) ----------

    /// A full box: version and flags, then a creation and a modification time (64-bit for
    /// version 1, 32-bit otherwise), then `rest`.
    fn dated(name: &[u8; 4], version: u8, created: u64, modified: u64, rest: &[u8]) -> Vec<u8> {
        let mut p = vec![version, 0, 0, 0];
        if version == 1 {
            p.extend_from_slice(&created.to_be_bytes());
            p.extend_from_slice(&modified.to_be_bytes());
        } else {
            p.extend_from_slice(&(created as u32).to_be_bytes());
            p.extend_from_slice(&(modified as u32).to_be_bytes());
        }
        p.extend_from_slice(rest);
        bx(name, &p)
    }

    /// 2026-06-01, in seconds since 1904 (the movie headers' clock).
    const FILMED: u64 = 3_863_548_800;

    /// A movie whose movie, track and media headers all say when it was filmed: `mvhd` and
    /// `mdhd` in the 32-bit form, `tkhd` in the 64-bit form.
    fn dated_movie() -> Vec<u8> {
        let minf = bx(b"minf", &bx(b"vmhd", &filler(12, 7)));
        let mdia = bx(b"mdia", &cat(&[dated(b"mdhd", 0, FILMED, FILMED + 5, &filler(12, 21)), bx(b"hdlr", &filler(25, 9)), minf]));
        let trak = bx(b"trak", &cat(&[dated(b"tkhd", 1, FILMED, FILMED + 5, &filler(68, 22)), mdia]));
        let moov = bx(b"moov", &cat(&[dated(b"mvhd", 0, FILMED, FILMED + 5, &filler(88, 23)), trak]));
        cat(&[ftyp_mp4(), moov, bx(b"mdat", &frames())])
    }

    /// WHEN IT WAS FILMED GOES TOO (the privacy review, 2026-12-08). The creation and modification
    /// times in the movie header (`mvhd`), each track header (`tkhd`) and each media header
    /// (`mdhd`) are set to zero where they stand, 32-bit or 64-bit by the box's version, and
    /// nothing else in those boxes changes (the time scale and the duration that playback needs
    /// stay). Seen red 2026-12-08 against the strip before, which never touched those boxes:
    /// "mvhd: its times must be zero".
    #[test]
    fn when_it_was_filmed_is_zeroed_in_every_movie_header() {
        let before = dated_movie();
        let (after, r) = strip_mem(&before);
        assert_eq!(after.len(), before.len(), "the size must never change");
        for (name, version) in [(b"mvhd", 0u8), (b"tkhd", 1), (b"mdhd", 0)] {
            let b = find_box(&before, name);
            let times = b.start + 12..b.start + 12 + if version == 1 { 16 } else { 8 };
            assert!(after[times.clone()].iter().all(|&x| x == 0), "{}: its times must be zero", show_name(name));
            assert_eq!(after[b.start..times.start], before[b.start..times.start], "{}: its header and version kept", show_name(name));
            assert_eq!(after[times.end..b.end], before[times.end..b.end], "{}: the rest kept", show_name(name));
        }
        assert!(r.changed() && r.complete(), "{r:?}");
        let fields: Vec<(&str, u64)> = r.fields_zeroed.iter().map(|z| (z.path.as_str(), z.len)).collect();
        assert_eq!(fields, vec![("moov/mvhd", 8), ("moov/trak/tkhd", 16), ("moov/trak/mdia/mdhd", 8)]);
        assert!(r.neutralised.is_empty() && r.bytes_zeroed == 32, "{r:?}");
        assert_only_reported_boxes_changed(&before, &after, &r);
        assert_eq!(find_box(&after, b"mdat"), find_box(&before, b"mdat"));
        assert_eq!(after[find_box(&before, b"mdat")], before[find_box(&before, b"mdat")], "the frames untouched");
        // Times already zero are left as they are: a second run changes nothing.
        let (again, r2) = strip_mem(&after);
        assert!(!r2.changed() && again == after, "{r2:?}");
    }

    /// A producer reference time (`prft`: the wall-clock time a live encoder made a piece of the
    /// file, in NTP form) is neutralised like the other metadata boxes. Seen red 2026-12-08
    /// against the strip before: the report was `[]` where `["prft"]` was expected.
    #[test]
    fn a_producer_reference_time_is_neutralised() {
        let ntp = 0xEA1F_3B80_1234_5678u64.to_be_bytes();
        let prft = bx(b"prft", &cat(&[vec![0; 4], 1u32.to_be_bytes().to_vec(), ntp.to_vec(), 0u32.to_be_bytes().to_vec()]));
        let before = cat(&[movie(Layout::MoovFirst, ftyp_mp4(), &Extras::default()), prft]);
        let (after, r) = strip_mem(&before);
        assert_eq!(r.paths(), vec!["prft"]);
        assert!(!contains(&after, &ntp), "the wall-clock time must be gone");
        assert_only_reported_boxes_changed(&before, &after, &r);
    }

    // ---------- WebM and Matroska (the privacy review, 2026-12-08) ----------

    /// The size of an EBML element as a variable-length number, in the fewest bytes.
    fn vsize(n: usize) -> Vec<u8> {
        for w in 1..=8usize {
            if (n as u64) < (1u64 << (7 * w)) - 1 {
                let v = (n as u64) | (1u64 << (7 * w));
                return v.to_be_bytes()[8 - w..].to_vec();
            }
        }
        unreachable!()
    }

    /// One EBML element: its id as written, its size, its data.
    fn el(id: &[u8], data: &[u8]) -> Vec<u8> {
        cat(&[id.to_vec(), vsize(data.len()), data.to_vec()])
    }

    /// An element whose size is "unknown" (all ones), as a live recording writes its Segment and
    /// Clusters: it runs until something that cannot be inside it begins.
    fn el_open(id: &[u8], data: &[u8]) -> Vec<u8> {
        cat(&[id.to_vec(), vec![0x01, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF], data.to_vec()])
    }

    /// 2026-06-01, in nanoseconds since 2001 (Matroska's DateUTC).
    const MADE_NS: i64 = 801_964_800_000_000_000;

    const INFO: [u8; 4] = [0x15, 0x49, 0xA9, 0x66];
    const SEGMENT: [u8; 4] = [0x18, 0x53, 0x80, 0x67];
    const CLUSTER: [u8; 4] = [0x1F, 0x43, 0xB6, 0x75];

    fn ebml_header() -> Vec<u8> {
        el(&[0x1A, 0x45, 0xDF, 0xA3], &cat(&[el(&[0x42, 0x86], &[1]), el(&[0x42, 0x82], b"webm"), el(&[0x42, 0x87], &[4]), el(&[0x42, 0x85], &[2])]))
    }

    /// The Segment's Info: the time scale, the muxing and writing programs, when it was made, a
    /// title and a file name, and the duration; `crc` puts a CRC-32 element first.
    fn mkv_info(crc: bool) -> Vec<u8> {
        let mut parts = Vec::new();
        if crc {
            parts.push(el(&[0xBF], &[0x12, 0x34, 0x56, 0x78]));
        }
        parts.extend([
            el(&[0x2A, 0xD7, 0xB1], &[0x0F, 0x42, 0x40]),
            el(&[0x4D, 0x80], b"Lavf60.3.100"),
            el(&[0x57, 0x41], b"Lavf60.3.100 on Bob's laptop"),
            el(&[0x44, 0x61], &MADE_NS.to_be_bytes()),
            el(&[0x7B, 0xA9], b"Grandma's 90th birthday"),
            el(&[0x73, 0x84], b"grandma-party.mkv"),
            el(&[0x44, 0x89], &[0x40, 0x8F, 0x40, 0, 0, 0, 0, 0]),
        ]);
        el(&INFO, &cat(&parts))
    }

    fn mkv_tracks() -> Vec<u8> {
        el(&[0x16, 0x54, 0xAE, 0x6B], &el(&[0xAE], &cat(&[el(&[0xD7], &[1]), el(&[0x83], &[1]), el(&[0x86], b"V_VP9")])))
    }

    /// One frame's bytes (filler, so no element id can be read out of them by accident).
    fn mkv_frame(n: usize) -> Vec<u8> {
        el(&[0xA3], &filler(200, n))
    }

    fn mkv_cluster(n: usize, open: bool) -> Vec<u8> {
        let body = cat(&[el(&[0xE7], &[n as u8]), mkv_frame(n)]);
        if open { el_open(&CLUSTER, &body) } else { el(&CLUSTER, &body) }
    }

    /// Where it was recorded and when, as a tag.
    fn mkv_tags() -> Vec<u8> {
        let simple = |name: &[u8], value: &[u8]| el(&[0x67, 0xC8], &cat(&[el(&[0x45, 0xA3], name), el(&[0x44, 0x87], value)]));
        el(&[0x12, 0x54, 0xC3, 0x67], &el(&[0x73, 0x73], &cat(&[simple(b"RECORDING_LOCATION", PLACE), simple(b"DATE_RECORDED", b"2026-06-01")])))
    }

    /// A whole WebM. `live`: as a browser or a phone records one, the Segment and every Cluster of
    /// unknown size (the tags then come after the last cluster, where a reader finds them only by
    /// walking the clusters).
    fn webm(live: bool, crc: bool) -> Vec<u8> {
        let body = cat(&[mkv_info(crc), mkv_tracks(), mkv_cluster(1, live), mkv_cluster(2, live), mkv_tags()]);
        let segment = if live { el_open(&SEGMENT, &body) } else { el(&SEGMENT, &body) };
        cat(&[ebml_header(), segment])
    }

    /// The (id, data range) of each element between `start` and `end`, read the way any EBML
    /// reader reads them (sizes known: the test files below have known sizes where this is used).
    fn ebml_children(b: &[u8], start: usize, end: usize) -> Vec<(Vec<u8>, Range<usize>)> {
        let vlen = |x: u8| x.leading_zeros() as usize + 1;
        let mut out = Vec::new();
        let mut pos = start;
        while pos < end {
            let il = vlen(b[pos]);
            let id = b[pos..pos + il].to_vec();
            let sl = vlen(b[pos + il]);
            let mut size = (b[pos + il] as u64) & ((1u64 << (8 - sl)) - 1);
            for k in 1..sl {
                size = (size << 8) | b[pos + il + k] as u64;
            }
            let data = pos + il + sl;
            out.push((id, data..data + size as usize));
            pos = data + size as usize;
        }
        assert_eq!(pos, end, "the elements fill their parent exactly");
        out
    }

    /// WEBM AND MATROSKA ARE CLEANED TOO (the privacy review, 2026-12-08: they were sent as they
    /// came, by both apps and the relay). In the Segment's Info, DateUTC (when it was made), the
    /// Title and the file names become Void elements of exactly their length; the muxing and
    /// writing programs' names (required elements) are blanked to zeros, which read as empty;
    /// the Tags, where a recording's place and date are written, become a Void. The file keeps its
    /// length, every other element stays where it was, and the tracks and frames are untouched, in
    /// a file with known sizes and in a live recording whose Segment and Clusters have none. Seen
    /// red 2026-12-08 against the strip before, which left every WebM untouched: "the date it was
    /// made must be gone".
    #[test]
    fn webm_loses_its_date_title_programs_and_tags() {
        for live in [false, true] {
            let before = webm(live, false);
            let (after, r) = strip_mem(&before);
            assert_eq!(after.len(), before.len(), "live {live}: the size must never change");
            assert!(!contains(&after, &MADE_NS.to_be_bytes()), "live {live}: the date it was made must be gone");
            assert!(!contains(&after, b"Grandma") && !contains(&after, b"grandma-party"), "live {live}: the title and file name must be gone");
            assert!(!contains(&after, b"Lavf60") && !contains(&after, b"Bob's laptop"), "live {live}: the programs' names must be gone");
            assert!(!contains(&after, PLACE) && !contains(&after, b"DATE_RECORDED"), "live {live}: the tags must be gone");
            assert!(contains(&after, &mkv_tracks()), "live {live}: the tracks untouched");
            for n in [1, 2] {
                assert!(contains(&after, &mkv_frame(n)), "live {live}: frame {n} untouched");
            }
            assert_eq!(r.kind, VideoKind::Matroska);
            assert!(r.changed() && r.complete(), "live {live}: {r:?}");
            assert_eq!(r.paths(), vec!["Info/DateUTC", "Info/Title", "Info/SegmentFilename", "Tags"], "live {live}");
            let fields: Vec<&str> = r.fields_zeroed.iter().map(|z| z.path.as_str()).collect();
            assert_eq!(fields, vec!["Info/MuxingApp", "Info/WritingApp"], "live {live}");
            assert_only_reported_boxes_changed(&before, &after, &r);
            let (again, r2) = strip_mem(&after);
            assert!(!r2.changed() && again == after, "live {live}: a second run changes nothing: {r2:?}");
        }
        // Any EBML reader still reads it: the Info's children are where they were, the removed ones
        // now Void elements (0xEC), and the programs' names the same length, all zeros.
        let before = webm(false, true);
        let (after, _) = strip_mem(&before);
        let seg = &ebml_children(&after, ebml_header().len(), after.len())[0];
        assert_eq!(seg.0, SEGMENT.to_vec());
        let level1 = ebml_children(&after, seg.1.start, seg.1.end);
        let ids: Vec<Vec<u8>> = level1.iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(ids, vec![INFO.to_vec(), vec![0x16, 0x54, 0xAE, 0x6B], CLUSTER.to_vec(), CLUSTER.to_vec(), vec![0xEC]], "the tags became a Void");
        let info = ebml_children(&after, level1[0].1.start, level1[0].1.end);
        let ids: Vec<Vec<u8>> = info.iter().map(|(id, _)| id.clone()).collect();
        assert_eq!(
            ids,
            vec![vec![0xEC], vec![0x2A, 0xD7, 0xB1], vec![0x4D, 0x80], vec![0x57, 0x41], vec![0xEC], vec![0xEC], vec![0xEC], vec![0x44, 0x89]],
            "the CRC-32 (no longer right) and the removed ones became Voids"
        );
        assert!(after[info[2].1.clone()].iter().all(|&x| x == 0) && info[2].1.len() == 12, "the muxing program blanked");
        assert!(after[info[3].1.clone()].iter().all(|&x| x == 0), "the writing program blanked");
    }

    /// A WebM cut off part way (a recording that stopped, a download that did not finish) is
    /// cleaned as far as it reads and says it stopped early, so the apps count it as not checked.
    /// Seen red 2026-12-08 against the strip before: the cut file was not changed at all.
    #[test]
    fn a_cut_webm_is_cleaned_as_far_as_it_reads_and_says_so() {
        let whole = webm(false, false);
        let cut_at = whole.len() - 30; // inside the tags
        let before = whole[..cut_at].to_vec();
        let (after, r) = strip_mem(&before);
        assert!(!contains(&after, &MADE_NS.to_be_bytes()), "what was read is cleaned");
        assert!(!r.complete() && !r.stopped_early.is_empty(), "and it says it stopped: {r:?}");
        assert_only_reported_boxes_changed(&before, &after, &r);
    }
}
