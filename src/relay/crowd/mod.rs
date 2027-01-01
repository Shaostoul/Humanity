//! Everybody who walks in the shared world, apart from the world's own lock (2026-12-26, docs/design/flood-defense.md
//! section 21).
//!
//! WHY. Until then a step, a join, a trade and the message of movement to everybody stood in one line for one lock. Measured
//! with 400 people walking in one square it was held 81% of the time, 6,300 steps a second were all it let through, and
//! everybody was drawn where they had been two seconds before, while 2.8 of the 4 processor cores had nothing to do.
//!
//! HOW IT IS NOW.
//! - *A step takes no lock that anybody else needs.* Each person has a cell of their own ([`walker::Walker`]: where they
//!   are, how far they may still go, their newest row). Their own connection's task judges each step there, on whichever
//!   core it runs, by what is the same for everybody and hardly ever changes ([`ground::Ground`]: the ship, the rules, the
//!   doors of the homes).
//! - *The ring is cut into stretches* ([`Cut`], `stretch_m`), each with a beat of its own. A beat copies where the
//!   people in its stretch and the two beside it are, which is the only moment it touches their cells, and from the copy works
//!   out what each person there is sent: who came into their view and who left it, the rows that are due (beat.rs), and the
//!   news about somebody they see ([`Crowd::tell`]).
//! - *As many workers as the server uses cores* (cores.rs: all there are) do that, a few people at a time, the stretches in
//!   turn (turns.rs): a crowd in one never slows a beat in another, and a connection's own work (chat, private messages)
//!   waits for a worker no longer than a few people take.
//! - *What a person is sent goes to their own connection*, not into the queue every connection reads. When a slow line has no
//!   room, they are not looked at until it has: the next message then says what is true at that moment. Nothing is lost,
//!   and nothing old is sent.
//!
//! IN ORDER. What a person is told about whom they see has one writer, the beat of the stretch they are in, so nothing
//! about somebody reaches them after that one went out of view. What goes the common way (relay.rs `broadcast_tx`: the welcome,
//! above all) and was sent before a beat arrives before it: a connection sends all of that first.
//!
//! THE WORLD (game_state.rs `GameWorld`, behind world_lock.rs) still knows where everybody is: whoever takes its
//! lock finds the places as they are at that moment ([`GameWorld::places_now`]). What a step sets off there, a quest's room
//! visited or a frame of building pieces in view, is done a moment later, for all who stepped at once ([`after_steps`]).

pub mod beat;
pub mod ground;
pub mod turns;
pub mod walker;

use std::collections::{BTreeMap, HashMap};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock, RwLockReadGuard};
use std::time::{Duration, Instant};

use axum::extract::ws::Message;
use tokio::sync::mpsc;

use self::ground::{Ground, Somewhere};
use self::turns::Turns;
use self::walker::{Card, Now, Walker};
use super::flood::KeyId;
use super::handlers::game_state::GameWorld;
use super::handlers::names_shown::KnownNames;
use super::relay::{notice_text, RelayState};
use super::world_lock::WorldTimes;
use super::world_room::Late;

/// So many messages of the crowd wait for a connection whose line is slow; with these waiting its person is not looked at.
pub const LINE: usize = 4;
/// How often what the steps set off in the world is done ([`after_steps`]).
const AFTER_STEPS_EVERY: Duration = Duration::from_millis(100);

/// What one beat sends one person, in order.
#[derive(Debug)]
pub struct Told {
    pub frames: Vec<Message>,
    /// When it was made, while the world's times are kept (world_lock.rs).
    pub made: Option<Instant>,
}

/// The way from the crowd to one connection.
pub type Line = mpsc::Sender<Told>;

/// Where a connection takes its newest line from the crowd: every join makes a new one, for what waited in the one before
/// was about the view before that welcome.
pub struct Lines(mpsc::UnboundedSender<mpsc::Receiver<Told>>);

impl Lines {
    pub fn renewed(&self) -> Line {
        let (line, hears) = mpsc::channel(LINE);
        // Whoever closed their connection meanwhile hears nothing.
        let _ = self.0.send(hears);
        line
    }
}

/// What a connection hears from the crowd.
pub struct Hears {
    lines: mpsc::UnboundedReceiver<mpsc::Receiver<Told>>,
    line: Option<mpsc::Receiver<Told>>,
}

/// One connection's two ends of it.
pub fn lines() -> (Lines, Hears) {
    let (tx, rx) = mpsc::unbounded_channel();
    (Lines(tx), Hears { lines: rx, line: None })
}

impl Hears {
    /// What there is next. Given up while it waits, nothing is lost.
    pub async fn next(&mut self) -> Told {
        let Hears { lines, line } = self;
        loop {
            tokio::select! {
                biased;
                Some(newer) = lines.recv() => *line = Some(newer),
                Some(told) = async { match line { Some(line) => line.recv().await, None => None } } => return told,
                else => return std::future::pending().await,
            }
        }
    }

