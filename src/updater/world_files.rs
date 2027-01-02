//! The game's world, arriving by itself after a small first download (2027-01-01;
//! docs/design/downloadable-packs.md section 7). The operator: "Why is it so big?" and "Can we separate what
//! is absolutely necessary from what can be loaded after?"
//!
//! A computer's first download holds the program and what Chat and the tools read
//! (scripts/lib/release-files.js, "THE FIRST DOWNLOAD"). Beside them lie the list of its release's files and
//! a note that some are not here yet ([`super::desktop::LEFT_OUT_NAME`]; the program alone, whose first
//! update leaves the world out, has the same note). While the note is there, [`World`] fetches them, from
//! the first start on, and Play waits for them (engine/world_prep.rs).
//!
//! WHERE FROM: the release's whole package ([`WHOLE`]), read a stretch at a time over HTTP ranges
//! ([`arrive`]). Its own list, at its end, says where each file lies in it and how long it is packed
//! ([`directory`]); files that lie side by side come in one stretch, up to [`STRETCH_BYTES`]. So about 607 MB
//! come over the line, where the raw file host an update reads sends the same files unpacked, about 960 MB.
//! Every platform's whole package holds the same files, so one name serves them all.
//!
//! WHAT IS KEPT: a file only when its size and SHA-256 are the ones on the list of this version's files: the
//! one that came beside the program, or for a version an update brought, the one the release's signed
//! manifest names. A file that was never there takes its place as soon as it is checked, by a rename, so
//! nobody reads half of one and no restart is needed: nothing has read it before, since Play waits. A file
//! the person has is never touched, except one that arrived for an earlier version and is still as it came.
//!
//! IT NEVER uses a connection that is paid by the amount before the person says so, fills the disk past what
//! `data/gui/new_packs.ron` leaves free, or goes on while it is paused. What has arrived stays: it goes on
//! from there, also after a restart.

use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{Cursor, Read};
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::data_sync::{self, DataFile, DataManifest, Held};
use super::desktop::{self, LeftOut};
use super::fetch;

/// The release's whole package the files come out of.
pub const WHOLE: &str = "HumanityOS-linux-x64-whole.zip";

/// The most that comes in one stretch, packed, unless one file alone is longer: small enough that a pause,
/// or a connection that became one paid by the amount, is noticed soon.
pub const STRETCH_BYTES: u64 = 8 * 1024 * 1024;

/// In the updates folder: the stretch under way and the file being unpacked.
const FOLDER: &str = "world-arriving";

/// Where the files of letters are: once one came, the words are drawn again.
const LETTERS: &str = "data/fonts/";

/// How long a wait for the line's sake is at the most before it asks again whether it still has to be.
const LOOK_UP: Duration = Duration::from_millis(100);

/// The longest list a whole package may carry at its end (v0.1601.0's is 1 MB for 9,084 files).
const DIRECTORY_MAX: u64 = 32 * 1024 * 1024;

// ── The whole package's own list ────────────────────────────────────────────────────────────────────────

/// One thing in the whole package, where its list says it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Entry {
    /// Its path in the app's folder: the package's own folder taken off. A folder ends with `/`.
    pub path: String,
    /// Where it begins in the package (its own short header, then its bytes).
    pub at: u64,
    pub packed: u64,
    pub size: u64,
    /// 0: as it is; 8: deflated.
    pub method: u16,
}

/// The package's list: everything in it by where it lies, and where the last one ends.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Directory {
    pub entries: Vec<Entry>,
    pub end: u64,
}

fn u16_at(b: &[u8], i: usize) -> Option<u64> {
    Some(u16::from_le_bytes(b.get(i..i + 2)?.try_into().ok()?) as u64)
}

fn u32_at(b: &[u8], i: usize) -> Option<u64> {
    Some(u32::from_le_bytes(b.get(i..i + 4)?.try_into().ok()?) as u64)
}

/// Where the list lies, from the package's last bytes (`tail`): its first byte and its length.
fn directory_place(tail: &[u8]) -> Result<(u64, u64), String> {
    let mark = (0..=tail.len().saturating_sub(22)).rev().find(|&i| tail.get(i..i + 4) == Some(b"PK\x05\x06")).ok_or("no list at the end of the package")?;
    match (u32_at(tail, mark + 16), u32_at(tail, mark + 12)) {
        // 0xffffffff: a package past 4 GB says it elsewhere. Ours is under one.
        (Some(at), Some(len)) if at < u32::MAX as u64 && len <= DIRECTORY_MAX => Ok((at, len)),
        _ => Err("the package's list is not one this reads".into()),
    }
}

