//! Every app Windows itself lists (2026-12-24; the operator: "As long as people can use all their
//! other apps easy (IE: Steam, Epic, Netflix, Amazon, Discord, Claude Code, Firefox, whatever").
//! Until then the Apps page knew only the stores' games and the programs of our own catalog, so a
//! person's Discord or Firefox was nowhere on it.
//!
//! THE LIST IS WINDOWS' OWN: its Apps folder (`shell:AppsFolder`), the one the Start menu shows, so
//! desktop programs and Microsoft Store apps are found the same way, each with the id Windows
//! starts it by. READ ONLY, on the page's worker thread, when the page opens and on Refresh.
//!
//! WHAT IS LEFT OUT is data (`data/external/start_menu.json`): Windows lists uninstallers, manuals
//! and web links beside the programs. What the page already shows another way is left out too: a
//! catalog program found here ([`others`]), and a game of a store (gui/pages/apps/library.rs).
//!
//! Elsewhere than Windows the list is empty.
//!
//! THE ICON is the one the Start menu shows, read app by app after the list is on the page (about a
//! twentieth of a second each, and a computer holds a hundred), drawn by Windows' own shell into memory and shown to
//! this person here (docs/reference/findings/2026-10-19-games-page-art-stats-and-links.md).

use std::path::{Path, PathBuf};

use regex::{Regex, RegexBuilder};
use serde::Deserialize;

use super::{CatalogEntry, Installed};
use crate::games::art::Icon;
use crate::games::Launch;

/// One app of Windows' own list.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StartApp {
    /// What Windows starts it by (its "app user model id").
    pub id: String,
    /// The name the Start menu shows.
    pub name: String,
    /// Its program file, when it is a desktop program that says one.
    pub program: Option<PathBuf>,
    /// Its icon, when it came with one (a test's); the page reads the others after the list is up.
    pub icon: Option<Icon>,
}

/// The rules for what is left out, as `data/external/start_menu.json` holds them.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default)]
pub struct LeftOut {
    pub names: Vec<String>,
    pub starts: Vec<String>,
    pub endings: Vec<String>,
    pub ids: Vec<String>,
    pub windows_folders: Vec<String>,
    pub windows_keep: Vec<String>,
}

impl LeftOut {
    /// The rules in the data folder `data`, or the ones built in when that file is missing or cannot
    /// be read.
    pub fn load(data: &Path) -> Self {
        humanity_core::embedded_data::load_text_or_embedded(data, "external/start_menu.json", |text: &str| serde_json::from_str(text).map_err(|e| e.to_string())).unwrap_or_default()
    }

    /// `apps` without the ones these rules leave out.
    pub fn sift(&self, apps: &[StartApp]) -> Vec<StartApp> {
        let names: Vec<Regex> = self.names.iter().filter_map(|n| RegexBuilder::new(n).case_insensitive(true).build().ok()).collect();
        apps.iter().filter(|a| !self.leaves_out(&names, a)).cloned().collect()
    }

    fn leaves_out(&self, names: &[Regex], app: &StartApp) -> bool {
        let id = app.id.to_lowercase();
        let program = app.program.as_deref().map(|p| p.to_string_lossy().to_lowercase()).unwrap_or_default();
        let is = |list: &[String], with: &dyn Fn(&str) -> bool| list.iter().any(|x| with(&x.to_lowercase()));
        app.name.trim().is_empty()
            || names.iter().any(|r| r.is_match(&app.name))
            || is(&self.starts, &|x| id.starts_with(x))
            || is(&self.endings, &|x| id.ends_with(x) || program.ends_with(x))
            || is(&self.ids, &|x| id == x)
            || (is(&self.windows_folders, &|x| id.starts_with(x)) && !is(&self.windows_keep, &|x| id.rsplit('\\').next() == Some(x)))
    }
}

/// Every app Windows' own list holds now, without its icon ([`icon`]). Elsewhere than Windows, none.
pub fn read() -> Vec<StartApp> {
    #[cfg(windows)]
    {
        crate::games::note_disk_read();
        windows_list::read()
    }
    #[cfg(not(windows))]
    Vec::new()
}

