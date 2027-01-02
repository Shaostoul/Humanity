//! TWO GAMES OR THREE, AND A SERVER, TOGETHER (2026-12-25; docs/design/game-modes.md, sections 7.6 and 7.7). The server is its own code
//! (src/relay/handlers/lying.rs and lending.rs, with a database); each game is what giving changes of one (`Mine`), and it plays,
//! saves, stops and comes back. Ada has the things, Ben and Cyn reach for them.
//!
//! WHATEVER GOES WRONG, AND WHENEVER, NOTHING IS DOUBLED AND NOTHING IS LOST. Each story is played through once with nothing wrong, and
//! then again for every word between a game and the server and every save on the way: there the line is cut, or the game stops and comes
//! back from its last save, or it comes back from its first one; once, and once more a little later. At the end every thing is in one
//! place, as it was, in the games and on their disks.

use super::*;
use crate::engine::lending;
use crate::relay::flood::key_id;
use crate::relay::handlers::{lending as server_lending, lying as server_lying};
use crate::relay::relay::{RelayMessage, RelayState};
use crate::relay::storage::lying::Now;
use crate::relay::storage::Storage;
use crate::save_load::{apply_save_to_world, extract_world_save};
use humanity_core::ecs::components::{Appearance, Controllable, Name};
use humanity_core::storage::data_dir;
use humanity_core::test_clock::ManualClock;
use humanity_systems::equipment::EquipmentRegistry;
use humanity_systems::persistence::WorldSave;
use humanity_systems::skills::PlayerSkills;
use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

const FLOOR: f32 = -18.0;
/// Where Ada puts things down.
const AT: [f32; 3] = [0.5, FLOOR, 0.0];
const ADA: usize = 0;
const BEN: usize = 1;
const CYN: usize = 2;
const NAMES: [&str; 3] = ["Ada", "Ben", "Cyn"];
/// Room for everything here, and for one hammer (0.29 l) alone, litres.
const ROOM_L: f32 = 65.0;
const ONE_HAMMER_L: f32 = 0.5;

/// What the people do, over and over, whenever they can.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Story {
    /// Ada puts a hammer down, and Ben picks it up.
    PutDown,
    /// Ben and Cyn reach for it in the same moment.
    TwoReach,
    /// Ada puts down two, and Ben reaches for both in the same moment.
    BothAtOnce,
    /// Ada holds five ropes out to Ben, and he takes them.
    HeldOut,
    /// Ada takes them back in the same moment; is her word there before his?
    TakenBack { ada_first: bool },
    /// Ada goes down with the hammer in her hand, Ben borrows it, she gets up, and he lets go of it.
    Borrowed,
}

/// What goes wrong for one of them.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Wrong {
    /// What was on its way does not arrive, and the line is cut.
    Line,
    /// The game stops, and comes back from its last save.
    Stops,
    /// It comes back from its first save, from before anything here.
    OldSave,
}

/// One person's game.
struct Game {
    key: String,
    world: hecs::World,
    gui: GuiState,
    giving: Giving,
    room_l: f32,
    /// On its disk: the first save, and the last one.
    saves: [String; 2],
    /// Is it in the server's world?
    line: bool,
    /// What it has told the person.
    said: Vec<Says>,
    said_of_loans: Vec<lending::Says>,
    /// How often they reached for something that they had no room for.
    no_room: usize,
    /// How often Ada still parts with something.
    tries: u32,
}

fn body(room_l: f32) -> hecs::World {
    let mut world = hecs::World::new();
    let mut pack = Inventory::new(36);
    pack.volume_capacity_l = room_l;
    let ts = Gifts { home_id: format!("home-{:016x}", rand::random::<u64>()), ..Default::default() };
    world.spawn((Controllable, pack, PlayerSkills::new(), Name("Ada".into()), Appearance::default(), Outfit::default(), ts));
    world
}

/// What is written on the disk (`save_load::save_home_at` and `persistence::save_world`), as far as giving goes.
fn written(world: &hecs::World, placed: &[PlacedItem]) -> String {
    let mut save = extract_world_save(world);
    save.placed_items = Some(placed.to_vec());
    serde_json::to_string(&save).unwrap()
}

