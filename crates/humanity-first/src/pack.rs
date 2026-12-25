//! THE BIG PART, PACKED BEHIND THE SMALL PROGRAM IN ONE FILE (scripts/join-program.js writes it).
//!
//! Windows starts an exe whatever follows it in its file, so a download stays one file, as every version before
//! this one downloads and puts in place. From the front: the small program; the source stamp of the big part, plain,
//! for the scripts that read it out of an exe; the big part, packed with Zstandard; a few lines of JSON ([`Pack`]);
//! their length in four bytes; and [`MARK`]. All of it is covered by the release's signature, being one file.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::Path;

use serde::Deserialize;
use sha2::{Digest, Sha256};

use crate::place::{part_name, Part};

/// The last bytes of a file with a big part behind it.
pub const MARK: &[u8; 16] = b"HumanityOS pack1";

/// What stands behind the small program in a file.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
pub struct Pack {
    /// Its version, and its size and SHA-256 once unpacked.
    pub version: String,
    pub size: u64,
    pub sha256: String,
    /// How many bytes it is packed, their SHA-256, and where they start in the file.
    packed: u64,
    packed_sha256: String,
    #[serde(skip)]
    at: u64,
}

/// What `file` holds behind its small program; `None` when it is no such file, or one cut short.
pub fn of(file: &Path) -> std::io::Result<Option<Pack>> {
    let mut f = std::fs::File::open(file)?;
    let len = f.metadata()?.len();
    let tail = (MARK.len() + 4) as u64;
    if len < tail {
        return Ok(None);
    }
    let mut end = [0u8; 20];
    f.seek(SeekFrom::Start(len - tail))?;
    f.read_exact(&mut end)?;
    let json_len = u64::from(u32::from_le_bytes([end[0], end[1], end[2], end[3]]));
    if end[4..] != MARK[..] || json_len > 4096 || len < tail + json_len {
        return Ok(None);
    }
    let mut json = vec![0u8; json_len as usize];
    f.seek(SeekFrom::Start(len - tail - json_len))?;
    f.read_exact(&mut json)?;
    let Ok(mut pack) = serde_json::from_slice::<Pack>(&json) else { return Ok(None) };
    let Some(at) = (len - tail - json_len).checked_sub(pack.packed) else { return Ok(None) };
    pack.at = at;
    Ok(Some(pack))
}

/// Take `pack` out of `file` into `folder`, checked: under a name of its own beside its place first, and renamed there
/// once it is whole and its SHA-256 is the one named. One that is there already, whole, is used as it is.
pub fn take_out(file: &Path, pack: &Pack, folder: &Path) -> Result<Part, String> {
    let part = Part { file: part_name(&pack.version, &pack.sha256)?, size: pack.size, sha256: pack.sha256.clone() };
    let path = folder.join(&part.file);
    if hash_and_size(&path).is_ok_and(|(sha256, size)| sha256 == part.sha256 && size == part.size) {
        return Ok(part);
    }
    let said = |e: std::io::Error| format!("{}: {e}", path.display());
    std::fs::create_dir_all(folder).map_err(said)?;
    let new = folder.join(format!("{}.new", part.file));
    let taken = unpack(file, pack, &new).and_then(|()| std::fs::rename(&new, &path).map_err(said));
    if taken.is_err() {
        let _ = std::fs::remove_file(&new);
    }
    taken.map(|()| part)
}

fn unpack(file: &Path, pack: &Pack, to: &Path) -> Result<(), String> {
    let unread = |e: std::io::Error| format!("{}: {e}", file.display());
    let mut from = std::fs::File::open(file).map_err(unread)?;
    // The packed bytes are checked first, so the unpacker only ever sees what the release packed.
    from.seek(SeekFrom::Start(pack.at)).map_err(unread)?;
    if hash_of((&mut from).take(pack.packed)).map_err(unread)? != (pack.packed_sha256.clone(), pack.packed) {
        return Err(format!("{}: what is packed in it is damaged", file.display()));
    }
    from.seek(SeekFrom::Start(pack.at)).map_err(unread)?;
    let packed = std::io::BufReader::with_capacity(1 << 20, from.take(pack.packed));
    let mut unpacked = ruzstd::decoding::StreamingDecoder::new(packed).map_err(|e| format!("{}: {e}", file.display()))?;
    let said = |e: std::io::Error| format!("{}: {e}", to.display());
    let mut out = std::fs::File::create(to).map_err(said)?;
    let (mut hash, mut size, mut buf) = (Sha256::new(), 0u64, vec![0u8; 1 << 20]);
    loop {
        let n = unpacked.read(&mut buf).map_err(unread)?;
        if n == 0 {
            break;
        }
        size += n as u64;
        if size > pack.size {
            return Err(format!("{}: more is packed in it than it says", file.display()));
        }
        hash.update(&buf[..n]);
        out.write_all(&buf[..n]).map_err(said)?;
    }
    out.sync_all().map_err(said)?;
    if size != pack.size || hex(&hash.finalize()) != pack.sha256 {
        return Err(format!("{}: what is packed in it is damaged", file.display()));
    }
    Ok(())
}

/// The SHA-256 (in hex) and the size of the file at `path`, read whole.
pub fn hash_and_size(path: &Path) -> std::io::Result<(String, u64)> {
    hash_of(std::fs::File::open(path)?)
}

fn hash_of(mut bytes: impl Read) -> std::io::Result<(String, u64)> {
    let (mut hash, mut size, mut buf) = (Sha256::new(), 0u64, vec![0u8; 1 << 20]);
    loop {
        let n = bytes.read(&mut buf)?;
        if n == 0 {
            return Ok((hex(&hash.finalize()), size));
        }
        size += n as u64;
        hash.update(&buf[..n]);
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

/// For tests, here and in the engine: a release's file as scripts/join-program.js writes it, of a small program that is
/// none and version `version`'s big part `big`.
#[cfg(any(test, feature = "test-support"))]
pub fn joined(version: &str, big: &[u8]) -> Vec<u8> {
    let packed = ruzstd::encoding::compress_to_vec(big, ruzstd::encoding::CompressionLevel::Fastest);
    let json = serde_json::json!({ "version": version, "size": big.len(), "sha256": hex(&Sha256::digest(big)), "packed": packed.len(), "packed_sha256": hex(&Sha256::digest(&packed)) }).to_string();
    [&b"MZ the small program, and a source stamp"[..], &packed, json.as_bytes(), &(json.len() as u32).to_le_bytes(), MARK].concat()
}

#[cfg(test)]
#[path = "pack_tests.rs"]
mod tests;
