//! MOVING HOUSE (docs/design/ship-homes-and-logistics.md section 10.3, 2026-12-23): the home a person lives in,
//! with everything in it, goes to another address on the ship. The operator: "each player once per minute
//! change where they're located by walking over to the appropriate spot on the map". (Moving into another
//! HOUSE on the same plot is engine/moving_house.rs.)
//!
//! ONE WAY IN: whoever asks, a page or the town square's map, leaves the plot asked for in
//! `HomesArea::move_house`, and [`poll`] does it. On a server the server decides, and holds the wait between
//! two moves (`game_move_home`, relay/handlers/home_plots.rs `move_house`); its answer moves the home
//! ([`on_server`]). In a person's own world nobody else lives aboard, so the home moves at once.
//!
//! THE MAPS of the ship's homes, on the page Your home (gui/pages/home_map.rs) and in the town square's floor
//! (engine/floor_map.rs), are fed from here ([`feed_map`], [`hear`]): in a person's own world from the ship itself, on a
//! server from its answers, asked for while the page is open or somebody is near the square, and again once a
//! minute. A home picked on either goes the one way in.
//!
//! The person stays where they stand, except in the house that goes from around them, when they are stood
//! on the street by its old door, and on the ground it comes to, when they are stood at its new one.

use std::time::{Duration, Instant};

use glam::Vec3;
use humanity_core::i18n::{add_sentence, t, tf};
use humanity_ship::home_cells::{address_words, home_words, PlotKey, RingMap};
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::starts::{HomeAnswer, TAKE_BUNK, TRANSPORT_LIST};
use humanity_systems::persistence::live_save::active_home;
use humanity_systems::persistence::SaveSlot;

use crate::engine::home_plot::{aboard, move_home, off_neighbours_ground, plot_ground_of, put_player_at};
use crate::engine::state::EngineState;
use crate::gui::pages::home_map::{plan as map_plan, plan::{Step, Told}, Ask};
use crate::gui::{GuiPage, GuiState};

/// The ring people live on, whose map the page shows.
const RING: u64 = 0;
/// An open map asks its server again this often, as often as a server tells anew which homes are lived in.
const MAP_ASKED_EVERY: Duration = Duration::from_secs(60);
/// A server that has not answered a move after this long is not going to.
const ANSWER_WITHIN: Duration = Duration::from_secs(10);

/// The home on another plot, and what its move does with the person.
#[derive(Debug)]
struct Moving {
    ship: ShipStructure,
    /// Where they arrive home from now on (Respawn).
    door: Vec3,
    /// Where they are stood now; None: they stay.
    stand_at: Option<Vec3>,
}

/// What moving the home on `ship` to the plot `to` comes to, for a person standing at `standing` (None: not
/// aboard). Err for a plot that is no home like theirs, or that the home does not fit. Pure.
fn plan(ship: &ShipStructure, to: &str, standing: Option<Vec3>) -> Result<Moving, String> {
    let (design, from) = ship.home_design().zip(ship.home_plot()).ok_or("no home stands aboard")?;
    let plot = ship.plots.iter().find(|p| p.id == to && p.kind == design.kind).ok_or_else(|| format!("{to} is no {} plot", design.kind))?;
    let door = ShipStructure::plot_spawn(plot, &design);
    let on = standing.and_then(|p| plot_ground_of(ship, p)).map(|p| p.id.as_str());
    let (leaves, comes) = (on == Some(from.id.as_str()), on == Some(to));
    let ship = ship.ship_file().assemble(design, to)?;
    let stand_at = match (leaves, comes) {
        (_, true) => Some(door),
        (true, false) => off_neighbours_ground(&ship, standing, None),
        _ => None,
    };
    Ok(Moving { ship, door, stand_at })
}

/// Do what a page or the map asked for, if it asked. Once a frame.
pub(crate) fn poll(state: &mut EngineState) {
    feed_map(&mut state.gui_state);
    let Some(to) = state.gui_state.homes.move_house.take() else { return };
    let said = match &state.gui_state.player.save_slot {
        SaveSlot::Offline => go(state, &to),
        _ => ask_server(state, &to),
    };
    if let Err(why) = said {
        tell(&mut state.gui_state, why, false);
    }
}

