//! Which catalog programs are installed: each entry's `detect` and `steam_appid` (data, in
//! data/external/catalog.json) matched against what Windows and Steam record (records.rs, and the
//! games' Steam reader). Runs on the Apps page's worker thread; the only disk work here is
//! asking whether a file is there, and reading an installed program's icon from its own file
//! (games/art.rs, the program opened as data, never run).
//!
//! An entry is installed when, in this order:
//! 1. a program in Windows' installed-programs list has a name its `display_name` pattern matches
//!    (of several, the one whose program is found on the disk, then the newest version);
//! 2. else Windows' App Paths knows one of its programs by file name;
//! 3. else Steam has its `steam_appid` fully installed;
//! 4. else (2026-10-20) this person has a Microsoft Store package of one of its `store_family`
//!    (store.rs), started by its app id, never by a program file;
//! 5. else (2026-12-24) its `file` is there: the whole path its maker's own installer puts it at,
//!    for a program that leaves no record with Windows (Claude Code);
//! 6. else (2026-12-24) Windows' own list of apps holds one of its name (start_menu.rs).
//!
//! Its program (what Launch starts) is looked for in its install folder (each `exe` path), then
//! as its DisplayIcon (when that names one of its programs; with no `exe` in the data, any program
//! DisplayIcon names that is not an uninstaller), then in App Paths, then (2026-10-19) as the
//! program its Start-menu shortcut names (shortcuts.rs: DaVinci Resolve's record names none), or
//! that shortcut itself when it names no program, then (2026-12-24) the app of its name in Windows'
//! own list, started by its id (Discord's shortcut names its updater, not itself). A program that
//! cannot be found is still installed, just not startable from here.

use std::path::{Path, PathBuf};

use humanity_core::i18n::t;

use super::catalog::{Detect, CatalogEntry};
use super::records::{clean_path, Records, Uninstall};
use crate::games::art::Icon;
use crate::games::{Game, Launch, State};

/// Where an installed program was found.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Via {
    /// Windows' installed-programs list.
    Windows,
    /// Windows' App Paths.
    AppPaths,
    /// Steam's install records.
    Steam,
    /// Windows' list of this person's Microsoft Store apps (2026-10-20, store.rs).
    Store,
    /// Its own file, where its maker's installer puts it (2026-12-24).
    File,
    /// Windows' own list of apps, the Start menu's (2026-12-24, start_menu.rs).
    StartMenu,
}

impl Via {
    /// Said in its details.
    pub fn words(self) -> &'static str {
        match self {
            Via::Windows => t("apps_shelf.via_windows"),
            Via::AppPaths => t("apps_shelf.via_app_paths"),
            Via::Steam => "Steam", // i18n-exempt: a brand's own name
            Via::Store => t("apps_shelf.via_store"),
            Via::File => t("apps_shelf.via_file"),
            Via::StartMenu => t("apps_shelf.via_start_menu"),
        }
    }
}

/// A catalog program found on this computer.
#[derive(Debug, Clone, PartialEq)]
pub struct Installed {
    pub via: Via,
    /// The name Windows keeps for it, when found in its list.
    pub name_in_windows: Option<String>,
    /// Its version, as its installer wrote it.
    pub version: Option<String>,
    /// The folder it is installed in, when known.
    pub folder: Option<PathBuf>,
    /// Its program file, when found on the disk.
    pub program: Option<PathBuf>,
    /// The Start-menu shortcut its program was found through, when that is how (2026-10-19).
    pub shortcut: Option<PathBuf>,
    /// What Launch does: its program, Steam's own link for a copy Steam installed, or its
    /// Start-menu shortcut when the shortcut names no program file.
    pub launch: Option<Launch>,
    /// Its program's icon, read from the program's own file.
    pub icon: Option<Icon>,
}

impl Installed {
    /// What Show in folder shows: its program in its folder, else its folder, else its shortcut.
    /// Nothing for a Store copy: Windows keeps the Store's apps in a folder people are not let into.
    pub fn show(&self) -> Option<PathBuf> {
        if self.via == Via::Store {
            return None;
        }
        self.program.clone().or_else(|| self.folder.clone()).or_else(|| self.shortcut.clone())
    }
}

/// A file is there (counted as a disk read, for the page's no-reading-per-frame test).
fn is_file(p: &Path) -> bool {
    crate::games::note_disk_read();
    p.is_file()
}

/// The last part of a path written with either slash ("bin/krita.exe" is "krita.exe").
fn file_name(rel: &str) -> &str {
    rel.rsplit(['/', '\\']).next().unwrap_or(rel)
}

/// `rel` ("bin/krita.exe") under `folder`, with the separators Windows uses.
fn under(folder: &Path, rel: &str) -> PathBuf {
    let mut p = folder.to_path_buf();
    for part in rel.split(['/', '\\']).filter(|s| !s.is_empty() && *s != "." && *s != "..") {
        p.push(part);
    }
    p
}