/// Whether Windows' own list holds an app it starts by `id` now. That one item is asked for, not
/// the list: this runs as Launch is pressed.
pub fn listed(id: &str) -> bool {
    #[cfg(windows)]
    {
        windows_list::holds(id)
    }
    #[cfg(not(windows))]
    {
        let _ = id;
        false
    }
}

/// The icon the Start menu shows for the app it starts by `id`, drawn by Windows into memory.
/// `None` when it has none, or elsewhere than Windows.
pub fn icon(id: &str) -> Option<Icon> {
    #[cfg(windows)]
    {
        crate::games::note_disk_read();
        windows_list::icon(id)
    }
    #[cfg(not(windows))]
    {
        let _ = id;
        None
    }
}

/// Windows' Apps folder through its own shell: each item's name, its id and the program it points
/// at. Nothing in it is opened, started or changed. The thread joins COM for the call, as
/// shortcuts.rs does.
#[cfg(windows)]
mod windows_list {
    use std::path::PathBuf;
    use std::sync::Arc;

    use windows::core::{Interface, GUID, HSTRING, PWSTR};
    use windows::Win32::Foundation::{PROPERTYKEY, SIZE};
    use windows::Win32::Graphics::Gdi::{DeleteObject, GetDC, GetDIBits, GetObjectW, ReleaseDC, BITMAP, BITMAPINFO, BITMAPINFOHEADER, BI_RGB, DIB_RGB_COLORS, HBITMAP};
    use windows::Win32::System::Com::{CoInitializeEx, CoTaskMemFree, CoUninitialize, COINIT_APARTMENTTHREADED};
    use windows::Win32::UI::Shell::{BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItem2, IShellItemImageFactory, SHCreateItemFromParsingName, SHGetKnownFolderItem, SHGetKnownFolderPath, KF_FLAG_DEFAULT, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, SIIGBF_ICONONLY};

    use super::StartApp;
    use crate::games::art::Icon;

    /// More than any Start menu holds.
    const MOST: usize = 5_000;
    /// The icon's side, in pixels: sharp at twice a row's size.
    const SIDE: i32 = 64;
    /// The program a shortcut in the list points at (propkey.h, PKEY_Link_TargetParsingPath).
    const TARGET: PROPERTYKEY = PROPERTYKEY { fmtid: GUID::from_u128(0xb9b4b3fc_2b51_4a42_b5d8_324146afcf25), pid: 2 };

