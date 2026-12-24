//! The theme's file, `data/gui/theme.ron`: read when the app starts, written by the Theme page's Save theme
//! (and by the two switches it also keeps, the cheats' and Developer mode's), and read again while the app
//! runs when it is saved in a text editor (engine/hot_reload_gates.rs).
//!
//! It is the one in the data folder the rest of the app reads. Until 2026-12-23 only a `data` folder in the
//! working folder or beside the program was looked in, so with the data in the person's own folder the
//! file there was never read, and Save theme said "saved" and wrote nothing (BUG-719).

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use super::Theme;

/// The file's place in the data folder.
pub const FILE: &str = "gui/theme.ron";

/// What [`Theme::save`] wrote last, so the file watcher's word of it is not taken for an edit: a slider
/// moved right after Save would jump back.
static WRITTEN: Mutex<String> = Mutex::new(String::new());

/// Where the file may be, the data folder's first; the others for what draws before that folder is known
/// (the splash).
fn places() -> Vec<PathBuf> {
    let mut places = vec![humanity_core::storage::data_dir().join(FILE), Path::new("data").join(FILE)];
    if let Some(beside) = std::env::current_exe().ok().and_then(|p| p.parent().map(|d| d.join("data").join(FILE))) {
        places.push(beside);
    }
    places
}

/// The look the theme file holds; the one the app comes with when there is no file, or it does not read.
pub fn load_theme() -> Theme {
    for path in places() {
        let Ok(contents) = std::fs::read_to_string(&path) else { continue };
        return match ron::from_str::<Theme>(&contents) {
            Ok(theme) => {
                log::info!("Loaded theme from {}", path.display());
                theme
            }
            Err(e) => {
                humanity_core::embedded_data::note_unreadable(FILE, format_args!("{} does not parse ({e})", path.display()));
                Theme::as_shipped().clone()
            }
        };
    }
    log::info!("Using the theme built into the app ({FILE} not found)");
    Theme::as_shipped().clone()
}

/// The look an edit in a text editor gives, or where and why the file does not read (then the look stays
/// as it is). None when the file holds what the app wrote itself, or is not there.
pub fn edited() -> Option<Result<Theme, String>> {
    edited_at(&humanity_core::storage::data_dir().join(FILE))
}

fn edited_at(path: &Path) -> Option<Result<Theme, String>> {
    let contents = std::fs::read_to_string(path).ok()?;
    if *WRITTEN.lock().unwrap_or_else(|e| e.into_inner()) == contents {
        return None;
    }
    let read = ron::from_str::<Theme>(&contents).map_err(|e| e.to_string());
    match &read {
        // It reads again: off Settings > Data's list of files this run could not use.
        Ok(_) => humanity_core::embedded_data::note_reads_again(FILE),
        Err(e) => log::warn!("Theme: {} does not parse ({e}), so the look stays as it was", path.display()),
    }
    Some(read)
}

impl Theme {
    /// Keep this look in the theme file. False when nothing could be written (the log says why).
    pub fn save(&self) -> bool {
        self.write_to(&humanity_core::storage::data_dir().join(FILE))
    }

    fn write_to(&self, path: &Path) -> bool {
        let text = match ron::ser::to_string_pretty(self, ron::ser::PrettyConfig::default()) {
            Ok(text) => text,
            Err(e) => {
                log::warn!("Theme: not saved: {e}");
                return false;
            }
        };
        if let Some(folder) = path.parent() {
            let _ = std::fs::create_dir_all(folder);
        }
        if let Err(e) = std::fs::write(path, &text) {
            log::warn!("Theme: not saved to {}: {e}", path.display());
            return false;
        }
        log::info!("Saved theme to {}", path.display());
        *WRITTEN.lock().unwrap_or_else(|e| e.into_inner()) = text;
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// SAVE THEME KEEPS THE LOOK, IN THE FOLDER THE APP READS, AND SAYS SO TRUTHFULLY: written where no
    /// `gui` folder was yet, it reads back the same; the app's own save is no edit, a text editor's is; a
    /// file that does not read changes nothing; and a place that cannot be written says it was not saved.
    #[test]
    fn a_saved_look_reads_back_and_an_edit_in_a_text_editor_shows() {
        let folder = std::env::temp_dir().join(format!("hos-theme-file-{}", std::process::id()));
        let path = folder.join(FILE);
        let mut theme = Theme::as_shipped().clone();
        theme.row_height = 21.0;
        theme.accent = (0.25, 0.5, 0.75, 1.0);
        assert!(theme.write_to(&path), "saved into a folder with no gui folder yet");
        assert!(edited_at(&path).is_none(), "the app's own save is not an edit");
        let text = std::fs::read_to_string(&path).expect("the file");
        let back: Theme = ron::from_str(&text).expect("it reads");
        assert_eq!((back.row_height, back.accent), (theme.row_height, theme.accent));

        let edit = text.replace("row_height: 21.0", "row_height: 23.0");
        assert_ne!(edit, text, "the file names the row height");
        std::fs::write(&path, edit).expect("an edit");
        assert_eq!(edited_at(&path).expect("an edit").expect("it reads").row_height, 23.0);
        std::fs::write(&path, "( row_height: ").expect("a half-typed file");
        assert!(matches!(edited_at(&path), Some(Err(why)) if !why.is_empty()), "a file that does not read gives no look, and says why");

        // A folder stands where the file would go: nothing can be written there.
        assert!(!theme.write_to(&folder), "a save that wrote nothing says so");
        let _ = std::fs::remove_dir_all(&folder);
    }

    /// The first place looked in is the data folder the rest of the app reads.
    #[test]
    fn the_file_is_the_data_folders() {
        assert_eq!(places()[0], humanity_core::storage::data_dir().join("gui").join("theme.ron"));
    }
}
