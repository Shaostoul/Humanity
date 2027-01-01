//! One person in the shared world: where they are, how far they may still go, their newest move as it is sent, and whom they
//! see. Two locks of their own, which nobody ever waits for long: [`Now`] is changed by their own steps and copied by the
//! beats, [`View`] is the beats' own.

use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Instant;

use axum::extract::ws::Message;
use humanity_core::move_row::{self, MoveRow};

use super::ground::{Ground, Somewhere};
use super::{held, Crowd, Line};
use crate::relay::flood::{key_id, KeyId};
use crate::relay::handlers::move_check::{relay_now_s, MoveState, Verdict};
use crate::relay::storage::Storage;
use crate::relay::world_room::Trip;
use humanity_ship::ship_space::Aabb;

/// What the beats read of somebody: the kind of thing they are, and what anybody may know of it. Of a player it holds their
/// name too, which only some may know: handlers/names_shown.rs says who.
#[derive(Debug, Clone, Default)]
pub struct Card {
    pub kind: String,
    pub components: serde_json::Value,
}

pub struct Walker {
    pub id: u64,
    pub key: String,
    pub key_id: KeyId,
    now: Mutex<Now>,
    view: Mutex<View>,
}

/// Where somebody is, and what their next step is judged by.
pub struct Now {
    pub at: [f32; 3],
    pub rotation: [f32; 4],
    pub moving: MoveState,
    /// The plot they live on: its id and its box.
    pub own_plot: Option<(String, Aabb)>,
    pub card: Arc<Card>,
    /// Which of their moves `row` is, counted from 1 (0: none yet). An update that says the same as the one before is no
    /// move.
    pub(super) nth: u64,
    /// Their newest move as it is sent, with the time it was made, and where that was.
    pub(super) row: Vec<u8>,
    row_at: [f32; 3],
    /// The stretch they are in, once they have joined.
    pub(super) stretch: Option<i32>,
    /// The beat they joined at.
    pub(super) came: u64,
    /// They joined by waking after a death.
    pub(super) woke: bool,
    /// They stepped since the world's own book was last brought up to date ([`GameWorld::places_now`](super::GameWorld)).
    pub(super) stepped: bool,
    /// Their connection missed messages since their last check of the building pieces.
    pub missed: bool,
    /// Where they were when the building pieces in their view were last looked at.
    pub(super) looked_from: [f32; 3],
    /// Where the world was last told they are, for their quest.
    pub(in crate::relay) somewhere: Option<Somewhere>,
}

impl Now {
    pub fn place(&self) -> ([f32; 3], [f32; 4]) {
        (self.at, self.rotation)
    }

    /// `row` is what is said of them from now on.
    pub(super) fn says(&mut self, row: &MoveRow, round_m: Option<f32>) {
        let packed = row.pack(round_m);
        self.row_at = row.position;
        if self.nth == 0 || !move_row::same_but_time(&packed, &self.row) {
            self.nth += 1;
            self.row = packed;
        }
    }

    /// Their newest move, unless the relay has stood them somewhere else since: where they were is not news.
    pub(super) fn newest(&self) -> Option<(u64, &[u8])> {
        (self.nth > 0 && self.row_at == self.at).then_some((self.nth, &self.row))
    }
}

/// Whom somebody sees, and how they are told of it.
#[derive(Default)]
pub struct View {
    pub(super) line: Option<Line>,
    /// By id.
    pub(super) seen: Vec<Seen>,
    /// Players in view but for the crowd (`most_in_view`), whom their app was told of and keeps in mind, by number: one who is among the
    /// nearest again comes back with a row, 14 bytes, and not with who they are, 500. (Four bytes each: in a full square that is
    /// thousands of people for each of thousands.)
    pub(super) met: Vec<u32>,
    /// News their line had no room for.
    pub(super) kept: Vec<Message>,
    /// The beat they were last looked at in, and the last news there was then.
    pub(super) looked: u64,
    pub(super) heard: u64,
    /// How long what they are sent takes to reach them (world_room.rs).
    pub(super) trip: Trip,
    /// When they last said whom they draw ([`Walker::draws`]).
    pub(super) said_again: Option<Instant>,
}

/// One person or crew member in somebody's view, and what they were last sent of that one's movement.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Seen {
    pub id: u64,
    pub nth: u64,
    pub beat: u64,
    pub player: bool,
}

impl Seen {
    pub fn new(id: u64, player: bool) -> Self {
        Seen { id, nth: 0, beat: 0, player }
    }
}