    /// Run `f` with this thread in COM, leaving after only if this call joined. The shell's own
    /// items want an apartment of one thread.
    fn in_com<T>(f: impl FnOnce() -> Option<T>) -> Option<T> {
        // SAFETY: balanced below when it succeeded; a thread already in another apartment carries
        // on in it.
        let joined = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) }.is_ok();
        let out = f();
        if joined {
            // SAFETY: balances this call's own successful CoInitializeEx, after every COM object
            // `f` made has been dropped.
            unsafe { CoUninitialize() };
        }
        out
    }

    /// The words Windows allocated at `p`, given back after.
    fn taken(p: windows::core::Result<PWSTR>) -> Option<String> {
        let p = p.ok()?;
        // SAFETY: a NUL-terminated string the shell allocated for this caller, freed once.
        let text = unsafe { p.to_string() }.ok();
        unsafe { CoTaskMemFree(Some(p.as_ptr() as *const _)) };
        text.map(|t| t.trim().to_string()).filter(|t| !t.is_empty())
    }

    fn name(item: &IShellItem, form: SIGDN) -> Option<String> {
        // SAFETY: a live shell item.
        taken(unsafe { item.GetDisplayName(form) })
    }

    pub(super) fn read() -> Vec<StartApp> {
        in_com(|| {
            // SAFETY: the shell's own folder and its own enumerator, asked in turn.
            let items: IEnumShellItems = unsafe {
                let folder: IShellItem = SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None).ok()?;
                folder.BindToHandler(None, &BHID_EnumItems).ok()?
            };
            let mut out = Vec::new();
            while out.len() < MOST {
                let mut one: [Option<IShellItem>; 1] = [None];
                let mut got = 0u32;
                // SAFETY: room for the one item asked for; the count is ours.
                if unsafe { items.Next(&mut one, Some(&mut got)) }.is_err() || got == 0 {
                    break;
                }
                let Some(item) = one[0].take() else { break };
                let (Some(id), Some(shown)) = (name(&item, SIGDN_PARENTRELATIVEPARSING), name(&item, SIGDN_NORMALDISPLAY)) else { continue };
                // SAFETY: a live shell item, and a key of ours.
                let target = item.cast::<IShellItem2>().ok().and_then(|i| taken(unsafe { i.GetString(&TARGET) }));
                let program = target.map(PathBuf::from).or_else(|| in_known_folder(&id)).filter(|p| p.is_absolute());
                out.push(StartApp { id, name: shown, program, icon: None });
            }
            Some(out)
        })
        .unwrap_or_default()
    }

    /// An id that is a path from one of Windows' own folders ("{6D809377-...}\\Example\\app.exe").
    fn in_known_folder(id: &str) -> Option<PathBuf> {
        let (folder, rest) = id.strip_prefix('{')?.split_once("}\\")?;
        let folder = GUID::from_u128(u128::from_str_radix(&folder.replace('-', ""), 16).ok()?);
        // SAFETY: a folder id of ours; the path it allocates is freed in `taken`.
        let root = taken(unsafe { SHGetKnownFolderPath(&folder, KF_FLAG_DEFAULT, None) })?;
        Some(PathBuf::from(root).join(rest))
    }

    fn item<T: Interface>(id: &str) -> Option<T> {
        // SAFETY: the shell makes the item from its own list's address; this thread is in COM.
        unsafe { SHCreateItemFromParsingName(&HSTRING::from(format!("shell:AppsFolder\\{id}")), None) }.ok()
    }

    pub(super) fn holds(id: &str) -> bool {
        in_com(|| item::<IShellItem>(id).and_then(|i| name(&i, SIGDN_PARENTRELATIVEPARSING))).is_some_and(|own| own == id)
    }

    pub(super) fn icon(id: &str) -> Option<Icon> {
        in_com(|| {
            let drawn: IShellItemImageFactory = item(id)?;
            // SAFETY: a live shell item, which draws its icon into a bitmap of ours to delete.
            let bitmap = unsafe { drawn.GetImage(SIZE { cx: SIDE, cy: SIDE }, SIIGBF_ICONONLY) }.ok()?;
            let out = pixels(bitmap);
            // SAFETY: the bitmap GetImage gave us, deleted once.
            let _ = unsafe { DeleteObject(bitmap.into()) };
            out
        })
    }

    /// A 32-bit bitmap's pixels, from the top, as red, green, blue and how solid. Windows keeps the
    /// colours already multiplied by the last; here they are divided again.
    fn pixels(bitmap: HBITMAP) -> Option<Icon> {
        let mut b = BITMAP::default();
        // SAFETY: a live bitmap and a struct of the size passed.
        if unsafe { GetObjectW(bitmap.into(), std::mem::size_of::<BITMAP>() as i32, Some(&mut b as *mut _ as *mut _)) } == 0 {
            return None;
        }
        let (w, h) = (b.bmWidth, b.bmHeight.abs());
        if !(1..=1024).contains(&w) || !(1..=1024).contains(&h) || b.bmBitsPixel != 32 {
            return None;
        }
        // A height below zero asks for the rows from the top.
        let mut info = BITMAPINFO { bmiHeader: BITMAPINFOHEADER { biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB.0, ..Default::default() }, ..Default::default() };
        let mut px = vec![0u8; (w * h * 4) as usize];
        // SAFETY: `px` holds h rows of w pixels of four bytes, as `info` says; the screen's drawing
        // context is given back.
        let rows = unsafe {
            let dc = GetDC(None);
            let rows = GetDIBits(dc, bitmap, 0, h as u32, Some(px.as_mut_ptr() as *mut _), &mut info, DIB_RGB_COLORS);
            ReleaseDC(None, dc);
            rows
        };
        if rows != h || px.chunks_exact(4).all(|p| p[3] == 0) {
            return None;
        }
        for p in px.chunks_exact_mut(4) {
            let a = p[3] as u32;
            let whole = |c: u8| if a == 0 { 0 } else { ((c as u32 * 255 + a / 2) / a).min(255) as u8 };
            (p[0], p[1], p[2]) = (whole(p[2]), whole(p[1]), whole(p[0]));
        }
        Some(Icon { width: w as u32, height: h as u32, rgba: Arc::new(px) })
    }
}