    /// What there is now.
    #[cfg(test)]
    pub fn now(&mut self) -> Option<Told> {
        self.is_renewed();
        self.line.as_mut()?.try_recv().ok()
    }

    /// Whether they joined anew since [`Hears::next`]: then what it said is of no use any more.
    pub fn is_renewed(&mut self) -> bool {
        let newer = std::iter::from_fn(|| self.lines.try_recv().ok()).last();
        let is = newer.is_some();
        self.line = newer.or(self.line.take());
        is
    }
}

/// A lock whose holder failed is as good as ever: what it guards is only ever put in whole.
fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A game message as a connection sends it.
pub fn frame(msg: &serde_json::Value) -> Message {
    Message::Text(notice_text(format!("__game__:{msg}")))
}

/// How the ring is cut into stretches: whole ones, each at least as long as somebody is seen (`stretch_m`), so whoever a
/// person sees is in theirs or in one of the two beside it. A ship with no ring is cut the same way, without an end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Cut {
    round_m: Option<f32>,
    long_m: f32,
    /// How many there are right round; 0 with no ring.
    all: i32,
}

impl Cut {
    pub fn of(round_m: Option<f32>, stretch_m: f32) -> Self {
        match round_m.filter(|r| *r > 0.0) {
            Some(round) => {
                let all = (round / stretch_m).floor().max(1.0);
                Cut { round_m, long_m: round / all, all: all as i32 }
            }
            None => Cut { round_m: None, long_m: stretch_m, all: 0 },
        }
    }

    /// The stretch that `z`, along the ring, is in.
    pub fn at(&self, z: f32) -> i32 {
        match self.round_m {
            Some(round) => (((z + round / 2.0) / self.long_m).floor() as i32).rem_euclid(self.all),
            None => (z / self.long_m).floor() as i32,
        }
    }

    /// The middle of stretch `at`, along the ring.
    pub fn middle(&self, at: i32) -> f32 {
        (at as f32 + 0.5) * self.long_m - self.round_m.map_or(0.0, |round| round / 2.0)
    }

    /// `at` and the stretches beside it, each once.
    pub fn beside(&self, at: i32) -> impl Iterator<Item = i32> {
        let all = self.all;
        let (from, to) = match all {
            1 => (0, 0),
            2 => (0, 1),
            _ => (-1, 1),
        };
        (from..=to).map(move |off| if all > 0 { (at + off).rem_euclid(all) } else { at + off })
    }
}

/// One stretch, as its beats and whoever has news for it share it.
#[derive(Debug, Default)]
pub struct Stretch {
    pub at: i32,
    /// Its last beat is not done.
    busy: AtomicBool,
    /// Said since its last beat.
    news: Mutex<Vec<News>>,
}

/// Something about somebody, for whoever sees them.
#[derive(Debug, Clone)]
pub struct News {
    /// Counted through all that is said, so that nobody is told twice who walked from one stretch into the next.
    pub nth: u64,
    pub about: u64,
    pub frame: Message,
}

/// Who is in the shared world and in which stretch. Changed by a join, a leaving, and a step from one stretch into the next.
#[derive(Default)]
struct Here {
    by_key: HashMap<KeyId, Arc<Walker>>,
    by_id: HashMap<u64, Arc<Walker>>,
    /// The people in each stretch where there are any.
    stretches: BTreeMap<i32, (Arc<Stretch>, Vec<Arc<Walker>>)>,
}

impl Here {
    fn puts(&mut self, w: Arc<Walker>, at: i32) {
        let people = &mut self.stretches.entry(at).or_insert_with(|| (Arc::new(Stretch { at, ..Default::default() }), Vec::new())).1;
        people.retain(|p| p.id != w.id);
        people.push(w);
    }

    fn takes(&mut self, id: u64, at: i32) {
        let Some((stretch, people)) = self.stretches.get_mut(&at) else { return };
        people.retain(|p| p.id != id);
        // An empty one goes, but not while a beat of it is under way: a new one in its place would have two at a time.
        if people.is_empty() && !stretch.busy.load(Ordering::Acquire) {
            self.stretches.remove(&at);
        }
    }
}

/// One of the crew, as the beats see them.
#[derive(Debug, Clone)]
pub struct Crew {
    pub id: u64,
    pub at: [f32; 3],
    pub rotation: [f32; 4],
    pub card: Arc<Card>,
}

