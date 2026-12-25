//! HUMANITYOS AS ONE FILE: what an update renames beside it, so the version before can take its place again. On Linux
//! and macOS, in a developer's build, and in every Windows version from before the program was in two parts.

use std::path::{Path, PathBuf};

/// Where the exe a swap replaced is kept (`HumanityOS.exe.old` on Windows, `<name>.old` elsewhere) until
/// the next update's swap replaces it (2026-11-29, the critic's fourth look: it was removed once the new
/// version's first hold read came back clear, so a hold published later could not roll back).
pub fn old_exe(exe: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        exe.with_extension("exe.old")
    } else {
        exe.with_extension("old")
    }
}

/// Where a held version that was running is put aside while the version before it goes back in its
/// place ([`roll_back`]); removed at the next start.
pub fn held_exe(exe: &Path) -> PathBuf {
    if cfg!(target_os = "windows") {
        exe.with_extension("exe.held")
    } else {
        exe.with_extension("held")
    }
}

/// A hold read after the swap, before the new version ran (the app still runs the old one, from
/// [`old_exe`]): the held version at `exe` goes and the old one takes its place again. Its files were
/// only staged, never moved in (the caller drops them).
pub fn undo_swap(exe: &Path) -> Result<(), String> {
    let old = old_exe(exe);
    if !old.is_file() {
        return Err(format!("{} is not there to put back", old.display()));
    }
    std::fs::remove_file(exe).map_err(|e| format!("{}: {e}", exe.display()))?;
    std::fs::rename(&old, exe).map_err(|e| format!("{}: {e}", old.display()))
}

/// The version now in place is put aside and the one before it takes its place again, for the next start (a hold on
/// the version running, or the person's going back from it). A running program can be renamed. The files its start
/// moved in go back at that next start, before anything reads them (way_back.rs `mark_put_back`).
pub fn roll_back(exe: &Path) -> Result<(), String> {
    let old = old_exe(exe);
    if !old.is_file() {
        return Err(format!("{} is not there to go back to", old.display()));
    }
    let held = held_exe(exe);
    let _ = std::fs::remove_file(&held);
    std::fs::rename(exe, &held).map_err(|e| format!("{}: {e}", exe.display()))?;
    if let Err(e) = std::fs::rename(&old, exe) {
        let _ = std::fs::rename(&held, exe);
        return Err(format!("{}: {e}", old.display()));
    }
    Ok(())
}
