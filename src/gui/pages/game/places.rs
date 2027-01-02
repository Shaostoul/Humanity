//! THE PLACES A PERSON CAN PLAY IN (docs/design/top-menu-and-game-pages.md section 12): their own worlds, saved on this
//! computer, and the servers in their list. Which one stands large on the Game page, which are the others, and who goes in.
//!
//! A CHARACTER IS ITS SAVE until characters and worlds are separate files (docs/design/play-characters.md), so an own world
//! is entered as the character who lives there, and a server as the one played last.
//!
//! The saves' rows (`GuiState.player.launcher_homes`) are read here ([`load_homes`]), for this page, for Avatar's characters
//! and for the character picker (pages/showroom.rs).

use std::cell::RefCell;

use humanity_core::i18n::{t, tf, tn};
use humanity_systems::persistence;

use super::{home_here, servers};
use crate::gui::{GuiState, LauncherHome, LauncherWhere};

/// A place to play in.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Place {
    /// A world of their own, by its save's name.
    Own(String),
    /// The world of their own that is not made yet.
    New,
    /// A server, by its row's id (`servers::Row`).
    Server(String),
}

impl Place {
    /// The place a remembered pairing names (`GuiState.player.launcher_last_world`), None for none.
    fn of(pairing: &str) -> Option<Place> {
        if let Some(id) = pairing.strip_prefix("server:") {
            return (!id.is_empty()).then(|| Place::Server(id.to_string()));
        }
        // "home:" with no name is the world that was made with the last Enter, before its save had a name.
        pairing.strip_prefix("home:").map(|world| if world.is_empty() { Place::New } else { Place::Own(world.to_string()) })
    }
}

// Thread-local, the way where_you_live.rs keeps its draft: the pages are drawn on the one main thread, and a test's state stays
// its own.
thread_local! {
    /// The name of your own home's save (saves/offline_home.json) when the saves were last read, None when it has none: a new
    /// world is offered only then (`save_slot::follow` makes one only for a save that does not exist yet).
    static OWN_HOME: RefCell<Option<String>> = const { RefCell::new(None) };
}

/// The name of your own home's save, as last read (None: it has none).
pub(crate) fn own_home() -> Option<String> {
    OWN_HOME.with(|o| o.borrow().clone())
}

#[cfg(test)]
pub(crate) fn set_own_home(name: Option<&str>) {
    OWN_HOME.with(|o| *o.borrow_mut() = name.map(str::to_string));
}

/// Read the saves folder into the (character, home) rows, newest first.
///
/// This reads the files itself instead of calling `persistence::list_saves`, which returns only (world name, timestamp): a card
/// needs the character's name and the kind of home, and both already sit in the very file list_saves parses and throws away.
/// Rows are deduped by world name (the saves folder holds `offline_home.json` AND `auto_save.json`, which carry the SAME
/// `WorldSave.name`), newest kept, so a row's name is a stable key.
pub(crate) fn load_homes(state: &mut GuiState) {
    let dir = persistence::saves_dir();
    // Your own home's save, if it has one, and the connected server is asked afresh where you live on it.
    let own = persistence::slot_path(&dir, &persistence::SaveSlot::Offline);
    let own = own.exists().then(|| persistence::load_world(&own).map(|s| s.name).unwrap_or_default());
    OWN_HOME.with(|o| *o.borrow_mut() = own);
    home_here::forget();
    let mut homes: Vec<LauncherHome> = Vec::new();
    for entry in std::fs::read_dir(&dir).into_iter().flatten().filter_map(|e| e.ok()) {
        let path = entry.path();
        if path.extension().and_then(|x| x.to_str()) != Some("json") {
            continue;
        }
        let Ok(save) = persistence::load_world(&path) else { continue };
        if save.name.trim().is_empty() {
            continue;
        }
        let row = LauncherHome { world: save.name, character: save.character_name, design: save.start, timestamp: save.timestamp, picture: Some(path.with_extension("png")).filter(|p| p.is_file()) };
        match homes.iter_mut().find(|h| h.world == row.world) {
            Some(kept) if row.timestamp > kept.timestamp => *kept = row,
            Some(_) => {}
            None => homes.push(row),
        }
    }
    homes.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));
    state.player.launcher_homes = homes;
    state.player.launcher_homes_loaded = true;
    preselect(state);
}

