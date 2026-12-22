//! A data file a page reads, read again whenever the file's modified time changes (written
//! 2026-12-17 for the Humanity row's pages: the Roadmap, Rules and Humanity pages read their words
//! and lists from `data/` this way, each once rather than as three copies of the same twenty lines).
//! [`KeptJson`] reads a JSON file, [`KeptRon`] a RON file (2026-12-21, the Colony page reading the
//! in-game Earth's `planets/earth.ron`), [`KeptJsonAt`] a JSON file whose path data names (the same
//! day, a colony's market), and [`KeptJsonDir`] every JSON file in a folder, one thing per file
//! (the same day, `data/colonies/`: a new colony is a new file, docs/design/colonies.md).
//!
//! Moddable with a text editor (CLAUDE.md): an edit saved in Notepad shows on the next frame. The
//! reuse rule: what was read is kept only while the modified time matches (`reuse::keeps`; for a
//! folder, every file's name and modified time), and with the "turn off all reuse" switch off the
//! file is read again every time. A file that cannot be read or parsed gives None and a warning
//! naming it (in a folder, its name in the list of files not read), so the page can say so instead
//! of drawing nothing.

use serde::de::DeserializeOwned;
use std::sync::{Arc, Mutex};
use std::time::SystemTime;

/// What one file gave when it was last read: which file, its modified time then, and its contents
/// (None when it could not be read or parsed).
type Kept<T> = Mutex<(String, Option<SystemTime>, Option<Arc<T>>)>;

/// One JSON data file, as a `static` of the page that reads it. Each such static is a reuse site and
/// says so in its comment, as tests/reuse_switch_lint.rs asks.
pub struct KeptJson<T> {
    /// The data folder's file, as `data_dir().join(path)`.
    path: &'static str,
    /// The file's modified time when it was read, and what it gave.
    kept: Kept<T>,
}

impl<T: DeserializeOwned> KeptJson<T> {
    pub const fn new(path: &'static str) -> Self {
        KeptJson { path, kept: Mutex::new((String::new(), None, None)) }
    }

    /// The file's contents, read again when its modified time changed (or every time, with the
    /// reuse switch off); None when it cannot be read or parsed.
    pub fn get(&self) -> Option<Arc<T>> {
        read_kept(self.path, &self.kept, |s| serde_json::from_str::<T>(s).map_err(|e| e.to_string()))
    }
}

/// One RON data file at a time, as a `static` of the page that reads it: [`KeptJson`] for a file
/// the game itself reads as RON (a planet's file), so the page reads the one the game does, never a
/// copy. Its path is given each time, since data names it (a colony's `planet`): the last file
/// asked for is kept, and asking for another reads that one.
pub struct KeptRon<T> {
    /// The last file asked for, its modified time when it was read, and what it gave.
    kept: Kept<T>,
}

impl<T: DeserializeOwned> KeptRon<T> {
    pub const fn new() -> Self {
        KeptRon { kept: Mutex::new((String::new(), None, None)) }
    }

    /// The data folder's file `rel`, as [`KeptJson::get`].
    pub fn get(&self, rel: &str) -> Option<Arc<T>> {
        read_kept(rel, &self.kept, |s| ron::from_str::<T>(s).map_err(|e| e.to_string()))
    }
}

/// One JSON data file at a time whose path data names (a colony's `market`): [`KeptRon`] for JSON.
pub struct KeptJsonAt<T> {
    /// The last file asked for, its modified time when it was read, and what it gave.
    kept: Kept<T>,
}

impl<T: DeserializeOwned> KeptJsonAt<T> {
    pub const fn new() -> Self {
        KeptJsonAt { kept: Mutex::new((String::new(), None, None)) }
    }

    /// The data folder's file `rel`, as [`KeptJson::get`].
    pub fn get(&self, rel: &str) -> Option<Arc<T>> {
        read_kept(rel, &self.kept, |s| serde_json::from_str::<T>(s).map_err(|e| e.to_string()))
    }
}