/// The list itself, `bytes` read from the package's byte `end` on.
fn parse_directory(bytes: &[u8], end: u64) -> Result<Directory, String> {
    const SHORT: &str = "the package's list stops short";
    let mut entries = Vec::new();
    let mut i = 0usize;
    while bytes.get(i..i + 4) == Some(b"PK\x01\x02") {
        let long = |at: usize| u32_at(bytes, i + at).ok_or(SHORT);
        let short = |at: usize| u16_at(bytes, i + at).ok_or(SHORT);
        let (name, extra, comment) = (short(28)? as usize, short(30)? as usize, short(32)? as usize);
        let full = std::str::from_utf8(bytes.get(i + 46..i + 46 + name).ok_or(SHORT)?).map_err(|_| "a name in the package is not text")?;
        let path = full.split_once('/').map_or("", |(_, rest)| rest).to_string();
        entries.push(Entry { path, at: long(42)?, packed: long(20)?, size: long(24)?, method: short(10)? as u16 });
        i += 46 + name + extra + comment;
    }
    if entries.is_empty() {
        return Err("the package's list is empty".into());
    }
    entries.sort_by_key(|e| e.at);
    Ok(Directory { entries, end })
}

/// The bytes `start` to `start + len` of `url`, and the whole file's length.
fn read_range(agent: &ureq::Agent, url: &str, start: u64, len: u64) -> Result<(Vec<u8>, u64), String> {
    use crate::net::http::RequestExt;
    let response = agent.get(url).header("User-Agent", "HumanityOS-Updater").bytes(start, start + len.max(1) - 1).call().map_err(|e| format!("{url}: {e}"))?;
    let whole = crate::net::http::header(&response, "Content-Range").and_then(|r| r.rsplit('/').next()?.trim().parse::<u64>().ok());
    let (Some(whole), true) = (whole, response.status() == 206) else {
        return Err(humanity_core::i18n::tf("app_update.why.no_stretches", &[("url", &url)]));
    };
    let mut bytes = Vec::new();
    response.into_body().into_reader().take(len).read_to_end(&mut bytes).map_err(|e| format!("{url}: {e}"))?;
    Ok((bytes, whole))
}

/// The list of the whole package at `url`, read from its end.
pub fn directory(agent: &ureq::Agent, url: &str) -> Result<Directory, String> {
    let (_, whole) = read_range(agent, url, 0, 1)?;
    // The mark at the very end is 22 bytes, after it a comment of 64 KB at the most.
    let from = whole.saturating_sub(22 + 65_535);
    let (tail, _) = read_range(agent, url, from, whole - from)?;
    let (at, len) = directory_place(&tail).map_err(|e| format!("{url}: {e}"))?;
    let (bytes, _) = read_range(agent, url, at, len)?;
    parse_directory(&bytes, at).map_err(|e| format!("{url}: {e}"))
}

// ── What is missing, and in which stretches it comes ────────────────────────────────────────────────────

/// A file to bring, and whether it takes the place of one that arrived for an earlier version.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Missing<'a> {
    pub file: &'a DataFile,
    pub replace: bool,
}

/// What `root` lacks of the files on `list`: the ones that are not there, unless the program brings them
/// itself, or the person removed them (`held` says an update wrote them, or the mark of a removal is
/// there); and the ones that came for an earlier version and are still as they came.
pub fn missing<'a>(list: &'a DataManifest, held: &Held, root: &Path) -> Vec<Missing<'a>> {
    let mut out = Vec::new();
    for file in &list.files {
        if file.compiled_in || !data_sync::safe_path(&file.path) || data_sync::removed_by_person(root, file) {
            continue;
        }
        let at = root.join(&file.path);
        if !at.is_file() {
            if !held.files.contains_key(&file.path) {
                out.push(Missing { file, replace: false });
            }
            continue;
        }
        // Read only where the record names another file than the list does, which is next to never.
        let older = held.expected(&file.path).filter(|e| !e.eq_ignore_ascii_case(&file.sha256));
        if older.is_some_and(|e| data_sync::file_sha256(&at).is_some_and(|now| now.eq_ignore_ascii_case(e))) {
            out.push(Missing { file, replace: true });
        }
    }
    out
}

/// A stretch of the package: where it begins, how long it is, and the files in it that are wanted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Stretch<'a> {
    pub start: u64,
    pub len: u64,
    pub files: Vec<(Missing<'a>, Entry)>,
}

