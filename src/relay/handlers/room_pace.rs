//! A ROOM AS FAST AS PEOPLE CAN READ (2027-01-01, docs/design/flood-defense.md section 27).
//!
//! Every line goes to everybody who is connected, so what a room costs the server grows with the square of its people: with 32,000
//! aboard and one in a hundred of them writing, 25 lines a second and over 2 Gbit/s, more than all their steps, for a room that runs
//! past too fast for anybody. So chat has a share of the line to the internet (data/server-config.json `chat_mbit`). While the lines
//! fit into it, which on a server with a few hundred people they always do, everybody has every line, as ever. Past it a room's lines
//! go to everybody at the pace that fits, and never slower than [`READABLE`]. A line past that goes only to who wrote it, whom it names and
//! whom it answers; everybody else is told how many there were ([`RelayMessage::RoomMore`]). None is lost: each is kept like any
//! other, and whoever opens the room reads them all.
//!
//! "Somebody is typing" has no such floor: once there is no room for it, nobody is told.

use crate::relay::relay::{RelayMessage, RelayState};
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

/// So many lines a second of one room always go to everybody: about as many as somebody can follow.
const READABLE: f64 = 2.0;
/// What a line is on its way to one person, in bytes (measured 2027-01-01: 333).
const LINE_BYTES: f64 = 350.0;
/// A room that was quiet may be as far ahead of its pace as it writes in this long, seconds.
const AHEAD_S: f64 = 15.0;
/// How often people are told how many lines there were beside those they see.
const TOLD_EVERY: Duration = Duration::from_secs(10);
/// The room that stands for "somebody is typing", which names none. No room's id has a space.
const TYPING: &str = "is typing";

struct Room {
    /// How many more may go to everybody at this moment.
    may: f64,
    at: Instant,
    held_back: u32,
    told: Instant,
}

pub struct RoomPace {
    mbit: f64,
    rooms: Mutex<HashMap<String, Room>>,
}

impl RoomPace {
    pub fn of(config: &serde_json::Value) -> RoomPace {
        RoomPace { mbit: config["chat_mbit"].as_f64().unwrap_or(20.0).max(0.0), rooms: Mutex::default() }
    }

    /// How many lines a second fit, with so many people to send each to.
    fn fits(&self, people: usize) -> f64 {
        self.mbit * 125_000.0 / LINE_BYTES / people.max(1) as f64
    }

    /// Whether the next of `room` goes to everybody, at `a_second`.
    fn goes(&self, room: &str, a_second: f64, now: Instant) -> bool {
        let mut rooms = self.rooms.lock().unwrap_or_else(PoisonError::into_inner);
        let most = (a_second * AHEAD_S).max(1.0);
        let r = rooms.entry(room.to_string()).or_insert(Room { may: most, at: now, held_back: 0, told: now });
        r.may = (r.may + now.saturating_duration_since(r.at).as_secs_f64() * a_second).min(most);
        r.at = now;
        if r.may < 1.0 {
            r.held_back += 1;
            return false;
        }
        r.may -= 1.0;
        true
    }

    fn line(&self, room: &str, people: usize, now: Instant) -> bool {
        self.goes(room, self.fits(people).max(READABLE), now)
    }

    /// Whether everybody is told that somebody is typing.
    pub fn typing(&self, people: usize, now: Instant) -> bool {
        self.goes(TYPING, self.fits(people) / 4.0, now)
    }

    /// The rooms whose people are to be told now how many lines they did not see. Rooms that are quiet again are forgotten.
    fn to_tell(&self, now: Instant) -> Vec<(String, u32)> {
        let mut rooms = self.rooms.lock().unwrap_or_else(PoisonError::into_inner);
        let mut all = Vec::new();
        rooms.retain(|name, r| {
            if r.held_back > 0 && name != TYPING && now.saturating_duration_since(r.told) >= TOLD_EVERY {
                all.push((name.clone(), std::mem::take(&mut r.held_back)));
                r.told = now;
            }
            (r.held_back > 0 && name != TYPING) || now.saturating_duration_since(r.at).as_secs_f64() < AHEAD_S
        });
        all
    }
}