/// Everybody who walks in the shared world.
pub struct Crowd {
    /// What a step is judged by.
    ground: RwLock<Arc<Ground>>,
    here: RwLock<Here>,
    crew: RwLock<Arc<Vec<Crew>>>,
    /// Who is told whose name.
    pub names: KnownNames,
    /// How many beats there were.
    beats: AtomicU64,
    /// Who is somewhere else than in the world's own book ([`GameWorld::places_now`]).
    stepped: Mutex<Vec<u64>>,
    /// Who came into a place a quest may ask for, and where they stood ([`after_steps`]).
    visits: Mutex<Vec<(u64, [f32; 3])>>,
    /// Who is some steps from where the building pieces in their view were last looked at ([`after_steps`]).
    further: Mutex<Vec<u64>>,
    /// How much news there was. Held while a piece of it is put into its stretches, so each has them in this order.
    said: Mutex<u64>,
    turns: Turns,
    /// What takes how long, when it is asked for.
    pub times: WorldTimes,
}

impl Crowd {
    pub fn new(ground: Ground) -> Self {
        Crowd {
            ground: RwLock::new(Arc::new(ground)),
            here: Default::default(),
            crew: Default::default(),
            names: Default::default(),
            beats: AtomicU64::new(0),
            stepped: Default::default(),
            visits: Default::default(),
            further: Default::default(),
            said: Default::default(),
            turns: Turns::default(),
            times: WorldTimes::from_env(),
        }
    }

    /// What a step is judged by now.
    pub fn ground(&self) -> Arc<Ground> {
        self.ground.read().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// The world's ship or its rules may have changed: the steps go by them from now on. Asked whenever the world is let
    /// go (world_lock.rs), so nobody who changes them has to think of it.
    pub fn follow(&self, world: &GameWorld) {
        if !self.ground().is_of(world) {
            *self.ground.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(world.ground());
        }
    }

    fn here(&self) -> RwLockReadGuard<'_, Here> {
        self.here.read().unwrap_or_else(PoisonError::into_inner)
    }

    fn change_here<T>(&self, change: impl FnOnce(&mut Here) -> T) -> T {
        change(&mut self.here.write().unwrap_or_else(PoisonError::into_inner))
    }

    /// Whoever is in the shared world by this key.
    pub fn walker(&self, key: &KeyId) -> Option<Arc<Walker>> {
        self.here().by_key.get(key).cloned()
    }

    /// Whether `id` is somebody who walks here.
    fn is_here(&self, id: u64) -> bool {
        self.here().by_id.contains_key(&id)
    }

    /// How many people are sent everything more than `most` later than it can come, of how many who can tell.
    pub fn late(&self, most: Duration) -> Late {
        let (now, people) = (Instant::now(), self.here().by_id.values().cloned().collect::<Vec<_>>());
        people.iter().filter_map(|w| w.view().trip.is_late(most, now)).fold(Late::default(), |l, late| Late { late: l.late + usize::from(late), of: l.of + 1 })
    }

    /// Whether somebody is somewhere else than in the world's own book.
    pub fn somebody_stepped(&self) -> bool {
        !held(&self.stepped).is_empty()
    }

    /// The crew as they are now.
    pub fn crew_is(&self, crew: Vec<Crew>) {
        *self.crew.write().unwrap_or_else(PoisonError::into_inner) = Arc::new(crew);
    }

    /// `w` joined, or joined again: from now on others see them, and `line` is told of those they see, `knows` already
    /// (their welcome lists them). `woke`: they came by waking after a death. Called with the world held.
    pub fn comes(&self, w: &Arc<Walker>, line: Line, knows: &[u64], woke: bool) {
        let beats = self.beats.load(Ordering::Acquire);
        let heard = *held(&self.said);
        w.sees_from_now_on(line, knows, (beats, heard), |id| self.is_here(id));
        let ground = self.ground();
        let mut now = w.now();
        if now.stretch.is_none() {
            let at = ground.cut.at(now.at[2]);
            (now.stretch, now.came, now.woke) = (Some(at), beats, woke);
            self.change_here(|here| {
                here.by_key.insert(w.key_id, w.clone());
                here.by_id.insert(w.id, w.clone());
                here.puts(w.clone(), at);
            });
        }
    }

    /// `w` left the world: whoever sees them is told with the next beat.
    pub fn leaves(&self, w: &Walker) {
        let Some(at) = w.now().stretch.take() else { return };
        self.change_here(|here| {
            here.by_key.remove(&w.key_id);
            here.by_id.remove(&w.id);
            here.takes(w.id, at);
        });
    }