/// Who and where the character picker opens on: the last pairing while its save or server is still there, else the newest home
/// with whoever lives in it, else a new character in a new home.
fn preselect(state: &mut GuiState) {
    let newest = state.player.launcher_homes.first().map(|h| h.world.clone());
    let who = state.player.launcher_last_character.clone();
    let there = |state: &GuiState, world: &str| state.player.launcher_homes.iter().any(|h| h.world == world);
    if who.is_empty() || there(state, &who) {
        match Place::of(&state.player.launcher_last_world) {
            Some(Place::Server(id)) => {
                state.player.launcher_who = who;
                state.player.launcher_where_kind = LauncherWhere::Server;
                state.player.launcher_selected_server = Some(id);
                state.player.launcher_selected_world = String::new();
                return;
            }
            Some(Place::Own(world)) if there(state, &world) => {
                // A character lives in the save of their home.
                state.player.launcher_who = world.clone();
                state.player.launcher_where_kind = LauncherWhere::Home;
                state.player.launcher_selected_world = world;
                return;
            }
            _ => {}
        }
    }
    let world = newest.unwrap_or_default();
    state.player.launcher_who = world.clone();
    state.player.launcher_where_kind = LauncherWhere::Home;
    state.player.launcher_selected_world = world;
}

/// The place that stands large: the one they were in last while it is still there, else their newest world, else the world they
/// have not made yet.
pub fn large(state: &GuiState) -> Place {
    let homes = &state.player.launcher_homes;
    match Place::of(&state.player.launcher_last_world) {
        Some(Place::Own(world)) if homes.iter().any(|h| h.world == world) => Place::Own(world),
        // By the id its row has now: a server entered before it was in their list is in it since.
        Some(Place::Server(id)) if servers::row(state, &id).is_some() => Place::Server(servers::row(state, &id).map_or(id, |r| r.id)),
        _ => homes.first().map_or(Place::New, |h| Place::Own(h.world.clone())),
    }
}

/// Every other place, as cards: their own worlds, newest first, the world they can still make, and the servers.
pub fn others(state: &GuiState, large: &Place) -> Vec<Place> {
    let own = state.player.launcher_homes.iter().map(|h| Place::Own(h.world.clone()));
    let new = own_home().is_none().then_some(Place::New);
    let servers = servers::rows(state).into_iter().map(|r| Place::Server(r.id));
    own.chain(new).chain(servers).filter(|p| p != large).collect()
}

/// The home saved as `world`.
pub fn home<'a>(state: &'a GuiState, world: &str) -> Option<&'a LauncherHome> {
    state.player.launcher_homes.iter().find(|h| h.world == world)
}

/// The name of whoever lives in the home saved as `world`, or the home's own name when its save has none.
pub fn character_of(state: &GuiState, world: &str) -> String {
    home(state, world).map(|h| h.character.trim()).filter(|n| !n.is_empty()).unwrap_or(world).to_string()
}

/// The home whose character goes into a server: the one played last while its save is there, else the newest, else "" (somebody
/// new).
fn who_visits(state: &GuiState) -> String {
    let last = &state.player.launcher_last_character;
    home(state, last).or_else(|| state.player.launcher_homes.first()).map(|h| h.world.clone()).unwrap_or_default()
}

/// The name of whoever goes into `place`, None while there is nobody yet.
pub fn who(state: &GuiState, place: &Place) -> Option<String> {
    let world = match place {
        Place::Own(world) => world.clone(),
        Place::New => return None,
        Place::Server(_) => who_visits(state),
    };
    Some(character_of(state, &world)).filter(|n| !n.is_empty())
}

/// Choose the character saved in home `world`, in that home, for the next Enter: remembered the way an Enter is, and written to
/// the settings file when the world is entered.
pub fn choose(state: &mut GuiState, world: &str) {
    state.player.launcher_last_world = format!("home:{world}");
    state.player.launcher_last_character = world.to_string();
}

/// Go into `place`. A world not made yet opens the character picker first, on somebody new.
pub fn play(state: &mut GuiState, place: &Place) {
    match place {
        Place::Own(world) => choose(state, world),
        Place::Server(id) => {
            state.player.launcher_last_character = who_visits(state);
            state.player.launcher_last_world = format!("server:{id}");
        }
        Place::New => {
            crate::gui::pages::avatar::enter_world(state, true);
            state.player.launcher_new_character = true;
            return;
        }
    }
    crate::gui::pages::avatar::enter_world(state, false);
}

/// How long ago a save was written (unix seconds), in coarse words: a reminder of which world this is, not a log.
pub fn last_played(timestamp: u64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let secs = now.saturating_sub(timestamp);
    match secs {
        0..60 => t("game.just_now").to_string(),
        60..3600 => tf("game.min_ago", &[("n", &(secs / 60))]),
        3600..86_400 => tf("game.hours_ago", &[("n", &(secs / 3600))]),
        _ => tn("game.days_ago", (secs / 86_400) as i64, &[]),
    }
}
