//! THE WAY BACK (2026-12-23, docs/design/updater.md): "Go back to the version before", for a version that
//! an update put in place and that starts but does not stay up. (One that cannot run here at all never goes
//! in: trial.rs.) Until then the old program waited beside the new one, and only a hold, which the new
//! version has to run to read, put it back.
//!
//! WHO OFFERS IT, always with a question first; nothing goes back without a press:
//! - the icon beside the clock, once the game has stopped unexpectedly twice in a row (src/base/mod.rs);
//! - the game itself, at its third start in a row that no good end came before ([`Start`]), before it opens
//!   a window: for a desktop that shows no icon, and a crash that takes the icon down too.
//! Both only while the version has never once ended well since it was put in place.
//!
//! ONE WAY FOR BOTH: a program run of its own, `HumanityOS --way-back` ([`run`]), so a fault that keeps the game or
//! the base service from working does not reach it. It asks in the system's own plain window ([`ask`]: no
//! graphics card), stops the base service, KEEPS A COPY of what the person made (their files, saves and
//! messages) in the backups folder, puts the program and the data files back as they were (desktop.rs `roll_back` and
//! data_sync.rs `mark_put_back`, both built for holds), and starts the version before.
//!
//! WHY THE COPY, always: no save, settings file or database here says which version wrote it, so whether the
//! version before can read all of it cannot be known beforehand. The question says so before the press.
//!
//! WHAT IT KNOWS is one small file beside the program ([`Record`]), written as an update goes in. No update,
//! no file: a developer's build and a script's boot have none, and nothing is counted or asked.

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use super::{data_sync, desktop};
use humanity_core::i18n::{t, tf};

/// The program run of its own that asks and goes back (src/main.rs).
pub const FLAG: &str = "--way-back";
/// With [`FLAG`]: the game asks as it starts, so No goes on starting it.
pub const AT_START: &str = "--at-start";

/// How many starts in a row without a good end come before the game itself asks.
const STARTS_BEFORE_ASKING: u32 = 2;

/// How long a version runs before a start of it counts as one that worked, whatever ends it (a computer
/// switched off with the game open is no fault of the version).
pub const RAN_A_WHILE: std::time::Duration = std::time::Duration::from_secs(300);

/// The last update of this program, and how the version it put in place has fared since.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Record {
    /// The version put in place, and the one it replaced, kept beside it.
    pub version: String,
    pub before: String,
    /// The updates folder, where its data files' own way back is marked (none: they were left alone).
    pub updates: Option<PathBuf>,
    /// Its starts in a row that neither ended well nor ran a while.
    pub unfinished: u32,
    /// It ended well at least once: from then on nothing offers to go back.
    pub ended_well: bool,
    /// Where the copy of the person's things is, once they went back from it ([`go_back`]).
    pub copy: Option<PathBuf>,
}

fn path_for(exe: &Path) -> PathBuf {
    exe.with_file_name(format!("{}.last-update.json", exe.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default()))
}

fn read(exe: &Path) -> Option<Record> {
    serde_json::from_slice(&std::fs::read(path_for(exe)).ok()?).ok()
}

/// Written whole and then renamed, so a stop halfway leaves the one before.
fn write(exe: &Path, record: &Record) -> Result<(), String> {
    let path = path_for(exe);
    let new = path.with_extension("json.new");
    let bytes = serde_json::to_vec_pretty(record).map_err(|e| e.to_string())?;
    std::fs::write(&new, bytes).and_then(|()| std::fs::rename(&new, &path)).map_err(|e| format!("{}: {e}", path.display()))
}

/// `version` was put in place of `exe`, and `before` is kept beside it (src/updater.rs, right after the swap).
pub fn put_in_place(exe: &Path, version: &str, before: &str, updates: Option<PathBuf>) {
    let record = Record { version: bare(version), before: bare(before), updates, ..Record::default() };
    if let Err(e) = write(exe, &record) {
        log::warn!("Updater: the record of this update was not kept ({e}); going back from it will not be offered");
    }
}

fn bare(version: &str) -> String {
    version.trim_start_matches('v').to_string()
}

/// The record of the version now running, while going back from it can be offered: it never ended well, and
/// the version before it is still there.
fn troubled(exe: &Path, running: &str) -> Option<Record> {
    read(exe).filter(|r| r.version == bare(running) && !r.ended_well && desktop::old_exe(exe).is_file())
}

/// Whether going back from the version now running can be offered (the icon beside the clock).
pub fn can_go_back(exe: &Path, running: &str) -> bool {
    troubled(exe, running).is_some()
}

/// The game starts: this start counts as unfinished until it ends well or has run a while. Whether to ask
/// first: enough starts in a row before it went wrong.
fn starting(exe: &Path, running: &str) -> bool {
    let Some(mut record) = read(exe).filter(|r| r.version == bare(running) && !r.ended_well) else { return false };
    let before = record.unfinished;
    record.unfinished = before.saturating_add(1);
    if let Err(e) = write(exe, &record) {
        eprintln!("[Way back] this start was not counted: {e}");
    }
    before >= STARTS_BEFORE_ASKING && troubled(exe, running).is_some()
}