/// `wanted` as stretches of the package `dir` lists: what begins with one of `first` before the rest, in
/// its order, and otherwise in the order they lie there.
pub fn stretches<'a>(dir: &Directory, wanted: &[Missing<'a>], first: &[String]) -> Result<Vec<Stretch<'a>>, String> {
    let turn = |path: &str| first.iter().position(|f| path.starts_with(f.as_str())).unwrap_or(first.len());
    let mut left: HashMap<&str, &Missing<'a>> = wanted.iter().map(|m| (m.file.path.as_str(), m)).collect();
    let mut out: Vec<Stretch<'a>> = Vec::new();
    for (i, e) in dir.entries.iter().enumerate() {
        let Some(m) = left.remove(e.path.as_str()) else { continue };
        if e.size != m.file.size {
            return Err(format!("{}: {} bytes in the package, {} on the list", e.path, e.size, m.file.size));
        }
        let end = dir.entries.get(i + 1).map_or(dir.end, |next| next.at);
        let Some(len) = end.checked_sub(e.at).filter(|len| *len > e.packed) else {
            return Err(format!("{}: the package's list puts it over its neighbour", e.path));
        };
        match out.last_mut() {
            Some(s) if s.start + s.len == e.at && s.len + len <= STRETCH_BYTES && s.files.iter().all(|(m, _)| turn(&m.file.path) == turn(&e.path)) => {
                s.len += len;
                s.files.push((m.clone(), e.clone()));
            }
            _ => out.push(Stretch { start: e.at, len, files: vec![(m.clone(), e.clone())] }),
        }
    }
    match left.keys().next() {
        Some(gone) => Err(format!("{gone} is not in the package")),
        None => {
            out.sort_by_key(|s| s.files.first().map_or(first.len(), |(m, _)| turn(&m.file.path)));
            Ok(out)
        }
    }
}

/// Take one file out of a stretch's `bytes`, which begin at the package's byte `start`, into `to`: kept
/// only when its SHA-256 is the list's.
fn unpack(bytes: &[u8], start: u64, entry: &Entry, file: &DataFile, to: &Path) -> Result<(), String> {
    let short = || format!("{}: the stretch stops short", file.path);
    let head = (entry.at - start) as usize;
    if bytes.get(head..head + 4) != Some(b"PK\x03\x04") {
        return Err(format!("{}: the package holds something else there", file.path));
    }
    let skip = 30 + u16_at(bytes, head + 26).ok_or_else(short)? + u16_at(bytes, head + 28).ok_or_else(short)?;
    let from = head + skip as usize;
    let packed = Cursor::new(bytes.get(from..from + entry.packed as usize).ok_or_else(short)?);
    // Never more than the file has: a stretch that unpacks to more stops there, and its hash refuses it.
    let sha = match entry.method {
        0 => desktop::write_hashed(&mut packed.take(file.size + 1), to),
        8 => desktop::write_hashed(&mut flate2::read::DeflateDecoder::new(packed).take(file.size + 1), to),
        other => return Err(format!("{}: packed in a way ({other}) this does not read", file.path)),
    }
    .map_err(|e| format!("{}: {e}", to.display()))?;
    if sha.eq_ignore_ascii_case(&file.sha256) {
        return Ok(());
    }
    let _ = std::fs::remove_file(to);
    Err(format!("{}: the list names {}, the package's is {sha}", file.path, file.sha256))
}

/// Put a checked file in its place under `root`. One that is there by now (the Maps page brought its map
/// packs meanwhile, or the person put it there) is left.
fn place(root: &Path, m: &Missing, from: &Path) -> Result<(), String> {
    if data_sync::through_link(root, &m.file.path) {
        return Err(format!("{}: its folder is a link to another place", m.file.path));
    }
    let to = root.join(&m.file.path);
    if to.is_file() && !m.replace {
        let _ = std::fs::remove_file(from);
        return Ok(());
    }
    if let Some(dir) = to.parent() {
        std::fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    }
    // On the disk itself before it has its name: after a power cut a file that stands there is whole.
    std::fs::OpenOptions::new().write(true).open(from).and_then(|f| f.sync_all()).map_err(|e| format!("{}: {e}", from.display()))?;
    std::fs::rename(from, &to).map_err(|e| format!("{}: {e}", to.display()))
}

// ── Bringing them ───────────────────────────────────────────────────────────────────────────────────────