/// The shared body of [`KeptJson::get`], [`KeptRon::get`] and [`KeptJsonAt::get`]: the file read
/// again with `parse` unless it is the file kept, its modified time is the one kept, and reuse is on.
fn read_kept<T>(rel: &str, kept: &Kept<T>, parse: impl Fn(&str) -> Result<T, String>) -> Option<Arc<T>> {
    let path = humanity_core::storage::data_dir().join(rel);
    let mtime = std::fs::metadata(&path).and_then(|m| m.modified()).ok();
    let mut k = kept.lock().ok()?;
    if k.0 == rel && mtime.is_some_and(|m| humanity_core::reuse::keeps(k.1, m, humanity_core::reuse::enabled())) {
        return k.2.clone();
    }
    let got = match std::fs::read_to_string(&path).map_err(|e| e.to_string()).and_then(|s| parse(&s)) {
        Ok(v) => Some(Arc::new(v)),
        Err(e) => {
            log::warn!("{} was not read: {e}", path.display());
            None
        }
    };
    *k = (rel.to_string(), mtime, got.clone());
    got
}

/// What a folder gave: each file that read, by its name without `.json`, A to Z, and the names of
/// those that did not, each with why.
#[derive(Debug)]
pub struct DirRead<T> {
    /// The files that read, as (name without `.json`, contents), A to Z by name.
    pub items: Vec<(String, T)>,
    /// The files that did not read, as `name.json: why`.
    pub unread: Vec<String>,
}

/// Every `.json` file in one data folder, one thing per file, as a `static` of the page that reads
/// it. A reuse site like [`KeptJson`], kept while every file's name and modified time are the ones
/// read.
pub struct KeptJsonDir<T> {
    /// The data folder's folder, as `data_dir().join(path)`.
    path: &'static str,
    /// Each file's name and modified time when they were read, and what they gave.
    kept: Mutex<(Option<Vec<(String, SystemTime)>>, Option<Arc<DirRead<T>>>)>,
}

impl<T: DeserializeOwned> KeptJsonDir<T> {
    pub const fn new(path: &'static str) -> Self {
        KeptJsonDir { path, kept: Mutex::new((None, None)) }
    }

    /// The folder's files, read again when a file was added, removed or saved (or every time, with
    /// the reuse switch off). A folder that cannot be listed gives no items and says so in `unread`.
    pub fn get(&self) -> Arc<DirRead<T>> {
        let dir = humanity_core::storage::data_dir().join(self.path);
        let stamps = list_json(&dir);
        let mut k = match self.kept.lock() {
            Ok(k) => k,
            Err(_) => return Arc::new(DirRead { items: Vec::new(), unread: vec![format!("{}: locked", self.path)] }),
        };
        if let (Ok(s), Some(got)) = (&stamps, &k.1) {
            if humanity_core::reuse::keeps(k.0.as_ref(), s, humanity_core::reuse::enabled()) {
                return got.clone();
            }
        }
        let got = Arc::new(match &stamps {
            Ok(s) => read_dir_files(&dir, s),
            Err(e) => DirRead { items: Vec::new(), unread: vec![format!("{}: {e}", self.path)] },
        });
        for u in &got.unread {
            log::warn!("{} was not read: {u}", dir.display());
        }
        *k = (stamps.ok(), Some(got.clone()));
        got
    }
}

/// Every `.json` file's name and modified time in `dir`, A to Z by name.
fn list_json(dir: &std::path::Path) -> Result<Vec<(String, SystemTime)>, String> {
    let mut out = Vec::new();
    for entry in std::fs::read_dir(dir).map_err(|e| e.to_string())? {
        let entry = entry.map_err(|e| e.to_string())?;
        let name = entry.file_name().to_string_lossy().to_string();
        if !name.ends_with(".json") {
            continue;
        }
        let mtime = entry.metadata().and_then(|m| m.modified()).unwrap_or(SystemTime::UNIX_EPOCH);
        out.push((name, mtime));
    }
    out.sort();
    Ok(out)
}

