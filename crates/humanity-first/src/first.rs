//! WHAT HUMANITYOS.EXE DOES AT A START, on Windows (lib.rs says why): it settles which big part runs ([`ready`]), counts
//! the start (way_back.rs), loads the part into this process and hands over. The part is a library with one function,
//! `hos_program` (crates/humanity-big-part, the engine's src/program.rs behind it), which reads the command line itself, so every mode of HumanityOS
//! (the game, the base service, the server, the tools) starts this way and is one process, as before.
//!
//! WHEN IT CANNOT: a part that is missing or damaged is taken out of the exe again when the exe still holds that same
//! version, without a word. Else the person is asked whether to go back to the version before, and with none to go back to
//! they are told where to download HumanityOS again. A start nobody is looking at (the base service at sign-in, a
//! script's) says it on its error output and ends with 1.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use crate::ask::{ask, showing};
use crate::pack;
use crate::place::{older, parts_folder, Part, Place, Record};
use crate::way_back::{self, Answer, Because};
use crate::words::{t, tf};
use crate::{AFTER_ENV, RUNS_HERE};

/// Where HumanityOS is downloaded.
const DOWNLOAD_PAGE: &str = "https://united-humanity.us/download";

/// Why no big part can be started.
enum Trouble {
    /// There is none, and none is packed in the exe: the file is not whole.
    NotWhole,
    /// It could not be taken out: a full disk, a folder that cannot be written in.
    NotTakenOut(String),
    /// The version that should run has a fault.
    Broken(Record, String),
}

pub fn main() -> i32 {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Ok(exe) = std::env::current_exe() else { return 1 };
    let place = Place::in_two(&exe, &parts_folder());
    if let Some(pid) = std::env::var(AFTER_ENV).ok().and_then(|pid| pid.parse().ok()) {
        std::env::remove_var(AFTER_ENV);
        processes::wait_for(pid, 60_000);
    }
    let given = |flag: &str| args.iter().position(|a| a == flag);
    if let Some(i) = given(RUNS_HERE) {
        return trial(&place, args.get(i + 1).map(String::as_str));
    }
    way_back::speak_their_language(); // before the first word of what went wrong is put together
    // A start of the game: a plain one, which opens it, or the game itself as the base service starts it.
    let opens = args.is_empty() || given("--play").is_some();
    let asking = given(way_back::FLAG).is_some();
    let seen = asking || (opens && way_back::asked_by_a_person());
    // Every byte is looked at once a start did not end well, and when the part does not load. (Under a second for the
    // whole part, so a start that opens the game does it, and the short programs and the base service do not.)
    let mut every_byte = opens && place.read().is_some_and(|record| way_back::stopped_before(&place, &record));
    loop {
        let (record, path) = match ready(&place, every_byte, seen) {
            Ok(ready) => ready,
            Err(trouble) => return stopped(&place, trouble, seen),
        };
        let version = record.runs().0;
        if asking {
            return way_back::run(&place, version, given(way_back::AT_START).is_some(), || stop_others(&place));
        }
        if opens && way_back::starting(&place, version) && seen {
            if way_back::offer(&place, &record, Because::Stopped { at_start: true }, || stop_others(&place)) == Answer::WentBack {
                return 0;
            }
        }
        match load(&path) {
            Ok(program) => return program(),
            Err(why) if every_byte => return stopped(&place, Trouble::Broken(record, tf("way_back.not_loaded", &[("error", &why)])), seen),
            Err(_) => every_byte = true,
        }
    }
}