/// Whether two paths are one file (letter case aside, as Windows has it).
fn same_file(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().replace('/', "\\").to_lowercase() == b.to_string_lossy().replace('/', "\\").to_lowercase()
}

/// Whether `app` is the catalog program `entry`, found here as `found`: the same program file, the
/// same Store app, the entry's very name (a second copy: two rows no one could tell apart), or, for
/// one with no program on record, the name its entry is recognised by.
fn is_entry(app: &StartApp, entry: &CatalogEntry, found: &Installed) -> bool {
    if app.name.trim().eq_ignore_ascii_case(&entry.name) {
        return true;
    }
    let started = match &found.launch {
        Some(Launch::Program { exe, .. }) => Some(exe.as_path()),
        Some(Launch::StoreApp(id) | Launch::StartApp(id)) if *id == app.id => return true,
        _ => None,
    };
    let programs = [found.program.as_deref(), started];
    if let Some(p) = &app.program {
        if programs.iter().flatten().any(|x| same_file(x, p)) {
            return true;
        }
    }
    let unknown = programs.iter().all(Option::is_none) || app.program.is_none();
    let named = entry.detect.as_ref().and_then(|d| d.display_name.as_deref()).and_then(|n| RegexBuilder::new(n).case_insensitive(true).build().ok());
    unknown && named.is_some_and(|r| r.is_match(&app.name))
}

/// The apps of Windows' list that are none of the catalog's programs found here, each once.
pub fn others(apps: Vec<StartApp>, catalog: &[CatalogEntry], installed: &[Option<Installed>]) -> Vec<StartApp> {
    let mut out: Vec<StartApp> = Vec::new();
    for app in apps {
        let ours = catalog.iter().zip(installed).any(|(e, f)| f.as_ref().is_some_and(|f| is_entry(&app, e, f)));
        if !ours && !out.iter().any(|o| o.id == app.id) {
            out.push(app);
        }
    }
    out
}