/// Whether a program's file name looks like an uninstaller or a setup program (not the program).
fn looks_like_installer(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    ["unins", "uninst", "uninstall", "setup", "install", "update", "msiexec"].iter().any(|p| n.starts_with(p))
}

/// A version written as numbers and dots, as numbers to compare ("3.2.4.0" > "2.10.38").
fn version_key(v: Option<&str>) -> Vec<u64> {
    v.unwrap_or("").split(|c: char| !c.is_ascii_digit()).filter(|s| !s.is_empty()).map(|s| s.parse().unwrap_or(0)).collect()
}

/// The program of an installed-programs record, found on the disk: an `exe` under its install
/// folder, its DisplayIcon, or App Paths. `None` when none of them is there.
fn program_of(record: &Uninstall, exes: &[String], records: &Records) -> Option<PathBuf> {
    if let Some(folder) = &record.location {
        for rel in exes {
            let p = under(folder, rel);
            if is_file(&p) {
                return Some(p);
            }
        }
    }
    if let Some(icon) = record.icon.as_deref().and_then(clean_path) {
        let name = icon.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let is_exe = name.to_ascii_lowercase().ends_with(".exe");
        let named = if exes.is_empty() { is_exe && !looks_like_installer(&name) } else { exes.iter().any(|e| file_name(e).eq_ignore_ascii_case(&name)) };
        if named && is_file(&icon) {
            return Some(icon);
        }
    }
    app_path(exes, records)
}

/// One of `exes` in App Paths, found on the disk.
fn app_path(exes: &[String], records: &Records) -> Option<PathBuf> {
    for rel in exes {
        let name = file_name(rel);
        if let Some(a) = records.app_paths.iter().find(|a| a.exe_name.eq_ignore_ascii_case(name)) {
            if is_file(&a.path) {
                return Some(a.path.clone());
            }
        }
    }
    None
}

/// The install folder a program found on its own (by DisplayIcon or App Paths) is in: its path
/// with the entry's `exe` path taken off the end ("C:\Apps\obs-studio\bin\64bit\obs64.exe" with
/// "bin/64bit/obs64.exe" is "C:\Apps\obs-studio"), else the folder it is in.
fn folder_of(program: &Path, exes: &[String]) -> Option<PathBuf> {
    let parts = |p: &Path| p.components().map(|c| c.as_os_str().to_string_lossy().to_lowercase()).collect::<Vec<_>>();
    let have = parts(program);
    for rel in exes {
        let want: Vec<String> = rel.split(['/', '\\']).filter(|s| !s.is_empty()).map(str::to_lowercase).collect();
        if !want.is_empty() && want.len() < have.len() && have[have.len() - want.len()..] == want[..] {
            return program.ancestors().nth(want.len()).map(Path::to_path_buf);
        }
    }
    program.parent().map(Path::to_path_buf)
}

/// Start `program` in its own folder.
fn launch_of(program: &Path) -> Launch {
    Launch::Program { exe: program.to_path_buf(), args: String::new(), dir: program.parent().map(Path::to_path_buf).unwrap_or_default() }
}

/// A program found through its Start-menu shortcut: the shortcut, its program, and what Launch does.
#[derive(Clone)]
struct FromMenu {
    shortcut: PathBuf,
    program: Option<PathBuf>,
    launch: Launch,
}

/// A pattern, compiled (letter case ignored); `None` for one that does not compile or is empty.
fn pattern(p: Option<&str>) -> Option<regex::Regex> {
    let p = p.filter(|p| !p.trim().is_empty())?;
    regex::RegexBuilder::new(p).case_insensitive(true).size_limit(1 << 20).build().ok()
}

/// The entry's program as its Start-menu shortcut names it (shortcuts.rs), read only when its
/// record names no program file: of the shortcuts whose name matches its `shortcut` pattern (else
/// its `display_name` one), the first whose program is there (one of its `exe` files when the data
/// names any, never an uninstaller), started with the shortcut's own arguments and folder; else
/// the first that names no program file at all, which is started itself.
fn from_start_menu(detect: &Detect, records: &Records) -> Option<FromMenu> {
    let re = pattern(detect.shortcut.as_deref().or(detect.display_name.as_deref()))?;
    // Read lazily: `choose` stops at the first that will do.
    let read = records.shortcuts.iter().filter(|s| re.is_match(&s.name)).filter_map(|s| Some((s.path.clone(), super::shortcuts::target(&s.path)?)));
    choose(detect, read)
}

