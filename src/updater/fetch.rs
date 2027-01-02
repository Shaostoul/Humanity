//! Downloads that continue where they stopped (2026-11-28; docs/design/platforms.md, rung A2,
//! "Downloads that continue where they stopped").
//!
//! The operator approved this on 2026-11-28 with the other update improvements ("let's start with 1,
//! 2 and 5 first"). Until then every download began again from its first byte: the phone's update by
//! itself stopped when the phone moved onto mobile data and started over on Wi-Fi, a dropped
//! connection ended the download, and a start deleted every half-downloaded file. Each update was the
//! whole app, about 170 MB, so one bad tunnel on a train cost the person all of it again.
//!
//! WHAT HAPPENS NOW ([`to_part`]): the bytes go into a `.part` file beside the file's final place. A
//! later attempt (after a drop, a stop for mobile data, or a restart of the app) asks the server only
//! for the rest, with an HTTP Range request (`Range: bytes=<what the part holds>-`), and appends it.
//! A dropped connection is tried again, a few times with a pause between, from where it stopped. The
//! SHA-256 and the size are the FINISHED FILE's: once its last byte is in and it is closed, it is read
//! back whole ([`hash_and_size`]), so what is checked is what is on the disk, whichever way it came (in
//! one go, continued, or whole already), and whatever else wrote into it (BUG-715: hashed as the bytes
//! arrived, a file two downloads had written into passed). The callers check
//! that hash against the one they hold (the checksum, the signed release manifest, the data
//! manifest), and only a match is renamed to the final name; [`Fetched::resumed`] tells them when old
//! bytes took part, and a resumed file that does not match is deleted and fetched whole once (old
//! bytes of another file, or a file replaced on the server meanwhile), so a bad part can cost one
//! extra download but can never be installed.
//!
//! GITHUB ANSWERS RANGES (measured 2026-11-28 against v0.1574.0's APK on GitHub's release-asset host):
//! `bytes=169000000-` answered 206 Partial Content with `Content-Range: bytes 169000000-169035978/
//! 169035979`. A suffix range (`bytes=-2000000`, "the last two million bytes") is refused there with
//! 501, so only the `<start>-` form is ever sent. A server that ignores the range answers 200 with the
//! whole file, and the part is started over; one that answers a different start is not trusted and
//! the part is started over too; 416 (nothing past the end) means the part already holds the whole
//! file, which is then judged by its hash as it is.
//!
//! A STRETCH OF A FILE ([`slice_to_part`], 2027-01-01): the game's world comes out of the release's whole
//! package a stretch at a time (super::world_files), so both ends are named (`bytes=<start>-<last>`, which
//! GitHub's host answers, measured that day on v0.1601.0's zip). The part holds the stretch alone, and goes
//! on where it stopped like any other. A host that sends the whole file instead is not read.
//!
//! COMPRESSION: a fresh fetch asks for gzip and ureq unpacks it (GitHub's raw file host sends
//! text files gzipped), so the part holds the file's own bytes either way; a ranged request asks for
//! the file's own bytes (`Accept-Encoding: identity`, crate::net::http's `from_byte`: ureq 3 asks
//! for gzip on a ranged request too, where ureq 2 did not), so the rest arrives as the file's own
//! bytes and appends to them. An unpacked answer carries no Content-Length (ureq 3 drops it), so its
//! total is the size the release names.
//!
//! ONE AT A TIME: the callers run one download at a time (src/updater.rs refuses a second while one
//! is under way, the batch critic's race fixed on 2026-11-28; a desktop's program also takes turns by a
//! lock, [`turn`]), so a part file has one writer.

use crate::net::http::RequestExt;
use std::io::{Read, Write};
use std::path::Path;
use std::time::Duration;

use sha2::{Digest, Sha256};

/// What [`to_part`] answers when its `progress` said to stop. The part is kept, so the next attempt
/// continues it.
pub const STOPPED: &str = "the download was stopped";

/// The pauses before each new attempt after a dropped connection (or a connection that could not be
/// made): a short drop (a tunnel, a lift) is ridden out; a longer one ends the attempt with the part
/// kept, and the next one continues it. Short in tests, so a test of a drop does not wait.
const RETRY_PAUSES: [Duration; 3] = if cfg!(test) {
    [Duration::from_millis(5), Duration::from_millis(5), Duration::from_millis(5)]
} else {
    [Duration::from_secs(2), Duration::from_secs(5), Duration::from_secs(15)]
};