/// The version now running works: it ended well (`ended_well`), or has run a while.
pub fn works(exe: &Path, running: &str, ended_well: bool) {
    let Some(mut record) = read(exe).filter(|r| r.version == bare(running) && !r.ended_well) else { return };
    record.unfinished = 0;
    record.ended_well = ended_well;
    if let Err(e) = write(exe, &record) {
        log::warn!("Updater: that this version works was not written down ({e})");
    }
}

/// As the program starts: the update that put another version in place of the one now running, which is back.
/// The person went back ([`go_back`], with the copy's folder), or put the program back by hand, or a hold did.
/// That version is not installed by itself again.
pub fn went_back_from(exe: &Path, running: &str) -> Option<Record> {
    read(exe).filter(|r| r.before == bare(running))
}

/// One start of the game, from src/main.rs: counted, and with the question first when it is due.
pub struct Start {
    exe: Option<PathBuf>,
    went_back: bool,
}

impl Start {
    /// The game is about to start in this process. When the question is due it is asked by a program run of
    /// its own, which is waited for; a script's boot is counted and never asked.
    pub fn begin() -> Start {
        let exe = std::env::current_exe().ok();
        let due = exe.as_deref().is_some_and(|exe| starting(exe, env!("CARGO_PKG_VERSION")));
        let mut went_back = false;
        if let Some(exe) = exe.as_deref().filter(|_| due && asked_by_a_person()) {
            went_back = std::process::Command::new(exe).args([FLAG, AT_START]).status().is_ok_and(|s| s.success());
        }
        Start { exe, went_back }
    }

    /// The person chose to go back, and the version before is starting: this one ends.
    pub fn went_back(&self) -> bool {
        self.went_back
    }

    /// The game ended well.
    pub fn ended_well(&self) {
        if let Some(exe) = &self.exe {
            works(exe, env!("CARGO_PKG_VERSION"), true);
        }
    }
}

/// Not a script's boot (a rig, `just launch-bg`): those never get a question on the screen.
fn asked_by_a_person() -> bool {
    let env = std::env::var(crate::release_update::NO_HANDOFF_ENV).ok();
    crate::release_update::handoff_block_reason(env.as_deref(), false).is_none()
}

/// Where the person's own things are, and where the copy of them goes.
struct Person {
    /// The folder config.json is in, with everything of the person's beside it.
    settings: PathBuf,
    /// Their saves and their messages, by the name each has in the copy.
    folders: Vec<(&'static str, PathBuf)>,
    backups: PathBuf,
}

impl Person {
    fn here() -> Person {
        let config = crate::config::AppConfig::config_path();
        Person {
            settings: config.parent().map(Path::to_path_buf).unwrap_or_default(),
            folders: vec![("saves", humanity_systems::persistence::saves_dir()), ("dms", crate::net::dm_store::DmStore::store_dir())],
            backups: humanity_systems::persistence::backups_dir(),
        }
    }

