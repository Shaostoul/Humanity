//! THE WAY BACK (2026-12-23, docs/design/updater.md): "Go back to the version before", for a version that
//! an update put in place and that does not start, or starts and does not stay up. (One that cannot run here at all
//! never goes in: the engine's src/updater/trial.rs.)
//!
//! WHO OFFERS IT, always with a question first; nothing goes back without a press:
//! - the start itself, at the third in a row that no good end came before ([`starting`]), before the game opens a
//!   window, and at once when the big part is missing or damaged or does not load (first.rs);
//! - the icon beside the clock, once the game has stopped unexpectedly twice in a row (the engine's src/base/mod.rs).
//! For stops, only while the version has never once ended well since it was put in place.
//!
//! ONE WAY FOR ALL ([`offer`]), in the small program that starts first, or, where HumanityOS is one file, in a program
//! run of its own (`HumanityOS --way-back`), so a fault that keeps the game or the base service from working does not
//! reach it. It asks in the system's own plain window (ask.rs: no graphics card), stops the other programs of
//! HumanityOS, KEEPS A COPY of what the person made (their files, saves and messages) in the backups folder, puts the
//! program and the data files back as they were, and starts the version before.
//!
//! WHY THE COPY, always: no save, settings file or database here says which version wrote it, so whether the
//! version before can read all of it cannot be known beforehand. The question says so before the press.
//!
//! WHAT IT KNOWS is the record of the last update (place.rs), written as one goes in. No record: a developer's build
//! and a first install, where nothing is counted or asked.

use std::path::{Path, PathBuf};

use humanity_core::storage;

use crate::ask::ask;
use crate::place::{Fault, Part, Place, Record};
use crate::words::{self, t, tf};
use crate::{pack, whole};

/// The program run of its own that asks and goes back.
pub const FLAG: &str = "--way-back";

/// Set, this boot runs exactly the program it was started from and asks nothing: a rig's, `just launch-bg`'s.
pub const NO_HANDOFF_ENV: &str = "HUMANITY_NO_HANDOFF";

/// How many starts in a row without a good end come before a start itself asks.
const STARTS_BEFORE_ASKING: u32 = 2;

/// How long a version runs before a start of it counts as one that worked, whatever ends it (a computer
/// switched off with the game open is no fault of the version).
pub const RAN_A_WHILE: std::time::Duration = std::time::Duration::from_secs(300);

/// The mark in the updates folder that takes a version's data files back at the next start: its name, and the engine's
/// src/updater/data_sync.rs reads it.
pub const PUT_BACK_NAME: &str = "data-put-back.txt";

fn bare(version: &str) -> &str {
    version.trim_start_matches('v')
}

/// `version` was put in place, by `running` (src/updater.rs), with its big part when the program is in two. The version
/// before it is the one running, also when another was put in place in the same run and never started.
pub fn put_in_place(place: &Place, version: &str, running: &str, part: Option<Part>, updates: Option<PathBuf>) -> Result<(), String> {
    let _turn = place.turn();
    let old = place.read().unwrap_or_default();
    let part_before = if old.version == bare(running) { old.part } else { old.part_before };
    place.write(&Record { version: bare(version).to_string(), before: bare(running).to_string(), updates, part, part_before, taken: old.taken, exe: old.exe, ..Record::default() })
}

/// What there is of the version before the one in place.
enum Kept {
    /// Its big part (`Record::part_before`).
    Part,
    /// The whole program, from before there were two parts, or where there is one.
    Whole,
    /// Only the big part the exe itself was downloaded with.
    Packed(pack::Pack),
}

fn kept(place: &Place, record: &Record, whole: bool) -> Option<Kept> {
    if record.back {
        return None;
    }
    if record.part_before.as_ref().is_some_and(|part| place.check(part, whole).is_ok()) {
        return Some(Kept::Part);
    }
    if record.part_before.is_none() && whole::old_exe(&place.exe).is_file() {
        return Some(Kept::Whole);
    }
    place.parts()?;
    pack::of(&place.exe).ok().flatten().filter(|p| p.version != record.version).map(Kept::Packed)
}

/// The record of the version now running, while going back from it can be offered: it never ended well, and
/// the version before it is still there.
fn troubled(place: &Place, running: &str) -> Option<Record> {
    place.read().filter(|r| r.version == bare(running) && !r.ended_well && kept(place, r, false).is_some())
}