/// Which version runs, and its part's file, there and right. What the exe holds is taken out when it was not before: the
/// first start, an update by a version from before there were two parts, and any download the person put in its place;
/// and again when it is the very part that is missing or damaged. That takes seconds, so a person who is looking
/// (`seen`) is shown a line meanwhile.
fn ready(place: &Place, every_byte: bool, seen: bool) -> Result<(Record, PathBuf), Trouble> {
    let _turn = place.turn();
    let folder = place.parts().unwrap_or(Path::new("."));
    let take_out = |p: &pack::Pack| {
        if !seen {
            return pack::take_out(&place.exe, p, folder);
        }
        showing(t("way_back.getting_ready"), || pack::take_out(&place.exe, p, folder))
    };
    let packed = pack::of(&place.exe).ok().flatten();
    let mut record = match place.read() {
        // One that names no version: the program was one file again since (place.rs `gone_whole`).
        Some(record) => Some(record).filter(|r| !r.version.is_empty()),
        None => place.found().map(|found| {
            // What the exe holds counts as taken out already, unless it is newer than what was found.
            let taken = packed.iter().filter(|p| !older(&found.version, &p.version)).map(|p| p.sha256.clone()).collect();
            // A version that is one file tries an update before it puts it in place ([`trial`]), which takes it out.
            let told = told(place, &found.version).unwrap_or_default();
            Record { taken, before: told.before, updates: told.updates, ..found }
        }),
    };
    let exe = place.exe.to_string_lossy().to_string();
    if let Some(p) = packed.as_ref().filter(|p| record.as_ref().is_none_or(|r| !r.taken.contains(&p.sha256) || fetched_again(place, r, &exe, p))) {
        let part = take_out(p).map_err(Trouble::NotTakenOut)?;
        let new = Record { exe: exe.clone(), ..by_hand(place, record, &p.version, part) };
        place.write(&new).map_err(Trouble::NotTakenOut)?;
        record = Some(new);
    }
    let Some(mut record) = record else { return Err(Trouble::NotWhole) };
    let Some(part) = record.runs().1.cloned() else { return Err(Trouble::NotWhole) };
    let path = match place.check(&part, every_byte) {
        Ok(path) => path,
        Err(fault) => match packed.filter(|p| p.sha256 == part.sha256) {
            Some(p) => {
                take_out(&p).map_err(Trouble::NotTakenOut)?;
                folder.join(&part.file)
            }
            None => return Err(Trouble::Broken(record, way_back::fault_words(fault))),
        },
    };
    if record.exe != exe {
        record.exe = exe;
        let _ = place.write(&record); // only what the next start compares with
    }
    place.clean_up(&record);
    Ok((record, path))
}

/// The person downloaded the version they had once more, as the guide says to when an update does not open: another
/// exe than the last start's, with an older version in it than the one that runs, which has only ever stopped. (An exe
/// that was moved looks the same, and holds the version it was downloaded with; while the version that runs works, it
/// goes on running.)
fn fetched_again(place: &Place, record: &Record, exe: &str, p: &pack::Pack) -> bool {
    !record.exe.is_empty() && record.exe != exe && !record.back && !record.ended_well && older(&p.version, record.runs().0) && way_back::stopped_before(place, record)
}

/// What a version that is one file wrote down when it put this exe, the download of `version`, in its own place.
fn told(place: &Place, version: &str) -> Option<Record> {
    Place::whole(&place.exe).read().filter(|r| r.version == version)
}

/// The record once `version`, whose part was just taken out of the exe, is the one that runs. `old` is the one until now.
fn by_hand(place: &Place, old: Option<Record>, version: &str, part: Part) -> Record {
    let mut taken = old.as_ref().map(|r| r.taken.clone()).unwrap_or_default();
    if !taken.contains(&part.sha256) {
        taken.push(part.sha256.clone());
    }
    let new = Record { version: version.to_string(), part: Some(part), taken, ..Record::default() };
    // A version that is one file put this exe in its place, and wrote down which it was: whatever ran in two parts
    // before that one is not the version before.
    let told = told(place, version);
    let Some(old) = old.filter(|_| told.is_none()) else {
        let told = told.unwrap_or_default();
        return Record { before: told.before, updates: told.updates, ..new };
    };
    let (runs, runs_part) = (old.runs().0.to_string(), old.runs().1.cloned());
    if runs == version {
        // The same version, built again: what is written of it stays.
        let Record { part, taken, .. } = new;
        return if old.back { Record { part_before: part, taken, ..old } } else { Record { part, taken, starts: Vec::new(), unfinished: 0, ended_well: false, ..old } };
    }
    if older(version, &runs) {
        // An older download, started by hand, is going back: the newer one is not installed by itself again.
        if let Some(Err(e)) = old.updates.as_deref().filter(|_| !old.back).map(|updates| way_back::mark_put_back(updates, &runs)) {
            eprintln!("HumanityOS: the data files of {runs} stay ({e})");
        }
        return Record { version: runs, part: runs_part, before: new.version, part_before: new.part, back: true, taken: new.taken, ..Record::default() };
    }
    Record { before: runs, part_before: runs_part, ..new }
}