impl Walker {
    pub fn new(id: u64, key: &str, at: [f32; 3], rules: &humanity_ship::moves::MovingRules) -> Self {
        let now = Now {
            at,
            rotation: [0.0, 0.0, 0.0, 1.0],
            moving: MoveState::fresh(relay_now_s(), rules),
            own_plot: None,
            card: Default::default(),
            nth: 0,
            row: Vec::new(),
            row_at: at,
            stretch: None,
            came: 0,
            woke: false,
            stepped: false,
            missed: false,
            looked_from: at,
            somewhere: None,
        };
        Walker { id, key: key.to_string(), key_id: key_id(key), now: Mutex::new(now), view: Default::default() }
    }

    pub fn now(&self) -> MutexGuard<'_, Now> {
        held(&self.now)
    }

    pub(super) fn view(&self) -> MutexGuard<'_, View> {
        held(&self.view)
    }

    /// A step their game says they took. Taken, that is where they are from now on; else what to answer. Whoever is stood
    /// on the street outside a home by it is seen there.
    pub fn steps(&self, crowd: &Crowd, db: &Storage, row: MoveRow, raw: &serde_json::Value) -> (Verdict, Option<serde_json::Value>) {
        let ground = crowd.ground();
        ground.reread_let_in(self.id, row.position, db);
        let mut now = self.now();
        let was = now.at;
        let (verdict, correction) = ground.judge(self, &mut now, row.position, raw);
        if verdict == Verdict::Accept {
            (now.at, now.rotation) = (row.position, row.rotation);
            now.says(&row, ground.round_m);
        } else if now.at != was {
            now.rotation = row.rotation;
            let stands = MoveRow { position: now.at, velocity: [0.0; 3], stance: Default::default(), doing: Default::default(), ..row };
            now.says(&stands, ground.round_m);
        } else {
            return (verdict, correction);
        }
        crowd.moved(self, &mut now, &ground);
        (verdict, correction)
    }

    /// When the home they stand in is shut to them they stand on the street outside it: what their game is told.
    pub fn stands_outside(&self, crowd: &Crowd, ground: &Ground) -> Option<serde_json::Value> {
        let mut now = self.now();
        ground.shut_home(self, &now, now.at.into(), true, relay_now_s())?;
        let at = now.at;
        let (_, correction) = ground.judge(self, &mut now, at, &serde_json::json!({}));
        let row = MoveRow { player_id: self.id, position: now.at, rotation: now.rotation, velocity: [0.0; 3], timestamp: 0.0, stance: Default::default(), doing: Default::default() };
        now.says(&row, ground.round_m);
        crowd.moved(self, &mut now, ground);
        correction
    }

    /// The relay stands them at `at` itself: what they last said of their place is no longer so.
    pub fn is_put(&self, crowd: &Crowd, ground: &Ground, at: [f32; 3], rotation: [f32; 4]) {
        let mut now = self.now();
        (now.at, now.rotation) = (at, rotation);
        crowd.moved(self, &mut now, ground);
    }

    /// From now on `line` is told whom they see; of those in `knows` it has been told.
    pub(super) fn sees_from_now_on(&self, line: Line, knows: &[u64], (looked, heard): (u64, u64), player: impl Fn(u64) -> bool) {
        let mut seen: Vec<Seen> = knows.iter().map(|id| Seen::new(*id, player(*id))).collect();
        seen.sort_unstable_by_key(|s| s.id);
        *self.view() = View { line: Some(line), seen, looked, heard, ..Default::default() };
    }

    /// Their connection missed messages, and these are the people and crew they draw: the next beat sends them what is not
    /// so. Asked again within `again_after`, nothing.
    pub fn draws(&self, drawn: impl Iterator<Item = u64>, again_after: std::time::Duration) {
        let mut view = self.view();
        let now = Instant::now();
        if view.said_again.is_some_and(|at| now.saturating_duration_since(at) < again_after) {
            return;
        }
        view.said_again = Some(now);
        let was = std::mem::take(&mut view.seen);
        let known = |id: u64| was.binary_search_by_key(&id, |s| s.id).map_or_else(|_| Seen::new(id, false), |i| was[i]);
        view.seen = drawn.map(known).collect();
        view.seen.sort_unstable_by_key(|s| s.id);
        view.seen.dedup_by_key(|s| s.id);
        // (Whoever missed messages may have missed who somebody is.)
        view.met.clear();
    }

    /// The next beat tells them anew of these, if it still sees them.
    pub fn meets_again(&self, ids: &[u64]) {
        let mut view = self.view();
        view.seen.retain(|s| !ids.contains(&s.id));
        view.met.retain(|id| !ids.contains(&u64::from(*id)));
    }

    /// Their app answered a ping that went out behind a beat.
    pub fn answered(&self, words: &[u8]) {
        self.view().trip.answered(words, Instant::now());
    }

    /// The numbers of those they see.
    pub fn sees(&self) -> Vec<u64> {
        self.view().seen.iter().map(|s| s.id).collect()
    }
}