/// Of the shortcuts read (each with what it starts), the one [`from_start_menu`] takes.
fn choose(detect: &Detect, read: impl Iterator<Item = (PathBuf, super::shortcuts::Target)>) -> Option<FromMenu> {
    let mut bare: Option<FromMenu> = None;
    for (lnk, target) in read {
        match target.program {
            Some(program) => {
                let name = program.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
                let named = if detect.exe.is_empty() { name.to_ascii_lowercase().ends_with(".exe") && !looks_like_installer(&name) } else { detect.exe.iter().any(|e| file_name(e).eq_ignore_ascii_case(&name)) };
                if named && is_file(&program) {
                    let dir = target.dir.filter(|d| d.is_dir()).or_else(|| program.parent().map(Path::to_path_buf)).unwrap_or_default();
                    let launch = Launch::Program { exe: program.clone(), args: target.args, dir };
                    return Some(FromMenu { shortcut: lnk, program: Some(program), launch });
                }
            }
            None if bare.is_none() => bare = Some(FromMenu { launch: Launch::Shortcut(lnk.clone()), shortcut: lnk, program: None }),
            None => {}
        }
    }
    bare
}

/// Whether `entry` is installed, by `records` and Steam's installed games (`steam`), and how.
/// The icon is not read here (see [`find_with_icon`]).
pub fn find(entry: &CatalogEntry, records: &Records, steam: &[Game]) -> Option<Installed> {
    let mut found = on_record(entry, records, steam);
    let start_in = entry.detect.as_ref().and_then(|d| clean_path(d.start_in.as_deref()?)).filter(|d| d.is_absolute() && d.is_dir());
    if let (Some(Launch::Program { dir, .. }), Some(folder)) = (found.as_mut().and_then(|f| f.launch.as_mut()), start_in) {
        *dir = folder;
    }
    if found.as_ref().is_some_and(|f| f.launch.is_some()) {
        return found;
    }
    // Nothing to start it by, or not found at all: the app of its name in Windows' own list.
    let Some(app) = super::start_menu::of_entry(entry, &records.start_apps) else { return found };
    let listed = Installed { via: Via::StartMenu, name_in_windows: Some(app.name.clone()), version: None, folder: None, program: None, shortcut: None, launch: None, icon: None };
    Some(Installed { launch: Some(Launch::StartApp(app.id.clone())), ..found.unwrap_or(listed) })
}

/// [`find`] by the first five ways.
fn on_record(entry: &CatalogEntry, records: &Records, steam: &[Game]) -> Option<Installed> {
    let detect = entry.detect.clone().unwrap_or_default();
    // 1. Windows' installed-programs list.
    // A pattern that does not compile matches nothing (the catalog test checks every one).
    if let Some(re) = pattern(detect.display_name.as_deref()) {
        let mut best: Option<(bool, Vec<u64>, Installed)> = None;
        // The Start menu is read once, and only when a record names no program file.
        let mut menu: Option<Option<FromMenu>> = None;
        for record in records.uninstall.iter().filter(|u| re.is_match(&u.display_name)) {
            let mut program = program_of(record, &detect.exe, records);
            let mut launch = program.as_deref().map(launch_of);
            let mut shortcut = None;
            if program.is_none() {
                if let Some(m) = menu.get_or_insert_with(|| from_start_menu(&detect, records)).clone() {
                    program = m.program;
                    launch = Some(m.launch);
                    shortcut = Some(m.shortcut);
                }
            }
            let folder = record.location.clone().or_else(|| program.as_deref().and_then(|p| folder_of(p, &detect.exe)));
            let found = Installed {
                via: Via::Windows,
                name_in_windows: Some(record.display_name.clone()),
                version: record.version.clone(),
                launch,
                folder,
                program,
                shortcut,
                icon: None,
            };
            // Startable first (its program found, or its shortcut), then the newest.
            let rank = (found.launch.is_some(), version_key(record.version.as_deref()));
            if best.as_ref().is_none_or(|(p, v, _)| rank > (*p, v.clone())) {
                best = Some((rank.0, rank.1, found));
            }
        }
        if let Some((_, _, found)) = best {
            return Some(found);
        }
    }
    // 2. App Paths.
    if let Some(program) = app_path(&detect.exe, records) {
        return Some(Installed {
            via: Via::AppPaths,
            name_in_windows: None,
            version: None,
            folder: folder_of(&program, &detect.exe),
            launch: Some(launch_of(&program)),
            program: Some(program),
            shortcut: None,
            icon: None,
        });
    }
    // 3. Steam.
    if let Some(appid) = entry.steam_appid.map(|id| id.to_string()) {
        if let Some(game) = steam.iter().find(|g| g.id == appid && g.state == State::Ready) {
            let program = detect.exe.iter().map(|rel| under(&game.folder, rel)).find(|p| is_file(p));
            return Some(Installed {
                via: Via::Steam,
                name_in_windows: None,
                version: None,
                folder: Some(game.folder.clone()),
                program,
                shortcut: None,
                launch: game.play.clone(),
                icon: None,
            });
        }
    }
    // 4. The Microsoft Store (2026-10-20): a package of one of its families, the catalog's order
    //    first (its maker's main listing before an older version's), started by its app id.
    // 5. Its own file, for a program that leaves no record.
    store_copy(entry, records).or_else(|| own_file(&detect))
}