impl Game {
    /// A person with `ropes` in the backpack and `hands` in their hands, whose game has been saved once.
    fn new(key: String, room_l: f32, ropes: u32, hands: &[Goods]) -> Game {
        let world = body(room_l);
        let p = player(&world).unwrap();
        if ropes > 0 {
            world.get::<&mut Inventory>(p).unwrap().add_item("rope_0", ropes, 20);
        }
        for (g, hand) in hands.iter().zip(HANDS) {
            world.get::<&mut Outfit>(p).unwrap().put_on(hand, g.item.clone(), g.wear, g.quality);
        }
        let save = written(&world, &[]);
        Game { key, world, gui: GuiState::default(), giving: Giving::default(), room_l, saves: [save.clone(), save], line: false, said: Vec::new(), said_of_loans: Vec::new(), no_room: 0, tries: 3 }
    }

    /// It stops, and starts again from the save `which`, which is the last one then.
    fn starts_from(&mut self, which: usize) {
        self.saves[1] = self.saves[which].clone();
        let save: WorldSave = serde_json::from_str(&self.saves[1]).unwrap();
        self.world = body(self.room_l);
        apply_save_to_world(&mut self.world, &save);
        self.gui = GuiState::default();
        self.gui.build.placed_items = save.placed_items.unwrap();
        self.giving = Giving::default();
        self.line = false;
    }

    /// How much of the backpack is full, which the systems' tick sums up.
    fn sums_up(&mut self, items: &ItemRegistry) {
        let p = player(&self.world).unwrap();
        let mut pack = self.world.get::<&mut Inventory>(p).unwrap();
        pack.volume_current_l = pack.slots.iter().flatten().map(|s| s.quantity as f32 * items.volume_for(&s.item_id)).sum();
    }

    fn mine<'a>(&'a mut self, data: &'a DataStore) -> Mine<'a> {
        Mine { world: &mut self.world, gui: &mut self.gui, items: items_of(data), giving: &mut self.giving }
    }

    fn loans<'a>(&'a mut self, data: &'a DataStore) -> lending::Mine<'a> {
        lending::Mine { world: &mut self.world, gui: &mut self.gui, loans: &mut self.giving.loans, data }
    }

    /// As net_route.rs has it.
    fn hears(&mut self, v: &Value, data: &DataStore, now: f64) {
        if let Some(said) = self.mine(data).hears(v, true, now) {
            self.said.extend(said);
        } else if v["type"] == "game_loan" {
            let said = self.loans(data).hears(v, &[]);
            self.said_of_loans.extend(said);
        }
    }

    fn outfit(&self) -> Outfit {
        (*self.world.get::<&Outfit>(player(&self.world).unwrap()).unwrap()).clone()
    }

    /// What they have been told that they got.
    fn got(&self) -> Vec<&Goods> {
        self.said.iter().filter_map(|s| if let Says::Got(g) = s { Some(g) } else { None }).collect()
    }

    /// All that is this person's: "hammer_0 40/2" and how many, where it is.
    fn has(&self) -> Vec<(&'static str, String, u32)> {
        let what = |item: &str, wear: u32, quality: u8| format!("{item} {wear}/{quality}");
        let (p, o) = (player(&self.world).unwrap(), self.outfit());
        let mut all: Vec<(&'static str, String, u32)> = Vec::new();
        for (slot, item) in o.equipped.iter().filter(|(slot, _)| !o.borrowed.contains_key(*slot)) {
            let (wear, quality) = o.worn.get(slot).copied().unwrap_or_default();
            all.push(("hand", what(item, wear, quality), 1));
        }
        all.extend(o.lent.iter().map(|l| ("lent", what(&l.thing.0, l.thing.1, l.thing.2), 1)));
        all.extend(self.world.get::<&Inventory>(p).unwrap().slots.iter().flatten().map(|s| ("pack", what(&s.item_id, s.wear, s.quality), s.quantity)));
        all.extend(self.world.get::<&Gifts>(p).unwrap().drops_held.iter().map(|h| ("held", what(&h.goods.item, h.goods.wear, h.goods.quality), h.goods.qty)));
        all.extend(giving::own(&self.world).iter().map(|d| ("floor", what(&d.goods.item, d.goods.wear, d.goods.quality), d.goods.qty)));
        all.extend(self.gui.build.placed_items.iter().map(|i| ("stored", what(&i.key, i.wear, i.quality), i.qty)));
        all.sort();
        all
    }
}

fn hammer(wear: u32) -> Goods {
    Goods { item: "hammer_0".into(), qty: 1, wear, quality: 2, age_s: 0.0 }
}

fn ropes(qty: u32) -> Goods {
    Goods { item: "rope_0".into(), qty, ..Goods::default() }
}

/// The server, which outlives every game here, and what the games know of things.
struct Server {
    state: Arc<RelayState>,
    clock: Arc<ManualClock>,
    data: DataStore,
}

impl Server {
    fn new(tag: &str) -> Server {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("giving_together_{tag}"))));
        let clock = ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok());
        let read = |file: &str| std::fs::read(data_dir().join(file)).unwrap();
        let mut data = DataStore::new();
        data.insert("item_registry", ItemRegistry::from_csv(&read("items.csv")).unwrap());
        data.insert("equipment_registry", EquipmentRegistry::from_csv(&read("equipment.csv")).unwrap());
        Server { state, clock, data }
    }
}

