//! The shared world's lock, with a clock on it (2026-12-25, docs/design/flood-defense.md section 21).
//!
//! WHY. Past some 400 people in one crowd the relay fell behind with most of its processor idle: something only one task
//! may do at once was full, and which was a guess. This says it: for every place in the code that takes the world's lock, how
//! often it did, how long it stood waiting for it and how long it kept it; and the same for the steps inside a player's move
//! and a beat ([`WorldTimes::step`]).
//!
//! Off unless the relay is started with `HUMANITY_WORLD_TIMES=1` (the load test does, scripts/load-test.js): then one line of
//! numbers goes into the log every few seconds. Off, it costs one test of a bool each time.

use std::collections::BTreeMap;
use std::future::Future;
use std::ops::{Deref, DerefMut};
use std::panic::Location;
use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use tokio::sync::{RwLock, RwLockReadGuard, RwLockWriteGuard, TryLockError};

use super::crowd::Crowd;
use super::handlers::game_state::GameWorld;

/// How often the numbers go into the log.
const SAID_EVERY: Duration = Duration::from_secs(5);
/// What a line of numbers begins with in the log (scripts/load-test.js reads it).
pub const SAID_AS: &str = "world times ";
/// Bins of times: each reaches 1.5 times as far as the one before, from a microsecond to some ten minutes.
const BINS: usize = 50;

/// The world everybody shares, behind the one lock. Who walks in it and where is beside it (crowd/mod.rs): whoever takes the
/// world finds everybody where they are at that moment, and when they let it go the steps are judged by what they
/// changed.
pub struct WorldLock {
    world: RwLock<GameWorld>,
    pub crowd: Arc<Crowd>,
}

impl WorldLock {
    pub fn new(world: GameWorld) -> Self {
        Self { crowd: world.crowd.clone(), world: RwLock::new(world) }
    }

    /// The world to change, alone.
    #[track_caller]
    pub fn write(&self) -> impl Future<Output = Held<'_, RwLockWriteGuard<'_, GameWorld>>> + Send + '_ {
        let by = Location::caller();
        async move {
            let asked = self.crowd.times.now();
            let mut world = self.world.write().await;
            let kept = self.crowd.times.kept(by, "alone", asked);
            world.places_now();
            Held { world, changes: Some(&self.crowd), kept }
        }
    }

    /// The world to look at, beside others who look.
    #[track_caller]
    pub fn read(&self) -> impl Future<Output = Held<'_, RwLockReadGuard<'_, GameWorld>>> + Send + '_ {
        let by = Location::caller();
        async move {
            let asked = self.crowd.times.now();
            let mut world = self.world.read().await;
            if world.places_at != self.crowd.steps() {
                drop(world);
                let mut to_bring_up_to_date = self.world.write().await;
                to_bring_up_to_date.places_now();
                world = to_bring_up_to_date.downgrade();
            }
            Held { world, changes: None, kept: self.crowd.times.kept(by, "looks", asked) }
        }
    }

    pub fn try_write(&self) -> Result<RwLockWriteGuard<'_, GameWorld>, TryLockError> {
        self.world.try_write()
    }

    pub fn try_read(&self) -> Result<RwLockReadGuard<'_, GameWorld>, TryLockError> {
        self.world.try_read()
    }
}

/// The world, held: let go when dropped, and how long it was held noted.
pub struct Held<'a, G: Deref<Target = GameWorld>> {
    world: G,
    /// Who goes by what may have been changed.
    changes: Option<&'a Crowd>,
    #[allow(dead_code)] // its drop is what it is for
    kept: Option<Step<'a>>,
}

impl<G: Deref<Target = GameWorld>> Drop for Held<'_, G> {
    fn drop(&mut self) {
        if let Some(crowd) = self.changes {
            crowd.follow(&self.world);
        }
    }
}

impl<G: Deref<Target = GameWorld>> Deref for Held<'_, G> {
    type Target = GameWorld;
    fn deref(&self) -> &GameWorld {
        &self.world
    }
}

impl<G: DerefMut<Target = GameWorld>> DerefMut for Held<'_, G> {
    fn deref_mut(&mut self) -> &mut GameWorld {
        &mut self.world
    }
}

#[derive(Clone)]
struct Row {
    times: u64,
    total_us: f64,
    /// The longest since the last line in the log.
    most_us: f64,
    bins: [u32; BINS],
}

impl Default for Row {
    fn default() -> Self {
        Row { times: 0, total_us: 0.0, most_us: 0.0, bins: [0; BINS] }
    }
}

fn bin(us: f64) -> usize {
    (us.max(1.0).ln() / 1.5f64.ln()) as usize
}

/// What took how long, by name.
#[derive(Default)]
pub struct WorldTimes {
    on: bool,
    rows: Mutex<BTreeMap<String, Row>>,
}

/// One thing being timed: noted when dropped.
pub struct Step<'a> {
    times: &'a WorldTimes,
    name: String,
    from: Instant,
}

