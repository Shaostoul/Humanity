//! The folder the app works in, whoever started it (BUG-725, 2026-12-23).
//!
//! A program starts in the folder of whatever started it. A double-click in the app's own folder is
//! the only start that begins there: the sign-in start begins in Windows' system folder, a shortcut
//! with an empty "Start in" in the desktop's, the tray's Play and the restart into an update wherever
//! the program before them began. The data folder is found from the exe's place (lib.rs
//! `find_data_dir`), but hundreds of readers open "data/..." from the working folder, so every start
//! from elsewhere ran without those files. On the operator's own PC, v0.1598.0 started from the tray:
//! one level each for mirrors, shadows, bounced light and furniture, clothes at 1K in place of 2K, and
//! that 1K saved over the choice.
//!
//! So the base service and the game take the data folder's parent as their working folder as soon as
//! they run, before anything reads a file ([`settle`], called first thing in program.rs), as the phone's app does
//! (src/android.rs `use_app_folder`). The server (`--headless`), the simulation runs and the
//! command-line tools keep the folder they were started in: a path given to them is relative to it.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// What [`settle`] did, until [`say`] puts it in the log (the first runs before there is one).
static DONE: Mutex<Option<String>> = Mutex::new(None);

/// Work from the parent of the data folder `data` from now on. Called before any other thread runs
/// (engine_boot.rs `work_beside_the_data`), and once more when a new computer's files get their place
/// (engine/frame_hud_voice.rs).
pub(crate) fn settle(data: &Path) {
    // A sandbox given as a relative path means the folder this program was started in.
    if let Some(dir) = humanity_core::storage::data_dir_override().filter(|d| d.is_relative()) {
        if let Ok(whole) = std::path::absolute(&dir) {
            std::env::set_var("HUMANITY_DATA_DIR", whole);
        }
    }
    let here = std::env::current_dir().unwrap_or_default();
    let done = match folder_for(data, &here) {
        None => format!("working in {}", here.display()),
        Some(to) => match std::env::set_current_dir(&to) {
            Ok(()) => format!("started in {}, working in {}, where the data folder is", here.display(), to.display()),
            Err(e) => format!("started in {}, and {} could not be made the working folder ({e}): files read as data/... are missing", here.display(), to.display()),
        },
    };
    *DONE.lock().unwrap_or_else(|e| e.into_inner()) = Some(done);
}

/// Say it in the log, now that there is one.
pub(crate) fn say() {
    if let Some(done) = DONE.lock().unwrap_or_else(|e| e.into_inner()).take() {
        log::info!("[Start] {done}");
    }
}

/// The folder to work in for the data folder `data`, started in `here`; None to stay. Staying is right
/// when `here` already leads to that same data folder, whether it is there or linked: a rig keeps its own
/// folder, with a `data` that links to the checkout's, and its requests and pictures go beside it. It is
/// also all there is to do when no data folder was found ("data").
fn folder_for(data: &Path, here: &Path) -> Option<PathBuf> {
    if data.is_relative() || same_folder(&here.join("data"), data) {
        return None;
    }
    data.parent().map(Path::to_path_buf)
}

fn same_folder(a: &Path, b: &Path) -> bool {
    matches!((a.canonicalize(), b.canonicalize()), (Ok(a), Ok(b)) if a == b)
}

#[cfg(test)]
mod tests;