/// One telling of a story.
struct Telling<'a> {
    server: &'a Server,
    rx: tokio::sync::broadcast::Receiver<RelayMessage>,
    story: Story,
    games: Vec<Game>,
    /// What the server has said, and to whose games on which line: they hear it in the next second.
    on_its_way: Vec<(Vec<usize>, Value)>,
    now: f64,
    /// Every word on its way and every save so far, and which of them go wrong, and how.
    moments: usize,
    wrong: Option<(Wrong, Vec<usize>)>,
    log: Vec<String>,
    /// Does the server know that Ada is down, on this line of hers? Has Ben had what he borrowed, and is she up?
    down_said: bool,
    up: bool,
}

/// How many of each there are.
fn sum(games: &[Game]) -> BTreeMap<String, u32> {
    let mut all = BTreeMap::new();
    for (_, what, n) in games.iter().flat_map(Game::has) {
        *all.entry(what).or_default() += n;
    }
    all
}

impl Telling<'_> {
    /// Something is about to pass between `who`'s game and the server, or onto its disk. False: that is where it goes wrong.
    fn goes_well(&mut self, who: usize, what: &str) -> bool {
        self.moments += 1;
        let bad = self.wrong.as_ref().filter(|(_, at)| at.contains(&self.moments)).map(|(w, _)| *w);
        self.log.push(format!("{:>3}  {} {what}{}", self.moments, NAMES[who], bad.map_or(String::new(), |w| format!("  <-- {w:?}"))));
        let Some(wrong) = bad else { return true };
        self.down_said &= who != ADA;
        self.on_its_way.iter_mut().for_each(|(to, _)| to.retain(|w| *w != who));
        let g = &mut self.games[who];
        g.line = false;
        match wrong {
            Wrong::Line => {}
            Wrong::Stops => g.starts_from(1),
            Wrong::OldSave => g.starts_from(0),
        }
        false
    }

    /// `who`'s game sends `word`, and the server does what it does.
    async fn sends(&mut self, who: usize, word: Value) {
        let kind = word["type"].as_str().unwrap().to_string();
        if !self.games[who].line || !self.goes_well(who, &format!("says {kind}")) {
            return;
        }
        self.server.clock.advance(Duration::from_millis(300));
        let (state, key) = (&self.server.state, &self.games[who].key);
        if kind == "game_attack_down" {
            server_lending::on_down(state, key, (word["down"] == true).then(|| &word["hands"])).await;
        } else {
            server_lying::handle(state, key, &kind, &word).await;
        }
        self.server_says().await;
    }

    /// Whatever the server has to say goes on its way.
    async fn server_says(&mut self) {
        tokio::task::yield_now().await;
        let word = |message: &str| serde_json::from_str(message.strip_prefix("__game__:").unwrap()).unwrap();
        while let Ok(m) = self.rx.try_recv() {
            let there = (0..self.games.len()).filter(|who| self.games[*who].line);
            match m {
                RelayMessage::GameTo { to, message } => {
                    let to = there.filter(|who| to.contains(&self.games[*who].key)).collect();
                    self.on_its_way.push((to, word(&message)));
                }
                RelayMessage::GameEach(each) => {
                    for who in there {
                        for frame in each.for_key(&key_id(&self.games[who].key)) {
                            let frame: Value = serde_json::from_str(frame.to_text().unwrap()).unwrap();
                            self.on_its_way.push((vec![who], word(frame["message"].as_str().unwrap())));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    /// What was on its way arrives.
    fn everybody_hears(&mut self) {
        while !self.on_its_way.is_empty() {
            let who = match self.on_its_way[0].0.first() {
                Some(who) => *who,
                None => {
                    self.on_its_way.remove(0);
                    continue;
                }
            };
            self.on_its_way[0].0.remove(0);
            let v = self.on_its_way[0].1.clone();
            if self.goes_well(who, &format!("hears {v}")) {
                self.games[who].hears(&v, &self.server.data, self.now);
            }
        }
    }

    /// `who`'s game comes into the server's world.
    async fn joins(&mut self, who: usize) {
        let key = self.games[who].key.clone();
        let world = self.server.state.game_world.read().await;
        let v = json!({ "lying": server_lying::welcome_field(&self.server.state, &world, &key), "loans": server_lending::welcome_field(&self.server.state, &world, &key) });
        drop(world);
        self.server_says().await;
        if self.goes_well(who, &format!("is welcomed {v}")) {
            let g = &mut self.games[who];
            g.mine(&self.server.data).welcomed(&v);
            g.loans(&self.server.data).welcomed(&v);
            g.line = true;
        }
    }

    /// A second goes by: each game hears what there is, saves and says what it has to, and then the people do what they do.
    async fn second(&mut self) {
        self.now += 1.0;
        self.everybody_hears();
        let server = self.server;
        for who in 0..self.games.len() {
            self.games[who].sums_up(items_of(&server.data).unwrap());
            if self.games[who].giving.wants_save(self.now) && self.goes_well(who, "saves") {
                let g = &mut self.games[who];
                g.saves[1] = written(&g.world, &g.gui.build.placed_items);
                g.giving.on_saved(true, self.now);
            }
            if !self.games[who].line {
                self.joins(who).await;
            }
            if !self.games[who].line {
                continue;
            }
            if let Some(word) = self.games[who].mine(&server.data).word("s", self.now) {
                self.sends(who, word).await;
            }
            for id in self.games[who].loans(&server.data).let_go_of() {
                self.sends(who, json!({ "type": "game_lend_back", "id": id, "at": AT })).await;
            }
        }
        for (who, word) in self.act() {
            self.sends(who, word).await;
        }
    }

    /// Everybody does what the story has them do, if they can: what their games say of it, in the order in which the server hears it.
    fn act(&mut self) -> Vec<(usize, Value)> {
        match self.story {
            Story::PutDown | Story::TwoReach | Story::BothAtOnce => {
                self.ada_parts_with(None);
                let mut words = self.reaches(BEN);
                if self.story == Story::TwoReach {
                    words.extend(self.reaches(CYN));
                }
                words
            }
            Story::HeldOut => {
                self.ada_parts_with(Some(BEN));
                self.takes(BEN)
            }
            Story::TakenBack { ada_first } => {
                self.ada_parts_with(Some(BEN));
                let mut words = self.takes(BEN);
                if let (Tap::Off(id), true) = (self.games[ADA].giving.tap(), self.games[ADA].line) {
                    let at = if ada_first { 0 } else { words.len() };
                    words.insert(at, (ADA, json!({ "type": "game_offer_off", "id": id })));
                }
                words
            }
            Story::Borrowed => {
                let has_it = !self.games[BEN].outfit().borrowed.is_empty();
                if self.up && has_it {
                    // Ben lets go of it; his game says so in the next second.
                    let p = player(&self.games[BEN].world).unwrap();
                    self.games[BEN].world.get::<&mut Outfit>(p).unwrap().take_off("grip_r");
                }
                self.up |= has_it || self.now > 20.0;
                let mut words = if self.up { Vec::new() } else { self.reaches(BEN) };
                if self.games[ADA].line && self.down_said == self.up {
                    self.down_said = !self.up;
                    let o = self.games[ADA].outfit();
                    let hands: Vec<Value> = HANDS.iter().filter_map(|h| {
                        let (wear, quality) = o.worn.get(*h).copied().unwrap_or_default();
                        Some(json!({ "hand": h, "goods": { "item": o.equipped.get(*h)?, "qty": 1, "wear": wear, "quality": quality }, "at": AT }))
                    }).collect();
                    words.push((ADA, json!({ "type": "game_attack_down", "down": !self.up, "hands": hands })));
                }
                words
            }
        }
    }

    /// `person`, as the server tells `viewer` of them, with the name they go by here.
    fn told(&self, viewer: usize, person: usize) -> Person {
        let world = self.server.state.game_world.try_read().unwrap();
        Person { name: Some(NAMES[person].into()), ..world.person_told(&self.games[viewer].key, &self.games[person].key) }
    }

    /// Ada puts down what is in her hand, or holds her ropes out to `to`, as `let_go` does it.
    fn ada_parts_with(&mut self, to: Option<usize>) {
        let data = &self.server.data;
        let to = to.map(|who| self.told(ADA, who));
        let g = &mut self.games[ADA];
        if g.tries == 0 || !g.line || g.giving.out.is_some() || !g.mine(data).knows() {
            return;
        }
        let goods = match &to {
            Some(_) => out_of_pack(&mut g.world, &g.gui, ropes(5)),
            None => out_of_hand(&mut g.world, items_of(data), None).map(|(goods, _)| goods),
        };
        if let Some(goods) = goods {
            g.tries -= 1;
            g.mine(data).hold(goods, "s".into(), AT, to);
        }
    }

    /// `who` reaches for all that Ada has put down, or that lies there to be borrowed: once it is all there.
    fn reaches(&mut self, who: usize) -> Vec<(usize, Value)> {
        let (items, ada) = (items_of(&self.server.data), self.told(who, ADA).who);
        let g = &mut self.games[who];
        let mut there: Vec<(u32, hecs::Entity)> = g.world.query::<(hecs::Entity, &Dropped)>().iter().filter(|(_, d)| d.shared.as_ref().is_some_and(|s| s.by.who == ada && !s.asked)).map(|(e, d)| (d.goods.wear, e)).collect();
        there.sort_by_key(|(wear, _)| *wear);
        if !g.line || (self.story == Story::BothAtOnce && there.len() < 2) {
            return Vec::new();
        }
        let mut words = Vec::new();
        for (_, e) in there {
            match reach_for(&mut g.world, items, e) {
                Reached::Ask { id, home } => words.push((who, json!({ "type": "game_pick_up", "id": id, "home": home }))),
                Reached::NoRoom(_) => g.no_room += 1,
                r => panic!("a server keeps it: {r:?}"),
            }
        }
        words
    }

    /// `who` takes what Ada holds out to them.
    fn takes(&mut self, who: usize) -> Vec<(usize, Value)> {
        let ada = self.told(who, ADA).who;
        let g = &mut self.games[who];
        if !g.line {
            return Vec::new();
        }
        match g.mine(&self.server.data).takes(&ada) {
            Reached::Ask { id, home } => vec![(who, json!({ "type": "game_pick_up", "id": id, "home": home }))],
            Reached::NoRoom(_) => {
                g.no_room += 1;
                Vec::new()
            }
            _ => Vec::new(),
        }
    }

    /// Play until nothing more happens; then what still lies there or is held out goes home, everybody joins once more, and so on until
    /// the server has nothing left.
    async fn plays(&mut self) -> Result<(), String> {
        let (mut quiet, mut joined_again) = (0, false);
        for _ in 0..200 {
            let before = self.moments;
            self.second().await;
            quiet = if self.moments > before { 0 } else { quiet + 1 };
            if quiet < 3 || (self.story == Story::Borrowed && !self.up) {
                continue;
            }
            let far = Now { real_s: i64::MAX / 2, world_s: 0.0 };
            let late = self.server.state.db.tidy_up(far, &Rules::default(), &|_| false).unwrap();
            if late.is_empty() && joined_again {
                return Ok(());
            }
            self.log.push(format!("     {} go home, and everybody joins again", late.len()));
            self.games.iter_mut().for_each(|g| g.line = false);
            self.on_its_way.clear();
            self.down_said = false;
            (quiet, joined_again) = (0, late.is_empty());
        }
        Err("it never comes to rest".into())
    }
}

/// Tell `story` once, with Ben's backpack holding `room_l`, and `wrong` at these moments. The telling, or what is not as it should be.
async fn tell<'a>(server: &'a Server, story: Story, room_l: f32, wrong: Option<(Wrong, Vec<usize>)>) -> Result<Telling<'a>, String> {
    let id = rand::random::<u32>();
    let key = |who: usize| format!("{}{id:08x}", NAMES[who].to_lowercase());
    let hands = [hammer(40), hammer(7)];
    let (ropes, hands) = match story {
        Story::HeldOut | Story::TakenBack { .. } => (5, &hands[..0]),
        Story::BothAtOnce => (0, &hands[..]),
        _ => (0, &hands[..1]),
    };
    let mut games = vec![Game::new(key(ADA), ROOM_L, ropes, hands), Game::new(key(BEN), room_l, 0, &[])];
    if story == Story::TwoReach {
        games.push(Game::new(key(CYN), ROOM_L, 0, &[]));
    }
    for (who, g) in games.iter().enumerate() {
        server.state.game_world.write().await.spawn_player(&g.key, [who as f32, FLOOR + 1.7, 0.5]);
        server.state.db.set_reach_settings(&g.key, &[("give", "anyone")]).unwrap();
    }
    let all = sum(&games);
    let what = format!("{story:?}, Ben has room for {room_l} l, {wrong:?}");
    let mut t = Telling { server, rx: server.state.broadcast_tx.subscribe(), story, games, on_its_way: Vec::new(), now: 0.0, moments: 0, wrong, log: Vec::new(), down_said: false, up: false };
    let rest = t.plays().await;
    server.state.game_world.write().await.entities = Default::default();
    let mut bad: Vec<String> = rest.err().into_iter().collect();
    if sum(&t.games) != all {
        bad.push(format!("there were {all:?}, and there are {:?}", sum(&t.games)));
    }
    let world = server.state.game_world.read().await;
    let loans: Vec<Value> = t.games.iter().map(|g| server_lending::welcome_field(&server.state, &world, &g.key)).collect();
    drop(world);
    if loans.iter().any(|l| *l != json!({ "borrowed": [], "lent": [] })) || !server_lending::lying(&server.state).is_empty() {
        bad.push(format!("the server still lends: {loans:?}"));
    }
    if t.games.iter().any(|g| !g.outfit().borrowed.is_empty() || g.has().iter().any(|(place, ..)| ["held", "lent", "floor"].contains(place))) {
        bad.push("something is on its way, or lent".to_string());
    }
    let has: Vec<_> = t.games.iter().map(Game::has).collect();
    // What a game that stops now has on its disk.
    t.games.iter_mut().for_each(|g| g.starts_from(1));
    if sum(&t.games) != all {
        bad.push(format!("there were {all:?}, and on the disks there are {:?}", sum(&t.games)));
    }
    if bad.is_empty() { Ok(t) } else { Err(format!("\n{what}: {}\n{has:?}\n{}", bad.join("; "), t.log.join("\n"))) }
}

/// Tell `story` with nothing wrong, and then with everything that can go wrong at every moment of it. The first telling.
async fn whatever_goes_wrong(server: &Server, story: Story, room_l: f32) -> Telling<'_> {
    let well = tell(server, story, room_l, None).await.unwrap_or_else(|e| panic!("{e}"));
    let (mut bad, mut n) = (Vec::new(), 0);
    for at in 1..=well.moments {
        for wrong in [Wrong::Line, Wrong::Stops, Wrong::OldSave] {
            for when in [vec![at], vec![at, at + 3]] {
                n += 1;
                bad.extend(tell(server, story, room_l, Some((wrong, when))).await.err());
            }
        }
    }
    assert!(bad.is_empty(), "{} of {n} tellings end badly, the first of them:{}", bad.len(), bad.iter().take(3).cloned().collect::<String>());
    assert!(well.moments > 12, "{}", well.log.join("\n"));
    well
}

/// PUT DOWN AND PICKED UP: Ben has it, as it was, and Ada does not. With no room for it in his backpack he does not even ask, and it goes
/// home to her.
///
/// RED 2026-12-25 with each of: a save forgets what is held; said again, it is put down again; it is put down before the list
/// has come; what was sent on a line that was cut is sent no more; the server never says that that was all.
#[tokio::test]
async fn put_down_and_picked_up_it_is_once_there() {
    let s = Server::new("down");
    let t = whatever_goes_wrong(&s, Story::PutDown, ROOM_L).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![], vec![("pack", "hammer_0 40/2".into(), 1)]));
    assert_eq!(t.games[BEN].got(), [&hammer(40)]);

    let t = whatever_goes_wrong(&s, Story::PutDown, 0.1).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![("stored", "hammer_0 40/2".into(), 1)], vec![]));
    assert!(t.games[BEN].no_room > 0 && t.games[BEN].said.is_empty());
}

