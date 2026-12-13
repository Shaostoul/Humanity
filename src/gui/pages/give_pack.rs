//! Packing a chosen folder into one file for "Give something you made" (2026-12-12,
//! pages/give_made.rs, docs/design/contributions.md). Child of give_made.rs.
//!
//! WHY. Putting a folder into a .zip is a skill many people do not have, and the steps are for
//! people new to computers. So the giver chooses the folder (or drops it on the window) and the app
//! packs it.
//!
//! WHAT. A gzip-compressed tar, `<folder>.tar.gz`, written here by hand: a tar header is 512 bytes
//! of fixed fields, and gzip is flate2, already in the build for the desktop updater, so nothing new
//! is downloaded. It is the format `just intake` already reads (scripts/intake-contribution.js
//! `readTar`). Every path inside starts with the folder's own name, with `/` between parts. A path
//! longer than a header's 100 bytes goes in a GNU long-name entry just before its file, which the
//! intake reads too. Only files are written (no folder entries, no permissions beyond 0644, every
//! time stamp 0), in name order, so the same folder always packs to the same bytes.
//!
//! LEFT OUT, and said. Whatever data/contributions.json's `leave_out` names: `made_by_computer`
//! (build and editor leftovers nobody needs, which are most of a project's size) and `private`
//! (files that usually hold passwords or keys, left out to protect the giver). Also every link or
//! shortcut (it could point anywhere on the computer, and the intake refuses links too) and anything
//! that is not a plain file. Each is listed back to the giver, so nothing goes missing silently.
//!
//! BOUNDS. Packing stops as soon as the packed bytes pass `max` (the server's private file limit),
//! after MAX_FILES files, or once RAW_FACTOR times `max` has been read from disk, so choosing a
//! folder that holds a whole drive ends in a plain "too big" instead of minutes of reading. It runs
//! on a worker thread, never in the frame.

use humanity_core::credits::LeaveOut;
use std::io::Write;
use std::path::{Path, PathBuf};

/// The most files one packed folder may hold.
pub(crate) const MAX_FILES: usize = 20_000;

/// How much may be read from disk, as a multiple of the packed limit: source text packs to about a
/// fifth of its size, so sixteen times leaves room for that and stops a folder of videos early.
const RAW_FACTOR: u64 = 16;

/// A packed folder and what was left out of it.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Packed {
    /// `<folder>.tar.gz`.
    pub file_name: String,
    pub bytes: Vec<u8>,
    /// How many files went in.
    pub files: usize,
    /// Left out, each as its path inside the folder (`/` between parts): build leftovers, files that
    /// usually hold passwords, and links or anything else that is not a plain file.
    pub left_made: Vec<String>,
    pub left_private: Vec<String>,
    pub left_links: Vec<String>,
}

/// Why a folder could not be packed.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum PackError {
    /// Nothing in it to give, once the left-out names are taken away.
    Nothing,
    /// More than the packed limit, or more than RAW_FACTOR times it to read.
    TooBig,
    /// More than MAX_FILES files.
    TooMany,
    /// A file or folder in it could not be read: its path inside the folder and why.
    Read { name: String, why: String },
}

/// Whether the file or folder name `name` matches `pattern`: the exact name, `*.ext` (ends with) or
/// `name*` (starts with), in any case. A bare `*` matches nothing, so a slip in the data file can
/// never leave out everything.
pub(crate) fn matches(pattern: &str, name: &str) -> bool {
    let (p, n) = (pattern.to_lowercase(), name.to_lowercase());
    if let Some(end) = p.strip_prefix('*') {
        return !end.is_empty() && n.ends_with(end);
    }
    if let Some(start) = p.strip_suffix('*') {
        return !start.is_empty() && n.starts_with(start);
    }
    p == n
}

