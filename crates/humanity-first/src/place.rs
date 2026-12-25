//! WHERE HUMANITYOS'S PROGRAM IS, and the one small file that says which version runs ([`Record`]).
//!
//! In two parts (Windows): the exe, anywhere, and the `program` folder beside the person's settings (beside the exe for
//! a portable install), with a file for each version of the big part and `program.json`, the record. As one file
//! (Linux, macOS, a developer's build): the exe, and `<its name>.last-update.json` beside it once an update went in.

use std::path::{Path, PathBuf};
use std::sync::OnceLock;

use humanity_core::storage::{self, StorageMode};
use serde::{Deserialize, Serialize};

use crate::pack;

/// Where the program is that this copy of HumanityOS runs from.
#[derive(Debug, Clone)]
pub struct Place {
    pub exe: PathBuf,
    /// The folder of the big parts, when the program is in two.
    parts: Option<PathBuf>,
}

/// One version of the big part: its file in the `program` folder, and what that file holds.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Part {
    pub file: String,
    pub size: u64,
    pub sha256: String,
}

/// The last version put in place, how it has fared since, and the one before it.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    /// The version put in place, and the one it replaced, kept beside it. `before` is empty when that is not known: a
    /// version of 2026-12 or older wrote nothing down.
    pub version: String,
    pub before: String,
    /// The updates folder, where its data files' own way back is marked (none: they were left alone).
    pub updates: Option<PathBuf>,
    /// The starts of it now running or that stopped without a good end, by process, and how many in a row did not end
    /// well.
    pub starts: Vec<u32>,
    pub unfinished: u32,
    /// It ended well at least once: from then on nothing offers to go back.
    pub ended_well: bool,
    /// Where the copy of the person's things is, once they went back from it.
    pub copy: Option<PathBuf>,
    /// In two parts: the big part of each of the two versions, and whether the one before is the one that runs.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part: Option<Part>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub part_before: Option<Part>,
    pub back: bool,
    /// The SHA-256 of each big part that was taken out of an exe to be the one that runs, so each is once.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub taken: Vec<String>,
    /// The exe the last start came from.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub exe: String,
}

impl Record {
    /// The version that runs, and its part.
    pub fn runs(&self) -> (&str, Option<&Part>) {
        if self.back {
            (&self.before, self.part_before.as_ref())
        } else {
            (&self.version, self.part.as_ref())
        }
    }
}

/// What is wrong with a big part's file.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Fault {
    Missing,
    Damaged,
}

/// The folder of the big parts, once the small program loaded this one ([`Place::here`]).
static IN_TWO: OnceLock<PathBuf> = OnceLock::new();

/// The small program loaded this copy of HumanityOS (src/program.rs `in_two_parts`): it is in two parts.
pub fn loaded_by_the_small_program() {
    let _ = IN_TWO.set(parts_folder());
}

/// Where the big parts are: `program` beside the person's settings, or beside a portable exe.
pub fn parts_folder() -> PathBuf {
    let own = if storage::mode() == StorageMode::Portable { None } else { storage::os_root() };
    own.unwrap_or_else(storage::exe_dir).join("program")
}