/// The program at its `file`, when it is there.
fn own_file(detect: &Detect) -> Option<Installed> {
    let program = clean_path(detect.file.as_deref()?).filter(|p| p.is_absolute() && is_file(p))?;
    Some(Installed {
        via: Via::File,
        name_in_windows: None,
        version: None,
        folder: program.parent().map(Path::to_path_buf),
        launch: Some(launch_of(&program)),
        program: Some(program),
        shortcut: None,
        icon: None,
    })
}

/// A copy of `entry` installed from the Microsoft Store: the first of its `store_family` this
/// person has, started through its first app (its main one) by its app id.
fn store_copy(entry: &CatalogEntry, records: &Records) -> Option<Installed> {
    let package = entry.store_family.iter().find_map(|f| records.store.iter().find(|p| p.family.eq_ignore_ascii_case(f)))?;
    Some(Installed {
        via: Via::Store,
        name_in_windows: package.name.clone(),
        version: package.version.clone(),
        folder: package.folder.clone(),
        program: None,
        shortcut: None,
        launch: package.apps.first().filter(|id| super::store::app_id_ok(id)).map(|id| Launch::StoreApp(id.clone())),
        icon: None,
    })
}

/// [`find`], and the icon of the program found, read from its own file.
pub fn find_with_icon(entry: &CatalogEntry, records: &Records, steam: &[Game]) -> Option<Installed> {
    let mut found = find(entry, records, steam)?;
    found.icon = found.program.as_deref().and_then(crate::games::art::program_icon);
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::super::catalog::Detect;
    use super::super::records::{AppPath, Hive};
    use super::*;

    fn entry(name: &str, display_name: Option<&str>, exe: &[&str], steam: Option<u32>) -> CatalogEntry {
        CatalogEntry {
            name: name.into(),
            kind: "software".into(),
            detect: Some(Detect { display_name: display_name.map(str::to_string), exe: exe.iter().map(|s| s.to_string()).collect(), shortcut: None, ..Detect::default() }),
            steam_appid: steam,
            ..CatalogEntry::default()
        }
    }

    fn record(name: &str, version: Option<&str>, location: Option<&Path>, icon: Option<&str>) -> Uninstall {
        Uninstall { key: name.into(), display_name: name.into(), version: version.map(str::to_string), location: location.map(Path::to_path_buf), icon: icon.map(str::to_string), hive: Hive::Machine }
    }

    /// A program file in a scratch folder.
    fn program(dir: &Path, rel: &str) -> PathBuf {
        let p = under(dir, rel);
        std::fs::create_dir_all(p.parent().unwrap()).unwrap();
        std::fs::write(&p, "x").unwrap();
        p
    }

    /// THE MATCHER, AGAINST WINDOWS' RECORDS AS THE OPERATOR'S COMPUTER HAS THEM (2026-10-19): GIMP
    /// 2 and GIMP 3 both installed, GIMP 3 chosen (the newer), its program under its folder; OBS
    /// Studio with no install folder, found by its DisplayIcon; Notepad++ by App Paths; DaVinci
    /// Resolve installed with no folder recorded anywhere (installed, nothing to start); "FFmpeg
    /// 5.0.0 for Audacity" is not Audacity; "DaVinci Resolve Control Panels" is not DaVinci
    /// Resolve; an entry with no `detect` is never installed.
    ///
    /// Seen red 2026-10-19 with the candidates ranked by version alone (`rank` without
    /// `program.is_some()` first), and GIMP 3's program removed from its folder: GIMP 2.10.38 (its
    /// program there) lost to 3.2.4 (none), "the one whose program is there wins" got
    /// Some("3.2.4.0").
    #[test]
    fn the_matcher_against_windows_records() {
        let dir = humanity_core::test_temp::dir("sw_matcher");
        let gimp2 = dir.join("GIMP 2");
        let gimp3 = dir.join("GIMP 3");
        let g2 = program(&gimp2, "bin/gimp-2.10.exe");
        let g3 = program(&gimp3, "bin/gimp-3.exe");
        let obs = program(&dir, "obs-studio/bin/64bit/obs64.exe");
        let npp = program(&dir, "Notepad++/notepad++.exe");
        let records = Records {
            uninstall: vec![
                record("GIMP 2.10.38", Some("2.10.38"), Some(&gimp2), Some(&g2.display().to_string())),
                record("GIMP 3.2.4", Some("3.2.4.0"), Some(&gimp3), Some(&g3.display().to_string())),
                record("OBS Studio", Some("32.2.2"), None, Some(&format!("{},0", obs.display()))),
                record("DaVinci Resolve", Some("20.0.00049"), None, None),
                record("DaVinci Resolve Control Panels", Some("2.3.2.0"), None, None),
                record("FFmpeg 5.0.0 for Audacity - x86_64", None, Some(&dir.join("ffmpeg")), None),
            ],
            app_paths: vec![AppPath { exe_name: "notepad++.exe".into(), path: npp.clone() }],
            shortcuts: vec![],
            store: vec![],
            start_apps: vec![],
        };
        let gimp = find(&entry("GIMP", Some(r"^GIMP \d"), &["bin/gimp-3.exe", "bin/gimp-2.10.exe"], None), &records, &[]).expect("GIMP is installed");
        assert_eq!((gimp.version.as_deref(), gimp.program.as_ref()), (Some("3.2.4.0"), Some(&g3)), "the newer of the two");
        assert_eq!(gimp.launch, Some(Launch::Program { exe: g3.clone(), args: String::new(), dir: gimp3.join("bin") }));
        assert_eq!(gimp.folder.as_ref(), Some(&gimp3));

        let obs_found = find(&entry("OBS Studio", Some("^OBS Studio"), &["bin/64bit/obs64.exe"], None), &records, &[]).expect("OBS is installed");
        assert_eq!(obs_found.program.as_ref(), Some(&obs), "found by its DisplayIcon");
        assert_eq!(obs_found.folder.as_ref(), Some(&dir.join("obs-studio")), "its install folder, its exe path taken off");

        let npp_found = find(&entry("Notepad++", Some(r"^Notepad\+\+"), &["notepad++.exe"], None), &records, &[]).expect("Notepad++ by App Paths");
        assert_eq!((npp_found.via, npp_found.program.as_ref()), (Via::AppPaths, Some(&npp)));

        let resolve = find(&entry("DaVinci Resolve", Some("^DaVinci Resolve$"), &["Resolve.exe"], None), &records, &[]).expect("DaVinci Resolve is installed");
        assert_eq!((resolve.name_in_windows.as_deref(), resolve.version.as_deref()), (Some("DaVinci Resolve"), Some("20.0.00049")), "not its Control Panels");
        assert_eq!((resolve.program.as_ref(), resolve.launch.as_ref(), resolve.folder.as_ref()), (None, None, None), "installed, with nothing to start from here");

        assert_eq!(find(&entry("Audacity", Some(r"^Audacity( \d|$)"), &["Audacity.exe"], None), &records, &[]), None, "FFmpeg for Audacity is not Audacity");
        let none = CatalogEntry { name: "Photopea".into(), ..CatalogEntry::default() };
        assert_eq!(find(&none, &records, &[]), None, "no detect, never installed");

        // The red run's case: GIMP 3 listed, its program gone; GIMP 2's there.
        std::fs::remove_file(&g3).unwrap();
        let gimp = find(&entry("GIMP", Some(r"^GIMP \d"), &["bin/gimp-3.exe", "bin/gimp-2.10.exe"], None), &records, &[]).unwrap();
        assert_eq!(gimp.version.as_deref(), Some("2.10.38"), "the one whose program is there wins");
    }

    /// A PROGRAM THAT LEAVES NO RECORD WITH WINDOWS (Claude Code, put in the person's own folder by its
    /// maker's installer) is found at its `file`, and is not when that file is gone; a `file` that is
    /// no whole path finds nothing.
    // Seen red 2026-12-24 with the file not looked for: found after it was gone.
    #[test]
    fn a_program_with_no_record_is_found_at_its_file() {
        let dir = humanity_core::test_temp::dir("sw_file");
        let exe = program(&dir, "bin/claude.exe");
        let at = |file: &str| CatalogEntry { detect: Some(Detect { file: Some(file.into()), ..Detect::default() }), ..entry("Claude Code", None, &[], None) };
        let found = find(&at(&exe.display().to_string()), &Records::default(), &[]).expect("its file is there");
        assert_eq!((found.via, found.program.as_ref(), found.launch), (Via::File, Some(&exe), Some(launch_of(&exe))));
        // It works on the folder it is started in: not its own, when the catalog says which.
        let mut elsewhere = at(&exe.display().to_string());
        elsewhere.detect.as_mut().unwrap().start_in = Some(dir.display().to_string());
        let launch = find(&elsewhere, &Records::default(), &[]).and_then(|f| f.launch);
        assert_eq!(launch, Some(Launch::Program { exe: exe.clone(), args: String::new(), dir: dir.to_path_buf() }), "starts in the folder named");
        assert_eq!(find(&at("bin/claude.exe"), &Records::default(), &[]), None, "no whole path");
        std::fs::remove_file(&exe).unwrap();
        assert_eq!(find(&at(&exe.display().to_string()), &Records::default(), &[]), None, "gone");
    }

    /// WINDOWS' OWN LIST STARTS WHAT NOTHING ELSE CAN: a program on record whose program was not found
    /// is started by its id there, and keeps the rest of its record; one with no record at all is
    /// found by its name there.
    // Seen red 2026-12-24 with its Windows record thrown away: no version 1.0.9.
    #[test]
    fn windows_own_list_starts_what_nothing_else_can() {
        let discord = entry("Discord", Some("^Discord$"), &[], None);
        let app = crate::software::start_menu::StartApp { id: "com.example.Discord".into(), name: "Discord".into(), ..Default::default() };
        let mut records = Records { uninstall: vec![record("Discord", Some("1.0.9"), None, None)], start_apps: vec![app], ..Records::default() };
        let found = find(&discord, &records, &[]).expect("on record");
        assert_eq!((found.via, found.version.as_deref(), found.launch), (Via::Windows, Some("1.0.9"), Some(Launch::StartApp("com.example.Discord".into()))));
        records.uninstall.clear();
        assert_eq!(find(&discord, &records, &[]).map(|f| f.via), Some(Via::StartMenu));
        records.start_apps.clear();
        assert_eq!(find(&discord, &records, &[]), None);
    }

    /// A COPY STEAM INSTALLED COUNTS: Blender from Steam (its app id fully installed) is installed
    /// through Steam, Launch sends Steam's own link, and its program is found in Steam's folder;
    /// one Steam is still downloading does not count; a copy in Windows' own list wins over Steam's.
    ///
    /// Seen red 2026-10-19 with Steam's state not checked (`g.state == State::Ready` taken out):
    /// "one Steam is still downloading does not count" got Some(Installed { via: Steam, .. }).
    #[test]
    fn a_copy_steam_installed_counts() {
        let dir = humanity_core::test_temp::dir("sw_steam");
        let folder = dir.join("steamapps").join("common").join("Blender");
        let exe = program(&folder, "blender.exe");
        let game = |state: State| Game {
            store: crate::games::Store::Steam,
            id: "365670".into(),
            name: "Blender".into(),
            folder: folder.clone(),
            folder_here: true,
            state,
            play: (state == State::Ready).then(|| Launch::Link("steam://rungameid/365670".into())),
            show: folder.clone(),
            details: Default::default(),
        };
        let blender = entry("Blender", Some(r"^Blender( \d|$)"), &["blender.exe"], Some(365670));
        let found = find(&blender, &Records::default(), &[game(State::Ready)]).expect("Steam's copy counts");
        assert_eq!((found.via, found.launch.clone(), found.program.as_ref()), (Via::Steam, Some(Launch::Link("steam://rungameid/365670".into())), Some(&exe)));
        assert_eq!(find(&blender, &Records::default(), &[game(State::BeingInstalled)]), None, "one Steam is still downloading does not count");
        let own = dir.join("Blender Foundation");
        let own_exe = program(&own, "blender.exe");
        let records = Records { uninstall: vec![record("Blender", Some("5.2.2"), Some(&own), None)], app_paths: vec![], shortcuts: vec![], store: vec![], start_apps: vec![] };
        let found = find(&blender, &records, &[game(State::Ready)]).unwrap();
        assert_eq!((found.via, found.program.as_ref()), (Via::Windows, Some(&own_exe)), "Windows' own copy wins");
    }

    /// A COPY FROM THE MICROSOFT STORE COUNTS (2026-10-20): Paint.NET installed from the Store (a
    /// package of its `store_family` in this person's Store apps, which Windows' installed-programs
    /// list does not hold) is installed through the Store, with the package's version and folder,
    /// and Launch starts its main app by its app id; it has no program file and no Show in folder;
    /// of Blender's listings, the first the catalog names that the person has is the one taken; a
    /// package of another family, or one whose app id is not well formed, is not taken as Launch;
    /// and a copy in Windows' own list wins over the Store's.
    ///
    /// Seen red 2026-10-20 with step 4 left out of `find` (`store_copy` never asked, `None`
    /// returned): "Paint.NET from the Store" failed.
    #[test]
    fn a_copy_from_the_store_counts() {
        use super::super::records::StorePackage;
        let pkg = |family: &str, app: &str| StorePackage {
            family: family.into(),
            name: Some("paint.net".into()),
            version: Some("5.1.12.0".into()),
            folder: Some(PathBuf::from(r"C:\Program Files\WindowsApps\dotPDNLLC.paint.net_5.1.12.0_x64__h55e3w7q8jbva")),
            apps: vec![format!("{family}!{app}")],
        };
        let paint = CatalogEntry { store_family: vec!["dotPDNLLC.paint.net_h55e3w7q8jbva".into()], ..entry("Paint.NET", Some("^paint\\.net"), &["paintdotnet.exe"], None) };
        let records = Records { store: vec![pkg("Other.App_aaaaaaaaaaaaa", "App"), pkg("dotPDNLLC.paint.net_h55e3w7q8jbva", "dotPDNLLC.paint.net")], ..Records::default() };
        let found = find(&paint, &records, &[]).expect("Paint.NET from the Store");
        assert_eq!((found.via, found.version.as_deref()), (Via::Store, Some("5.1.12.0")));
        assert_eq!(found.launch, Some(Launch::StoreApp("dotPDNLLC.paint.net_h55e3w7q8jbva!dotPDNLLC.paint.net".into())), "started by its app id");
        assert_eq!((found.program.as_ref(), found.show()), (None, None), "no program file, no Show in folder");
        assert!(found.folder.is_some(), "its folder, said in its details");

        let blender = CatalogEntry { store_family: vec!["BlenderFoundation.Blender_ppwjx1n5r4v9t".into(), "BlenderFoundation.Blender4.5LTS_ppwjx1n5r4v9t".into()], ..entry("Blender", Some(r"^Blender( \d|$)"), &["blender.exe"], None) };
        let both = Records { store: vec![pkg("BlenderFoundation.Blender4.5LTS_ppwjx1n5r4v9t", "Blender"), pkg("BlenderFoundation.Blender_ppwjx1n5r4v9t", "Blender")], ..Records::default() };
        assert_eq!(find(&blender, &both, &[]).and_then(|f| f.launch), Some(Launch::StoreApp("BlenderFoundation.Blender_ppwjx1n5r4v9t!Blender".into())), "its maker's main listing first");

        let mut odd = pkg("dotPDNLLC.paint.net_h55e3w7q8jbva", "x");
        odd.apps = vec!["dotPDNLLC.paint.net_h55e3w7q8jbva!paint & calc".into()];
        let found = find(&paint, &Records { store: vec![odd], ..Records::default() }, &[]).expect("installed");
        assert_eq!(found.launch, None, "an app id not well formed is never handed on");
        assert_eq!(find(&paint, &Records { store: vec![pkg("Other.App_aaaaaaaaaaaaa", "App")], ..Records::default() }, &[]), None, "another family's package is not Paint.NET");

        let dir = humanity_core::test_temp::dir("sw_store_own");
        let own = program(&dir, "paint.net/paintdotnet.exe");
        let with_own = Records { uninstall: vec![record("paint.net", Some("5.1.12"), Some(&dir.join("paint.net")), None)], ..records };
        let found = find(&paint, &with_own, &[]).unwrap();
        assert_eq!((found.via, found.program.as_ref()), (Via::Windows, Some(&own)), "Windows' own copy wins");
    }

    /// A DISPLAYICON THAT IS AN UNINSTALLER IS NOT THE PROGRAM: with no `exe` in the data, a
    /// program DisplayIcon names is taken unless it looks like an uninstaller or a setup program.
    ///
    /// Seen red 2026-10-19 with `looks_like_installer` answering false: "an uninstaller is not the
    /// program" got Some(".../unins000.exe").
    #[test]
    fn an_uninstaller_is_not_the_program() {
        let dir = humanity_core::test_temp::dir("sw_unins");
        let unins = program(&dir, "unins000.exe");
        let app = program(&dir, "wings3d.exe");
        let e = entry("Wings 3D", Some("^Wings 3D"), &[], None);
        let with = |icon: &Path| Records { uninstall: vec![record("Wings 3D 2.4.1", Some("2.4.1"), None, Some(&icon.display().to_string()))], app_paths: vec![], shortcuts: vec![], store: vec![], start_apps: vec![] };
        assert_eq!(find(&e, &with(&unins), &[]).unwrap().program, None, "an uninstaller is not the program");
        assert_eq!(find(&e, &with(&app), &[]).unwrap().program, Some(app));
    }

    /// WHICH START-MENU SHORTCUT IS TAKEN (2026-10-19): of the shortcuts read, the first whose
    /// program is there and is one of the entry's programs, started with the shortcut's own
    /// arguments in its own folder; a shortcut to another program, or to a program not on the disk,
    /// is passed over; with no `exe` in the data, an uninstaller is passed over; and a shortcut that
    /// names no program file is started itself, when no other will do.
    ///
    /// Seen red 2026-10-19 with the shortcut that names no program never kept (`bare` left `None`):
    /// "a shortcut naming no program is started itself" got None.
    #[test]
    fn which_start_menu_shortcut_is_taken() {
        use super::super::shortcuts::Target;
        let dir = humanity_core::test_temp::dir("sw_choose");
        let resolve = program(&dir, "DaVinci/Resolve.exe");
        let proxy = program(&dir, "DaVinci/ProxyGenerator.exe");
        let unins = program(&dir, "DaVinci/unins000.exe");
        let detect = Detect { display_name: Some("^DaVinci Resolve$".into()), exe: vec!["Resolve.exe".into()], shortcut: None, ..Detect::default() };
        let t = |p: Option<&Path>, args: &str| Target { program: p.map(Path::to_path_buf), args: args.into(), dir: Some(dir.join("DaVinci")) };
        let lnk = |n: &str| dir.join(format!("{n}.lnk"));
        let read = vec![
            (lnk("proxy"), t(Some(&proxy), "")),
            (lnk("advertised"), t(None, "")),
            (lnk("gone"), t(Some(&dir.join("Old").join("Resolve.exe")), "")),
            (lnk("resolve"), t(Some(&resolve), "-nosplash")),
        ];
        let got = choose(&detect, read.clone().into_iter()).expect("one is taken");
        assert_eq!((got.shortcut, got.program.as_ref()), (lnk("resolve"), Some(&resolve)), "the one whose program is there and is its own");
        assert_eq!(got.launch, Launch::Program { exe: resolve.clone(), args: "-nosplash".into(), dir: dir.join("DaVinci") }, "with the shortcut's arguments, in its folder");
        let bare = choose(&detect, read[..3].to_vec().into_iter()).map(|m| m.launch);
        assert_eq!(bare, Some(Launch::Shortcut(lnk("advertised"))), "a shortcut naming no program is started itself");
        let any = Detect { exe: vec![], ..detect.clone() };
        assert_eq!(choose(&any, vec![(lnk("unins"), t(Some(&unins), ""))].into_iter()).map(|m| m.program), None, "an uninstaller is passed over");
        assert!(choose(&detect, read[2..3].to_vec().into_iter()).is_none(), "a program not on the disk is passed over");
    }

    /// DAVINCI RESOLVE STARTS FROM ITS START-MENU SHORTCUT (2026-10-19, the operator's computer:
    /// Resolve installed in C:\Apps\DaVinci, its record naming no folder and no program): with a
    /// real shortcut written by Windows' own writer into a scratch Start menu, in Blackmagic
    /// Design's folder beside the Control Panels' installer's, Resolve is installed, its program is
    /// the one the shortcut names, Launch starts it with the shortcut's arguments in its folder, and
    /// its folder is that program's. Its record alone, without the shortcut, still gives nothing to
    /// start, as before.
    ///
    /// Seen red 2026-10-19 with `find` never reading the Start menu (the `program.is_none()` branch
    /// never taken): "its program, from its shortcut" got None.
    #[cfg(windows)]
    #[test]
    fn davinci_resolve_starts_from_its_start_menu_shortcut() {
        use super::super::shortcuts;
        let dir = humanity_core::test_temp::dir("sw_resolve_menu");
        let resolve = program(&dir, "Apps/DaVinci/Resolve.exe");
        let setup = program(&dir, "Apps/DaVinci/Setup Control Panels.exe");
        let menu = dir.join("Start Menu").join("Programs");
        let folder = menu.join("Blackmagic Design").join("DaVinci Resolve");
        shortcuts::write_for_test(&folder.join("DaVinci Resolve.lnk"), &resolve, "", resolve.parent().unwrap());
        shortcuts::write_for_test(&folder.join("DaVinci Resolve Control Panels Setup.lnk"), &setup, "", setup.parent().unwrap());
        let mut records = Records { uninstall: vec![record("DaVinci Resolve", Some("20.0.00049"), None, None)], app_paths: vec![], shortcuts: shortcuts::list(&[menu]), store: vec![], start_apps: vec![] };
        let e = CatalogEntry { detect: Some(Detect { display_name: Some("^DaVinci Resolve$".into()), exe: vec!["Resolve.exe".into()], shortcut: Some("^DaVinci Resolve$".into()), ..Detect::default() }), ..entry("DaVinci Resolve", None, &[], None) };
        let found = find(&e, &records, &[]).expect("installed");
        assert_eq!(found.program.as_ref(), Some(&resolve), "its program, from its shortcut");
        assert_eq!(found.launch, Some(Launch::Program { exe: resolve.clone(), args: String::new(), dir: resolve.parent().unwrap().to_path_buf() }), "Launch starts it in its folder");
        assert_eq!(found.shortcut.as_ref(), Some(&folder.join("DaVinci Resolve.lnk")), "found through its shortcut");
        assert_eq!((found.via, found.version.as_deref(), found.folder.as_deref()), (Via::Windows, Some("20.0.00049"), resolve.parent()));
        records.shortcuts.clear();
        assert_eq!(find(&e, &records, &[]).map(|f| f.launch), Some(None), "its record alone gives nothing to start");
    }
}