impl Drop for Step<'_> {
    fn drop(&mut self) {
        self.times.note(&self.name, self.from.elapsed());
    }
}

impl WorldTimes {
    /// On when the relay was started to keep them.
    pub fn from_env() -> Self {
        Self { on: std::env::var("HUMANITY_WORLD_TIMES").is_ok_and(|v| v == "1"), rows: Mutex::default() }
    }

    /// `name` happened once more.
    pub fn count(&self, name: &str) {
        if self.on {
            self.note(name, Duration::ZERO);
        }
    }

    /// The time now, when anybody asks for it.
    pub fn now(&self) -> Option<Instant> {
        self.on.then(Instant::now)
    }

    /// `name` starts now, and lasts until what this gives back is dropped.
    pub fn step(&self, name: &str) -> Option<Step<'_>> {
        self.on.then(|| Step { times: self, name: name.to_string(), from: Instant::now() })
    }

    /// `name` lasted from `from` until now.
    pub fn since(&self, name: &str, from: Option<Instant>) {
        if let Some(from) = from.filter(|_| self.on) {
            self.note(name, from.elapsed());
        }
    }

    /// The world (or the database, storage/mod.rs) was got at `by`, asked for at `asked`: the wait is noted, and the holding begins.
    pub(super) fn kept(&self, by: &Location<'_>, how: &str, asked: Option<Instant>) -> Option<Step<'_>> {
        let asked = asked?;
        let file = by.file().rsplit(['/', '\\']).next().unwrap_or_default();
        let place = format!("{file}:{} {how}", by.line());
        self.note(&format!("waits {place}"), asked.elapsed());
        self.step(&format!("holds {place}"))
    }

    fn note(&self, name: &str, took: Duration) {
        let us = took.as_secs_f64() * 1e6;
        let mut rows = self.rows.lock().unwrap_or_else(PoisonError::into_inner);
        if !rows.contains_key(name) {
            rows.insert(name.to_string(), Row::default());
        }
        let Some(row) = rows.get_mut(name) else { return };
        row.times += 1;
        row.total_us += us;
        row.most_us = row.most_us.max(us);
        row.bins[bin(us).min(BINS - 1)] += 1;
    }

    /// Everything since the relay started, but for the longest, which is since the last time this was asked:
    /// `{name: [how often, milliseconds together, the longest in milliseconds, [how many in each bin]]}`.
    pub fn said(&self) -> serde_json::Value {
        let mut rows = self.rows.lock().unwrap_or_else(PoisonError::into_inner);
        let said = rows.iter_mut().map(|(name, r)| {
            let most = std::mem::take(&mut r.most_us);
            let last = r.bins.iter().rposition(|n| *n > 0).map_or(0, |i| i + 1);
            (name.clone(), serde_json::json!([r.times, r.total_us / 1e3, most / 1e3, r.bins[..last]]))
        });
        serde_json::Value::Object(said.collect())
    }
}

/// Put the numbers into the log for as long as the relay runs, when it was started to.
pub fn start(state: std::sync::Arc<super::relay::RelayState>) {
    if !state.game_world.crowd.times.on {
        return;
    }
    tokio::spawn(async move {
        loop {
            tokio::time::sleep(SAID_EVERY).await;
            let mut said = state.game_world.crowd.times.said();
            if let (Some(all), serde_json::Value::Object(db)) = (said.as_object_mut(), state.db.times.said()) {
                all.extend(db);
            }
            tracing::info!("{SAID_AS}{said}");
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHO HOLDS THE WORLD, AND WHO WAITS FOR IT, IS SAID BY THE LINE THAT DOES: two places take it, the second while the
    /// first has it for 40 ms.
    #[tokio::test]
    async fn the_clock_names_who_holds_the_world_and_who_waits() {
        let mut world = GameWorld::new();
        Arc::get_mut(&mut world.crowd).expect("nobody has it yet").times.on = true;
        let lock = WorldLock::new(world);
        let (first, second) = (line!() + 2, line!() + 7);
        let holds = async {
            let world = lock.write().await;
            tokio::time::sleep(Duration::from_millis(40)).await;
            drop(world);
        };
        let waits = async {
            assert!(lock.read().await.player_count() == 0);
        };
        tokio::join!(holds, waits);
        let said = lock.crowd.times.said();
        let ms = |what: &str, line: u32, how: &str| said[format!("{what} world_lock.rs:{line} {how}")][1].as_f64().unwrap_or_else(|| panic!("no {what} at {line} in {said}"));
        assert!(ms("holds", first, "alone") >= 39.0, "{said}");
        assert!(ms("waits", second, "looks") >= 39.0, "{said}");
        assert!(ms("waits", first, "alone") < 20.0 && ms("holds", second, "looks") < 20.0, "{said}");
    }

    /// Not asked for, nothing is kept.
    #[tokio::test]
    async fn the_clock_is_off_until_it_is_asked_for() {
        let lock = WorldLock::new(GameWorld::new());
        drop(lock.write().await);
        assert_eq!(lock.crowd.times.said(), serde_json::json!({}));
    }
}