/// Read and parse each listed file.
fn read_dir_files<T: DeserializeOwned>(dir: &std::path::Path, stamps: &[(String, SystemTime)]) -> DirRead<T> {
    let mut items = Vec::new();
    let mut unread = Vec::new();
    for (name, _) in stamps {
        match std::fs::read_to_string(dir.join(name)).map_err(|e| e.to_string()).and_then(|s| serde_json::from_str::<T>(&s).map_err(|e| e.to_string())) {
            Ok(v) => items.push((name.trim_end_matches(".json").to_string(), v)),
            Err(e) => unread.push(format!("{name}: {e}")),
        }
    }
    DirRead { items, unread }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(serde::Deserialize, Debug, PartialEq)]
    struct Thing {
        n: u32,
    }

    /// A folder of its own under the system's temp folder, emptied first. The readers join their
    /// path to the data folder, and joining an absolute path gives that path, so no test touches
    /// the real data.
    fn scratch(name: &str) -> std::path::PathBuf {
        let dir = std::env::temp_dir().join(format!("humanity-kept-json-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("make the scratch folder");
        dir
    }

    /// One thing per file, A to Z; a file added or removed is seen on the next read; one that does
    /// not parse is named, with the rest still read; a file that is not JSON is left alone.
    #[test]
    fn a_folder_gives_each_file_and_names_the_ones_it_cannot_read() {
        let dir = scratch("dir");
        std::fs::write(dir.join("b.json"), r#"{"n": 2}"#).unwrap();
        std::fs::write(dir.join("a.json"), r#"{"n": 1}"#).unwrap();
        std::fs::write(dir.join("notes.txt"), "not a thing").unwrap();
        let kept: KeptJsonDir<Thing> = KeptJsonDir::new(Box::leak(dir.to_string_lossy().into_owned().into_boxed_str()));
        let got = kept.get();
        assert_eq!(got.items, vec![("a".to_string(), Thing { n: 1 }), ("b".to_string(), Thing { n: 2 })]);
        assert!(got.unread.is_empty(), "{:?}", got.unread);

        std::fs::write(dir.join("c.json"), "{ broken").unwrap();
        let got = kept.get();
        assert_eq!(got.items.len(), 2, "the good files are still read");
        assert_eq!(got.unread.len(), 1);
        assert!(got.unread[0].starts_with("c.json: "), "{:?}", got.unread);

        std::fs::remove_file(dir.join("c.json")).unwrap();
        std::fs::remove_file(dir.join("a.json")).unwrap();
        let got = kept.get();
        assert_eq!(got.items, vec![("b".to_string(), Thing { n: 2 })]);
        assert!(got.unread.is_empty());
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A folder that is not there gives nothing and says so.
    #[test]
    fn a_missing_folder_is_said() {
        let gone = scratch("gone").join("nowhere");
        let kept: KeptJsonDir<Thing> = KeptJsonDir::new(Box::leak(gone.to_string_lossy().into_owned().into_boxed_str()));
        let got = kept.get();
        assert!(got.items.is_empty());
        assert_eq!(got.unread.len(), 1, "{:?}", got.unread);
    }

    /// Asking a KeptRon for another file gives that file's contents, never the last one's.
    #[test]
    fn a_kept_ron_gives_the_file_asked_for() {
        let dir = scratch("ron");
        let (a, b) = (dir.join("a.ron"), dir.join("b.ron"));
        std::fs::write(&a, "(n: 1)").unwrap();
        std::fs::write(&b, "(n: 2)").unwrap();
        let kept: KeptRon<Thing> = KeptRon::new();
        for (path, n) in [(&a, 1), (&b, 2), (&a, 1)] {
            assert_eq!(kept.get(&path.to_string_lossy()).as_deref(), Some(&Thing { n }));
        }
        assert!(kept.get(&dir.join("c.ron").to_string_lossy()).is_none(), "a missing file gives None");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
