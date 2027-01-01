//! A FULL SHIP AND THE HOMES OF PEOPLE WHO STAY AWAY (2026-12-24, question 19 of
//! docs/design/ship-homes-and-logistics.md). The operator: "Each home must be tied to a user key. If the key doesn't
//! respond on the chat server within a month the home slot is freed if/when the server(s) is full."
//!
//! - Nobody loses a home while any is free. Only when somebody without one asks ([`make_room`]: a join of the shared
//!   world, or a choice in "Where you live") and no home of any kind on offer is free does the server look for homes
//!   of the kind they ask for whose holder has been away longer than `away_days`; the one away longest is free for them
//!   to pick, one for each person who asks.
//! - A holder is here on any signed sign-in to this server ([`holder_here`]), and all the while they stay connected
//!   ([`run`]). Nobody who stands in the shared world loses a home.
//! - What stood on the plot is packed for them, whoever built it, and put back when they have a home of that kind again
//!   ([`settle`]); what does not fit there stays packed until it does. An admin's release and an erased account take it down for good, as before.
//! - A home whose plot left the ship, since its files changed and a park stands there now, say, goes the same way when its
//!   holder next asks ([`left_the_ship`]): what stood on it is packed, and put back on the home they get instead. So does a home on
//!   another ship this server had before.
//! - Whoever comes back is told in one sentence ([`HomeWent`], in the welcome and in `game_home`); their own game
//!   says it in their language. Each server judges for itself: no other server is asked or told.
//!
//! WHETHER HOMES ARE OPEN AT ALL (2026-12-24, question 20): while they are not, nobody is given one on any way there is, and nobody's
//! is freed for somebody else; but whoever a home is held for may have that one.
//!
//! A HOME HELD FOR ONE PERSON (2026-12-24; the operator: "I want to be the first home in the list closest to the town hall"): the server's
//! owner names a home and whose it is ([`HeldFor`]). It is the first given to that person, and to nobody else, by a choice or a
//! move, while homes are not open too, on a full ship or not, however long they stay away; to the rest it reads as lived in. Whoever lives
//! on it when it is named keeps it.
//!
//! A NUMBER KEPT ASIDE (the operator, 2026-12-24, gives homes away as gifts and prizes, by number: 69, 420): the owner lists home numbers that
//! go to nobody, on any ring, until they hold that home for a person or take its number off the list. The map says "kept for a prize". And
//! one nobody is ever given (`never`): the hens'.
//!
//! OPENING DAY ([`numbers_stay`]): once homes are open, the order they are counted in is written down, and no home's number changes again,
//! whatever is rebuilt. Before that day an owner can let every home go and start over ([`start_over`]).
//!
//! The settings: data/server/homes.ron and Server Settings (`Rules`). What is kept, and for how long: storage/homes_away.rs.
//! Every function here that takes `world` is called with the game world's write lock held, as every claim is.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

use humanity_ship::home_cells::{self, RingMap};
use humanity_ship::ship_structure::ShipPlots;
use humanity_ship::starts::{HomeRefusal, HomeWent};
use serde::{Deserialize, Serialize};

use crate::relay::handlers::game_state::{is_this_ship, start_of_kind, GameWorld, JoinHome};
use crate::relay::handlers::shared_build;
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;
use crate::relay::storage::homes_away::today;
use crate::relay::storage::{plot_owner_id, Storage, StoredPiece};

/// Whether people may have a home yet, whether the map of them is shown, how long the homes of people who stay away are
/// kept, and which homes are not for just anybody (data/server/homes.ron).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub open: bool,
    /// People are told where they pick a home that homes may be reset later ([`start_over`]).
    pub may_reset: bool,
    pub map: bool,
    pub away_days: u32,
    pub held: Vec<HeldFor>,
    /// Home numbers kept aside on every ring, for the owner to give.
    pub aside: Vec<u32>,
    /// Home numbers nobody is ever given, on every ring.
    pub never: Vec<u32>,
}

/// A home of the ship held for one person.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HeldFor {
    /// Which: its number, with its ring's when that is not the first, or its address (`ShipPlots::home_named`).
    pub home: String,
    /// Whose: their `did:hum:` id, or their public key.
    pub person: String,
}

impl HeldFor {
    /// The id a plot of theirs is held under.
    pub fn owner(&self) -> String {
        let person = self.person.trim();
        if person.starts_with("did:hum:") { person.to_string() } else { plot_owner_id(person) }
    }
}

impl OwnerRules for Rules {
    const REL: &'static str = "server/homes.ron";
    const KEY: &'static str = "homes";