/// No big part to start. With a person looking: go back to the version before if there is one, else say what to do.
fn stopped(place: &Place, trouble: Trouble, seen: bool) -> i32 {
    let why = match &trouble {
        Trouble::NotWhole => t("way_back.not_whole").to_string(),
        Trouble::NotTakenOut(why) => tf("way_back.not_taken_out", &[("why", why)]),
        Trouble::Broken(record, why) => tf("way_back.broken", &[("version", &record.runs().0), ("why", &why)]),
    };
    if !seen {
        eprintln!("HumanityOS: {why}");
        return 1;
    }
    if let Trouble::Broken(record, why) = &trouble {
        match way_back::offer(place, record, Because::Broken(why.clone()), || stop_others(place)) {
            Answer::WentBack => return 0,
            Answer::Stays => return 1,
            Answer::NotAsked => {}
        }
    }
    let title = t("way_back.cannot_start");
    if matches!(trouble, Trouble::NotTakenOut(_)) {
        let _ = ask(title, &why, None);
    } else if ask(title, &tf("way_back.download_again", &[("what", &why), ("page", &DOWNLOAD_PAGE)]), Some(("", ""))) == Some(true) {
        let _ = Command::new("explorer").arg(DOWNLOAD_PAGE).spawn();
    }
    1
}

/// Start the part named `file`, or the one packed in this very file, to say its version's name and end. Nothing is
/// written down: what was taken out is used again when this version is put in place.
fn trial(place: &Place, file: Option<&str>) -> i32 {
    let path = match file {
        Some(file) => place.part_path(file).ok_or_else(|| format!("no part's name: {file}")),
        None => {
            let _turn = place.turn();
            match (pack::of(&place.exe), place.parts()) {
                (Ok(Some(p)), Some(folder)) => pack::take_out(&place.exe, &p, folder).map(|part| folder.join(part.file)),
                _ => Err("this file is not whole".to_string()),
            }
        }
    };
    match path.and_then(|path| load(&path)) {
        Ok(program) => program(),
        Err(why) => {
            eprintln!("HumanityOS: {why}");
            1
        }
    }
}