    /// `w` is somewhere else than before (`now` is theirs): into the next stretch with them, and what it sets off in the world is
    /// remembered.
    fn moved(&self, w: &Walker, now: &mut Now, ground: &Ground) {
        if let Some(was) = now.stretch {
            let at = ground.cut.at(now.at[2]);
            if at != was {
                now.stretch = Some(at);
                self.change_here(|here| {
                    // In both lists or in neither for nobody: a beat copies them under the same lock.
                    if let Some(w) = here.by_id.get(&w.id).cloned() {
                        here.takes(w.id, was);
                        here.puts(w, at);
                    }
                });
            }
        }
        let somewhere = ground.somewhere(now);
        if now.somewhere != Some(somewhere) {
            now.somewhere = Some(somewhere);
            if somewhere != Somewhere::Nowhere {
                held(&self.visits).push((w.id, now.at));
            }
        }
        let far = glam::Vec3::from(now.looked_from).distance(now.at.into()) >= super::handlers::shared_build::LOOK_AGAIN_M;
        if far {
            now.looked_from = now.at;
            held(&self.further).push(w.id);
        }
        if !std::mem::replace(&mut now.stepped, true) {
            held(&self.stepped).push(w.id);
        }
    }

    /// `msg`, about somebody (a player or one of the crew), for whoever has them in view: with the next beat of each stretch
    /// near them.
    pub fn tell(&self, about: u64, msg: &serde_json::Value) {
        let ground = self.ground();
        let of_crew = || self.crew.read().unwrap_or_else(PoisonError::into_inner).iter().find(|c| c.id == about).map(|c| ground.cut.at(c.at[2]));
        // (Never their cell while the lists are held: a step takes the two the other way round.)
        let walks = self.here().by_id.get(&about).cloned();
        let Some(at) = walks.map_or_else(of_crew, |w| w.now().stretch) else { return };
        let frame = frame(msg);
        let mut said = held(&self.said);
        *said += 1;
        let news = News { nth: *said, about, frame };
        let here = self.here();
        for near in ground.cut.beside(at) {
            if let Some((stretch, _)) = here.stretches.get(&near) {
                held(&stretch.news).push(news.clone());
            }
        }
    }

    /// The next beat: of every stretch with people in it whose last one is done.
    pub fn beat(&self) {
        let nth = self.beats.fetch_add(1, Ordering::AcqRel) + 1;
        let here = self.here();
        for (stretch, people) in here.stretches.values() {
            if people.is_empty() {
                held(&stretch.news).clear();
            } else if stretch.busy.swap(true, Ordering::AcqRel) {
                self.times.count("a beat: a stretch left out, its last one is not done");
            } else {
                self.turns.begins(stretch.clone(), nth, self.times.now());
            }
        }
    }
}

impl GameWorld {
    /// Where everybody is now, in the world's own book: of those who stepped since the last time, whoever else is aboard. It is asked for
    /// whenever anybody takes the world, some hundred times a second.
    pub fn places_now(&mut self) {
        let stepped = std::mem::take(&mut *held(&self.crowd.stepped));
        for id in stepped {
            let Some(w) = self.walkers.get(&id) else { continue };
            // (A step from here on puts them on the next list.)
            let (at, rotation) = {
                let mut now = w.now();
                now.stepped = false;
                now.place()
            };
            if let Some(e) = self.entities.get_mut(&id) {
                (e.position, e.rotation, e.last_update) = (at, rotation, self.game_time);
            }
        }
    }
}

/// What the steps since the last time set off in the world: a quest's room visited, a frame of building pieces that came into
/// view or left it.
pub async fn after_steps(state: &Arc<RelayState>) {
    let crowd = &state.game_world.crowd;
    let (visits, further) = (std::mem::take(&mut *held(&crowd.visits)), std::mem::take(&mut *held(&crowd.further)));
    if visits.is_empty() && further.is_empty() {
        return;
    }
    let mut world = state.game_world.write().await;
    let quests: Vec<_> = visits.into_iter().filter_map(|(id, at)| Some((world.walkers.get(&id)?.key.clone(), id, world.quest_step_at(id, at)))).collect();
    super::handlers::shared_build::on_moves(state, &mut world, &further);
    drop(world);
    for (key, id, (progress, greeting)) in quests {
        super::handlers::msg_handlers::quest_news(state, &key, id, progress, greeting).await;
    }
}

/// The beats, the workers and what follows the steps, for as long as the relay runs.
pub fn start(state: Arc<RelayState>) {
    let rules = state.game_world.crowd.ground().rules.delivery.clone();
    for _ in 0..tokio::runtime::Handle::current().metrics().num_workers() {
        tokio::spawn(turns::works(state.game_world.crowd.clone()));
    }
    let beats = state.game_world.crowd.clone();
    tokio::spawn(async move {
        let mut every = tokio::time::interval(Duration::from_secs_f32(rules.batch_every_s));
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        let mut last = None;
        loop {
            every.tick().await;
            beats.times.since("a beat: since the last one", last);
            last = beats.times.now();
            beats.beat();
        }
    });
    tokio::spawn(async move {
        let mut every = tokio::time::interval(AFTER_STEPS_EVERY);
        every.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Delay);
        loop {
            every.tick().await;
            after_steps(&state).await;
        }
    });
}

#[cfg(test)]
pub(crate) mod tests;