/// What bringing the files needs.
pub struct Job {
    /// The version running: its release, the app's folder and the updates folder.
    pub files: desktop::Job,
    /// Where the whole package is, in order.
    pub packages: Vec<String>,
    /// The signed list of this version's files, for a version whose own list did not come beside the program.
    pub signed_list: Box<dyn Fn() -> Result<Vec<u8>, String> + Send>,
    /// Whether the connection is paid by the amount; None when this system does not say.
    pub metered: fn() -> Option<bool>,
    /// Free bytes on the disk of a folder, and how many of them are to stay free.
    pub free: fn(&Path) -> Option<u64>,
    pub keep_free: u64,
    /// While somebody plays or talks: this share of the line's speed, and so many bytes a second as long as
    /// that speed is not known.
    pub busy_share: f64,
    pub busy_start: f64,
    /// What begins with one of these comes before the rest (large_download.json `first_to_come`).
    pub first: Vec<String>,
}

/// What the thread that brings them and the app tell each other.
#[derive(Debug, Default)]
pub struct Told {
    /// The app: stop, and keep what has arrived.
    pub stop: AtomicBool,
    /// The app: the person said yes to a connection that is paid by the amount.
    pub any_line: AtomicBool,
    /// The app: somebody plays or talks, so only a share of the line and of the disk is taken.
    pub busy: AtomicBool,
    /// The thread: the first stretch is on its way, and this many packed bytes are still to come.
    pub coming: AtomicBool,
    pub left: AtomicU64,
    /// The thread: files of letters took their place, so words can be drawn with them from now on.
    pub letters: AtomicBool,
    /// The thread: how it ended.
    pub end: Mutex<Option<End>>,
}

/// How bringing them ended.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum End {
    /// Every file is in its place.
    Whole,
    Stopped,
    /// The connection is paid by the amount, and the person has not said yes to it.
    Metered,
    /// The disk lacks this many bytes.
    NoRoom(u64),
    /// This folder may not be written to.
    NoWrite(String),
    Failed(String),
}

/// How fast it may go: as fast as the line gives while nobody else needs it, and a share of that while
/// somebody plays or talks.
struct Pace {
    share: f64,
    start: f64,
    /// Bytes a second the line gave when nobody else needed it, 0 until that is known.
    full: f64,
    busy: bool,
    done: u64,
    since: Option<(Instant, u64)>,
}

impl Pace {
    fn new(share: f64, start: f64) -> Self {
        Self { share: share.clamp(0.01, 1.0), start: start.max(1.0), full: 0.0, busy: false, done: 0, since: None }
    }

    /// `bytes` more have come at `now`: how long to wait before the next ones.
    fn came(&mut self, bytes: u64, busy: bool, now: Instant) -> Duration {
        if self.busy != busy || self.since.is_none() {
            self.busy = busy;
            self.since = Some((now, self.done));
        }
        let (t0, b0) = self.since.unwrap_or((now, self.done));
        self.done += bytes;
        let (took, came) = (now.saturating_duration_since(t0).as_secs_f64(), (self.done - b0) as f64);
        if !busy {
            if took >= 1.0 {
                // A moment's dip does not count as the line's speed at once.
                self.full = (came / took).max(self.full * 0.8);
                self.since = Some((now, self.done));
            }
            return Duration::ZERO;
        }
        let wait = came / if self.full > 0.0 { self.full * self.share } else { self.start } - took;
        if wait <= 0.0 && took >= 1.0 {
            // What it did not take is not saved up for a burst.
            self.since = Some((now, self.done));
        }
        Duration::from_secs_f64(wait.max(0.0))
    }

    /// How long the disk rests after work that `took` so long.
    fn rest(&self, took: Duration) -> Duration {
        took.mul_f64(1.0 / self.share - 1.0).min(Duration::from_secs(2))
    }
}

/// Wait `long`, unless the person stops it or nobody needs the line any more. False: stopped.
fn give_way(told: &Told, long: Duration) -> bool {
    let until = Instant::now() + long;
    loop {
        if told.stop.load(Ordering::Relaxed) {
            return false;
        }
        let rest = until.saturating_duration_since(Instant::now());
        if rest.is_zero() || !told.busy.load(Ordering::Relaxed) {
            return true;
        }
        std::thread::sleep(rest.min(LOOK_UP));
    }
}

/// Bring every missing file (the module docs). `wake` is called when there is news to draw.
pub fn arrive(job: &Job, told: &Told, wake: &dyn Fn()) -> End {
    match bring(job, told, wake) {
        Ok(()) => End::Whole,
        Err(end) => end,
    }
}