/// How a fetch into a part file ended ([`to_part`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    /// The SHA-256 of the finished file, read back from the disk, lowercase hex.
    pub sha256: String,
    /// Bytes an earlier attempt left took part: the server honoured a Range request, or answered that
    /// the part already held everything. A mismatch may then be the old bytes' fault, so the caller
    /// fetches the file whole once before refusing it.
    pub resumed: bool,
    /// The finished file's size, as read back.
    pub size: u64,
}

/// The SHA-256 (lowercase hex) and the size of `file` as it is on the disk, read whole.
pub fn hash_and_size(part: &Path) -> Result<(String, u64), String> {
    let mut hasher = Sha256::new();
    let mut file = std::fs::File::open(part).map_err(|e| format!("Read error ({}): {e}", part.display()))?;
    let mut buf = vec![0u8; 64 * 1024];
    let mut len = 0u64;
    loop {
        let n = file.read(&mut buf).map_err(|e| format!("Read error ({}): {e}", part.display()))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
        len += n as u64;
    }
    Ok((hex::encode(hasher.finalize()), len))
}

/// The whole file `part` now holds, closed and read back ([`hash_and_size`]).
fn finished(part: &Path, resumed: bool) -> Attempt {
    match hash_and_size(part) {
        Ok((sha256, size)) => Attempt::Whole(Fetched { sha256, resumed, size }),
        Err(e) => Attempt::Over(e),
    }
}

/// A download's turn to put a program in place of `exe` (BUG-715): held from before its first byte until
/// the program is in, by the system's own file lock, so another waits, also another copy of the app's. The
/// lock goes with the file handle, or with a program that ends. Whether it had to wait is said, since the
/// one before it may have put the same version in place.
pub fn turn(exe: &Path) -> Result<(std::fs::File, bool), String> {
    let path = exe.with_file_name(format!("{}.update.lock", exe.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()));
    let said = |e: String| format!("{}: {e}", path.display());
    let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(&path).map_err(|e| said(e.to_string()))?;
    if file.try_lock().is_ok() {
        return Ok((file, false));
    }
    // A folder whose file system has no locks: the app's own one at a time (src/updater.rs) stands, and the
    // finished file is checked either way, so an update still comes.
    if let Err(e) = file.lock() {
        log::warn!("Updater: {}; going on without a turn", said(e.to_string()));
        return Ok((file, false));
    }
    Ok((file, true))
}

/// The start and the whole size a `Content-Range: bytes <start>-<end>/<total>` header names (`total`
/// 0 when the server wrote `*`).
fn content_range(header: &str) -> Option<(u64, u64)> {
    let rest = header.trim().strip_prefix("bytes")?.trim_start();
    let (span, total) = rest.split_once('/')?;
    let (start, _end) = span.split_once('-')?;
    let start = start.trim().parse().ok()?;
    let total = if total.trim() == "*" { 0 } else { total.trim().parse().ok()? };
    Some((start, total))
}

/// One attempt's end: the file is whole, the attempt should be tried again (a dropped connection),
/// or the fetch is over with an answer that is not a file (a 404, a disk that cannot be written, a
/// stop).
enum Attempt {
    Whole(Fetched),
    Again(String),
    Over(String),
}

/// Fetch `url` into the file `part`, continuing the bytes already in it (the module docs).
/// `expected_size` is the whole file's size when known (0 when not): it measures the progress when
/// the server does not say (a gzipped answer has no length), and a part already that long is not
/// asked for more. `progress` is told the share done (0 to 1) and answers whether to go on; told to
/// stop, the fetch answers [`STOPPED`] and keeps the part. A dropped connection is tried again, after
/// each of [`RETRY_PAUSES`], from where it stopped; after the last, the error is answered and the part
/// kept. The caller checks [`Fetched::sha256`] and renames the part only on a match.
pub fn to_part(url: &str, part: &Path, expected_size: u64, progress: &mut dyn FnMut(f32) -> bool) -> Result<Fetched, String> {
    to_part_with(&agent(), url, part, expected_size, progress)
}

/// The updater's HTTP agent: a host that does not answer within [`CONNECT_TIMEOUT`], or goes silent for
/// [`READ_TIMEOUT`] in the middle of an answer, fails the attempt instead of holding the download for the
/// rest of the run (2026-11-29, the critic: ureq has no read timeout of its own, so a silent server, the
/// project's or one edited into data/updater/mirrors.json, hung the download, and with it every other
/// download and the charger and mobile-data stops).
pub fn agent() -> ureq::Agent {
    crate::net::http::idle_agent(CONNECT_TIMEOUT, READ_TIMEOUT)
}