/// Say what asking to move came to: beside the button on the map when it was asked there, else as a notice.
fn tell(gui: &mut GuiState, words: String, yes: bool) {
    gui.homes.move_house_asked = None;
    if gui.homes.home_map.asking() {
        gui.homes.home_map.answered(words, yes);
    } else {
        gui.shell.pending_notices.push(words);
    }
}

/// `words` to somebody who just moved in, and that homes may be reset later where that is so.
fn moved_in(gui: &GuiState, mut words: String) -> String {
    if gui.homes.home_map.may_reset() {
        add_sentence(&mut words, t("home_map.may_reset_short"));
    }
    words
}

/// The map of `ring` on the page Your home and in the town square's floor, with `mine` as the person's own plot and what
/// else the ship said of homes.
fn show_map(gui: &mut GuiState, ring: &RingMap, mine: Option<&str>, said_of: &HomeAnswer) {
    let at = |n: u64| usize::try_from(n).unwrap_or(0);
    let more = |n: i64| usize::try_from(n).unwrap_or(0);
    let said = map_plan::Ring {
        ring: u32::try_from(ring.ring).unwrap_or(0),
        rows: at(ring.rows),
        cols: at(ring.cols),
        block: at(ring.block),
        along_m: ring.along_m,
        around_m: ring.around_m,
        path_m: ring.path_m,
        cross_m: ring.cross_m,
        margin_m: ring.margin_m,
        line_every: at(ring.line_every),
        squares: ring.squares.iter().map(|(row, col)| (at(*row), at(*col))).collect(),
        hall_m: ring.hall_m,
        kinds: ring.kinds.clone(),
        fixed: ring.fixed,
        written: ring.written.clone(),
    };
    let on_it = |plot: Option<&str>| plot.and_then(PlotKey::of).filter(|k| k.ring == ring.ring).and_then(|k| Some((at(k.row), at(k.column(ring.cols)?))));
    let key = mine.and_then(PlotKey::of);
    let homes = &mut gui.homes;
    // The other rings are the ship's own word: nobody can live there yet, on any server.
    let ship = gui.build.ship_structure.as_ref().map_or(&[][..], |s| &s.rings[..]);
    homes.rings = ship.iter().map(|r| if r.ring == ring.ring { ring.clone() } else { r.clone() }).collect();
    homes.rings_mine = key;
    homes.rings_unsaid = false;
    homes.homes_not_open = said_of.open == Some(false);
    homes.move_wait_until = said_of.wait_s.map(|s| Instant::now() + Duration::from_secs(u64::from(s)));
    let Some(plan) = map_plan::Plan::new(said) else { return };
    let room = said_of.room.map(|r| map_plan::Room {
        bunks: r.bunks as usize,
        bunks_free: r.bunks_free as usize,
        waiting: r.waiting as usize,
        bunk: r.bunk,
        number: r.number as usize,
    });
    let grown = said_of.new_7_days.unwrap_or_default();
    let told = Told {
        mine: on_it(mine),
        held: on_it(said_of.held_for_you.as_deref()),
        open: said_of.open,
        may_reset: said_of.may_reset,
        room,
        wait_s: u64::from(said_of.wait_s.unwrap_or(0)),
        new_7_days: map_plan::New7Days { homes: more(grown.homes), bunks: more(grown.bunks), waiting: more(grown.waiting) },
    };
    gui.homes.home_map.take(plan, told);
    gui.homes.home_map_of = Some((gui.player.save_slot.clone(), mine.map(str::to_string)));
}