/// Whether going back from the version now running can be offered (the icon beside the clock).
pub fn can_go_back(place: &Place, running: &str) -> bool {
    troubled(place, running).is_some()
}

/// This program starts the game, or starts what opens it: it counts as unfinished once it has stopped without a good
/// end ([`works`], [`handed_over`]). Whether to ask first: enough starts in a row before it went wrong.
pub fn starting(place: &Place, running: &str) -> bool {
    starting_as(place, running, std::process::id(), &|pid| alive(pid, &place.exe))
}

/// Whether a start of the version that runs has stopped without a good end since the last one that did.
pub fn stopped_before(place: &Place, record: &Record) -> bool {
    record.unfinished > 0 || record.starts.iter().any(|pid| !alive(*pid, &place.exe))
}

fn starting_as(place: &Place, running: &str, me: u32, alive: &dyn Fn(u32) -> bool) -> bool {
    let counted = place.change(|r| {
        if r.runs().0 != bare(running) || r.starts.contains(&me) {
            return false;
        }
        let before = r.starts.len();
        r.starts.retain(|pid| alive(*pid));
        r.unfinished = r.unfinished.saturating_add((before - r.starts.len()) as u32);
        r.starts.push(me);
        r.unfinished >= STARTS_BEFORE_ASKING
    });
    match counted {
        Some(Ok(due)) => due && troubled(place, running).is_some(),
        Some(Err(e)) => {
            eprintln!("[Way back] this start was not counted: {e}");
            false
        }
        None => false,
    }
}

/// This start only opened HumanityOS for the person (the base service has the game in hand): it did its part.
pub fn handed_over(place: &Place) {
    let _ = place.change(|r| r.starts.retain(|pid| *pid != std::process::id()));
}

/// The version now running works: it ended well (`ended_well`), or has run a while.
pub fn works(place: &Place, running: &str, ended_well: bool) {
    let written = place.change(|r| {
        if r.runs().0 == bare(running) {
            r.starts.retain(|pid| *pid != std::process::id());
            r.unfinished = 0;
            r.ended_well |= ended_well && !r.back;
        }
    });
    if let Some(Err(e)) = written {
        log::warn!("Updater: that this version works was not written down ({e})");
    }
}

/// The version now running is about to move its data files in, from the updates folder `updates` (desktop.rs
/// `commit_at_start`): going back from it takes them back there. A version that put this one in place before there was
/// a record wrote no folder down.
pub fn files_go_in(place: &Place, running: &str, updates: &Path) {
    let _ = place.change(|r| {
        if r.version == bare(running) && r.updates.is_none() {
            r.updates = Some(updates.to_path_buf());
        }
    });
}

/// As the program starts: the update that put another version in place of the one now running, which is back.
/// The person went back, or put the program back by hand, or a hold did. That version is not installed by itself again.
pub fn went_back_from(place: &Place, running: &str) -> Option<Record> {
    place.read().filter(|r| !r.version.is_empty() && r.before == bare(running))
}

/// A hold took back the version in place, for the next start. `started`: it is the one running; else it never ran and
/// the one before it still does. The caller marks or drops its data files.
pub fn hold(place: &Place, started: bool) -> Result<(), String> {
    if place.parts().is_none() {
        return if started { whole::roll_back(&place.exe) } else { whole::undo_swap(&place.exe) };
    }
    let record = place.read().ok_or("the record of the last update cannot be read")?;
    let copy = record.copy.clone();
    put_back(place, record, copy)
}

/// One start of the game in the engine's own process (src/program.rs): counted, and with the question first when it is
/// due. In two parts the small program did both before this one was loaded, and only the end is left to write down.
pub struct Start {
    place: Place,
    running: &'static str,
    went_back: bool,
}

impl Start {
    /// The game is about to start in this process. When the question is due it is asked by a program run of
    /// its own, which is waited for; a script's boot is counted and never asked.
    pub fn begin(running: &'static str) -> Start {
        let place = Place::here();
        let due = starting(&place, running) && asked_by_a_person();
        let asked = || std::process::Command::new(&place.exe).arg(FLAG).status();
        let went_back = due && asked().is_ok_and(|s| s.success());
        Start { place, running, went_back }
    }

    /// The person chose to go back, and the version before is starting: this one ends.
    pub fn went_back(&self) -> bool {
        self.went_back
    }

    /// The game ended well.
    pub fn ended_well(&self) {
        works(&self.place, self.running, true);
    }
}