/// End every other program of HumanityOS that runs from this exe: the base service is asked first, with its windows; what
/// still runs a while later is ended.
fn stop_others(place: &Place) -> Result<(), String> {
    let me = std::process::id();
    let others = || processes::of_program(&place.exe).into_iter().filter(|pid| *pid != me).collect::<Vec<_>>();
    if others().is_empty() {
        return Ok(());
    }
    if let Ok(mut asked) = Command::new(&place.exe).arg("--base-stop").spawn() {
        let until = Instant::now() + Duration::from_secs(20);
        while Instant::now() < until && matches!(asked.try_wait(), Ok(None)) {
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    let until = Instant::now() + Duration::from_secs(5);
    while !others().is_empty() && Instant::now() < until {
        std::thread::sleep(Duration::from_millis(50));
    }
    others().into_iter().for_each(processes::end);
    if others().is_empty() { Ok(()) } else { Err(t("way_back.still_running").to_string()) }
}

/// Load the big part at `path` into this process, and give its one function.
fn load(path: &Path) -> Result<impl FnOnce() -> i32, String> {
    use std::ffi::{c_char, c_void};
    use std::os::windows::ffi::OsStrExt;
    #[link(name = "kernel32")]
    extern "system" {
        fn LoadLibraryW(path: *const u16) -> *mut c_void;
        fn GetProcAddress(library: *mut c_void, name: *const c_char) -> *mut c_void;
        fn SetErrorMode(mode: u32) -> u32;
    }
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    // SAFETY: a zero-ended path that outlives the call; the error mode is this process's own and is put back (without
    // SEM_FAILCRITICALERRORS Windows opens an error window of its own for a damaged library); the library is never
    // unloaded, so the function stays, and the engine declares it exactly so.
    unsafe {
        let before = SetErrorMode(0x0001);
        let library = LoadLibraryW(wide.as_ptr());
        let error = std::io::Error::last_os_error();
        SetErrorMode(before);
        if library.is_null() {
            return Err(error.to_string());
        }
        let program = GetProcAddress(library, c"hos_program".as_ptr());
        if program.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let program: extern "C" fn() -> i32 = std::mem::transmute(program);
        Ok(move || program())
    }
}

/// The programs running on this computer, as far as this one needs to know them.
pub mod processes {
    use super::{Path, PathBuf};
    use std::ffi::c_void;
    use std::os::windows::ffi::OsStringExt;

    #[link(name = "kernel32")]
    extern "system" {
        fn OpenProcess(access: u32, inherit: i32, pid: u32) -> *mut c_void;
        fn CloseHandle(handle: *mut c_void) -> i32;
        fn GetExitCodeProcess(process: *mut c_void, code: *mut u32) -> i32;
        fn QueryFullProcessImageNameW(process: *mut c_void, flags: u32, name: *mut u16, len: *mut u32) -> i32;
        fn TerminateProcess(process: *mut c_void, code: u32) -> i32;
        fn WaitForSingleObject(handle: *mut c_void, ms: u32) -> u32;
        fn K32EnumProcesses(pids: *mut u32, bytes: u32, needed: *mut u32) -> i32;
    }

    /// The program process `pid` runs; `None` once it ended.
    pub fn program_of(pid: u32) -> Option<PathBuf> {
        const QUERY_LIMITED: u32 = 0x1000;
        const STILL_ACTIVE: u32 = 259;
        // SAFETY: the handle is checked and closed; both buffers outlive the calls and their sizes are given.
        unsafe {
            let process = OpenProcess(QUERY_LIMITED, 0, pid);
            if process.is_null() {
                return None;
            }
            let (mut code, mut name, mut len) = (0u32, vec![0u16; 32768], 32768u32);
            let runs = GetExitCodeProcess(process, &mut code) != 0 && code == STILL_ACTIVE;
            let named = QueryFullProcessImageNameW(process, 0, name.as_mut_ptr(), &mut len) != 0;
            CloseHandle(process);
            (runs && named).then(|| PathBuf::from(std::ffi::OsString::from_wide(&name[..len as usize])))
        }
    }

    /// Whether two paths are one program.
    pub fn same(a: &Path, b: &Path) -> bool {
        let real = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf()).to_string_lossy().to_lowercase();
        real(a) == real(b)
    }

    /// Every process that runs `exe`.
    pub fn of_program(exe: &Path) -> Vec<u32> {
        let (mut pids, mut bytes) = (vec![0u32; 65536], 0u32);
        // SAFETY: the buffer outlives the call and its size in bytes is given.
        if unsafe { K32EnumProcesses(pids.as_mut_ptr(), (pids.len() * 4) as u32, &mut bytes) } == 0 {
            return Vec::new();
        }
        pids.truncate(bytes as usize / 4);
        pids.retain(|pid| program_of(*pid).is_some_and(|p| same(&p, exe)));
        pids
    }

    /// End process `pid` and wait until it is gone.
    pub fn end(pid: u32) {
        const TERMINATE: u32 = 0x0001;
        // SAFETY: the handle is checked and closed.
        unsafe {
            let process = OpenProcess(TERMINATE, 0, pid);
            if !process.is_null() {
                TerminateProcess(process, 1);
                CloseHandle(process);
            }
        }
        wait_for(pid, 5000);
    }

    /// Wait until process `pid` is gone, `ms` at most.
    pub fn wait_for(pid: u32, ms: u32) {
        const SYNCHRONIZE: u32 = 0x0010_0000;
        // SAFETY: the handle is checked and closed.
        unsafe {
            let process = OpenProcess(SYNCHRONIZE, 0, pid);
            if !process.is_null() {
                WaitForSingleObject(process, ms);
                CloseHandle(process);
            }
        }
    }
}

#[cfg(test)]
#[path = "first_tests.rs"]
mod tests;