/// A line of `room`, kept already, goes out: to everybody, or past the room's pace to `theirs`, the people it is about, and to whomever
/// its `words` name.
pub fn say(state: &RelayState, room: &str, line: RelayMessage, words: &str, theirs: &[&str]) {
    let line = if state.room_pace.line(room, state.flood.connected(), Instant::now()) {
        line
    } else {
        let mut to: HashSet<String> = theirs.iter().map(|key| key.to_string()).collect();
        to.extend(super::names::mentioned(state, words));
        RelayMessage::LineFor { to: Arc::new(to), line: Box::new(line) }
    };
    let _ = state.broadcast_tx.send(line);
}

/// Every second: whoever is due is told how many lines there were.
pub async fn run(state: Arc<RelayState>) {
    let mut second = tokio::time::interval(Duration::from_secs(1));
    loop {
        second.tick().await;
        for (channel, count) in state.room_pace.to_tell(Instant::now()) {
            let _ = state.broadcast_tx.send(RelayMessage::RoomMore { channel, count });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::storage::Storage;

    fn pace(mbit: u32) -> RoomPace {
        RoomPace::of(&serde_json::json!({ "chat_mbit": mbit }))
    }

    /// Of `a_second` lines a second for a minute, how many go to everybody, and how many people are told of.
    fn a_minute(pace: &RoomPace, people: usize, a_second: u32) -> (u32, u32) {
        let began = Instant::now();
        let (mut all, mut told) = (0, 0);
        for n in 0..a_second * 60 {
            let now = began + Duration::from_secs(60) * n / (a_second * 60);
            all += u32::from(pace.line("global", people, now));
            if n % a_second == 0 {
                told += pace.to_tell(now).iter().map(|(_, count)| count).sum::<u32>();
            }
        }
        // Quiet again: the last of them are told of, and the room is forgotten.
        told += pace.to_tell(began + Duration::from_secs(75)).iter().map(|(_, count)| count).sum::<u32>();
        assert!(pace.to_tell(began + Duration::from_secs(90)).is_empty() && pace.rooms.lock().unwrap().is_empty());
        (all, told)
    }

    /// A few hundred people, who write as much as they like, see every line. A full ship sees two a second, with what was spare at first,
    /// and hears of each of the others.
    #[test]
    fn a_small_server_sees_every_line_and_a_full_ship_as_many_as_one_can_read() {
        assert_eq!(a_minute(&pace(20), 300, 20), (1_200, 0));
        let (all, told) = a_minute(&pace(20), 32_010, 25);
        assert!((145..=151).contains(&all), "{all} lines in a minute to everybody");
        assert_eq!(all + told, 1_500, "none goes unsaid");
        assert_eq!(a_minute(&pace(0), 32_010, 2).0, 120, "two a second always");
    }

    /// Typing notices fill their own share, and nobody is told how many were left out.
    #[test]
    fn typing_is_told_while_there_is_room_for_it() {
        let (small, full, now) = (pace(20), pace(20), Instant::now());
        assert!((0..100).all(|_| small.typing(100, now)));
        assert_eq!((0..100).filter(|_| full.typing(32_010, now)).count(), 1);
        assert!(full.to_tell(now + Duration::from_secs(60)).is_empty());
    }

    /// PAST THE PACE A LINE STILL REACHES WHO WROTE IT, WHOM IT NAMES AND WHOM IT ANSWERS, and nobody else.
    #[test]
    fn a_line_held_back_still_reaches_those_it_is_about() {
        let mut state = RelayState::new(Storage::open_temp("room_pace"));
        state.room_pace = pace(0);
        state.db.register_name("Cleo", "key_of_cleo").unwrap();
        let mut rx = state.broadcast_tx.subscribe();
        let line = |words: &str| RelayMessage::System { message: words.to_string() };
        let (mut all, mut some) = (0, Vec::new());
        for n in 0..40 {
            say(&state, "global", line(&format!("{n}")), "hello @Cleo", &["key_of_ann", "key_of_bo"]);
            match rx.try_recv().unwrap() {
                RelayMessage::LineFor { to, line } => some.push((to, line)),
                _ => all += 1,
            }
        }
        assert_eq!((all, some.len()), (30, 10));
        let want: HashSet<String> = ["key_of_ann", "key_of_bo", "key_of_cleo"].map(String::from).into();
        assert!(some.iter().all(|(to, _)| **to == want), "{:?}", some[0].0);
        assert!(matches!(&*some[0].1, RelayMessage::System { message } if message == "30"));
        say(&state, "help", line("another room"), "", &[]);
        assert!(matches!(rx.try_recv().unwrap(), RelayMessage::System { .. }), "a busy room holds up no other");
    }
}