/// The app of the list that `entry` goes by: its Start-menu name, else Windows' name for it.
pub fn of_entry<'a>(entry: &CatalogEntry, apps: &'a [StartApp]) -> Option<&'a StartApp> {
    let detect = entry.detect.as_ref()?;
    let named = RegexBuilder::new(detect.shortcut.as_deref().or(detect.display_name.as_deref())?).case_insensitive(true).build().ok()?;
    apps.iter().find(|a| named.is_match(&a.name))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::software::catalog::Detect;
    use crate::software::Via;

    fn app(id: &str, name: &str, program: Option<&str>) -> StartApp {
        StartApp { id: id.into(), name: name.into(), program: program.map(PathBuf::from), icon: None }
    }

    fn names(apps: &[StartApp]) -> Vec<&str> {
        apps.iter().map(|a| a.name.as_str()).collect()
    }

    /// WHAT IS NO APP IS LEFT OUT, by the shipped rules, over items as a real Start menu lists them;
    /// Windows' own small programs stay; and the rules are the file's, so a line taken out brings
    /// its items back.
    // Seen red 2026-12-24 with the names not looked at: the uninstaller and the release notes stayed;
    // and with every "docs" left out: the app called Docs was gone.
    #[test]
    fn the_shipped_rules_leave_only_the_apps() {
        let apps = vec![
            app("Example.Easel", "Easel", Some(r"C:\Apps\Easel\easel.exe")),
            app("a", "Uninstall Easel", Some(r"C:\Apps\Easel\unins000.exe")),
            app("b", "Easel Manual (PDF)", Some(r"C:\Apps\Easel\manual.pdf")),
            app("https://example.org/", "Easel on the web", None),
            app("c", "Release Notes", None),
            app("d", "Easel (Safe Mode)", Some(r"C:\Apps\Easel\easel.exe")),
            app("e", "Docs", Some(r"C:\Apps\Web\docs.exe")),
            app(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\notepad.exe", "Notepad", Some(r"C:\Windows\System32\notepad.exe")),
            app(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\odbcad32.exe", "ODBC Data Sources (64-bit)", None),
            app("f", "Example 3 Module Docs (64-bit)", Some(r"C:\Apps\Example\example.exe")),
            app("Microsoft.Windows.Shell.RunDialog", "Run", None),
            app("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App", "Calculator", None),
        ];
        let mut rules = LeftOut::load(Path::new("data"));
        assert_eq!(names(&rules.sift(&apps)), ["Easel", "Docs", "Notepad", "Calculator"]);
        rules.ids.clear();
        assert_eq!(names(&rules.sift(&apps)), ["Easel", "Docs", "Notepad", "Run", "Calculator"]);
    }

    /// WHAT IS LEFT OUT STARTS NOTHING EITHER: a program whose own app is gone is not started by the
    /// item that resets its settings.
    // Seen red 2026-12-24 with the list not sifted first: it was started by the reset.
    #[test]
    fn what_is_left_out_starts_nothing() {
        let player = CatalogEntry { name: "Example Player".into(), kind: "software".into(), detect: Some(Detect { display_name: Some("^Example Player".into()), ..Detect::default() }), ..CatalogEntry::default() };
        let own = app("1", "Example Player", None);
        let reset = app("2", "Example Player - reset preferences and cache files", None);
        let launch = |apps: Vec<StartApp>| {
            let sources = crate::software::Sources { records: crate::software::records::Records { start_apps: apps, ..Default::default() }, left_out: LeftOut::load(Path::new("data")), ..Default::default() };
            crate::software::read(&sources, std::slice::from_ref(&player)).get(0).and_then(|f| f.launch.clone())
        };
        assert_eq!(launch(vec![reset.clone(), own]), Some(Launch::StartApp("1".into())));
        assert_eq!(launch(vec![reset]), None);
    }

    /// A CATALOG PROGRAM IS NOT LISTED TWICE: by its program file whatever Windows calls it, by its
    /// Store id, or by its very name (a second copy in another folder); another version with a name
    /// of its own stays, and so does everything while the program is not found here.
    // Seen red 2026-12-24 with letter case told apart: GIMP 3.2.4 was listed again;
    // and with the very name not asked of one that starts: the second Steam was listed.
    #[test]
    fn a_catalog_program_is_not_listed_twice() {
        let gimp = CatalogEntry { name: "GIMP".into(), detect: Some(Detect { display_name: Some(r"^GIMP \d".into()), ..Detect::default() }), ..CatalogEntry::default() };
        let steam = CatalogEntry { name: "Steam".into(), detect: Some(Detect { display_name: Some("^Steam$".into()), ..Detect::default() }), ..CatalogEntry::default() };
        let at = |p: &str| Some(Installed { via: Via::Windows, name_in_windows: None, version: None, folder: None, program: Some(p.into()), shortcut: None, launch: Some(Launch::Program { exe: p.into(), args: String::new(), dir: PathBuf::new() }), icon: None });
        let apps = vec![
            app("1", "GIMP 3.2.4", Some(r"c:\apps\gimp 3\bin\gimp-3.exe")),
            app("2", "GIMP 2.10.38", Some(r"C:\Apps\GIMP 2\bin\gimp-2.10.exe")),
            app("3", "Steam", Some(r"D:\Steam\steam.exe")),
            app("4", "Steam", Some(r"E:\Steam\steam.exe")),
        ];
        let found = [at(r"C:\Apps\GIMP 3\bin\gimp-3.exe"), at(r"D:\Steam\steam.exe")];
        let catalog = [gimp, steam];
        assert_eq!(names(&others(apps.clone(), &catalog, &found)), ["GIMP 2.10.38"]);
        assert_eq!(others(apps.clone(), &catalog, &[None, None]).len(), 4);
        assert_eq!(of_entry(&catalog[1], &apps).map(|a| a.id.as_str()), Some("3"));
    }
}