    fn in_range(self) -> Rules {
        Rules { away_days: self.away_days.min(3650), ..self }
    }
}

/// How often it looks at who is connected.
const LOOK_EVERY: Duration = Duration::from_secs(3600);

/// The person with `key` signed in, or a connection of theirs closed: they are here today.
pub fn holder_here(state: &RelayState, key: &str) {
    if let Err(e) = state.db.home_holder_here(&plot_owner_id(key), today()) {
        tracing::warn!("Game: could not note that a home's holder is here: {e}");
    }
}

/// The days go by (`Storage::home_days_pass`), and whoever is connected is here. Once before this server takes
/// connections, then every hour.
pub async fn days_pass(state: &RelayState) {
    let here: Vec<String> = state.live_conns.read().await.sockets.keys().map(|key| plot_owner_id(key)).collect();
    if let Err(e) = state.db.home_days_pass(today(), &here) {
        tracing::warn!("Game: could not count the day for the homes on the ship: {e}");
    }
}

pub async fn run(state: Arc<RelayState>) {
    loop {
        tokio::time::sleep(LOOK_EVERY).await;
        days_pass(&state).await;
    }
}

/// Why a home is not for just anybody.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Back {
    /// Held for one person: the id their plot is held under.
    For(String),
    /// Kept aside, to give away.
    Aside,
    /// Nobody is ever given it.
    Never,
}

/// Every home that is not for just anybody, by its plot's id, one nobody can live in yet too. Of two rows for one home the first
/// holds; one that names no home of this ship holds nothing.
pub fn kept_back(world: &GameWorld, rules: &Rules) -> HashMap<String, Back> {
    let ship = &world.ship_plots;
    let mut back = HashMap::new();
    let of = |numbers: &[u32]| numbers.iter().flat_map(|&n| ship.homes_numbered(n)).collect::<Vec<_>>();
    for plot in of(&rules.never) {
        back.insert(plot, Back::Never);
    }
    for h in &rules.held {
        if let Some((_, _, plot)) = ship.home_named(&h.home) {
            back.entry(plot.to_string()).or_insert_with(|| Back::For(h.owner()));
        }
    }
    for plot in of(&rules.aside) {
        back.entry(plot).or_insert(Back::Aside);
    }
    back
}

/// The home held for the person with `key` that they do not live in, by its plot's id: None for none, for one nobody can live in yet, and while
/// somebody lives there.
pub fn held_for(world: &GameWorld, db: &Storage, rules: &Rules, key: &str) -> Option<String> {
    let me = Back::For(plot_owner_id(key));
    let home = kept_back(world, rules).into_iter().find(|(_, b)| *b == me)?.0;
    let lived_in = db.plot_holder(&world.ship_plots.ship_id, &home).inspect_err(|e| tracing::warn!("Game: could not read who lives in a held home: {e}"));
    world.ship_plots.plot(&home).filter(|_| matches!(lived_in, Ok(None)))?;
    Some(home)
}

/// Why the person with `key` cannot have the home `plot`, whether or not somebody lives there: homes are not open yet, or it is not for
/// them. None: they can.
pub fn refusal(world: &GameWorld, db: &Storage, key: &str, plot: &str) -> Option<HomeRefusal> {
    let rules = Rules::load(db);
    match kept_back(world, &rules).get(plot) {
        Some(Back::For(who)) if *who == plot_owner_id(key) => None,
        _ if !rules.open => Some(HomeRefusal::NotOpen),
        Some(_) => Some(HomeRefusal::Taken),
        None => None,
    }
}

/// The homes of `kind` that may go to the person with `key`, in the order they are given: the one held for them, then, once homes are
/// open, the rest as `GameWorld::plot_ids_of_kind` has them, without the ones kept back.
pub fn homes_for<'a>(world: &'a GameWorld, db: &Storage, kind: &str, key: &str) -> Vec<&'a str> {
    let rules = Rules::load(db);
    let (back, me) = (kept_back(world, &rules), Back::For(plot_owner_id(key)));
    // (A ring has 16,005 homes, and each is looked up once.)
    let (mut mine, mut rest) = (Vec::new(), Vec::new());
    for id in world.plot_ids_of_kind(kind) {
        match back.get(id) {
            Some(b) if *b == me => mine.push(id),
            None if rules.open => rest.push(id),
            _ => {}
        }
    }
    mine.append(&mut rest);
    mine
}

