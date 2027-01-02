//! THE STORED WORLD, READ ENTRY BY ENTRY (2026-12-24, before invite day; docs/design/ship-homes-and-logistics.md, "The
//! stored world").
//!
//! WHY. The relay keeps the shared world as one text in one row of `game_world_snapshots` and writes it over every 30
//! seconds. It was read in one go: one entry that could not be read (an infinite number is written as `null`; BUG-729
//! closed the door by which one came in) cost the whole of it. The clock began again at 0, ids were handed out twice, the
//! stores were full, the crew's meals and the ship's air forgotten, and half a minute later the fresh world stood in the
//! row, so nobody could mend it by hand either.
//!
//! NOW.
//! - Each entry is read by itself ([`StoredWorld::read`]). One that cannot be read is left out and named in the log by its
//!   number, its kind and what is wrong with it, never by a person.
//! - The clock and the count of ids stand in the row's own columns too, and are taken from there when the text says none.
//! - A start that read everything keeps a copy beside it ([`before_key`]), written after whoever was on when the server stopped has been taken
//!   out of the world, so there is nobody in it. When the newest row is no world at all, that copy is read, by the newest
//!   row's clock.
//! - Whatever could not be read is kept as it was ([`unread_key`]) before anything is written over it.
//! - The owner is told ([`Unread`]): an alert at the start, and a line in System health until the next start.
//!
//! WHOEVER ERASES THEIR ACCOUNT is taken out of every one of these rows (`Storage::erase_from_stored_worlds`).

use std::collections::HashMap;

use humanity_systems::sealing::Hole;
use humanity_systems::ship_air::AirEvent;
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use serde_json::Value;

use super::game_state::{GameEntity, GameWorld};
use crate::relay::storage::{GameWorldSnapshot, Storage};

/// The row the copy of the start before stands in.
pub fn before_key() -> String {
    format!("{}_before", GameWorld::PERSIST_KEY)
}

/// The row that could not be read, as it was, the newest one.
pub fn unread_key() -> String {
    format!("{}_unread", GameWorld::PERSIST_KEY)
}

/// What a stored world says, as far as it can be read.
#[derive(Default)]
pub struct StoredWorld {
    pub entities: HashMap<u64, GameEntity>,
    pub air_events: Vec<AirEvent>,
    pub air_holes: Vec<Hole>,
    pub game_time: f64,
    /// The date the world began, a day number; None when the text says none (the world is then on today's date).
    pub starts_on: Option<i64>,
    pub next_entity_id: u64,
    /// How many of its entries could not be read.
    pub left_out: u64,
    /// It is no world at all: only the clock and the count of ids say something.
    pub no_world: bool,
    /// It is the copy of the start before ([`load`]).
    pub older: bool,
}

/// What a start could not read, for the owner.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(tag = "what", rename_all = "snake_case")]
pub enum Unread {
    /// So many entries were left out; the rest is as it was.
    LeftOut { count: u64 },
    /// No world at all: the copy of the start before is in use.
    OlderCopy,
    /// No world at all, and no copy: the ship is as its files make it.
    StartedAnew,
}

impl StoredWorld {
    pub fn read(row: &GameWorldSnapshot) -> StoredWorld {
        let clock = if row.game_time.is_finite() { row.game_time } else { 0.0 };
        let mut world = StoredWorld { game_time: clock, next_entity_id: row.next_entity_id, ..Default::default() };
        let text: Value = serde_json::from_str(&row.snapshot_json).unwrap_or_else(|e| {
            tracing::error!("Stored world {}: it is no JSON: {e}", row.world_id);
            Value::Null
        });
        let Some(entries) = text["entities"].as_object() else {
            world.no_world = true;
            return world;
        };
        for (id, raw) in entries {
            match (id.parse::<u64>(), GameEntity::deserialize(raw)) {
                (Ok(number), Ok(entity)) => drop(world.entities.insert(number, entity)),
                (_, read) => {
                    world.left_out += 1;
                    let why = read.err().map_or("its number is none".to_string(), |e| e.to_string());
                    tracing::error!("Stored world {}: entry {id} ({}) cannot be read and is left out: {why}", row.world_id, raw["entity_type"]);
                }
            }
        }
        world.air_events = each(&text, "air_events", &mut world.left_out);
        world.air_holes = each(&text, "air_holes", &mut world.left_out);
        world.game_time = text["game_time"].as_f64().unwrap_or(clock);
        world.starts_on = text["starts_on"].as_str().and_then(humanity_core::civil_date::day_of_text);
        world.next_entity_id = world.next_entity_id.max(text["next_entity_id"].as_u64().unwrap_or(0));
        world
    }
}

/// The list `name` of a stored world, one by one.
fn each<T: DeserializeOwned>(text: &Value, name: &str, left_out: &mut u64) -> Vec<T> {
    let mut read = Vec::new();
    for raw in text[name].as_array().into_iter().flatten() {
        match T::deserialize(raw) {
            Ok(one) => read.push(one),
            Err(e) => {
                *left_out += 1;
                tracing::error!("Stored world: one of its {name} cannot be read and is left out: {e}");
            }
        }
    }
    read
}

/// What this start goes on from, and what to tell the owner. (None, None) on a server that has stored no world yet.
pub fn load(db: &Storage) -> (Option<StoredWorld>, Option<Unread>) {
    let newest = match db.load_game_world(GameWorld::PERSIST_KEY) {
        Ok(None) => return (None, None),
        Ok(Some(row)) => StoredWorld::read(&row),
        Err(e) => {
            tracing::error!("The stored world's row cannot be read: {e}");
            StoredWorld { no_world: true, ..Default::default() }
        }
    };
    if !newest.no_world && newest.left_out == 0 {
        return (Some(newest), None);
    }
    if let Err(e) = db.copy_game_world(GameWorld::PERSIST_KEY, &unread_key()) {
        tracing::error!("What could not be read of the stored world could not be kept: {e}");
    }
    if !newest.no_world {
        let count = newest.left_out;
        return (Some(newest), Some(Unread::LeftOut { count }));
    }
    let before = db.load_game_world(&before_key()).ok().flatten().map(|row| StoredWorld::read(&row));
    let Some(before) = before.filter(|b| !b.no_world) else { return (Some(newest), Some(Unread::StartedAnew)) };
    let older = StoredWorld {
        entities: before.entities,
        game_time: newest.game_time.max(before.game_time),
        starts_on: before.starts_on,
        next_entity_id: newest.next_entity_id.max(before.next_entity_id),
        older: true,
        // What had failed in the air then may be mended since, and would have been failing all the while: the ship is whole.
        ..Default::default()
    };
    (Some(older), Some(Unread::OlderCopy))
}

impl Unread {
    /// For the server's alert channels, which speak English.
    pub fn alert(&self) -> String {
        let server = std::env::var("SERVER_NAME").unwrap_or_else(|_| "HumanityOS relay".into());
        let what = match self {
            Unread::LeftOut { count } => format!("{count} of the things in the shared world could not be read at this start and were left out. The rest is as it was."),
            Unread::OlderCopy => "the shared world could not be read at this start. The copy of the start before is in use, with the clock as it was.".to_string(),
            Unread::StartedAnew => "the shared world could not be read at this start, and there was no copy of it. It started anew, with the clock as it was.".to_string(),
        };
        format!("{server}: {what} Homes, built pieces and saved progress are kept elsewhere and are not touched. What could not be read is kept in the database: game_world_snapshots, row {}.", unread_key())
    }
}

#[cfg(test)]
#[path = "stored_world_tests.rs"]
mod tests;
