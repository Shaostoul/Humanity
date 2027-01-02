//! How many connections this server has room for: it works that out by itself, and the owner can fix the number instead
//! (operator, 2026-12-26: "Yes, make it automatic", and "Once it figures out what the hardware can handle then the server
//! own could be like I want this number."). docs/design/flood-defense.md, section 24.
//!
//! Every second: everybody who is connected now, and as many more as fit in the memory that is still free, less what is
//! kept free for everything else the computer does. Somebody who has just come takes little and more later, so everybody
//! counts with what a person ends up taking (server-config.json), and with what they really take where that is more: they
//! leave less free memory then, and the next look finds less room. The other thing that ends is how many files the system
//! lets the server have open, since each connection is one.
//!
//! What the number does, and the owner's own number in its place: flood.rs (`Flood::most`).

use std::sync::Arc;
use std::time::Duration;

use humanity_core::memory::Memory;
use serde::Serialize;

use super::relay::RelayState;

/// So many get in however little memory is free (25 MB): a few friends on a computer that is busy with something else.
const ALWAYS: usize = 50;
/// Where the computer does not say what is free.
const NOT_KNOWN: usize = 500;
/// And where it does not say how much memory it has at all.
const MEMORY_NOT_KNOWN_MB: u64 = 2048;
/// Open files the server needs for itself: its database, its log, the data it reads, the owner's door.
const OWN_FILES: usize = 300;

/// So much may always wait for somebody whose connection is slow, in bytes.
const LEAST_WAITING: usize = 32 << 10;

/// What ends the room.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum By {
    Memory,
    OpenFiles,
    NotKnown,
}

/// The connections there is room for, those there are included, and what ends it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Found {
    pub places: usize,
    pub by: By,
}

impl Default for Found {
    fn default() -> Self {
        Found { places: NOT_KNOWN, by: By::NotKnown }
    }
}

/// The numbers of data/server-config.json that this goes by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rules {
    /// `memory_a_person_mb`
    pub a_person_mb: f64,
    /// `memory_kept_free_mb`: on a computer with less than four times that, a quarter of its memory.
    pub kept_free_mb: u64,
    /// `memory_for_pieces_percent`
    pub pieces_percent: f64,
}

impl Rules {
    pub fn of(config: &serde_json::Value) -> Rules {
        Rules {
            a_person_mb: config["memory_a_person_mb"].as_f64().unwrap_or(0.5).max(0.01),
            kept_free_mb: config["memory_kept_free_mb"].as_u64().unwrap_or(1024),
            pieces_percent: config["memory_for_pieces_percent"].as_f64().unwrap_or(5.0).clamp(0.0, 50.0),
        }
    }

    /// How many building pieces people may keep on the ship: this share of the computer's `total_mb` of memory, a kilobyte for each, which
    /// holds the piece, where to find it, and its row on the way to the disk. Until 2027-01-01 it was 4,096 on any computer.
    pub fn pieces(&self, total_mb: Option<u64>) -> usize {
        (total_mb.unwrap_or(MEMORY_NOT_KNOWN_MB) as f64 * self.pieces_percent / 100.0 * 1024.0) as usize
    }
}

/// The room with `connected` here, this memory, `own_mb` of it the server's, and at most `files` open files.
fn found(connected: usize, memory: Option<Memory>, own_mb: u64, files: Option<usize>, rules: Rules) -> Found {
    let by_memory = memory.map(|m| {
        let free = m.free_mb.saturating_sub(rules.kept_free_mb.min(m.total_mb / 4)) as f64;
        // What those who are here have not taken yet: they still will.
        let to_come = (connected as f64 * rules.a_person_mb - own_mb as f64).max(0.0);
        (connected as f64 + (free - to_come) / rules.a_person_mb).max(ALWAYS as f64) as usize
    });
    // The flood defense holds up to one and a half sockets a place while many come and go at once (`Flood::live_ceiling`).
    let by_files = files.map(|f| (f.saturating_sub(OWN_FILES) * 5 / 8).max(1));
    let (places, by) = match (by_memory.unwrap_or(NOT_KNOWN), by_files) {
        (memory, Some(files)) if files < memory => (files, By::OpenFiles),
        (memory, _) => (memory, if by_memory.is_some() { By::Memory } else { By::NotKnown }),
    };
    Found { places, by }
}

/// What may wait for each connection that is slow, in bytes (post.rs; never more than `waiting_mb`): half of the memory that is
/// free, shared among everybody here. As it fills, less is free and each share shrinks, so all that waits together never takes
/// more than a third of what was free. Without it a crowd that is in and stops reading could take all of it, which no door
/// can help any more: with thousands here, 2 MB for each is more than the server has.
fn may_wait(connected: usize, free_mb: u64) -> usize {
    (((free_mb << 20) / 2) as usize / connected.max(1)).max(LEAST_WAITING)
}

/// `n` in two figures, rounded down: 4,137 is 4,100. The room is an estimate, and it shows as one.
pub fn about(n: usize) -> usize {
    let mut unit = 1;
    while n / unit >= 100 {
        unit *= 10;
    }
    n / unit * unit
}

/// How many files the system lets this program have open; None where nothing sets such an end (Windows), or it does not say.
fn open_files() -> Option<usize> {
    let limits = std::fs::read_to_string("/proc/self/limits").ok()?;
    limits.lines().find_map(|l| l.strip_prefix("Max open files"))?.split_whitespace().next()?.parse().ok()
}