/// Keep the maps true while somebody can see one, and pass on what was picked on it. Once a frame.
fn feed_map(gui: &mut GuiState) {
    match gui.homes.home_map.take_ask() {
        // Asked on the map, so there is one, and it says how many columns go round.
        Some(Ask::Home { row, col }) => gui.homes.move_house = gui.homes.home_map.columns().map(|around| PlotKey::at(RING, row as u64, col as u64, around as u64).to_string()),
        Some(Ask::Place(step)) => {
            if let Err(why) = ask_for_a_place(gui, step) {
                tell(gui, why, false);
            }
        }
        None => {}
    }
    if gui.homes.move_house_asked.is_some_and(|at| at.elapsed() > ANSWER_WITHIN) {
        tell(gui, t("where_you_live.refused_again").to_string(), false);
    }
    let slot = gui.player.save_slot.clone();
    if gui.homes.home_map_of.as_ref().is_some_and(|(of, _)| *of != slot) {
        // Another world: those were not its homes.
        gui.homes.home_map = Default::default();
        (gui.homes.rings, gui.homes.rings_mine, gui.homes.move_wait_until, gui.homes.homes_not_open) = (Vec::new(), None, None, false);
        gui.homes.rings_unsaid = false;
        (gui.homes.home_map_of, gui.homes.home_map_asked) = (None, None);
    }
    if gui.shell.active_page != GuiPage::YourHome && !gui.homes.floor_map.near {
        return;
    }
    if slot == SaveSlot::Offline {
        let Some(ship) = &gui.build.ship_structure else { return };
        let mine = ship.home_plot().map(|p| p.id.clone());
        if gui.homes.home_map_of.as_ref().is_some_and(|(_, of)| *of == mine) {
            return;
        }
        let Some(ring) = ship.rings.iter().find(|r| r.ring == RING).map(|r| r.with(mine.as_deref(), humanity_ship::home_cells::TAKEN)) else { return };
        // Your own world has a home for you, and nobody else's: every other is yours to move to at once, today. No barracks
        // to sleep in, no list, and no wait.
        show_map(gui, &ring, mine.as_deref(), &HomeAnswer { open: Some(true), ..HomeAnswer::default() });
        return;
    }
    // The ring, its towns and "You are here" are for everybody, whatever the server says of homes: the ship itself has them.
    if gui.homes.rings.is_empty() {
        gui.homes.rings = gui.build.ship_structure.as_ref().map(|s| s.rings.clone()).unwrap_or_default();
        gui.homes.rings_unsaid = true;
    }
    if gui.homes.home_map_asked.is_none_or(|at| at.elapsed() >= MAP_ASKED_EVERY) {
        let Some(ws) = gui.chat.ws_client.as_ref().filter(|w| w.is_connected() && gui.chat.ws_identified) else { return };
        ws.send(&serde_json::json!({ "type": humanity_ship::starts::HOME_REQUEST, "ring": RING }).to_string());
        gui.homes.home_map_asked = Some(Instant::now());
    }
}

/// A server's `game_home` answer, for the map and for whoever asked to move (engine/save_slot.rs
/// `on_game_message`): the map it brings is shown, and a refusal or a first home is said. A home that moved says so
/// when it has ([`go`]).
pub(crate) fn hear(gui: &mut GuiState, answer: &HomeAnswer) {
    // The server the game talks to may not be the one this world is on.
    let here = crate::gui::pages::where_you_live::server_slot(gui).is_some_and(|s| s == gui.player.save_slot);
    if let Some(map) = answer.map.as_ref().filter(|_| here) {
        show_map(gui, map, answer.plot.as_ref().map(|p| p.id.as_str()), answer);
    } else if let Some(open) = answer.open.filter(|_| here) {
        // A server that keeps its map to itself (data/server/homes.ron `map`) still says whether homes are open.
        gui.homes.homes_not_open = !open;
    }
    if gui.homes.move_house_asked.is_none() {
        return;
    }
    if let Some(why) = answer.refused {
        tell(gui, crate::gui::pages::where_you_live::refused_words(why, answer.wait_s), false);
    } else if let Some(home) = answer.plot.as_ref().filter(|_| answer.chose) {
        let mut words = tf("home_map.you_live", &[("address", &home_words(&home.id, home.number))]);
        // Said this once: somebody whose old home went while they were away has their things back.
        if let Some(went) = &answer.went {
            add_sentence(&mut words, &crate::gui::pages::where_you_live::went_words(went, true));
        }
        let words = moved_in(gui, words);
        tell(gui, words, true);
    } else if answer.gave_back {
        tell(gui, t("where_you_live.own_gave_back").to_string(), true);
    } else if gui.homes.home_map.asking_a_place() && here {
        // The page says where they stand now by itself.
        tell(gui, String::new(), true);
    }
}

