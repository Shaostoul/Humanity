//! The readers of the Apps page's "Other programs" (2026-10-19; the operator: "What if we make the
//! tools page like the games page? Then what if through that interface users can install/launch/go
//! to the website(s) for the various non-game apps?"). The Tools page became the Apps page's blue
//! part the same day: src/gui/pages/apps.rs, its programs in apps/programs.rs.
//!
//! WHAT IS DONE HERE, and no more:
//! - READ which catalog programs are installed on this computer, from what Windows records about
//!   installed programs (its installed-programs list and App Paths, `records`), the Start menu's
//!   shortcuts for a program whose record names no program file (`shortcuts`), and Steam's own
//!   install records (the games' Steam reader, games/steam.rs), and (2026-10-20, `store`) this
//!   person's Microsoft Store apps of the package families the catalog names, matched to the
//!   catalog's entries by their DATA fields (`catalog`: `detect`, `steam_appid`, `store_family`).
//!   Read only: no key or file is written.
//!   And (2026-12-24, `start_menu`) every other app Windows' own Start menu lists, so a person's
//!   Discord or Firefox is on the page too.
//!   Read on the page's worker thread when the page opens and on Refresh, never every frame.
//! - LAUNCH an installed program only when the person presses Launch, through the games' one
//!   launcher (games/launch.rs: its own program, Steam's own link for a copy Steam installed, its
//!   Start-menu shortcut when that is all there is, or a Store copy's own app id).
//! - INSTALL through winget, Windows' own package manager (`install`): on a click, only after the
//!   person agrees to the package's licence and agreements in HumanityOS's own window, that exact
//!   package from winget's own source, never accepting a source agreement for anyone. The rules are
//!   the dated finding docs/reference/findings/2026-10-19-tools-page-install-launch-and-icons.md.
//! - PICTURES: an installed program shows the icon in its own file (games/art.rs, the program
//!   opened as data, never run). No logo is fetched from any website.
//!
//! Nothing read here leaves this computer.
//!
//! DESKTOP ONLY, and the finding of what is installed is Windows only: a web page cannot see what
//! is installed on the computer it runs on, and the records read are Windows' own.

pub mod catalog;
pub mod install;
pub mod matcher;
pub mod records;
pub mod shortcuts;
pub mod start_menu;
pub mod store;

use std::path::PathBuf;

pub use catalog::CatalogEntry;
pub use matcher::{Installed, Via};

/// Where the readers look: this computer's records (`Sources::this_computer`, on the worker), or a
/// test's own.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sources {
    /// What Windows records about installed programs.
    pub records: records::Records,
    /// Steam's own folder, when Steam is installed.
    pub steam_root: Option<PathBuf>,
    /// What of Windows' own list of apps is left out (`data/external/start_menu.json`).
    pub left_out: start_menu::LeftOut,
}

impl Sources {
    /// Read this computer's records (the registry, the Start menu and, of the Store package
    /// families `catalog` names, this person's Store apps; read only). Slow enough to belong on a
    /// worker.
    pub fn this_computer(catalog: &[CatalogEntry]) -> Self {
        #[cfg(windows)]
        {
            let families: Vec<String> = catalog.iter().flat_map(|e| e.store_family.iter().cloned()).collect();
            Self { records: records::this_computer(&families), steam_root: crate::games::steam::root_on_this_computer(), left_out: start_menu::LeftOut::load(&humanity_core::storage::data_dir()) }
        }
        #[cfg(not(windows))]
        {
            let _ = catalog;
            Self::default()
        }
    }
}

/// What was found: for each catalog entry, in the catalog's order, how it is installed, or `None`.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Found {
    pub installed: Vec<Option<Installed>>,
    /// Every other app Windows lists (start_menu.rs): not one of the catalog's found above.
    pub others: Vec<start_menu::StartApp>,
}

impl Found {
    /// How entry `i` is installed, when it is.
    pub fn get(&self, i: usize) -> Option<&Installed> {
        self.installed.get(i).and_then(Option::as_ref)
    }

    /// How many entries are installed.
    pub fn count(&self) -> usize {
        self.installed.iter().filter(|i| i.is_some()).count()
    }
}

/// Which of `catalog`'s programs are installed, by `sources`. Help services are never installed.
pub fn read(sources: &Sources, catalog: &[CatalogEntry]) -> Found {
    let steam = sources.steam_root.as_deref().filter(|p| p.is_dir()).map(crate::games::steam::installed).unwrap_or_default();
    // What is left out is neither listed nor the way a program is started.
    let records = records::Records { start_apps: sources.left_out.sift(&sources.records.start_apps), ..sources.records.clone() };
    let installed = catalog.iter().map(|e| if e.is_software() { matcher::find_with_icon(e, &records, &steam) } else { None }).collect::<Vec<_>>();
    let others = start_menu::others(records.start_apps, catalog, &installed);
    Found { installed, others }
}

/// The detector against THIS computer, printed for a look by hand (the other tests read only their
/// own records): `node scripts/lib-tests.js software::this_computer --ignored --nocapture`. Ignored
/// because what it finds depends on the machine. It reads only, as the page does, and starts
/// nothing.
#[cfg(test)]
mod this_computer {
    #[test]
    #[ignore]
    fn print_what_the_tools_page_would_find_here() {
        let catalog = super::catalog::parse(&std::fs::read_to_string("data/external/catalog.json").unwrap()).unwrap();
        let sources = super::Sources::this_computer(&catalog);
        println!(
            "Windows' installed-programs list: {} programs; App Paths: {} programs; Start-menu shortcuts: {}; Store apps of the catalog's families: {}; Steam: {:?}",
            sources.records.uninstall.len(),
            sources.records.app_paths.len(),
            sources.records.shortcuts.len(),
            sources.records.store.len(),
            sources.steam_root
        );
        for p in &sources.records.store {
            println!("  Store: {} | {:?} | {:?} | {:?} | {:?}", p.family, p.name, p.version, p.folder, p.apps);
        }
        let found = super::read(&sources, &catalog);
        let software: Vec<_> = catalog.iter().enumerate().filter(|(_, e)| e.is_software()).collect();
        println!("{} of {} catalog programs installed here:", found.count(), software.len());
        for (i, e) in &software {
            match found.get(*i) {
                None => println!("  -  {}{}", e.name, if e.detect.is_none() && e.steam_appid.is_none() { "  (nothing to recognise it by)" } else { "" }),
                Some(f) => println!(
                    "  OK {} | via {:?} | Windows' name {:?} | version {:?} | folder {:?} | program {:?} | shortcut {:?} | launch {:?} | icon {}",
                    e.name,
                    f.via,
                    f.name_in_windows,
                    f.version,
                    f.folder,
                    f.program,
                    f.shortcut,
                    f.launch,
                    f.icon.as_ref().map(|i| format!("{}x{}", i.width, i.height)).unwrap_or_else(|| "-".into())
                ),
            }
        }
    }
}