fn bring(job: &Job, told: &Told, wake: &dyn Fn()) -> Result<(), End> {
    may_go_on(job, told)?;
    let (root, updates, version) = (&job.files.root, &job.files.updates, job.files.running.trim_start_matches('v'));
    may_write(root)?;
    let list = list_of(job, version).map_err(End::Failed)?;
    let held = {
        // Never against a folder half put back (a held version's files still going back).
        let _lock = data_sync::StageLock::take(updates).map_err(End::Failed)?;
        if data_sync::put_back_pending(updates) {
            return Err(End::Failed("the files of a version held back are still going back".into()));
        }
        desktop::held_files(&job.files)
    };
    // Said before the first byte of it is asked for.
    enough_room(job, &missing(&list, &held, root))?;
    let mut pace = Pace::new(job.busy_share, job.busy_start);
    let mut last = String::from("no address to ask");
    for url in &job.packages {
        let wanted = missing(&list, &held, root);
        if wanted.is_empty() {
            break;
        }
        match from_package(job, told, wake, url, &wanted, &mut pace) {
            Err(End::Failed(why)) => {
                log::warn!("World files: {url} could not be used ({why}); the next address is asked");
                last = why;
            }
            ended => ended?,
        }
    }
    if missing(&list, &held, root).iter().any(|m| !m.replace) {
        return Err(End::Failed(last));
    }
    done(updates, version);
    Ok(())
}

/// Nothing more is missing of `version`'s files: the note goes, unless it is a newer version's (an update
/// waits for its start, and has more to bring then), and with it what was used to bring them.
fn done(updates: &Path, version: &str) {
    let _ = std::fs::remove_dir_all(updates.join(FOLDER));
    if desktop::left_out_of(updates).is_some_and(|note| !super::is_newer(&note.version, version)) {
        let _ = std::fs::remove_file(updates.join(desktop::LEFT_OUT_NAME));
    }
    log::info!("World files: every file of v{version} is here");
}

fn may_go_on(job: &Job, told: &Told) -> Result<(), End> {
    if told.stop.load(Ordering::Relaxed) {
        return Err(End::Stopped);
    }
    if !told.any_line.load(Ordering::Relaxed) && (job.metered)() == Some(true) {
        return Err(End::Metered);
    }
    Ok(())
}

/// Whether the app may write into its own folder `root`, tried with a file of no length.
fn may_write(root: &Path) -> Result<(), End> {
    let probe = root.join(".may-write");
    let tried = std::fs::File::create(&probe);
    let _ = std::fs::remove_file(&probe);
    tried.map(|_| ()).map_err(|e| {
        log::warn!("World files: {} may not be written to ({e})", root.display());
        End::NoWrite(root.display().to_string())
    })
}

/// Whether the disk has room for `wanted`, for the longest stretch beside them, and for what is to stay free.
fn enough_room(job: &Job, wanted: &[Missing]) -> Result<(), End> {
    let (all, longest) = wanted.iter().fold((0u64, 0u64), |(all, longest), m| (all + m.file.size, longest.max(m.file.size)));
    let need = all + longest.max(STRETCH_BYTES).min(all) + job.keep_free;
    match (job.free)(&job.files.root).and_then(|free| need.checked_sub(free)) {
        Some(short) if short > 0 && !wanted.is_empty() => Err(End::NoRoom(short)),
        _ => Ok(()),
    }
}

/// The list of `version`'s files: the one in the updates folder, else the signed one, kept there.
fn list_of(job: &Job, version: &str) -> Result<DataManifest, String> {
    if let Some(list) = data_sync::list_beside(&job.files.updates, version) {
        return Ok(list);
    }
    let bytes = (job.signed_list)()?;
    let list = data_sync::read_manifest(&bytes, version)?;
    std::fs::create_dir_all(&job.files.updates).map_err(|e| e.to_string())?;
    data_sync::write_whole(&job.files.updates.join(data_sync::data_manifest_name(version)), &bytes)?;
    Ok(list)
}