/// The ring `map` as the person with `key` sees it, None for anybody at all: a home somebody lives in (`lived_in`) or that is held for
/// somebody else is taken, and never whose; one kept aside or never given says so.
pub fn shown<'a>(world: &GameWorld, rules: &Rules, map: &RingMap, lived_in: impl IntoIterator<Item = &'a str>, key: Option<&str>) -> RingMap {
    let (back, me) = (kept_back(world, rules), key.map(plot_owner_id));
    let which = |what: fn(&Back) -> bool| back.iter().filter(move |(_, b)| what(b)).map(|(plot, _)| plot.as_str());
    let others = back.iter().filter(|(_, b)| matches!(b, Back::For(who) if Some(who) != me.as_ref())).map(|(plot, _)| plot.as_str());
    map.with(lived_in, home_cells::TAKEN).with(others, home_cells::TAKEN).with(which(|b| *b == Back::Aside), home_cells::PRIZE).with(which(|b| *b == Back::Never), home_cells::NEVER)
}

/// Where the order of the homes is kept once it is written down (`Storage::set_state`).
const NUMBERS: &str = "home_numbers";

/// THE HOMES' NUMBERS STAY FROM THE DAY HOMES ARE OPEN (the Orchestrator, 2026-12-24: "write the order down once, on opening day, and
/// read it from then on"): the first time homes are found open their order is written down, and from then on it is read. Called when the
/// server starts, when its owner changes a setting, and when the map is told anew, for the file can be changed by hand.
pub fn numbers_stay(world: &mut GameWorld, db: &Storage) {
    if world.ship_plots.rings.is_empty() || world.ship_plots.rings.iter().all(|m| m.fixed) {
        return;
    }
    let kept = match db.get_state(NUMBERS) {
        Ok(kept) => kept,
        Err(e) => return tracing::warn!("Game: could not read the homes' numbers: {e}; they are counted anew until it can be read"),
    };
    let text = match kept {
        Some(text) => text,
        None if Rules::load(db).open => {
            let text = world.ship_plots.numbers_text();
            if let Err(e) = db.set_state(NUMBERS, &text) {
                return tracing::error!("Game: could not write down the homes' numbers: {e}");
            }
            tracing::info!("Game: homes are open, and their numbers are written down");
            text
        }
        None => return,
    };
    // A ship of its own from here on: whoever goes by the old one sees that it is another (`Ground::is_of`).
    Arc::make_mut(&mut world.ship_plots).write_down(&text);
}

/// EVERY HOME ON THE SHIP GOES, but the one lived in by the person it is held for (the operator, 2026-12-24: "all homes are unclaimed except
/// mine"), and the numbers are counted anew. What stood on one is packed for whoever lived there, for their next home. Somebody in the world now
/// keeps theirs. How many went, and how many are in the world.
pub fn start_over(state: &RelayState, world: &mut GameWorld) -> Result<(usize, usize), rusqlite::Error> {
    let (db, ship) = (&state.db, world.ship_plots.ship_id.clone());
    db.clear_state(NUMBERS)?;
    Arc::make_mut(&mut world.ship_plots).count_anew();
    let back = kept_back(world, &Rules::load(db));
    let (mut went, mut here) = (0, 0);
    for (was, plot, owner) in db.all_homes()? {
        if was == ship && back.get(&plot) == Some(&Back::For(owner.clone())) {
            continue;
        }
        if world.plot_holder_in_world(&owner) {
            here += 1;
            continue;
        }
        let frame = shared_build::plot_frame_id(&plot);
        db.home_left_behind(&was, &ship, &plot, &frame, &owner)?;
        if was == ship {
            shared_build::forget_frame(state, world, &frame);
        }
        went += 1;
    }
    world.lived_in.read_again();
    Ok((went, here))
}

/// How many homes of each kind on offer the person with `key`, without one, can have now, as (start id, how many), in the starts
/// file's order: the free ones, and, when there is none of any kind, the ones that would go to whoever asks. While homes are not
/// open, only the one held for them. Counts, never whose.
pub fn to_be_had(world: &GameWorld, db: &Storage, key: &str) -> Vec<(String, u32)> {
    let kinds: Vec<(&str, &str)> = world.starts.offered().map(|s| (s.id.as_str(), s.plot_kind.as_str())).collect();
    let rules = Rules::load(db);
    let count = || -> Result<Vec<(String, u32)>, rusqlite::Error> {
        let free = kinds.iter().map(|(id, kind)| Ok((id.to_string(), free_of(world, db, kind, key)?))).collect::<Result<Vec<_>, rusqlite::Error>>()?;
        if !rules.open || free.iter().any(|(_, n)| *n > 0) {
            return Ok(free);
        }
        kinds.iter().map(|(id, kind)| Ok((id.to_string(), away(world, db, kind, rules.away_days)?.len() as u32))).collect()
    };
    count().unwrap_or_else(|e| {
        tracing::warn!("Game: could not count the free homes: {e}");
        kinds.iter().map(|(id, _)| (id.to_string(), 0)).collect()
    })
}