/// Pack the folder `dir` (see the module doc), leaving out what `rules` names, within `max` bytes.
pub(crate) fn pack(dir: &Path, rules: &LeaveOut, max: u64) -> Result<Packed, PackError> {
    let root = dir.file_name().map(|n| n.to_string_lossy().into_owned()).filter(|n| !n.is_empty()).unwrap_or_else(|| "folder".to_string());
    let mut gz = flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::default());
    let mut out = Packed { file_name: format!("{root}.tar.gz"), bytes: Vec::new(), files: 0, left_made: Vec::new(), left_private: Vec::new(), left_links: Vec::new() };
    let raw_cap = max.saturating_mul(RAW_FACTOR);
    let mut raw = 0u64;
    let failed = |name: &str, e: std::io::Error| PackError::Read { name: name.to_string(), why: e.to_string() };
    // Depth first, each folder's files in name order before its folders.
    let mut folders: Vec<(PathBuf, String)> = vec![(dir.to_path_buf(), String::new())];
    while let Some((folder, rel)) = folders.pop() {
        let shown = if rel.is_empty() { root.clone() } else { rel.clone() };
        let mut entries: Vec<std::fs::DirEntry> = std::fs::read_dir(&folder).map_err(|e| failed(&shown, e))?.filter_map(Result::ok).collect();
        entries.sort_by_key(|e| e.file_name());
        let mut inner = Vec::new();
        for entry in entries {
            let name = entry.file_name().to_string_lossy().into_owned();
            let path = if rel.is_empty() { name.clone() } else { format!("{rel}/{name}") };
            // symlink_metadata: a link is seen as a link, never followed (on Windows a junction too).
            let meta = std::fs::symlink_metadata(entry.path()).map_err(|e| failed(&path, e))?;
            if meta.file_type().is_symlink() {
                out.left_links.push(path);
            } else if rules.made_by_computer.iter().any(|p| matches(p, &name)) {
                out.left_made.push(path);
            } else if rules.private.iter().any(|p| matches(p, &name)) {
                out.left_private.push(path);
            } else if meta.is_dir() {
                inner.push((entry.path(), path));
            } else if !meta.is_file() {
                out.left_links.push(path);
            } else {
                out.files += 1;
                if out.files > MAX_FILES {
                    return Err(PackError::TooMany);
                }
                raw = raw.saturating_add(meta.len());
                if raw > raw_cap {
                    return Err(PackError::TooBig);
                }
                let data = std::fs::read(entry.path()).map_err(|e| failed(&path, e))?;
                write_file(&mut gz, &format!("{root}/{path}"), &data).map_err(|e| failed(&path, e))?;
                if gz.get_ref().len() as u64 > max {
                    return Err(PackError::TooBig);
                }
            }
        }
        folders.extend(inner.into_iter().rev());
    }
    if out.files == 0 {
        return Err(PackError::Nothing);
    }
    // Two empty blocks end a tar.
    gz.write_all(&[0u8; 1024]).map_err(|e| failed(&root, e))?;
    out.bytes = gz.finish().map_err(|e| failed(&root, e))?;
    if out.bytes.len() as u64 > max {
        return Err(PackError::TooBig);
    }
    Ok(out)
}

/// One file into the tar: a GNU long-name entry first when its path is over 100 bytes, then its
/// header, then its bytes padded to a whole block.
fn write_file(w: &mut impl Write, path: &str, data: &[u8]) -> std::io::Result<()> {
    let name = path.as_bytes();
    if name.len() > 100 {
        let mut long = name.to_vec();
        long.push(0);
        w.write_all(&header(b"././@LongLink", long.len() as u64, b'L'))?;
        write_padded(w, &long)?;
    }
    w.write_all(&header(&name[..name.len().min(100)], data.len() as u64, b'0'))?;
    write_padded(w, data)
}

fn write_padded(w: &mut impl Write, data: &[u8]) -> std::io::Result<()> {
    w.write_all(data)?;
    let rest = (512 - data.len() % 512) % 512;
    w.write_all(&vec![0u8; rest])
}

/// A ustar header for `name` (at most 100 bytes), `size` bytes long, of kind `kind` ('0' a file,
/// 'L' a GNU long name): mode 0644, owner 0, time 0, and its checksum.
fn header(name: &[u8], size: u64, kind: u8) -> [u8; 512] {
    let mut h = [0u8; 512];
    h[..name.len()].copy_from_slice(name);
    octal(&mut h[100..108], 0o644);
    octal(&mut h[108..116], 0);
    octal(&mut h[116..124], 0);
    octal(&mut h[124..136], size);
    octal(&mut h[136..148], 0);
    h[148..156].copy_from_slice(b"        ");
    h[156] = kind;
    h[257..263].copy_from_slice(b"ustar\0");
    h[263..265].copy_from_slice(b"00");
    let sum: u32 = h.iter().map(|b| u32::from(*b)).sum();
    h[148..156].copy_from_slice(format!("{sum:06o}\0 ").as_bytes());
    h
}