/// Bring `wanted` out of the package at `url`.
fn from_package(job: &Job, told: &Told, wake: &dyn Fn(), url: &str, wanted: &[Missing], pace: &mut Pace) -> Result<(), End> {
    let (root, updates, version) = (&job.files.root, &job.files.updates, job.files.running.trim_start_matches('v'));
    // One agent for all of it, so its connections stay open between the stretches.
    let agent = fetch::agent();
    let dir = directory(&agent, url).map_err(End::Failed)?;
    let stretches = stretches(&dir, wanted, &job.first).map_err(End::Failed)?;
    let mut left: u64 = stretches.iter().map(|s| s.len).sum();
    log::info!("World files: {} files of v{version} in {} stretches, {left} bytes packed, from {url}", wanted.len(), stretches.len());
    let folder = updates.join(FOLDER);
    std::fs::create_dir_all(&folder).map_err(|e| End::Failed(format!("{}: {e}", folder.display())))?;
    keep_only(&folder, &stretches, version);
    told.left.store(left, Ordering::Relaxed);
    told.coming.store(true, Ordering::Relaxed);
    wake();
    for s in &stretches {
        may_go_on(job, told)?;
        bring_stretch(&agent, url, &folder, version, root, s, told, pace, left)?;
        note_held(updates, s).map_err(End::Failed)?;
        if s.files.iter().any(|(m, _)| m.file.path.starts_with(LETTERS)) {
            told.letters.store(true, Ordering::Relaxed);
        }
        left -= s.len;
        told.left.store(left, Ordering::Relaxed);
        wake();
    }
    Ok(())
}

/// One stretch: its bytes, then each of its files checked and put in its place. Bytes that do not hold the
/// files the list names are fetched whole once more when an earlier try's took part, else refused.
#[allow(clippy::too_many_arguments)]
fn bring_stretch(agent: &ureq::Agent, url: &str, folder: &Path, version: &str, root: &Path, s: &Stretch, told: &Told, pace: &mut Pace, left: u64) -> Result<(), End> {
    let part = folder.join(part_name(version, s));
    let out = folder.join("file");
    let busy = || told.busy.load(Ordering::Relaxed);
    loop {
        // What an earlier try left of it came without waiting.
        let mut before = std::fs::metadata(&part).map_or(0, |m| m.len());
        let mut progress = |share: f32| {
            let here = (share as f64 * s.len as f64) as u64;
            told.left.store(left.saturating_sub(here), Ordering::Relaxed);
            let wait = pace.came(here.saturating_sub(before), busy(), Instant::now());
            before = here;
            give_way(told, wait)
        };
        let got = fetch::slice_to_part(agent, url, &part, s.start, s.len, &mut progress).map_err(|e| if e == fetch::STOPPED { End::Stopped } else { End::Failed(e) })?;
        let bytes = std::fs::read(&part).map_err(|e| End::Failed(format!("{}: {e}", part.display())))?;
        let taken = s.files.iter().try_for_each(|(m, entry)| {
            let t0 = Instant::now();
            unpack(&bytes, s.start, entry, m.file, &out)?;
            place(root, m, &out)?;
            if busy() {
                give_way(told, pace.rest(t0.elapsed()));
            }
            Ok::<(), String>(())
        });
        let _ = std::fs::remove_file(&part);
        match taken {
            Ok(()) => return Ok(()),
            Err(why) if got.resumed => log::warn!("World files: {why}; the stretch is fetched whole once more"),
            Err(why) => return Err(End::Failed(why)),
        }
    }
}

fn part_name(version: &str, s: &Stretch) -> String {
    format!("{version}-{}-{}.part", s.start, s.len)
}

/// Parts of other stretches (another version's, or a plan made when other files were missing) go.
fn keep_only(folder: &Path, stretches: &[Stretch], version: &str) {
    let wanted: HashSet<String> = stretches.iter().map(|s| part_name(version, s)).collect();
    for e in std::fs::read_dir(folder).into_iter().flatten().flatten() {
        if !e.file_name().to_str().is_some_and(|n| wanted.contains(n)) {
            let _ = std::fs::remove_file(e.path());
        }
    }
}

/// What arrived, in the record of what the folder holds, where the record names another file there (the
/// install came with an earlier version's list): else the next update would take it for the person's own.
fn note_held(updates: &Path, s: &Stretch) -> Result<(), String> {
    let _lock = data_sync::StageLock::take(updates)?;
    let Some(mut held) = data_sync::held_of(updates) else { return Ok(()) };
    let mut changed = false;
    for (m, _) in &s.files {
        if held.expected(&m.file.path).map_or(true, |e| !e.eq_ignore_ascii_case(&m.file.sha256)) {
            held.files.remove(&m.file.path);
            held.base_files.insert(m.file.path.clone(), m.file.sha256.to_ascii_lowercase());
            changed = true;
        }
    }
    if changed {
        data_sync::write_held(updates, &held)?;
    }
    Ok(())
}

// ── What the app knows of it ────────────────────────────────────────────────────────────────────────────