fn free_of(world: &GameWorld, db: &Storage, kind: &str, key: &str) -> Result<u32, rusqlite::Error> {
    db.free_of(&world.ship_plots.ship_id, &homes_for(world, db, kind, key))
}

/// The homes of `kind` whose holders have been away longer than `days` and are not in the world, the longest away
/// first, each with its holder. Never one held for somebody, nor one whose number is kept aside.
fn away(world: &GameWorld, db: &Storage, kind: &str, days: u32) -> Result<Vec<(String, String)>, rusqlite::Error> {
    if days == 0 {
        return Ok(Vec::new());
    }
    let mut away = db.homes_away(&world.ship_plots.ship_id, &world.plot_ids_of_kind(kind), today() - i64::from(days))?;
    if !away.is_empty() {
        let back = kept_back(world, &Rules::load(db));
        away.retain(|(plot, _)| !back.contains_key(plot));
        let here: HashSet<String> = world.everybody().map(plot_owner_id).collect();
        away.retain(|(_, holder)| !here.contains(holder));
    }
    Ok(away)
}

/// Somebody (`key`) asks for a home on a plot of `kind`. When they hold none and no home is free, the one of that kind
/// whose holder has been away longest is freed for them. A database that cannot say who holds what frees nothing.
pub fn make_room(state: &RelayState, world: &mut GameWorld, key: &str, kind: &str) {
    if let Err(e) = try_make_room(state, world, key, kind) {
        tracing::warn!("Game: could not look for a home to give: {e}; none was freed");
    }
}

/// A plot the person with `key` holds is none of this ship's, for its files changed or this server had another ship then: it is given back,
/// everything that stood on it is packed for them, and `went` says so until they have a home again.
fn left_the_ship(db: &Storage, ship: &ShipPlots, key: &str) -> Result<(), rusqlite::Error> {
    let owner = plot_owner_id(key);
    for (was, plot) in db.homes_of(&owner)? {
        if was == ship.ship_id && ship.plot(&plot).is_some() {
            continue;
        }
        let packed = db.home_left_behind(&was, &ship.ship_id, &plot, &shared_build::plot_frame_id(&plot), &owner)?;
        tracing::info!("Game: plot {plot} of {was} is not of this ship: its holder gets another home, {packed} piece(s) packed");
    }
    Ok(())
}

fn try_make_room(state: &RelayState, world: &mut GameWorld, key: &str, kind: &str) -> Result<(), rusqlite::Error> {
    let (db, ship) = (&state.db, world.ship_plots.ship_id.clone());
    if !world.ship_plots.ship_hash.is_empty() {
        left_the_ship(db, &world.ship_plots, key)?;
    }
    if world.ship_plots.ship_hash.is_empty() || !Rules::load(db).open || db.held_by(&ship, &plot_owner_id(key))?.is_some_and(|plot| world.ship_plots.plot(&plot).is_some()) {
        return Ok(());
    }
    // Fewer homes held than there are to give: one is free, whichever they are, and nobody has to look which.
    let held = db.count_held(&ship)?;
    for start in world.starts.offered() {
        if homes_for(world, db, &start.plot_kind, key).len() as u32 > held || free_of(world, db, &start.plot_kind, key)? > 0 {
            return Ok(());
        }
    }
    let days = Rules::load(db).away_days;
    for (plot, holder) in away(world, db, kind, days)? {
        let frame = shared_build::plot_frame_id(&plot);
        // None: they signed in this very moment, so the next one goes.
        if let Some(packed) = db.let_home_go(&ship, &plot, &frame, &holder, kind, days, today() - i64::from(days))? {
            shared_build::forget_frame(state, world, &frame);
            world.lived_in.read_again();
            // No key beside a plot id: the log would say who lives where (increment 6 plan 3.11).
            tracing::info!("Game: the ship is full, and the holder of plot {plot} has been away more than {days} days: it goes to somebody who asks, {packed} piece(s) packed");
            return Ok(());
        }
    }
    Ok(())
}