/// Mark `version`'s data files to go back at the next start, before anything reads them.
pub fn mark_put_back(updates: &Path, version: &str) -> Result<(), String> {
    std::fs::create_dir_all(updates).map_err(|e| format!("{}: {e}", updates.display()))?;
    humanity_core::atomic_write::write_atomic(&updates.join(PUT_BACK_NAME), put_back_mark(version).as_bytes())
}

/// What that mark says.
pub fn put_back_mark(version: &str) -> String {
    serde_json::json!({ "version": bare(version) }).to_string()
}

/// Not a script's boot (a rig, `just launch-bg`): those never get a question on the screen.
pub fn asked_by_a_person() -> bool {
    std::env::var(NO_HANDOFF_ENV).map_or(true, |v| v.is_empty() || v == "0")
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
        let saves = storage::saves_dir();
        Person {
            settings: storage::settings_dir(),
            backups: saves.with_file_name("backups"),
            folders: vec![("saves", saves), ("dms", storage::messages_dir())],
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
fn go_back(place: &Place, record: &Record, person: &Person, copy: &Path) -> Result<(), String> {
    if let Err(why) = storage::keep_person_files(&person.settings, &person.folders, copy) {
        // Half a copy helps nobody, and may be what filled the disk. The folder is this try's own.
        let _ = std::fs::remove_dir_all(copy);
        return Err(why);
    }
    let config = person.settings.join("config.json");
    let was = if kept_nothing_down(record) { ask_first(&config)? } else { None };
    if let Err(why) = put_back(place, record.clone(), Some(copy.to_path_buf())) {
        if let Some(Err(e)) = was.map(|was| humanity_core::atomic_write::write_atomic(&config, &was)) {
            eprintln!("[Way back] the choice to ask before an update stays: {e}");
        }
        return Err(why);
    }
    if let Some(Err(e)) = record.updates.as_deref().map(|updates| mark_put_back(updates, &record.version)) {
        eprintln!("[Way back] the data files of {} stay ({e})", record.version);
    }
    Ok(())
}

/// Whether the version before is from 2026-12 or older: it wrote no name down, and does not know which version was left.
fn kept_nothing_down(record: &Record) -> bool {
    record.before.is_empty()
}

/// Such a version would install the one that was left by itself again, so it is set to ask first (Settings > Updates),
/// as the question said it would be. Answers what `config` held, when it was changed.
fn ask_first(config: &Path) -> Result<Option<Vec<u8>>, String> {
    let said = |e: &dyn std::fmt::Display| format!("{}: {e}", config.display());
    let Ok(was) = std::fs::read(config) else { return Ok(None) };
    let mut settings: serde_json::Value = serde_json::from_slice(&was).map_err(|e| said(&e))?;
    if let Some(settings) = settings.as_object_mut() {
        settings.insert("update_install".into(), "AskFirst".into());
    }
    let bytes = serde_json::to_vec_pretty(&settings).map_err(|e| said(&e))?;
    humanity_core::atomic_write::write_atomic(config, &bytes).map(|()| Some(was))
}

/// The version before `record`'s takes its place, and the record says so.
fn put_back(place: &Place, mut record: Record, copy: Option<PathBuf>) -> Result<(), String> {
    let kept = kept(place, &record, true).ok_or("the version before is not there to go back to")?;
    record.copy = copy;
    (record.starts, record.unfinished) = (Vec::new(), 0);
    let _turn = place.turn();
    match kept {
        Kept::Part => {}
        Kept::Packed(packed) => {
            let folder = place.parts().ok_or("one file has no parts")?;
            record.part_before = Some(pack::take_out(&place.exe, &packed, folder)?);
            record.before = packed.version;
        }
        Kept::Whole => {
            whole::roll_back(&place.exe)?;
            // The version before is one file: it reads its record beside itself, and knows no other.
            if place.parts().is_some() {
                place.gone_whole();
            }
            record.part = None;
            if let Err(e) = Place::whole(&place.exe).write(&record) {
                eprintln!("[Way back] Settings will not name the copy's folder: {e}");
            }
            return Ok(());
        }
    }
    record.back = true;
    place.write(&record)
}

/// Why going back is offered.
pub enum Because {
    /// It stopped unexpectedly, more than once.
    Stopped,
    /// Its big part cannot be used.
    Broken(String),
}

/// A big part's fault in words.
pub fn fault_words(fault: Fault) -> String {
    match fault {
        Fault::Missing => t("way_back.missing").to_string(),
        Fault::Damaged => t("way_back.damaged").to_string(),
    }
}

/// The question's words.
fn question(record: &Record, because: &Because) -> String {
    let version: (&str, &dyn std::fmt::Display) = ("version", &record.version);
    let what = match because {
        Because::Stopped => tf("way_back.stopped", &[version]),
        Because::Broken(why) => tf("way_back.broken", &[version, ("why", why)]),
    };
    let (back, again) = if kept_nothing_down(record) {
        (t("way_back.back_unknown").to_string(), t("way_back.again_asks").to_string())
    } else {
        (tf("way_back.back", &[("before", &record.before)]), tf("way_back.again_not", &[version]))
    };
    tf("way_back.question", &[("what", &what), ("back", &back), version, ("again", &again)])
}

/// What its two buttons say: which version each of them leaves in place. One that cannot start is not kept, only left.
fn buttons(record: &Record, because: &Because) -> (String, String) {
    let yes = if kept_nothing_down(record) { t("way_back.yes_unknown").to_string() } else { tf("way_back.yes", &[("before", &record.before)]) };
    let no = match because {
        Because::Stopped => tf("way_back.no", &[("version", &record.version)]),
        Because::Broken(_) => t("way_back.not_now").to_string(),
    };
    (yes, no)
}

/// What came of offering to go back.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Answer {
    /// The version before is starting.
    WentBack,
    /// The person said No, or it could not be done, which they were told.
    Stays,
    /// There is no version to go back to, or no window to ask in.
    NotAsked,
}

/// Ask, and go back on a yes. `stop_others` ends every other program of HumanityOS first, so nothing writes while the
/// copy is made and the version before starts its own.
pub fn offer(place: &Place, record: &Record, because: Because, stop_others: impl FnOnce() -> Result<(), String>) -> Answer {
    speak_their_language();
    if kept(place, record, true).is_none() {
        return Answer::NotAsked;
    }
    let person = Person::here();
    let copy = person.copy_folder(&record.version);
    let (yes, no) = buttons(record, &because);
    match ask(t("way_back.title"), &question(record, &because), Some((&yes, &no))) {
        Some(true) => {}
        Some(false) => return Answer::Stays,
        None => {
            eprintln!("[Way back] this system has no plain window to ask in");
            return Answer::NotAsked;
        }
    }
    match stop_others().and_then(|()| go_back(place, record, &person, &copy)).and_then(|()| start_in_front(&place.exe)) {
        Ok(()) => Answer::WentBack,
        Err(why) => {
            let _ = ask(t("way_back.title"), &tf("way_back.failed", &[("why", &why), ("version", &record.version)]), None);
            Answer::Stays
        }
    }
}

/// `HumanityOS --way-back` for the version `running`. The exit code: 0 when it went back (the version before is
/// starting), 1 when not.
pub fn run(place: &Place, running: &str, stop_others: impl FnOnce() -> Result<(), String>) -> i32 {
    let Some(record) = troubled(place, running) else {
        eprintln!("[Way back] there is no version to go back to, or this one has ended well");
        return 1;
    };
    i32::from(offer(place, &record, Because::Stopped, stop_others) != Answer::WentBack)
}

/// The words in the person's language: the one in their settings, else English.
pub fn speak_their_language() {
    let settings = std::fs::read(storage::settings_dir().join("config.json")).ok();
    let settings = settings.and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok());
    if let Some(language) = settings.as_ref().and_then(|s| s.get("language")?.as_str()) {
        words::set_language(language);
    }
}

/// Start `exe` in front, for the person who just pressed Yes, as a restart from a game in front comes back in front. A
/// boot that was asked to stay quiet passes that on instead.
fn start_in_front(exe: &Path) -> Result<(), String> {
    let mut command = std::process::Command::new(exe);
    if std::env::var_os("HUMANITY_NO_FOCUS").is_none() {
        command.env("HUMANITY_TAKE_FOCUS", "1");
    }
    command.spawn().map(|_| ()).map_err(|e| e.to_string())
}

/// Whether process `pid` still runs the program `exe`. Where HumanityOS is one file one game runs at a time, and a start
/// still written down is one that stopped.
fn alive(pid: u32, exe: &Path) -> bool {
    #[cfg(windows)]
    return crate::first::processes::program_of(pid).is_some_and(|p| crate::first::processes::same(&p, exe));
    #[cfg(not(windows))]
    {
        let _ = (pid, exe);
        false
    }
}

#[cfg(test)]
#[path = "way_back_tests.rs"]
mod tests;