/// TWO REACH FOR IT IN THE SAME MOMENT: one has it, and the other is told that it is gone.
///
/// RED 2026-12-25 with each of: what is picked up lies there still; nobody says that it is gone.
#[tokio::test]
async fn of_two_who_reach_for_it_one_has_it() {
    let s = Server::new("two");
    let t = whatever_goes_wrong(&s, Story::TwoReach, ROOM_L).await;
    assert_eq!(t.games.iter().map(|g| g.has().len()).collect::<Vec<_>>(), [0, 1, 0]);
    assert_eq!((t.games[BEN].said.as_slice(), t.games[CYN].said.as_slice()), (&[Says::Got(hammer(40))][..], &[Says::Gone][..]));
}

/// THE BACKPACK IS FULL BY THE TIME THE SECOND ONE COMES: that one is in home storage, as it was.
///
/// RED 2026-12-25 with what has no room is gone.
#[tokio::test]
async fn what_comes_to_a_full_backpack_is_in_storage() {
    let s = Server::new("full");
    let t = whatever_goes_wrong(&s, Story::BothAtOnce, ONE_HAMMER_L).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![], vec![("pack", "hammer_0 7/2".into(), 1), ("stored", "hammer_0 40/2".into(), 1)]));
}

/// HELD OUT AND TAKEN: Ben has all five, and Ada is told who took them. With no room for them he does not even ask, and she has them back.
///
/// RED 2026-12-25 with each of: each line is done every time; an older save keeps what has gone.
#[tokio::test]
async fn held_out_and_taken_it_is_once_there() {
    let s = Server::new("out");
    let t = whatever_goes_wrong(&s, Story::HeldOut, ROOM_L).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![], vec![("pack", "rope_0 0/0".into(), 5)]));
    assert_eq!(t.games[BEN].got(), [&ropes(5)]);
    assert!(matches!(t.games[ADA].said.as_slice(), [.., Says::Offer(Heard::Taken(out))] if out.to.called() == "Ben"), "{:?}", t.games[ADA].said);

    let t = whatever_goes_wrong(&s, Story::HeldOut, 0.1).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![("pack", "rope_0 0/0".into(), 5)], vec![]));
    assert!(t.games[BEN].no_room > 0 && t.games[BEN].got().is_empty());
}