/// Before a join (`GameWorld::assign_home`): somebody whose home went while they were away asks for one of the kind they had, and on a
/// full ship there is one for them to pick when a home there stands empty.
pub fn before_join(state: &RelayState, world: &mut GameWorld, key: &str, join: &mut JoinHome) {
    if !is_this_ship(&world.ship_plots, join) {
        return;
    }
    if let Some(gone) = let_go(&state.db, &world.ship_plots, key).filter(|gone| !gone.kind.is_empty()) {
        join.start = Some(start_of_kind(&world.starts, &gone.kind));
    }
    let kind = world.start_asked(join).plot_kind.clone();
    make_room(state, world, key, &kind);
}

/// Tests: the person with `key` picks the first home of the kind `join` asks for, as on a server's card (home_plots.rs `answer_home`), and
/// comes in. Whoever holds one keeps it, and one naming no ship picks none.
#[cfg(test)]
pub fn picks_and_joins(world: &GameWorld, db: &Storage, key: &str, join: &JoinHome) -> crate::relay::handlers::game_state::HomeAssignment {
    let ship = &world.ship_plots;
    if is_this_ship(ship, join) {
        let all: Vec<&str> = ship.plots.iter().map(|p| p.id.as_str()).collect();
        db.claim_plot(&ship.ship_id, &plot_owner_id(key), &all, &homes_for(world, db, &world.start_asked(join).plot_kind, key)).unwrap();
    }
    world.assign_home(db, key, join)
}

fn let_go(db: &Storage, ship: &ShipPlots, key: &str) -> Option<crate::relay::storage::homes_away::LetGo> {
    db.home_let_go(&ship.ship_id, &plot_owner_id(key)).unwrap_or_else(|e| {
        tracing::warn!("Game: could not read whether a home went to somebody else: {e}");
        None
    })
}

/// What the person with `key` is told of a home that went while they were away, None when none did.
pub fn went(db: &Storage, ship: &ShipPlots, key: &str) -> Option<HomeWent> {
    let gone = let_go(db, ship, key)?;
    let kept = db.packed_pieces(&ship.ship_id, &plot_owner_id(key)).map_or(0, |p| p.len() as u32);
    Some(HomeWent { days: gone.days, kept })
}

/// The person with `key` has `plot` now, or is a guest: what is packed for them goes back up on a home of the kind it
/// stood on. What to tell them of the home that went, None when none did; told once a home is theirs, and every time
/// until then.
pub fn settle(state: &RelayState, world: &mut GameWorld, key: &str, plot: Option<&str>) -> Option<HomeWent> {
    if let Some(plot) = plot {
        if let Err(e) = put_back(state, world, key, plot) {
            tracing::error!("Game: what was packed for the holder of plot {plot} could not be put back: {e}; it stays packed");
        }
    }
    let told = went(&state.db, &world.ship_plots, key)?;
    if plot.is_some() {
        if let Err(e) = state.db.home_found(&world.ship_plots.ship_id, &plot_owner_id(key)) {
            tracing::warn!("Game: could not note that somebody has a home again: {e}");
        }
    }
    Some(told)
}

fn put_back(state: &RelayState, world: &mut GameWorld, key: &str, plot: &str) -> Result<(), rusqlite::Error> {
    let ship = world.ship_plots.ship_id.clone();
    let packed = state.db.packed_pieces(&ship, &plot_owner_id(key))?;
    let Some(kind) = world.ship_plots.plot(plot).map(|p| p.kind.clone()).filter(|_| !packed.is_empty()) else { return Ok(()) };
    let stood_on_one: HashSet<String> = world.plot_ids_of_kind(&kind).into_iter().map(shared_build::plot_frame_id).collect();
    let frame = shared_build::plot_frame_id(plot);
    // One whose plot left the ship stood on nobody can say what kind any more: it goes up if it fits.
    let left = |frame: &str| shared_build::plot_of_frame(frame).is_some_and(|id| world.ship_plots.plot(id).is_none());
    let fitting: Vec<StoredPiece> = packed.into_iter().filter(|p| stood_on_one.contains(&p.frame) || left(&p.frame)).collect();
    let fitting = shared_build::that_fit(world, &frame, &fitting);
    state.db.unpack_pieces(&fitting)?;
    if !fitting.is_empty() {
        tracing::info!("Game: {} piece(s) packed for the holder of plot {plot} stand on it again", fitting.len());
    }
    shared_build::put_up(state, world, &frame, fitting);
    Ok(())
}

#[cfg(test)]
#[path = "homes_away_tests.rs"]
mod tests;