/// How long a connection may take to open ([`agent`]).
pub const CONNECT_TIMEOUT: Duration = Duration::from_secs(30);
/// How long an answer may go silent ([`agent`]). The same in a test (BUG-561, 2026-12-19): it was
/// 400 ms there, so the one test of a silent server ended quickly, and a test server's thread that
/// a busy machine left waiting longer failed downloads meant to succeed. The silent-server test
/// gives its own agent a short limit instead (fetch_tests.rs).
pub const READ_TIMEOUT: Duration = Duration::from_secs(60);

/// [`to_part`] through `agent`: one agent for many files keeps its connections open between them
/// (2026-11-29, the critic: an agent per file was a fresh TLS connection per file, and a release can
/// change thousands of files; super::data_sync::stage hands one in for all of a sync's files).
pub fn to_part_with(agent: &ureq::Agent, url: &str, part: &Path, expected_size: u64, progress: &mut dyn FnMut(f32) -> bool) -> Result<Fetched, String> {
    try_again(agent, url, part, expected_size, None, progress)
}

/// [`to_part_with`] for the `len` bytes of the file at `url` from its byte `start` on (the module docs):
/// the part, its SHA-256 and its size are the stretch's.
pub fn slice_to_part(agent: &ureq::Agent, url: &str, part: &Path, start: u64, len: u64, progress: &mut dyn FnMut(f32) -> bool) -> Result<Fetched, String> {
    try_again(agent, url, part, len, Some(start), progress)
}

/// [`attempt`] until the bytes are here, a few times over when the connection drops.
fn try_again(agent: &ureq::Agent, url: &str, part: &Path, expected_size: u64, stretch: Option<u64>, progress: &mut dyn FnMut(f32) -> bool) -> Result<Fetched, String> {
    let mut pauses = RETRY_PAUSES.iter();
    loop {
        match attempt(agent, url, part, expected_size, stretch, progress) {
            Attempt::Whole(f) => return Ok(f),
            Attempt::Over(e) => return Err(e),
            Attempt::Again(e) => match pauses.next() {
                Some(pause) => {
                    log::info!("Updater: the download of {url} dropped ({e}); trying again in {} s from where it stopped", pause.as_secs_f32());
                    std::thread::sleep(*pause);
                }
                None => return Err(e),
            },
        }
    }
}

/// [`to_part`] from the first of `urls` that serves the file (2026-11-29, "our own servers"): GitHub's
/// address first, then each of the project's servers (super::choices `mirrors`). A host that fails
/// for good (refused, unreachable, an HTTP error, a connection dropped past every retry) hands the SAME
/// part to the next, which continues it with a Range request: the bytes are the same file's whichever
/// host serves them, and the caller checks the whole file's SHA-256 against the signed manifest either
/// way. Answers the fetch and which address served it, or the last host's error; a stop asked by
/// `progress` stops at once.
pub fn to_part_from(urls: &[String], part: &Path, expected_size: u64, progress: &mut dyn FnMut(f32) -> bool) -> Result<(Fetched, usize), String> {
    let mut last = String::from(humanity_core::i18n::t("app_update.why.no_address"));
    for (i, url) in urls.iter().enumerate() {
        match to_part(url, part, expected_size, progress) {
            Ok(fetched) => {
                if i > 0 {
                    log::info!("Updater: {url} served the download (the addresses before it failed); it is checked against the signed release manifest like any other");
                }
                return Ok((fetched, i));
            }
            Err(e) if e == STOPPED => return Err(e),
            Err(e) => {
                if i + 1 < urls.len() {
                    log::warn!("Updater: {url} could not serve the download ({e}); going on from the next address, the part kept");
                }
                last = e;
            }
        }
    }
    Err(last)
}