/// TAKEN AND TAKEN BACK IN THE SAME MOMENT: whoever's word is there first has them, and the other does not.
///
/// RED 2026-12-25 with it can be taken though it was taken back.
#[tokio::test]
async fn taken_and_taken_back_at_once_one_has_it() {
    let s = Server::new("back");
    let t = whatever_goes_wrong(&s, Story::TakenBack { ada_first: false }, ROOM_L).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![], vec![("pack", "rope_0 0/0".into(), 5)]));
    let t = whatever_goes_wrong(&s, Story::TakenBack { ada_first: true }, ROOM_L).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![("pack", "rope_0 0/0".into(), 5)], vec![]));
    assert!(t.games[BEN].said.contains(&Says::Gone) && t.games[ADA].said.contains(&Says::Back(ropes(5))));
}

/// BORROWED IN A FIGHT, IT IS ADA'S ALL THE WHILE: in her hand again at the end, and nobody else has one.
///
/// RED 2026-12-25 with each of: a loan that nobody has goes on; what is lent is not in the save.
#[tokio::test]
async fn what_was_borrowed_is_its_owners_again() {
    let s = Server::new("lent");
    let t = whatever_goes_wrong(&s, Story::Borrowed, ROOM_L).await;
    assert_eq!((t.games[ADA].has(), t.games[BEN].has()), (vec![("hand", "hammer_0 40/2".into(), 1)], vec![]));
    assert!(matches!(t.games[BEN].said_of_loans.as_slice(), [lending::Says::Borrowed { item, .. }, ..] if item == "hammer_0"), "{:?}", t.games[BEN].said_of_loans);
    assert!(matches!(t.games[ADA].said_of_loans.as_slice(), [lending::Says::Lent { .. }, lending::Says::Over(lending::Over::Mine { in_hand: true, .. })]), "{:?}", t.games[ADA].said_of_loans);
}