/// Ask the server for a bunk, or to be put on the emergency transport list or taken off it, with the ring, so that the
/// answer brings the map as it is now.
fn ask_for_a_place(gui: &mut GuiState, step: Step) -> Result<(), String> {
    let Some(ws) = gui.chat.ws_client.as_ref().filter(|w| w.is_connected() && gui.chat.ws_identified) else {
        return Err(t("where_you_live.connect_first").to_string());
    };
    let ask = match step {
        Step::TakeBunk => serde_json::json!({ "type": TAKE_BUNK, "ring": RING }),
        Step::JoinList | Step::LeaveList => serde_json::json!({ "type": TRANSPORT_LIST, "join": step == Step::JoinList, "ring": RING }),
    };
    ws.send(&ask.to_string());
    gui.homes.move_house_asked = Some(Instant::now());
    Ok(())
}

fn ask_server(state: &mut EngineState, to: &str) -> Result<(), String> {
    let gui = &mut state.gui_state;
    let Some(ws) = gui.chat.ws_client.as_ref().filter(|w| w.is_connected() && gui.chat.ws_identified) else {
        return Err(t("where_you_live.connect_first").to_string());
    };
    // With the ring, so the answer brings its map as it is now.
    ws.send(&serde_json::json!({ "type": humanity_ship::starts::MOVE_HOME, "plot": to, "ring": RING }).to_string());
    gui.homes.move_house_asked = Some(Instant::now());
    log::info!("Moving house: asked the server");
    Ok(())
}

/// The server moved this person's home to the plot `to` (engine/save_slot.rs `on_game_message`): `slot` is
/// their save there. When it is not the one being played, its place is written into it.
pub(crate) fn on_server(state: &mut EngineState, slot: &SaveSlot, to: &str) {
    if state.gui_state.player.save_slot == *slot {
        if let Err(why) = go(state, to) {
            // The server's word stands: the next welcome builds the home there.
            log::warn!("Moving house: {why}");
            tell(&mut state.gui_state, why, false);
        }
        return;
    }
    let place = crate::engine::save_slot::place_on(state.gui_state.build.ship_structure.as_ref(), to);
    crate::engine::save_slot::write_into(slot, |save| save.ship_place = place);
}