/// One attempt of [`to_part`], or of [`slice_to_part`] when `stretch` names where in the file the
/// `expected_size` bytes begin.
fn attempt(agent: &ureq::Agent, url: &str, part: &Path, expected_size: u64, stretch: Option<u64>, progress: &mut dyn FnMut(f32) -> bool) -> Attempt {
    let have = std::fs::metadata(part).map_or(0, |m| m.len());
    // A part already as long as the file (the app ended after the last byte, before the rename): it
    // is judged by its hash as it is, with nothing more asked of the server.
    if have > 0 && expected_size > 0 && have >= expected_size {
        return finished(part, true);
    }
    let mut request = agent.get(url).header("User-Agent", "HumanityOS-Updater");
    if let Some(from) = stretch {
        request = request.bytes(from + have, (from + expected_size).saturating_sub(1));
    } else if have > 0 {
        request = request.from_byte(have);
    }
    let response = match request.call() {
        Ok(r) => r,
        // Nothing past the end: the part holds the whole file (or more, which its hash then refuses).
        Err(ureq::Error::StatusCode(416)) if have > 0 && stretch.is_none() => {
            return finished(part, true);
        }
        Err(ureq::Error::StatusCode(code)) => {
            let reason = ureq::http::StatusCode::from_u16(code).ok().and_then(|s| s.canonical_reason()).unwrap_or("");
            return Attempt::Over(humanity_core::i18n::tf("app_update.why.download_status", &[("url", &url), ("code", &code), ("reason", &reason)]));
        }
        Err(e) => return Attempt::Again(humanity_core::i18n::tf("app_update.why.download_error", &[("error", &e)])),
    };
    // Only a stretch was asked for and the whole file answers: hundreds of megabytes, not read.
    if stretch.is_some() && response.status() != 206 {
        return Attempt::Over(humanity_core::i18n::tf("app_update.why.no_stretches", &[("url", &url)]));
    }
    let length = crate::net::http::header(&response, "Content-Length").and_then(|s| s.parse::<u64>().ok()).unwrap_or(0);
    let continued = have > 0 && response.status() == 206;
    let (start, total) = if continued || stretch.is_some() {
        match crate::net::http::header(&response, "Content-Range").and_then(content_range) {
            Some((start, _)) if stretch.is_some_and(|from| from + have == start) => (have, expected_size),
            Some((start, total)) if stretch.is_none() && start == have => (have, if total > 0 { total } else { have + length }),
            // Another start than the one asked for: not appended to the part. It is started over.
            other => {
                log::warn!("Updater: {url} answered a range {other:?} that does not continue the {have} bytes held; starting the file again");
                let _ = std::fs::remove_file(part);
                return Attempt::Again(humanity_core::i18n::t("app_update.why.other_range").into());
            }
        }
    } else {
        // The whole file (a fresh fetch, or a server that ignored the range): the part starts over.
        (0, if length > 0 { length } else { expected_size })
    };
    let file = if continued {
        std::fs::OpenOptions::new().append(true).open(part)
    } else {
        std::fs::File::create(part)
    };
    let mut file = match file {
        Ok(f) => f,
        Err(e) => return Attempt::Over(format!("File create error ({}): {e}", part.display())),
    };
    let mut reader = response.into_body().into_reader();
    let mut done = start;
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = match reader.read(&mut buf) {
            Ok(n) => n,
            Err(e) => {
                // Keep what arrived: the next attempt continues from it.
                let _ = file.sync_all();
                return Attempt::Again(humanity_core::i18n::tf("app_update.why.read", &[("error", &e)]));
            }
        };
        if n == 0 {
            break;
        }
        // Never more than the file has (2026-11-29, the critic): a server that sends more than the size
        // the release names (the signed manifest's, or the release's asset list) is cut off and its
        // part thrown away, so no host can fill the disk.
        if expected_size > 0 && done + n as u64 > expected_size {
            drop(file);
            let _ = std::fs::remove_file(part);
            return Attempt::Over(humanity_core::i18n::tf("app_update.why.sent_more", &[("url", &url), ("bytes", &expected_size)]));
        }
        if let Err(e) = file.write_all(&buf[..n]) {
            return Attempt::Over(format!("Write error ({}): {e}", part.display()));
        }
        done += n as u64;
        let share = if total > 0 { done as f32 / total as f32 } else { 0.0 };
        if !progress(share) {
            let _ = file.sync_all();
            return Attempt::Over(STOPPED.to_string());
        }
    }
    if let Err(e) = file.sync_all() {
        return Attempt::Over(format!("Write error ({}): {e}", part.display()));
    }
    // A body that ended early without an error (a server that closed the connection quietly) is a
    // drop, not a whole file, whenever its length was known.
    if total > 0 && done < total {
        return Attempt::Again(humanity_core::i18n::tf("app_update.why.closed_early", &[("done", &done), ("total", &total)]));
    }
    drop(file);
    finished(part, continued)
}

/// The version a part file of the updater's is of, by its name: `<prefix><version><suffix>.part`
/// (`HumanityOS-0.1580.0.apk.part` with prefix `HumanityOS-` and suffix `.apk`). Each start keeps the
/// parts of versions newer than the one running, so a download continues across restarts, and deletes
/// the rest.
pub fn part_version<'a>(name: &'a str, prefix: &str, suffix: &str) -> Option<&'a str> {
    name.strip_suffix(".part")?.strip_prefix(prefix)?.strip_suffix(suffix)
}

#[cfg(test)]
#[path = "fetch_tests.rs"]
mod tests;