/// `value` in octal, zero-padded to fill `field` but its last byte, which is NUL.
fn octal(field: &mut [u8], value: u64) {
    let width = field.len() - 1;
    let digits = format!("{value:0width$o}");
    field[..width].copy_from_slice(&digits.as_bytes()[digits.len() - width..]);
    field[width] = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    /// The files a packed tar.gz holds, as (path, bytes), read the way the intake reads them
    /// (a GNU long name applies to the entry after it).
    fn unpack(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
        let mut tar = Vec::new();
        flate2::read::GzDecoder::new(bytes).read_to_end(&mut tar).expect("gzip");
        let (mut at, mut out, mut long) = (0usize, Vec::new(), None::<String>);
        while at + 512 <= tar.len() && tar[at..at + 512].iter().any(|b| *b != 0) {
            let h = &tar[at..at + 512];
            let size = usize::from_str_radix(std::str::from_utf8(&h[124..135]).unwrap(), 8).unwrap();
            let stored: u32 = u32::from_str_radix(std::str::from_utf8(&h[148..154]).unwrap(), 8).unwrap();
            let sum: u32 = h.iter().enumerate().map(|(i, b)| if (148..156).contains(&i) { 32 } else { u32::from(*b) }).sum();
            assert_eq!(stored, sum, "every header's checksum is right");
            let data = tar[at + 512..at + 512 + size].to_vec();
            at += 512 + size.div_ceil(512) * 512;
            let short = String::from_utf8(h[..100].iter().take_while(|b| **b != 0).cloned().collect()).unwrap();
            match h[156] {
                b'L' => long = Some(String::from_utf8(data).unwrap().trim_end_matches('\0').to_string()),
                _ => out.push((long.take().unwrap_or(short), data)),
            }
        }
        out
    }

    fn rules() -> LeaveOut {
        LeaveOut { made_by_computer: vec!["node_modules".into(), ".git".into(), "*.pyc".into()], private: vec![".env*".into(), "*.pem".into()] }
    }

    fn put(dir: &Path, rel: &str, data: &[u8]) {
        let p = dir.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(p, data).unwrap();
    }

    /// A project folder packs to its own files under its own name, long paths whole, with build
    /// leftovers and password files left out and each named; the same folder packs to the same bytes.
    /// It also leaves the pack at humanityos-give-pack-sample.tar.gz in the system's temp folder, so
    /// `just intake` can be run on exactly what the app writes.
    /// Seen red 2026-12-12 with the `private` rule skipped: 4 files packed, not 3 (.env went in).
    #[test]
    fn a_folder_packs_its_own_files_and_leaves_out_the_rest() {
        let tmp = humanity_core::test_temp::dir("give_pack");
        let dir = tmp.path().join("aquarium");
        let deep = format!("{}/backgrounds.json", ["streams"; 12].join("/"));
        put(&dir, "src/main.rs", b"fn main() {}");
        put(&dir, "README.md", b"# Aquarium");
        put(&dir, &deep, b"[]");
        put(&dir, "node_modules/left/index.js", b"x");
        put(&dir, ".git/HEAD", b"ref");
        put(&dir, ".env", b"TOKEN=secret");
        put(&dir, "cache.pyc", b"x");
        std::fs::create_dir_all(dir.join("empty")).unwrap();
        let p = pack(&dir, &rules(), 6 * 1024 * 1024).expect("packs");
        let _ = std::fs::write(std::env::temp_dir().join("humanityos-give-pack-sample.tar.gz"), &p.bytes);
        assert_eq!(p.file_name, "aquarium.tar.gz");
        assert_eq!(p.files, 3);
        let got = unpack(&p.bytes);
        let names: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
        let long = format!("aquarium/{deep}");
        assert!(long.len() > 100, "the deep path needs a long-name entry");
        assert_eq!(names, vec!["aquarium/README.md", "aquarium/src/main.rs", long.as_str()], "its own files, in name order");
        assert_eq!(got[1].1, b"fn main() {}", "the bytes as they are");
        assert!(!names.iter().any(|n| n.contains(".env")), ".env went in");
        assert_eq!(p.left_made, vec![".git".to_string(), "cache.pyc".to_string(), "node_modules".to_string()]);
        assert_eq!(p.left_private, vec![".env".to_string()]);
        assert_eq!(pack(&dir, &rules(), 6 * 1024 * 1024).unwrap().bytes, p.bytes, "the same folder packs to the same bytes");
    }

    /// Over the limit is "too big", a folder of only left-out things has nothing to give, and a
    /// folder's own name never matters to the rules (only what is inside it).
    #[test]
    fn too_big_and_nothing_are_said() {
        let tmp = humanity_core::test_temp::dir("give_pack_limits");
        let dir = tmp.path().join("node_modules");
        let noise: Vec<u8> = (0..200_000u32).map(|i| (i.wrapping_mul(2_654_435_761) >> 13) as u8).collect();
        put(&dir, "big.bin", &noise);
        assert_eq!(pack(&dir, &rules(), 4096), Err(PackError::TooBig));
        assert!(pack(&dir, &rules(), 6 * 1024 * 1024).is_ok(), "the chosen folder's own name is not a rule");
        let only = tmp.path().join("only");
        put(&only, "node_modules/x.js", b"x");
        put(&only, ".env.local", b"x");
        assert_eq!(pack(&only, &rules(), 6 * 1024 * 1024), Err(PackError::Nothing));
    }

    /// The patterns: exact, ends with, starts with, any case, and a bare star matches nothing.
    #[test]
    fn leave_out_patterns_match_as_the_data_file_says() {
        assert!(matches("node_modules", "Node_Modules"));
        assert!(matches("*.pem", "server.PEM") && !matches("*.pem", "pem"));
        assert!(matches(".env*", ".env") && matches(".env*", ".env.local") && !matches(".env*", "my.env"));
        assert!(!matches("*", "anything") && !matches("target", "targets"));
    }
}