impl Place {
    /// The program now running.
    pub fn here() -> Place {
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("HumanityOS.exe"));
        Place { exe, parts: IN_TWO.get().cloned() }
    }

    /// A program that is one file.
    pub fn whole(exe: &Path) -> Place {
        Place { exe: exe.to_path_buf(), parts: None }
    }

    /// A program in two parts, its big parts in `folder`.
    pub fn in_two(exe: &Path, folder: &Path) -> Place {
        Place { exe: exe.to_path_buf(), parts: Some(folder.to_path_buf()) }
    }

    /// The folder of the big parts, when the program is in two.
    pub fn parts(&self) -> Option<&Path> {
        self.parts.as_deref()
    }

    /// Where the big part named `file` is. Only a plain name of one, never a path.
    pub fn part_path(&self, file: &str) -> Option<PathBuf> {
        let plain = file.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-'));
        (plain && file.starts_with(PART_START) && file.ends_with(PART_END)).then_some(())?;
        Some(self.parts.as_ref()?.join(file))
    }

    fn record_path(&self) -> PathBuf {
        match &self.parts {
            Some(folder) => folder.join("program.json"),
            None => self.exe.with_file_name(format!("{}.last-update.json", self.exe.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default())),
        }
    }

    /// The record, when there is one that can be read.
    pub fn read(&self) -> Option<Record> {
        serde_json::from_slice(&std::fs::read(self.record_path()).ok()?).ok()
    }

    /// Written whole, so a stop halfway leaves the one before.
    pub fn write(&self, record: &Record) -> Result<(), String> {
        let bytes = serde_json::to_vec_pretty(record).map_err(|e| e.to_string())?;
        humanity_core::atomic_write::write_atomic(&self.record_path(), &bytes)
    }

    /// The program is one file again (a version from before there were two parts took the exe's place): the big parts go.
    /// A record that names no version stays, so one left behind because it is in use is never taken for this one's.
    pub fn gone_whole(&self) {
        if let Err(e) = self.write(&Record::default()) {
            log::warn!("Updater: {e}");
        }
        self.clean_up(&Record::default());
    }

    /// Read the record, change it, and write it when it changed, with no other program of the person's between.
    pub fn change<T>(&self, change: impl FnOnce(&mut Record) -> T) -> Option<Result<T, String>> {
        let _turn = self.turn();
        let mut record = self.read()?;
        let was = record.clone();
        let answer = change(&mut record);
        if record == was {
            return Some(Ok(answer));
        }
        Some(self.write(&record).map(|()| answer))
    }

    /// One program at a time in the `program` folder, by the system's own file lock, which goes with the handle or
    /// with a program that ends. A program that is one file has a single game writing its record, and no lock.
    pub fn turn(&self) -> Option<std::fs::File> {
        let folder = self.parts.as_ref()?;
        std::fs::create_dir_all(folder).ok()?;
        let file = std::fs::OpenOptions::new().create(true).truncate(false).write(true).open(folder.join("turn.lock")).ok()?;
        file.lock().ok()?;
        Some(file)
    }

    /// Whether `part`'s file is there and is what it should be: by its size, and by every byte when `whole`.
    pub fn check(&self, part: &Part, whole: bool) -> Result<PathBuf, Fault> {
        let path = self.part_path(&part.file).ok_or(Fault::Missing)?;
        let size = std::fs::metadata(&path).map_err(|_| Fault::Missing)?.len();
        let right = size == part.size && (!whole || pack::hash_and_size(&path).is_ok_and(|(sha256, _)| sha256 == part.sha256));
        if right { Ok(path) } else { Err(Fault::Damaged) }
    }

    /// With the record lost or unreadable: the newest whole big part in the folder. Each file's name starts with its
    /// version and holds the first of its SHA-256, so it vouches for itself.
    pub fn found(&self) -> Option<Record> {
        let mut there: Vec<(Vec<u32>, String)> = std::fs::read_dir(self.parts.as_ref()?)
            .ok()?
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter_map(|name| Some((numbers(version_in(&name)?.0), name)))
            .collect();
        there.sort();
        there.into_iter().rev().find_map(|(_, name)| {
            let (version, start) = version_in(&name)?;
            let (sha256, size) = pack::hash_and_size(&self.part_path(&name)?).ok()?;
            let part = Part { file: name.clone(), size, sha256 };
            part.sha256.starts_with(start).then(|| Record { version: version.to_string(), part: Some(part), ..Record::default() })
        })
    }

    /// Remove what no record needs any more: other versions' big parts and halves of one, and, once the version before
    /// is a big part too, the whole program from before there were two and its record. One in use stays until later.
    pub fn clean_up(&self, record: &Record) {
        let Some(folder) = &self.parts else { return };
        let kept = [&record.part, &record.part_before].map(|p| p.as_ref().map(|p| p.file.as_str()));
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            let a_part = version_in(name.strip_suffix(".new").unwrap_or(&name)).is_some();
            if a_part && !kept.contains(&Some(name.as_str())) {
                let _ = std::fs::remove_file(entry.path());
            }
        }
        if record.part_before.is_some() {
            let _ = std::fs::remove_file(crate::whole::old_exe(&self.exe));
            let _ = std::fs::remove_file(Place::whole(&self.exe).record_path());
        }
    }
}

const PART_START: &str = "HumanityOS-";
const PART_END: &str = ".dll";

/// The file name of version `version`'s big part, which holds `sha256`: `HumanityOS-0.1600.0-1a2b3c4d.dll`. Another
/// content is another file, so none is ever written over.
pub fn part_name(version: &str, sha256: &str) -> Result<String, String> {
    let name = format!("{PART_START}{version}-{}{PART_END}", sha256.get(..8).unwrap_or_default());
    match version_in(&name) {
        Some((v, _)) if v == version => Ok(name),
        _ => Err(format!("no version of HumanityOS: {version:?}")),
    }
}

/// The version and the start of the SHA-256 in a big part's file name.
fn version_in(name: &str) -> Option<(&str, &str)> {
    let (version, start) = name.strip_prefix(PART_START)?.strip_suffix(PART_END)?.rsplit_once('-')?;
    let plain = !version.is_empty() && version.split('.').all(|n| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
    (plain && start.len() == 8 && start.bytes().all(|b| b.is_ascii_hexdigit())).then_some((version, start))
}

fn numbers(version: &str) -> Vec<u32> {
    version.split('.').map(|n| n.parse().unwrap_or(0)).collect()
}

/// Whether version `a` is older than `b`.
pub fn older(a: &str, b: &str) -> bool {
    numbers(a) < numbers(b)
}

#[cfg(test)]
#[path = "place_tests.rs"]
pub(crate) mod tests;