/// Move the live home to the plot `to` and say so. Err with a sentence, and nothing moved.
fn go(state: &mut EngineState, to: &str) -> Result<(), String> {
    if active_home().ship_place.is_some_and(|p| p.plot == to) {
        return Ok(());
    }
    let standing = aboard(state).then_some(state.camera.position);
    let failed = |why: String| {
        log::warn!("Moving house: {why}");
        tf("move_home.failed", &[("address", &address_words(to))])
    };
    let plan = plan(state.gui_state.build.ship_structure.as_ref().ok_or_else(|| failed("no ship".into()))?, to, standing).map_err(failed)?;
    crate::engine::save_slot::set_ship_place(state, Some(to.to_string()));
    move_home(state, plan.ship);
    state.fps_spawn = plan.door;
    if let Some(at) = plan.stand_at {
        put_player_at(state, at);
    }
    let words = moved_in(&state.gui_state, tf("move_home.done", &[("address", &address_words(to))]));
    tell(&mut state.gui_state, words, true);
    if let Some(line) = crate::engine::household::house_moved(&mut state.gui_state, to) {
        state.gui_state.shell.pending_notices.push(line);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn at_home(plot: &str) -> ShipStructure {
        ShipStructure::load_and_assemble_shipped(&Path::new(env!("HUMANITY_REPO_ROOT")).join("data"), Some(plot)).expect("the shipped ship")
    }

    /// WHERE A PERSON STANDS WHEN THEIR HOUSE MOVES: in the street, where they are; in the house or its pod,
    /// on the street by its old door; on the ground it comes to, at its new door. The home stands on the new
    /// plot, and the old one is a neighbour's again. A park, a plot that is none and the home of a guest move nothing.
    #[test]
    fn the_house_moves_and_the_person_stays_unless_they_were_in_the_way() {
        let ship = at_home("r0-32-0");
        let corner = |id: &str| ship.plots.iter().find(|p| p.id == id).map(|p| Vec3::new(p.origin.0, p.origin.1, p.origin.2)).unwrap();
        let (old, new) = (corner("r0-32-0"), corner("r0-20-1"));
        let street = ship.zones.iter().find(|z| z.id == "commons").unwrap().origin_vec() + Vec3::new(5.0, 1.7, 5.0);

        let m = plan(&ship, "r0-20-1", Some(street)).unwrap();
        assert_eq!((m.ship.home_plot().map(|p| p.id.as_str()), m.stand_at), (Some("r0-20-1"), None));
        assert!(m.ship.neighbour_plots().any(|p| p.id == "r0-32-0"), "the old plot is a neighbour's");
        assert!(plot_ground_of(&m.ship, m.door).is_some_and(|p| p.id == "r0-20-1"), "home is there now: {:?}", m.door);

        for inside in [Vec3::new(17.0, 1.7, 30.0), Vec3::new(17.0, -16.0, 5.0)] {
            let at = plan(&ship, "r0-20-1", Some(old + inside)).unwrap().stand_at.expect("the house went from around them");
            assert!(plot_ground_of(&m.ship, at).is_none(), "on the street: {at:?}");
            assert!((at - old).length() < 90.0 && (at.y - 1.7).abs() < 0.2, "by the old door: {at:?}");
        }
        let m = plan(&ship, "r0-20-1", Some(new + Vec3::new(10.0, 1.7, 20.0))).unwrap();
        assert_eq!(m.stand_at, Some(m.door), "the house came to where they stood");
        assert_eq!(plan(&ship, "r0-20-1", None).unwrap().stand_at, None, "not aboard");

        assert!(plan(&ship, "park-r23", None).is_err() && plan(&ship, "p1", None).is_err());
        assert!(plan(&ship.put_home_away().unwrap(), "r0-20-1", None).is_err(), "a guest");
    }

    /// THE MAP ON YOUR HOME, IN YOUR OWN WORLD: nothing before the page is open; then the ship's homes with yours among
    /// them; and a home picked on it is asked for the one way in. On a server it is that server's word alone: nothing of
    /// your own world's map, whether homes can be chosen there yet, and what it says of a move stands beside the button, not
    /// in a notice.
    #[test]
    fn the_map_is_the_worlds_own_and_a_home_picked_on_it_is_asked_for() {
        let mut gui = GuiState::default();
        gui.build.ship_structure = Some(at_home("r0-32-0"));
        gui.shell.active_page = GuiPage::None;
        feed_map(&mut gui);
        assert!(!gui.homes.home_map.ready(), "nobody looks at it");
        gui.shell.active_page = GuiPage::YourHome;
        feed_map(&mut gui);
        assert!(gui.homes.home_map.ready() && gui.homes.home_map.is_open(), "your own world waits for no day");
        assert_eq!(gui.homes.home_map_of, Some((SaveSlot::Offline, Some("r0-32-0".into()))));
        gui.homes.home_map.ask_for(Ask::Home { row: 20, col: 255 });
        feed_map(&mut gui);
        assert_eq!(gui.homes.move_house.take().as_deref(), Some("r0-20-1"));
        tell(&mut gui, "done".into(), true);
        assert!(!gui.homes.home_map.asking() && gui.shell.pending_notices.is_empty(), "said beside the button");

        // The same person on a server: its homes are not these, and none show until it has said so.
        gui.profile.profile_public_key = "ab".repeat(32);
        gui.chat.connected_server_url = "https://a.example/".into();
        gui.player.save_slot = crate::gui::pages::where_you_live::server_slot(&gui).expect("a server");
        feed_map(&mut gui);
        assert!(!gui.homes.home_map.ready() && gui.homes.home_map_asked.is_none(), "not connected, so not asked");
        // The square's floor shows the ship itself meanwhile, and for good where the server keeps its map to itself: no home
        // of it is anybody's, or free.
        assert!(gui.homes.rings_unsaid && gui.homes.rings_mine.is_none() && gui.homes.rings == gui.build.ship_structure.as_ref().unwrap().rings);
        hear(&mut gui, &HomeAnswer { open: Some(false), ..Default::default() });
        assert!(gui.homes.rings_unsaid && gui.homes.homes_not_open && !gui.homes.home_map.ready());
        let ring = gui.build.ship_structure.as_ref().unwrap().rings[0].with(["r0-30-0"], humanity_ship::home_cells::TAKEN);
        let said = |open| HomeAnswer { map: Some(ring.clone()), wait_s: Some(7), open, may_reset: open == Some(true), ..Default::default() };
        hear(&mut gui, &said(None));
        assert!(gui.homes.home_map.ready() && gui.homes.home_map_of.as_ref().is_some_and(|(_, mine)| mine.is_none()), "a guest's");
        assert!(!gui.homes.rings_unsaid && gui.homes.rings[0] == ring, "the server's word is the floor's too");
        // Closed until this server says otherwise; an answer that says nothing of it changes nothing.
        for (open, stands) in [(None, false), (Some(true), true), (None, true), (Some(false), false)] {
            hear(&mut gui, &said(open));
            let map = &gui.homes.home_map;
            assert_eq!((map.is_open(), map.may_reset()), (stands, stands), "after {open:?}");
        }
        // A first home here: they read once more that homes may be reset, where the server says so.
        for may_reset in [true, false] {
            gui.homes.move_house_asked = Some(Instant::now());
            let home = humanity_ship::starts::HeldHome { id: "r0-20-1".into(), kind: "homestead".into(), start: "homestead".into(), number: Some(3) };
            let went = may_reset.then_some(humanity_ship::starts::HomeWent { days: 30, kept: 1 });
            hear(&mut gui, &HomeAnswer { plot: Some(home), chose: true, may_reset, went, ..said(Some(true)) });
            let told = gui.shell.pending_notices.pop().expect("told where they live");
            assert_eq!(told.contains("what does not fit here is kept for you"), may_reset, "and what became of their old home's things: {told}");
            assert_eq!(told.ends_with(t("home_map.may_reset_short")), may_reset, "{told}");
        }

        // A server's owner gave theirs back.
        gui.homes.move_house_asked = Some(Instant::now());
        hear(&mut gui, &HomeAnswer { gave_back: true, ..said(Some(false)) });
        assert_eq!(gui.shell.pending_notices.pop().as_deref(), Some(t("where_you_live.own_gave_back")));

        let refused = HomeAnswer { refused: Some(humanity_ship::starts::HomeRefusal::Taken), ..Default::default() };
        gui.homes.home_map.ask_for(Ask::Home { row: 30, col: 0 });
        hear(&mut gui, &refused);
        assert!(gui.homes.home_map.asking(), "not the answer to a move that was never sent");
        gui.homes.move_house_asked = Some(Instant::now());
        hear(&mut gui, &refused);
        assert!(!gui.homes.home_map.asking() && gui.homes.move_house_asked.is_none() && gui.shell.pending_notices.is_empty());
        // A bunk asked for: the answer's own numbers say it, and the next ask is not kept waiting.
        gui.homes.home_map.ask_for(Ask::Place(Step::TakeBunk));
        feed_map(&mut gui);
        assert!(!gui.homes.home_map.asking(), "not connected, and told so");
        gui.homes.home_map.ask_for(Ask::Place(Step::TakeBunk));
        gui.homes.home_map.take_ask();
        gui.homes.move_house_asked = Some(Instant::now());
        hear(&mut gui, &HomeAnswer { room: Some(humanity_ship::starts::Room { bunks: 20, bunks_free: 3, waiting: 0, bunk: true, number: 0 }), ..Default::default() });
        assert!(!gui.homes.home_map.asking() && gui.shell.pending_notices.is_empty());
        // A server that never answers: the button comes back, and says so.
        gui.homes.home_map.ask_for(Ask::Home { row: 30, col: 0 });
        gui.homes.move_house_asked = Instant::now().checked_sub(ANSWER_WITHIN * 2);
        feed_map(&mut gui);
        assert!(!gui.homes.home_map.asking() && gui.homes.move_house_asked.is_none());
    }
}