/// What the person chose, kept with the settings (config.json `update_world_files`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Choice {
    /// It comes by itself, and asks first on a connection that is paid by the amount.
    #[default]
    ByItself,
    Paused,
    /// Yes to a connection that is paid by the amount.
    AnyLine,
}

impl Choice {
    pub fn key(self) -> &'static str {
        match self {
            Choice::ByItself => "by_itself",
            Choice::Paused => "paused",
            Choice::AnyLine => "any_line",
        }
    }

    pub fn of(key: &str) -> Choice {
        [Choice::Paused, Choice::AnyLine].into_iter().find(|c| c.key() == key).unwrap_or_default()
    }
}

/// Where it stands, for the line, Settings and Play.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Step {
    /// On its way, or about to be.
    Arriving,
    Paused,
    /// The connection is paid by the amount: the person is asked.
    Asks,
    /// The disk lacks this many bytes.
    NoRoom(u64),
    /// The app's own folder, this one, may not be written to.
    NoWrite(String),
    /// It broke off, and why; it is tried again by itself.
    Failed(String),
}

/// What is still to come: the packed bytes, and about how many seconds they take at the speed of the last
/// half minute (None until there is a speed to go by).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Left {
    pub bytes: u64,
    pub seconds: Option<u64>,
}

/// How long after a try that broke off the next one is, the last for every one after.
const TRY_AGAIN: [Duration; 3] = [Duration::from_secs(30), Duration::from_secs(120), Duration::from_secs(600)];
/// How often a connection paid by the amount, a full disk and a folder that may not be written to are looked
/// at again.
const LOOK_AGAIN: Duration = Duration::from_secs(60);
/// How far back the speed is measured, and the least it is measured over.
const SPEED_OVER: Duration = Duration::from_secs(30);
const SPEED_LEAST: Duration = Duration::from_secs(4);

/// The world's files as the app follows them ([`super::Updater`] `world`).
#[derive(Default)]
pub struct World {
    /// What is not here yet, when something is not: the note in the updates folder.
    pub note: Option<LeftOut>,
    pub choice: Choice,
    /// The last file came in this run: the line says so until it is closed.
    pub just_came: bool,
    /// The line was closed for this run.
    pub closed: bool,
    /// A person pressed Go on or Try again in this run: a build that does nothing by itself (a developer's,
    /// or one a script started) begins then.
    pub asked: bool,
    /// Somebody plays or talks (gui/bottom_strip/world_files.rs `line_is_needed`).
    busy: bool,
    /// Files of letters came ([`World::take_letters`]).
    letters: bool,
    told: Option<Arc<Told>>,
    /// What the last run of the thread came to.
    ended: Option<End>,
    left: Option<u64>,
    speed: VecDeque<(Instant, u64)>,
    tries: usize,
    again_at: Option<Instant>,
}

impl World {
    /// Whether files of the game's world are not here yet: Play waits for them.
    pub fn waiting(&self) -> bool {
        self.note.is_some()
    }

    /// Whether the line at the bottom says how it stands.
    pub fn on_line(&self) -> bool {
        !self.closed && (self.waiting() || self.just_came)
    }

    /// How much is still to come, when something is.
    pub fn left(&self) -> Option<Left> {
        let bytes = self.left.unwrap_or(self.note.as_ref()?.bytes);
        let seconds = match (self.speed.front(), self.speed.back()) {
            (Some((t0, b0)), Some((t1, b1))) if *t1 - *t0 >= SPEED_LEAST && b0 > b1 => Some((bytes as f64 * (*t1 - *t0).as_secs_f64() / (b0 - b1) as f64).ceil() as u64),
            _ => None,
        };
        Some(Left { bytes, seconds })
    }

    pub fn step(&self) -> Step {
        if self.choice == Choice::Paused {
            return Step::Paused;
        }
        // While it looks again, what it last said stays, until the bytes come.
        if self.told.as_ref().is_some_and(|t| t.coming.load(Ordering::Relaxed)) {
            return Step::Arriving;
        }
        match &self.ended {
            Some(End::Metered) => Step::Asks,
            Some(End::NoRoom(short)) => Step::NoRoom(*short),
            Some(End::NoWrite(folder)) => Step::NoWrite(folder.clone()),
            Some(End::Failed(why)) => Step::Failed(why.clone()),
            _ => Step::Arriving,
        }
    }

    /// Whether somebody plays or talks: then it takes only a share of the line and of the disk.
    pub fn give_way(&mut self, busy: bool) {
        self.busy = busy;
        if let Some(told) = &self.told {
            told.busy.store(busy, Ordering::Relaxed);
        }
    }