    /// The folder the copy goes into: a new one each time.
    fn copy_folder(&self, version: &str) -> PathBuf {
        let name = |n: u32| format!("before-going-back-from-{version}{}", if n == 1 { String::new() } else { format!("-{n}") });
        (1..).map(|n| self.backups.join(name(n))).find(|p| !p.exists()).unwrap_or_default()
    }
}

/// Go back from `record`'s version: first the copy of the person's things into `copy`, then the program, then
/// the mark that takes its data files back at the next start. An error leaves the version now in place.
fn go_back(exe: &Path, record: &Record, person: &Person, copy: &Path) -> Result<(), String> {
    if let Err(why) = humanity_core::storage::keep_person_files(&person.settings, &person.folders, copy) {
        // Half a copy helps nobody, and may be what filled the disk. The folder is this try's own.
        let _ = std::fs::remove_dir_all(copy);
        return Err(why);
    }
    desktop::roll_back(exe)?;
    if let Some(updates) = &record.updates {
        data_sync::mark_put_back(updates, &record.version);
    }
    if let Err(e) = write(exe, &Record { copy: Some(copy.to_path_buf()), ..record.clone() }) {
        eprintln!("[Way back] Settings will not name the copy's folder: {e}");
    }
    Ok(())
}

/// The question's words.
fn question(record: &Record, copy: &Path, at_start: bool) -> String {
    let no = if at_start { tf("way_back.no_start", &[("version", &record.version)]) } else { t("way_back.no_nothing").to_string() };
    tf("way_back.question", &[("version", &record.version), ("before", &record.before), ("folder", &copy.display()), ("no", &no)])
}

/// `HumanityOS --way-back`: ask, and go back on a yes. `stop_base` ends the base service first, so the version
/// before starts its own. The exit code: 0 when it went back (the version before is starting), 1 when not.
pub fn run(at_start: bool, stop_base: impl FnOnce() -> Result<(), String>) -> i32 {
    let Ok(exe) = std::env::current_exe() else { return 1 };
    humanity_core::i18n::set_language(&crate::config::AppConfig::load().language);
    let Some(record) = troubled(&exe, env!("CARGO_PKG_VERSION")) else {
        eprintln!("[Way back] there is no version to go back to, or this one has ended well");
        return 1;
    };
    let person = Person::here();
    let copy = person.copy_folder(&record.version);
    match ask(t("way_back.title"), &question(&record, &copy, at_start), Some((&tf("way_back.yes", &[("before", &record.before)]), t("way_back.no")))) {
        Some(true) => {}
        Some(false) => return 1,
        None => {
            eprintln!("[Way back] this system has no plain window to ask in");
            return 1;
        }
    }
    let went = stop_base().and_then(|()| go_back(&exe, &record, &person, &copy)).and_then(|()| super::start_in_front(&exe));
    match went {
        Ok(()) => 0,
        Err(why) => {
            let _ = ask(t("way_back.title"), &tf("way_back.failed", &[("why", &why), ("version", &record.version)]), None);
            1
        }
    }
}

/// Ask `text` in the system's own plain window, with `buttons` (yes, no) or just OK. No is the answer Enter
/// gives. `Some(true)` for yes; `None` where the system has no such window.
#[cfg(windows)]
fn ask(title: &str, text: &str, buttons: Option<(&str, &str)>) -> Option<bool> {
    #[link(name = "user32")]
    extern "system" {
        fn MessageBoxW(owner: *mut core::ffi::c_void, text: *const u16, caption: *const u16, kind: u32) -> i32;
    }
    // MB_YESNO | MB_DEFBUTTON2, else MB_OK; MB_ICONWARNING | MB_SETFOREGROUND | MB_TOPMOST.
    let kind = if buttons.is_some() { 0x4 | 0x100 } else { 0 } | 0x30 | 0x1_0000 | 0x4_0000;
    let wide = |s: &str| s.encode_utf16().chain(Some(0)).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide(title));
    // SAFETY: two zero-ended texts that live past the call; no owner window.
    let pressed = unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), kind) };
    (pressed != 0).then_some(pressed == 6) // IDYES
}

/// As on Windows, through what macOS always has: AppleScript's `display dialog`, the words given as arguments.
#[cfg(target_os = "macos")]
fn ask(title: &str, text: &str, buttons: Option<(&str, &str)>) -> Option<bool> {
    let script = match buttons {
        Some(_) => "display dialog (item 2 of argv) with title (item 1 of argv) buttons {item 3 of argv, item 4 of argv} default button 2 with icon caution",
        None => "display dialog (item 2 of argv) with title (item 1 of argv) buttons {\"OK\"} default button 1 with icon caution",
    };
    let (yes, no) = buttons.unwrap_or_default();
    let out = std::process::Command::new("osascript")
        .args(["-e", "on run argv", "-e", script, "-e", "end run", title, text, yes, no])
        .output()
        .ok()?;
    let said = String::from_utf8_lossy(&out.stdout);
    out.status.success().then(|| buttons.is_some() && said.trim().ends_with(yes))
}

/// As on Windows, through the desktop's own small tool, GNOME's `zenity` or KDE's `kdialog`, whichever is there.
/// In kdialog's own window with two buttons Enter is always Yes, so there the two answers are a list with No
/// chosen (seen 2026-12-23).
#[cfg(all(unix, not(any(target_os = "macos", target_os = "android"))))]
fn ask(title: &str, text: &str, buttons: Option<(&str, &str)>) -> Option<bool> {
    // Both tools end with 0 for OK and 1 for the other button or a closed window; anything else (no such tool, no
    // display, an option it does not know) is no answer. What they print is the chosen row of a list.
    let run = |tool: &str, args: &[&str]| {
        let out = std::process::Command::new(tool).args(args).stderr(std::process::Stdio::null()).output().ok()?;
        matches!(out.status.code(), Some(0 | 1)).then(|| (out.status.success(), String::from_utf8_lossy(&out.stdout).trim().to_string()))
    };
    match buttons {
        Some((yes, no)) => run("zenity", &["--question", "--no-markup", "--default-cancel", "--width=520", "--title", title, "--text", text, "--ok-label", yes, "--cancel-label", no])
            .map(|(ok, _)| ok)
            .or_else(|| run("kdialog", &["--title", title, "--radiolist", text, "no", no, "on", "yes", yes, "off"]).map(|(ok, chosen)| ok && chosen == "yes")),
        None => run("zenity", &["--warning", "--no-markup", "--width=520", "--title", title, "--text", text])
            .or_else(|| run("kdialog", &["--title", title, "--sorry", text]))
            .map(|_| false),
    }
}

/// A phone never comes here: Android installs and keeps its programs.
#[cfg(target_os = "android")]
fn ask(_title: &str, _text: &str, _buttons: Option<(&str, &str)>) -> Option<bool> {
    None
}

#[cfg(test)]
#[path = "way_back_tests.rs"]
mod tests;