/// Look once, and go by it from here on.
pub fn look(state: &RelayState) -> Found {
    let (connected, memory) = (state.flood.connected(), humanity_core::memory::now());
    let room = found(connected, memory, humanity_core::memory::own_mb(), open_files(), state.connection_rules);
    state.flood.found(room);
    if let Some(m) = memory {
        state.broadcast_tx.may_wait(may_wait(connected, m.free_mb));
    }
    room
}

/// The first look, before anybody can connect, and one every second.
pub fn watch(state: Arc<RelayState>) {
    let first = look(&state);
    tracing::info!("Connections: room for about {} at once ({:?}); the owner's own number: {}", first.places, first.by, state.flood.settings().connections);
    tokio::spawn(async move {
        let mut second = tokio::time::interval(Duration::from_secs(1));
        loop {
            second.tick().await;
            look(&state);
        }
    });
}

/// Each seen red once with its own fault, 2026-12-26.
#[cfg(test)]
mod tests {
    use super::*;

    const RULES: Rules = Rules { a_person_mb: 1.0, kept_free_mb: 1024, pieces_percent: 5.0 };

    fn memory(total_mb: u64, free_mb: u64) -> Option<Memory> {
        Some(Memory { total_mb, free_mb })
    }

    /// The live server as it was on 2026-12-26, a small computer, one that is short of memory, and one that does not say.
    #[test]
    fn the_room_is_what_the_free_memory_holds() {
        let room = |connected, memory, files| found(connected, memory, 0, files, RULES);
        assert_eq!(room(0, memory(5931, 5054), Some(65_536)), Found { places: 4_030, by: By::Memory });
        assert_eq!(room(0, memory(1000, 700), None), Found { places: 450, by: By::Memory }, "a quarter of a small computer is kept free");
        assert_eq!(room(3, memory(32_000, 900), None), Found { places: 50, by: By::Memory }, "a few friends always");
        assert_eq!(room(0, None, None), Found { places: 500, by: By::NotKnown });
        assert_eq!(room(0, memory(64_000, 60_000), Some(1024)), Found { places: 452, by: By::OpenFiles }, "each connection is an open file");
    }

    /// People who take more than a person was thought to leave less room, until nobody new fits.
    #[test]
    fn a_wrong_guess_puts_itself_right() {
        // Three times as much: 4,000 MB hold 1,333 of them.
        let room = |here: u64| found(here as usize, memory(6000, 5024 - here * 3), here * 3, None, RULES).places as u64;
        let mut here = 0;
        while here < room(here) {
            here += 10;
        }
        assert!((1_320..=1_340).contains(&here), "{here}");
    }

    /// WHOEVER HAS JUST COME IS COUNTED WITH WHAT THEY WILL TAKE. A crowd arrives faster than it grows: each takes a tenth at
    /// first. In the crowds of 2026-12-26 the memory that is kept free was used up after everybody was in, for that reason.
    #[test]
    fn a_crowd_that_has_just_come_still_has_room_to_grow() {
        let room = |here: u64, own: u64| found(here as usize, memory(6000, 5024 - own), own, None, RULES).places as u64;
        let mut here = 0;
        while here < room(here, here / 10) {
            here += 10;
        }
        assert_eq!(here, 4_000);
        assert_eq!(5024 - here, 1024, "all of them grown: what is kept free still is");
        assert_eq!(room(here, here), 4_000);
    }

    /// Four thousand people stop reading at once, on a server with 5,000 MB free: what waits for them ends at a third of that. A
    /// few of them on the same server have their whole two megabytes.
    #[test]
    fn what_waits_for_slow_connections_never_takes_the_memory() {
        let mut waiting: u64 = 0;
        for _ in 0..600 {
            let share = may_wait(4_000, 5_000 - waiting) as u64;
            waiting = (waiting + 100).min((share * 4_000) >> 20);
        }
        assert!((1_500..=1_700).contains(&waiting), "{waiting} MB");
        assert!(may_wait(200, 5_000) > 2 << 20);
        assert_eq!(may_wait(4_000, 0), LEAST_WAITING);
    }

    /// A bigger computer holds more of what people build: our small server, one for a full ship, and one that does not say.
    #[test]
    fn the_ship_holds_as_many_pieces_as_the_computer_has_room_for() {
        assert_eq!([Some(4096), Some(32 << 10), None].map(|mb| RULES.pieces(mb)), [209_715, 1_677_721, 104_857]);
    }

    /// The file that ships sets the numbers, and no fixed one is left in it.
    #[test]
    fn the_shipped_file_leaves_the_number_to_the_server() {
        let text = std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/server-config.json")).unwrap();
        let config: serde_json::Value = serde_json::from_str(&text).unwrap();
        assert!(["memory_a_person_mb", "memory_kept_free_mb", "memory_for_pieces_percent"].iter().all(|name| config[*name].is_number()));
        assert_eq!(Rules::of(&config), Rules { a_person_mb: 0.5, kept_free_mb: 1024, pieces_percent: 5.0 });
        assert!(config.get("max_connections").is_none(), "the owner fixes it in Server Settings");
    }

    #[test]
    fn a_number_is_shown_in_two_figures() {
        assert_eq!([about(7), about(99), about(101), about(4_137), about(40_772)], [7, 99, 100, 4_100, 40_000]);
    }
}