    /// How many tries in a row brought nothing: after a few of them our own server is asked too.
    pub fn tries(&self) -> usize {
        self.tries
    }

    pub fn pause(&mut self) {
        self.choice = Choice::Paused;
        if let Some(told) = &self.told {
            told.stop.store(true, Ordering::Relaxed);
        }
    }

    /// Go on, or try again now. `any_line`: also on a connection that is paid by the amount.
    pub fn go_on(&mut self, any_line: bool) {
        if any_line {
            self.choice = Choice::AnyLine;
        } else if self.choice == Choice::Paused {
            self.choice = Choice::ByItself;
        }
        if let Some(told) = &self.told {
            told.any_line.store(self.choice == Choice::AnyLine, Ordering::Relaxed);
        }
        self.closed = false;
        self.asked = true;
        self.tries = 0;
        self.again_at = None;
    }

    /// Whether the thread is to be started now.
    pub fn due(&self, now: Instant) -> bool {
        self.waiting() && self.told.is_none() && self.choice != Choice::Paused && self.again_at.map_or(true, |at| now >= at)
    }

    /// Start bringing them on a thread. `wake`: draw a frame, there is news.
    pub fn start(&mut self, job: Job, wake: impl Fn() + Send + 'static) {
        let told = Arc::new(Told::default());
        told.any_line.store(self.choice == Choice::AnyLine, Ordering::Relaxed);
        told.busy.store(self.busy, Ordering::Relaxed);
        self.told = Some(told.clone());
        self.speed.clear();
        let spawned = std::thread::Builder::new().name("world-files".into()).spawn(move || {
            let brought = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| arrive(&job, &told, &wake)));
            let end = brought.unwrap_or_else(|_| End::Failed("it stopped by a fault of its own".into()));
            *told.end.lock().unwrap_or_else(|e| e.into_inner()) = Some(end);
            wake();
        });
        if let Err(e) = spawned {
            self.finish(End::Failed(e.to_string()), Instant::now());
        }
    }

    /// Whether files of letters came since the last time this was asked: the words are drawn again then
    /// (`gui::fonts::letters_came`).
    pub fn take_letters(&mut self) -> bool {
        std::mem::take(&mut self.letters)
    }

    /// Follow the thread, once a frame. True on the frame the last file came.
    pub fn follow(&mut self, now: Instant) -> bool {
        let Some(told) = self.told.clone() else { return false };
        if told.coming.load(Ordering::Relaxed) {
            let left = told.left.load(Ordering::Relaxed);
            self.left = Some(left);
            self.measure(now, left);
        }
        let end = told.end.lock().unwrap_or_else(|e| e.into_inner()).take();
        // After the end was looked at: the last files may be letters.
        self.letters |= told.letters.swap(false, Ordering::Relaxed);
        end.is_some_and(|end| self.finish(end, now))
    }

    /// The bytes left, once a second, of the last half minute.
    fn measure(&mut self, now: Instant, left: u64) {
        if self.speed.back().is_some_and(|(at, _)| now.saturating_duration_since(*at) < Duration::from_secs(1)) {
            return;
        }
        self.speed.push_back((now, left));
        while self.speed.front().is_some_and(|(at, _)| now.saturating_duration_since(*at) > SPEED_OVER) {
            self.speed.pop_front();
        }
    }

    /// The thread ended. True when every file is here.
    fn finish(&mut self, end: End, now: Instant) -> bool {
        // Bytes came in this try: the line works, so the next try is soon again.
        if self.speed.front().zip(self.speed.back()).is_some_and(|(first, last)| first.1 > last.1) {
            self.tries = 0;
        }
        self.told = None;
        self.speed.clear();
        match &end {
            End::Whole => {
                self.note = None;
                self.left = None;
                self.just_came = true;
                self.closed = false;
                self.choice = Choice::ByItself;
            }
            // Paused, and told to go on before the thread had stopped: at once again.
            End::Stopped => self.again_at = None,
            End::Metered | End::NoRoom(_) | End::NoWrite(_) => self.again_at = Some(now + LOOK_AGAIN),
            End::Failed(why) => {
                log::warn!("World files: {why}");
                self.again_at = Some(now + TRY_AGAIN[self.tries.min(TRY_AGAIN.len() - 1)]);
                self.tries += 1;
            }
        }
        let whole = end == End::Whole;
        self.ended = Some(end);
        whole
    }
}

#[cfg(test)]
#[path = "world_files_tests.rs"]
mod tests;
