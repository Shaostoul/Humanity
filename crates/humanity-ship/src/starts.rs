//! The STARTS: the kinds of home a new player can start in, as data (ship homes increment 6,
//! docs/design/ship-homes-increment-6-plan.md section 3.1).
//!
//! data/homes/starts.ron holds one row per start (the homestead alone since 2026-12-18): the home design it
//! builds, the plot kind it lives on, its households (the old Settings choice of Family or Solo,
//! now per start), what each of food, water, energy and fertilizer asks of the player by default,
//! the ship's shared places it relies on, what a new character carries, the home's storage at the
//! start, the opening quest, whether the home has its own air, and which of the homestead's world
//! content it carries. The relay reads it to give a player a plot of the kind they asked for, the
//! game to build that home and load its household, and both agree because both read this file
//! (disk first, else the copy built into the exe, `embedded_data::STARTS_RON`).
//!
//! The `game_home` wire shapes live here too, so the relay, the game and the web test share them:
//! `game_home_request` asks where you live on this server and what is free, `game_choose_home`
//! chooses a start while you hold no home there, `game_move_home` moves the home you hold to another plot, and all
//! three are answered with `game_home`
//! (`HomeAnswer`), to the asker alone.
//!
//! Compiled into the relay as well as the game: nothing here may use a native-only crate.

use serde::{Deserialize, Serialize};
use std::path::Path;

/// The starts file, under data/.
pub const STARTS_FILE: &str = "homes/starts.ron";

/// How a domain (food, water, energy, fertilizer) is looked after by default
/// (docs/design/engagement-modes.md): by your own hands, from the ship's stores, by machines you set up, with
/// others, or in the background by the ship.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Engagement {
    Direct,
    Stores,
    Automation,
    Cooperative,
    Background,
}

/// One start's default engagement per domain. Shown in words; nothing else reads it yet.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EngagementDefaults {
    pub food: Engagement,
    pub water: Engagement,
    pub energy: Engagement,
    pub fertilizer: Engagement,
}

/// Who lives in a start's home: an id a save records ("family", "solo"), the words the choice
/// shows, and the machine file under data/machines/ it loads.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Household {
    pub id: String,
    pub name: String,
    pub machines: String,
}

/// The homestead's world content a start's home carries (src/engine/world_load.rs spawns each
/// only for a home that lists it): the herd, the wild spawns, the decoration plants, the
/// showcase garden's first planting, the hologram.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HomeContent {
    Herd,
    WildSpawns,
    Decorations,
    ShowcaseGarden,
    Hologram,
}

/// What already grows in some of a new home's machines (2026-12-22). Every place of `machines` (a
/// bed's plots, a tower's cups) holds a plant: the first place `crops`' first at `grown`'s first, and so
/// on, each list begun again when it runs out.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Growing {
    /// The machines' own ids in the household's file ("cool_bed_0": the first of its cool beds).
    pub machines: Vec<String>,
    /// plants.csv ids. Left out for a tower: what its own design plants.
    #[serde(default)]
    pub crops: Vec<String>,
    /// How far along each plant is, 0 (just sown) to 1 (ripe).
    pub grown: Vec<f32>,
}

/// One start: a row of data/homes/starts.ron (its header says what each field means).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Start {
    pub id: String,
    pub name: String,
    pub sentence: String,
    pub offered: bool,
    /// A DRAFT for developers (2026-11-13, the room program's homesteads): an offered start that only
    /// a game in the Dev play mode lists and makes (the new-home row in Dev), never a relay and never
    /// the list a player chooses from outside Dev (`offered`, `for_plot_kind`). A save that names one
    /// still loads it (`resolve`), so a Dev player's home of a draft kind is kept. Left out of the
    /// file while false.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub dev: bool,
    /// Why a start is not offered yet, shown on its greyed row. Empty for an offered start.
    #[serde(default)]
    pub not_offered_why: String,
    /// data/homes/shipped/<design>.ron; its `kind` must equal `plot_kind`.
    pub design: String,
    pub plot_kind: String,
    /// The first is the default.
    pub households: Vec<Household>,
    pub engagement: EngagementDefaults,
    /// zone_types.ron ids this start relies on aboard.
    pub shared: Vec<String>,
    /// What a new character carries: (items.csv id, how many).
    pub kit: Vec<(String, u32)>,
    /// The home's storage at the start, a places file under data/ ("" for none).
    pub storage: String,
    /// The quest a new character is given, or None.
    pub opening: Option<String>,
    /// False: the home is on the ship's ventilation and breathes the ship's air.
    pub own_air: bool,
    pub home_content: Vec<HomeContent>,
    /// What already grows there; the rest of its beds and towers stand empty.
    #[serde(default)]
    pub growing: Vec<Growing>,
}

/// The whole starts file.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Starts {
    /// The start a player who asks for nothing gets; offered.
    pub default: String,
    pub starts: Vec<Start>,
    /// The quest (data/quests/) given to somebody who is a guest in a shared world: first steps that need no home.
    #[serde(default)]
    pub guest_opening: Option<String>,
}

/// True for a start id a relay accepts in `game_join`: 1 to 32 characters of a-z, 0-9, - and _.
pub fn is_start_id(s: &str) -> bool {
    !s.is_empty() && s.len() <= 32 && s.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-' || b == b'_')
}

/// Every start's opening quest, as (start id, quest id), read once per run. Avatar's Quests section's
/// Available list asks every frame which quests are some start's opening, so a player is never
/// offered another start's (2026-10-12: a homestead player was offered the Cabin's "Settling
/// In", and a Cabin player the homestead's "First Steps").
pub fn opening_quests(data_dir: &Path) -> &'static [(String, String)] {
    static OPENINGS: std::sync::OnceLock<Vec<(String, String)>> = std::sync::OnceLock::new();
    OPENINGS.get_or_init(|| {
        Starts::load(data_dir).starts.iter().filter_map(|s| s.opening.clone().map(|q| (s.id.clone(), q))).collect()
    })
}

impl Starts {
    /// Parse a starts file and check it (`validate`): what `load` builds the disk copy and the
    /// built-in copy with, so a file that parses but breaks a rule is set aside like one that
    /// does not parse.
    pub fn parse(bytes: &[u8]) -> Result<Starts, String> {
        let starts: Starts = humanity_core::data_parse::parse_ron(bytes)?;
        starts.validate()?;
        Ok(starts)
    }

    /// data/homes/starts.ron from `data_dir`: the disk copy when this version can read it and it
    /// keeps the rules, else the copy built into the exe, which `load_data_or_embedded` logs
    /// (BUG-133). Both failing is a broken build (a test holds the built-in copy to the rules),
    /// and nothing in the game or the relay can place a player without starts, so that stops here
    /// with the reason rather than going on with none.
    pub fn load(data_dir: &Path) -> Starts {
        humanity_core::embedded_data::load_data_or_embedded(data_dir, STARTS_FILE, Self::parse)
            .unwrap_or_else(|e| panic!("{e}: this build has no starts to give anyone a home"))
    }

    /// The start with this id, offered or not.
    pub fn get(&self, id: &str) -> Option<&Start> {
        self.starts.iter().find(|s| s.id == id)
    }

    /// The default start (`default`, offered once validated).
    pub fn default_start(&self) -> &Start {
        self.get(&self.default)
            .or_else(|| self.starts.iter().find(|s| s.offered))
            .or_else(|| self.starts.first())
            .expect("a starts file lists at least one start (validate)")
    }

    /// The start a player who asked for `asked` gets: that start when it exists and is offered,
    /// else the default (an unknown id, a start not offered yet, or no ask at all).
    pub fn resolve(&self, asked: Option<&str>) -> &Start {
        asked.and_then(|a| self.get(a)).filter(|s| s.offered).unwrap_or_else(|| self.default_start())
    }

    /// The first OFFERED start whose plots are of `kind`: what a plot of that kind holds. A draft for
    /// developers (`dev`) is never one.
    pub fn for_plot_kind(&self, kind: &str) -> Option<&Start> {
        self.starts.iter().find(|s| s.offered && !s.dev && s.plot_kind == kind)
    }

    /// The household `household` of the start `start`: the start's first household when it has
    /// no such household, and the default start's when there is no such start.
    pub fn household(&self, start: &str, household: &str) -> &Household {
        let s = self.get(start).unwrap_or_else(|| self.default_start());
        s.households
            .iter()
            .find(|h| h.id == household)
            .or_else(|| s.households.first())
            .or_else(|| self.default_start().households.first())
            .expect("every start has a household (validate)")
    }

    /// The starts a player may choose, in file order: the offered ones, drafts for developers left out.
    pub fn offered(&self) -> impl Iterator<Item = &Start> {
        self.starts.iter().filter(|s| s.offered && !s.dev)
    }

    /// The rules every starts file keeps, whatever it holds: at least one start; every id a
    /// start id and unique; the default names an offered start; every start has households, each
    /// with a unique id and a plain machine file name; an offered start names its design and plot
    /// kind; a start not offered says why; no kit line carries nothing. (Whether the design is
    /// built in, the machine files load, the kit's items exist and the opening is a quest are the
    /// tests' to check against the data, below.)
    pub fn validate(&self) -> Result<(), String> {
        if self.starts.is_empty() {
            return Err("the starts file lists no start".into());
        }
        let mut seen = std::collections::HashSet::new();
        for s in &self.starts {
            if !is_start_id(&s.id) {
                return Err(format!("'{}' is not a start id (1 to 32 of a-z, 0-9, - and _)", s.id));
            }
            if !seen.insert(s.id.as_str()) {
                return Err(format!("the start '{}' is listed twice", s.id));
            }
            if s.households.is_empty() {
                return Err(format!("the start '{}' has no household", s.id));
            }
            let mut households = std::collections::HashSet::new();
            for h in &s.households {
                if h.id.is_empty() || !households.insert(h.id.as_str()) {
                    return Err(format!("the start '{}' has an empty or repeated household id '{}'", s.id, h.id));
                }
                let plain = !h.machines.is_empty() && h.machines.ends_with(".ron") && !h.machines.contains(['/', '\\']) && !h.machines.contains("..");
                if !plain {
                    return Err(format!("the start '{}' household '{}' names '{}', not a file in data/machines/", s.id, h.id, h.machines));
                }
            }
            if s.offered && (s.design.is_empty() || s.plot_kind.is_empty()) {
                return Err(format!("the start '{}' is offered but names no design or plot kind", s.id));
            }
            if !s.offered && s.not_offered_why.trim().is_empty() {
                return Err(format!("the start '{}' is not offered and does not say why", s.id));
            }
            if let Some((item, _)) = s.kit.iter().find(|(_, n)| *n == 0) {
                return Err(format!("the start '{}' carries none of {item}", s.id));
            }
            if let Some(g) = s.growing.iter().find(|g| g.grown.is_empty() || g.grown.iter().any(|a| !(0.0..=1.0).contains(a))) {
                return Err(format!("the start '{}': the plants at {:?} are {:?} grown; give each a share from 0 to 1", s.id, g.machines, g.grown));
            }
        }
        match self.get(&self.default) {
            None => Err(format!("the default start '{}' is not a start", self.default)),
            Some(d) if !d.offered => Err(format!("the default start '{}' is not offered", self.default)),
            Some(d) if d.dev => Err(format!("the default start '{}' is a draft for developers", self.default)),
            Some(_) => Ok(()),
        }
    }
}

// ── The game_home wire (3.1 "Wire shapes") ──────────────────────────────────────────────────

/// `{type}`: where do I live on this server, and what is free?
pub const HOME_REQUEST: &str = "game_home_request";
/// `{type, start}`: give me a home of this start (only while I hold none here).
pub const CHOOSE_HOME: &str = "game_choose_home";
/// "My home is to be on this plot" (`plot`, its id: home_cells.rs): the home I hold here moves there, and if I
/// hold none, that one is mine.
pub const MOVE_HOME: &str = "game_move_home";
/// A bunk in the barracks, for somebody no home is free for; and on or off the emergency transport list (`join`).
pub const TAKE_BUNK: &str = "game_take_bunk";
pub const TRANSPORT_LIST: &str = "game_transport_list";
/// "Who may come into my home" (`who`: build_permission.rs `HomeGuests`).
pub const HOME_GUESTS: &str = "game_home_guests";
/// While homes are not open yet, this server's owner takes the home they are offered (`HomeAnswer::own_home`): held for them, and theirs.
pub const OWN_HOME: &str = "game_own_home";
/// This server's owner gives the home they live in back: it is held for them no more, and what they built is packed for their next one.
pub const GIVE_HOME_BACK: &str = "game_give_home_back";
/// To everybody in the shared world: which homes everybody may now come into (`open`) and may no longer (`shut`),
/// by their plots. The welcome's `open_homes` has them all.
pub const OPEN_HOMES: &str = "game_open_homes";
/// "Here the house stands on my plot" (`boxes`: x0, z0, x1, z1 in metres from the plot's corner, indoors.rs). Everything else there is garden.
pub const HOUSE: &str = "game_house";
/// "Which of my friends' homes may I come into?" (`passes`: whose `key`, and the `pass` they gave the asker), and its
/// answer (`asked`, the serial numbers of the passes it is about; `homes`, a `serial` and a `plot` each).
pub const FRIENDS_HOMES: &str = "game_friends_homes";
/// The most passes in one such question: a pass is 8 KB at most, and with whose it is that is well under the server's 128 KB.
pub const PASSES_AT_ONCE: usize = 8;
/// The server takes such a question from one person this often at the most, milliseconds: every pass in it costs a signature check.
pub const FRIENDS_ASK_EVERY_MS: u64 = 2000;
/// A knock at the home on `plot`; and to the person who lives there, whose (`by`, and the `name` they go by in the world). Whoever knocked gets no answer to it.
pub const KNOCK: &str = "game_knock";
/// The person who lives there lets `by` in; and to that one, into which home and for how long (`plot`, `for_s`).
pub const LET_IN: &str = "game_let_in";
/// How long after a knock the next one goes, at whichever door, seconds.
pub const KNOCK_AGAIN_S: f64 = 60.0;
/// How long after a knock its door can still be opened, seconds.
pub const ANSWER_KNOCK_S: f64 = 120.0;
/// How long somebody let in after a knock may stay, seconds.
pub const LET_IN_FOR_S: f64 = 3600.0;
/// "Who is in my home now?", and its answer to the asker alone (`people`, a `key` and a `name` each).
pub const IN_MY_HOME: &str = "game_in_my_home";
/// The person who lives there shows `who` out, or lets them come again (`out`, true or false); and to that one, of which home
/// (`plot`, `out`).
pub const SHOW_OUT: &str = "game_show_out";
/// What the asker built at the home of whoever gave them `permit`, to live there, goes home with them; its answer (`plot`, and
/// `pieces`, a `piece_id` and a `blueprint_id` each); and that they have put those away (`got`).
pub const THINGS_HOME: &str = "game_things_home";
/// How long somebody shown out stays out, seconds.
pub const SHOWN_OUT_FOR_S: f64 = 86_400.0;
/// The answer to every question and wish about one's own home here (`HOME_REQUEST` to `GIVE_HOME_BACK`), to the asker alone:
/// `HomeAnswer` plus `type`.
pub const HOME_ANSWER: &str = "game_home";

/// The home the asker holds on this server: the plot id, its kind, and the start that kind is.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct HeldHome {
    pub id: String,
    pub kind: String,
    pub start: String,
    /// Its number on its ring's list of homes, 1 for the nearest to the first town hall.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<u32>,
}

/// One start as the answer offers it: its words (from the server's own starts file, so a client
/// never shows a copy of its own), whether it may be chosen, why not, and how many plots of its
/// kind nobody holds.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct StartOffer {
    pub id: String,
    pub name: String,
    pub sentence: String,
    pub offered: bool,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub why_not: String,
    pub free: u32,
}

impl StartOffer {
    /// A start as offered, with `free` plots of its kind free.
    pub fn of(start: &Start, free: u32) -> StartOffer {
        StartOffer {
            id: start.id.clone(),
            name: start.name.clone(),
            sentence: start.sentence.clone(),
            offered: start.offered,
            why_not: if start.offered { String::new() } else { start.not_offered_why.clone() },
            free,
        }
    }
}

/// Why a choice was refused.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HomeRefusal {
    /// You already hold a home on this ship (moving house comes later).
    HoldsOne,
    /// No plot of that kind is free.
    Full,
    /// That start is unknown or not offered.
    NotOffered,
    /// The server's ship did not load.
    NoShip,
    /// Asked again too soon.
    Again,
    /// Moving house, and that plot is no home, or takes another kind than yours.
    NotAHome,
    /// Moving house, and somebody lives there. Never who.
    Taken,
    /// A bunk or the transport list asked for, and a home is free.
    HomeFree,
    /// The transport list asked for, and a bunk is free.
    BunkFree,
    /// Every bunk in the barracks is taken.
    NoBunk,
    /// Moving house, and you moved less than the server's wait ago (`HomeAnswer::wait_s` says how long is left).
    TooSoon,
    /// This server gives no homes yet (`HomeAnswer::open`).
    NotOpen,
    /// You are a visitor here (the relay's visitors.rs): a home is for people somebody verified.
    Visitor,
}

/// WHERE EVERYBODY GOES WHEN NO HOME IS FREE (the operator, 2026-12-23): a bunk in the barracks, and with those full
/// the emergency transport list for the next mothership. How many there are of each, and the asker's own place on
/// either: numbers only, nobody is told who the others are.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Room {
    pub bunks: u32,
    pub bunks_free: u32,
    /// How many people are on the list: how many homes the ship is short of.
    pub waiting: u32,
    /// The asker has a bunk.
    pub bunk: bool,
    /// The asker's number on the list, or 0.
    pub number: u32,
}

/// Homes and bunks of a whole ship that are taken, and people waiting for one: how many there are, or how many more
/// than some days ago (less than none, when some went back).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeCounts {
    pub homes: i64,
    pub bunks: i64,
    pub waiting: i64,
}

fn is_false(b: &bool) -> bool {
    !*b
}

fn is_zero(n: &u32) -> bool {
    *n == 0
}

/// A home that went to somebody else while its holder stayed away and the ship was full (2026-12-24,
/// src/relay/handlers/homes_away.rs), or one whose plot the ship has no more since its files changed: what its holder is told
/// when they come back, in the app's own words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HomeWent {
    /// They had been away longer than this many days. 0: nobody was given it, the ship changed.
    pub days: u32,
    /// How many of the pieces that stood on their plot are packed for them still.
    pub kept: u32,
}

/// The `game_home` answer: the asker's own home here (None: none), the starts with their free
/// counts, and for a choice or a move, whether it was made, or why not in a sentence.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct HomeAnswer {
    pub plot: Option<HeldHome>,
    pub starts: Vec<StartOffer>,
    /// The ring asked about (`"ring": 0` in the message), one letter a plot: which homes are free. Never who
    /// lives where.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub map: Option<crate::home_cells::RingMap>,
    /// The barracks and the transport list.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub room: Option<Room>,
    /// How many more there are than seven days ago; with the map.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_7_days: Option<HomeCounts>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub chose: bool,
    /// Your home is on another plot now, `plot` (with `chose`: your first here).
    #[serde(default, skip_serializing_if = "is_false")]
    pub moved: bool,
    /// The whole seconds until you may move house; not there when you may.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wait_s: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub refused: Option<HomeRefusal>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub message: String,
    /// Whether this server gives homes at all yet (data/server/homes.ron `open`). Not there in an answer that says
    /// nothing of homes (too busy, no ship).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub open: Option<bool>,
    /// With `open`: homes here may be reset later, and whoever picks one is told so (data/server/homes.ron `may_reset`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub may_reset: bool,
    /// The plot of the home held for them, while they live elsewhere or nowhere: they may move there at any time, homes open or not.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub held_for_you: Option<String>,
    /// The asker owns this server: they may give the home they have here back (`GIVE_HOME_BACK`).
    #[serde(default, skip_serializing_if = "is_false")]
    pub owner: bool,
    /// The home this server's owner can take for themselves with one button while homes are not open (`OWN_HOME`); nobody else's answer has it.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub own_home: Option<HeldHome>,
    /// They just gave theirs back.
    #[serde(default, skip_serializing_if = "is_false")]
    pub gave_back: bool,
    /// How many days this server keeps a home for somebody who does not sign in, once its ship is full. 0: for good, as is
    /// the home held for its holder.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub away_days: u32,
    /// Their home here went to somebody else while they were away longer than that, and they have not been told yet
    /// or have none again (`plot` says which).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub went: Option<HomeWent>,
    /// Who may come into the asker's home; not there when they have none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub guests: Option<humanity_core::build_permission::HomeGuests>,
}

impl HomeAnswer {
    /// The message as sent: this answer's fields with `"type": "game_home"`.
    pub fn to_message(&self) -> serde_json::Value {
        let mut v = serde_json::to_value(self).unwrap_or_else(|_| serde_json::json!({}));
        if let Some(o) = v.as_object_mut() {
            o.insert("type".into(), serde_json::Value::String(HOME_ANSWER.into()));
        }
        v
    }

    /// Read a received `game_home` message (None for any other message or a malformed one).
    pub fn from_message(v: &serde_json::Value) -> Option<HomeAnswer> {
        if v.get("type").and_then(|t| t.as_str()) != Some(HOME_ANSWER) {
            return None;
        }
        serde_json::from_value(v.clone()).ok()
    }
}

/// "a cabin", "an apartment": a start or kind name as a person says it mid-sentence.
fn a_or_an(name: &str) -> String {
    let word = name.replace(['_', '-'], " ").to_lowercase();
    let article = if word.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" };
    format!("{article} {word}")
}

/// "a homestead", "a homestead or a farm", "a homestead, a farm or a house".
fn either(names: &[&str]) -> String {
    let named: Vec<String> = names.iter().map(|n| a_or_an(n)).collect();
    match named.split_last() {
        None => String::new(),
        Some((last, [])) => last.clone(),
        Some((last, rest)) => format!("{} or {last}", rest.join(", ")),
    }
}

/// The sentence a refusal shows (`HomeAnswer::message`). `asked` is the start asked for, `held`
/// the asker's home here when they hold one, `free_names` the names of the offered starts that
/// still have a plot free.
pub fn refusal_words(r: HomeRefusal, asked: &Start, held: Option<&HeldHome>, free_names: &[&str]) -> String {
    const LATER: &str = "Moving to another kind of home comes in a later update.";
    match r {
        HomeRefusal::HoldsOne => match held {
            Some(h) => format!("You already have a home on this ship: {}, {}. {LATER}", a_or_an(&h.kind), crate::home_cells::plain_address(&h.id)),
            None => format!("You already have a home on this ship. {LATER}"),
        },
        HomeRefusal::Full => {
            let none = format!("No {} is free on this ship right now.", asked.name.to_lowercase());
            if free_names.is_empty() {
                none
            } else {
                format!("{none} You can have {} instead.", either(free_names))
            }
        }
        HomeRefusal::NotOffered if !asked.not_offered_why.trim().is_empty() => asked.not_offered_why.clone(),
        HomeRefusal::NotOffered => format!("{} homes are not offered on this ship.", asked.name),
        HomeRefusal::NoShip => "This server's ship did not load, so there is no home to choose.".into(),
        HomeRefusal::Again => "The server is busy; try again in a moment.".into(),
        HomeRefusal::NotAHome => "There is no home like yours at that address.".into(),
        HomeRefusal::Taken => "Somebody lives there already.".into(),
        HomeRefusal::HomeFree => "A home is free. Pick one on the map.".into(),
        HomeRefusal::BunkFree => "A bunk in the barracks is free. Take that one.".into(),
        HomeRefusal::NoBunk => "Every bunk in the barracks is taken.".into(),
        // The server adds how long is left (handlers/home_plots.rs).
        HomeRefusal::TooSoon => "You moved house a moment ago.".into(),
        HomeRefusal::NotOpen => "Homes on this server are not open yet.".into(),
        HomeRefusal::Visitor => "You are a visitor here. A home is for people whom somebody who runs this server has verified.".into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EACH START NAMES ITS OWN OPENING, READ ONCE (Avatar's Quests section leaves out every other
    /// start's, lib.rs's Available list). Seen red 2026-10-12 with `opening_quests` returning an
    /// empty list: "the homestead's opening is listed" failed. The file ships one start since
    /// 2026-12-18, so one opening.
    #[test]
    fn each_start_names_its_own_opening() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let openings = opening_quests(&data);
        let of = |start: &str| openings.iter().find(|(s, _)| s == start).map(|(_, q)| q.as_str());
        assert_eq!(of("homestead"), Some("gs_first_steps"), "the homestead's opening is listed");
        assert_eq!(openings.len(), the_file().starts.iter().filter(|s| s.opening.is_some()).count(), "one opening for each start that names one");
        assert!(std::ptr::eq(openings, opening_quests(&data)), "read once");
    }
    use std::path::PathBuf;

    /// What grows in a new home is grown by a share from just sown to ripe, and a row that says none, or
    /// one past ripe, is refused by its start's and its machines' names.
    ///
    /// Seen red 2026-12-22 with the shares not checked: "refused: ()", such a row read as good.
    #[test]
    fn a_growing_row_says_how_far_along_its_plants_are() {
        let with = |grown: Vec<f32>| {
            let mut file = the_file();
            file.starts[0].growing = vec![Growing { machines: vec!["cool_bed_0".into()], crops: vec!["lettuce".into()], grown }];
            file.validate()
        };
        assert_eq!(with(vec![0.0, 1.0]), Ok(()));
        for bad in [vec![], vec![0.5, 1.2], vec![f32::NAN]] {
            let said = with(bad.clone()).expect_err("refused");
            assert!(said.contains("homestead") && said.contains("cool_bed_0"), "{bad:?}: {said}");
        }
    }

    fn data_dir() -> PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// The repo's starts file as the game reads it from disk, held to the rules.
    fn the_file() -> Starts {
        Starts::parse(&std::fs::read(data_dir().join(STARTS_FILE)).expect("data/homes/starts.ron is in the repo"))
            .unwrap_or_else(|e| panic!("data/homes/starts.ron: {e}"))
    }

    /// The repo's file with two made-up starts beside its one, so the rules for choosing among
    /// several keep their tests now the file ships the homestead alone (the cabin and apartment
    /// starts went with the seed ship, 2026-12-18): "cabin", offered, on cabin plots, its one
    /// household "family" in cabin.ron, its opening gs_first_steps_cabin, relying on three shared
    /// places; and "apartment", not offered, saying why.
    fn with_two_more() -> Starts {
        let mut starts = the_file();
        let mut cabin = starts.starts[0].clone();
        cabin.id = "cabin".into();
        cabin.name = "Cabin".into();
        cabin.sentence = "A room of your own off a shared hall.".into();
        cabin.design = "cabin".into();
        cabin.plot_kind = "cabin".into();
        cabin.households = vec![Household { id: "family".into(), name: "Family".into(), machines: "cabin.ron".into() }];
        cabin.shared = vec!["mess_hall".into(), "room_bathroom".into(), "recreation".into()];
        cabin.opening = Some("gs_first_steps_cabin".into());
        let mut apartment = starts.starts[0].clone();
        apartment.id = "apartment".into();
        apartment.name = "Apartment".into();
        apartment.sentence = "A flat in a block.".into();
        apartment.design = "apartment".into();
        apartment.plot_kind = "apartment".into();
        apartment.offered = false;
        apartment.not_offered_why = "Apartments come in a later update.".into();
        starts.starts.push(cabin);
        starts.starts.push(apartment);
        starts.validate().expect("the made-up starts keep the file's rules");
        starts
    }

    /// EACH OFFERED START HAS PLOTS AND ITS PLACES ABOARD (ship homes increment 6, lane 1A): on the
    /// world ship (the generated ring since 2026-12-18), every start a player may choose has plots
    /// of its kind, and its design stands on each of them (`assemble`: the kind, the size, the
    /// door); and every shared place it relies on (`shared`, zone_types.ron ids) is a zone type and
    /// stands aboard, as a labelled volume of that type in one of the ship's zones. A start's
    /// "the washroom is down the hall" is true only while these hold.
    ///
    /// Seen red 2026-10-12 with the sixteen cabin plots' kind spelt "cabins": "the cabin start
    /// lives on cabin plots, and the shipped ship has none".
    #[test]
    fn each_offered_start_has_plots_and_its_places_aboard() {
        use crate::ship_structure::{HomeDesign, ShipStructure};
        let starts = the_file();
        let ship = ShipStructure::load_ship_file(&data_dir()).expect("the ship file loads");
        let of_each = crate::test_homes::one_of_each_kind(&ship);
        let types = crate::structure::zone_types();
        // The drafts for developers too (`dev`): a Dev game makes them, so they must stand.
        for s in starts.starts.iter().filter(|s| s.offered) {
            let plots: Vec<&str> = ship.plots.iter().filter(|p| p.kind == s.plot_kind && of_each.contains(&p.id)).map(|p| p.id.as_str()).collect();
            assert!(!plots.is_empty(), "the {} start lives on {} plots, and the shipped ship has none", s.id, s.plot_kind);
            let design = HomeDesign::built_in(&s.design).expect("the design is built in");
            for id in &plots {
                ship.clone().assemble(design.clone(), id).unwrap_or_else(|e| panic!("the {} start's home does not stand on {id}: {e}", s.id));
            }
            for place in &s.shared {
                assert!(types.iter().any(|t| &t.id == place), "the {} start relies on '{place}', which is not a zone type", s.id);
                let aboard = ship.zones.iter().flat_map(|z| z.body.zones.iter()).filter(|v| &v.type_id == place && !v.label.trim().is_empty()).count();
                assert!(aboard > 0, "the {} start relies on a {place} aboard, and the ship has none", s.id);
            }
        }
    }

    /// The copy built into the exe is the file in the repo, so a fresh install, a throwaway relay
    /// and a rig all agree on the starts with the data folder this exe was built from.
    ///
    /// Seen red 2026-10-12 with one sentence changed in the disk copy after the build: "the
    /// starts built into the exe are not data/homes/starts.ron" failed.
    #[test]
    fn the_built_in_starts_are_the_file() {
        let built_in = Starts::parse(humanity_core::embedded_data::STARTS_RON.as_bytes()).expect("the built-in starts parse and keep the rules");
        assert_eq!(built_in, the_file(), "the starts built into the exe are not data/homes/starts.ron");
        // And a data folder without the file gets the built-in copy (logged).
        let empty = humanity_core::test_temp::dir("starts_empty");
        assert_eq!(Starts::load(&empty), built_in);
    }

    /// Asking for a start nobody may choose gets the default, never that start: an unknown id, a
    /// start not offered yet, or no ask at all. A household the start lacks is its first, and a
    /// start that does not exist is the default's.
    ///
    /// Seen red 2026-10-12 with `resolve` returning any start it found: "an unoffered start
    /// resolves to the default" failed (it gave the apartment).
    #[test]
    fn an_unknown_or_unoffered_start_is_the_default() {
        let starts = with_two_more();
        let default = starts.default_start().id.clone();
        assert_eq!(starts.resolve(None).id, default);
        assert_eq!(starts.resolve(Some("palace")).id, default, "an unknown start resolves to the default");
        assert!(!starts.get("apartment").expect("the apartment row").offered);
        assert_eq!(starts.resolve(Some("apartment")).id, default, "an unoffered start resolves to the default");
        assert_eq!(starts.resolve(Some("cabin")).id, "cabin");
        assert_eq!(starts.for_plot_kind("cabin").map(|s| s.id.as_str()), Some("cabin"));
        assert_eq!(starts.for_plot_kind("apartment"), None, "no offered start lives on apartment plots yet");
        assert_eq!(starts.household("homestead", "solo").machines, "home_cell.ron");
        assert_eq!(starts.household("cabin", "solo").machines, "cabin.ron", "an unknown household is the first");
        assert_eq!(starts.household("cabin", "family").machines, "cabin.ron", "a cabin has one household");
        assert_eq!(starts.household("palace", "solo").machines, starts.household(&default, "solo").machines);
        // The rules a file must keep.
        let mut broken = starts.clone();
        broken.default = "apartment".into();
        assert!(broken.validate().unwrap_err().contains("not offered"));
        let mut broken = starts.clone();
        broken.starts[0].households.clear();
        assert!(broken.validate().unwrap_err().contains("no household"));
        let mut broken = starts.clone();
        broken.starts.push(broken.starts[0].clone());
        assert!(broken.validate().unwrap_err().contains("twice"));
        assert!(is_start_id("cabin") && !is_start_id("Cabin") && !is_start_id("") && !is_start_id(&"x".repeat(33)));
    }

    /// The `game_home` answer reads on the wire exactly as section 3.1 writes it: `type`, the
    /// asker's plot, each start's words and free count, and `chose`, `refused` and `message`
    /// only when they say something. It reads back the same.
    ///
    /// Seen red 2026-10-12 with `free` renamed `free_count`: "assert_eq!(wire, json!({..}))" (the
    /// held home's answer against its JSON) failed, the answer carrying "free_count" for "free".
    #[test]
    fn the_wire_reads_as_written() {
        let starts = with_two_more();
        let cabin = starts.get("cabin").unwrap();
        let apartment = starts.get("apartment").unwrap();
        let held = HomeAnswer {
            plot: Some(HeldHome { id: "c2".into(), kind: "cabin".into(), start: "cabin".into(), number: None }),
            starts: vec![StartOffer::of(cabin, 14), StartOffer::of(apartment, 0)],
            ..Default::default()
        };
        let wire = held.to_message();
        assert_eq!(
            wire,
            serde_json::json!({
                "type": "game_home",
                "plot": {"id": "c2", "kind": "cabin", "start": "cabin"},
                "starts": [
                    {"id": "cabin", "name": cabin.name, "sentence": cabin.sentence, "offered": true, "free": 14},
                    {"id": "apartment", "name": apartment.name, "sentence": apartment.sentence, "offered": false,
                     "why_not": apartment.not_offered_why, "free": 0},
                ],
            })
        );
        for absent in ["chose", "moved", "map", "wait_s", "room", "new_7_days", "refused", "message", "open", "away_days", "went"] {
            assert!(wire.get(absent).is_none(), "{absent} is left out when it says nothing");
        }
        assert_eq!(HomeAnswer::from_message(&wire), Some(held));

        let mine = HeldHome { id: "r0-38-0".into(), kind: "homestead".into(), start: "homestead".into(), number: None };
        let refused = HomeAnswer {
            plot: Some(mine.clone()),
            refused: Some(HomeRefusal::HoldsOne),
            message: refusal_words(HomeRefusal::HoldsOne, cabin, Some(&mine), &[]),
            ..Default::default()
        };
        let wire = refused.to_message();
        assert_eq!(wire["refused"], "holds_one");
        assert_eq!(
            wire["message"],
            "You already have a home on this ship: a homestead, 1 Street 20. Moving to another kind of home comes in a later update."
        );
        assert_eq!(HomeAnswer::from_message(&wire), Some(refused));
        let chose = HomeAnswer { chose: true, ..Default::default() };
        assert_eq!(chose.to_message(), serde_json::json!({"type": "game_home", "plot": null, "starts": [], "chose": true}));
        // How long a home is kept here, and that theirs went while they were away.
        let away = HomeAnswer { away_days: 30, went: Some(HomeWent { days: 30, kept: 12 }), ..Default::default() };
        assert_eq!(away.to_message(), serde_json::json!({"type": "game_home", "plot": null, "starts": [], "away_days": 30, "went": {"days": 30, "kept": 12}}));
        assert_eq!(HomeAnswer::from_message(&away.to_message()), Some(away));
        assert_eq!(HomeAnswer::from_message(&serde_json::json!({"type": "game_welcome"})), None, "another message is not an answer");
        for (r, wire) in [
            (HomeRefusal::Full, "full"),
            (HomeRefusal::NotOffered, "not_offered"),
            (HomeRefusal::NoShip, "no_ship"),
            (HomeRefusal::Again, "again"),
            (HomeRefusal::NotAHome, "not_a_home"),
            (HomeRefusal::Taken, "taken"),
            (HomeRefusal::HomeFree, "home_free"),
            (HomeRefusal::BunkFree, "bunk_free"),
            (HomeRefusal::NoBunk, "no_bunk"),
            (HomeRefusal::Visitor, "visitor"),
            (HomeRefusal::TooSoon, "too_soon"),
            (HomeRefusal::NotOpen, "not_open"),
        ] {
            assert_eq!(serde_json::to_value(r).unwrap(), wire);
        }
    }

    /// A DRAFT FOR DEVELOPERS (`dev`, 2026-11-13: the room program's two homesteads) is never a start
    /// a player is offered or a plot is given as: `offered` and `for_plot_kind` leave it out, so
    /// a server's answer, its free counts and its refusals never name it, while a save that names
    /// one (a Dev game's own home) still resolves to it; and it can never be the default.
    ///
    /// Seen red 2026-11-13 with `offered` not leaving drafts out: "a server offers the draft
    /// household_homestead".
    ///
    /// The file ships no draft since 2026-12-11 (the operator deleted the room program's six draft
    /// homes: "Let's go through and delete the old stuff. Since the design is just placeholder."), so
    /// the test makes one of its own: the homestead's row as a draft of a plot kind nobody else
    /// uses.
    #[test]
    fn a_draft_for_developers_is_offered_by_no_server_and_still_loads() {
        let mut starts = the_file();
        let mut draft = starts.get("homestead").expect("the homestead row").clone();
        draft.id = "draft_cabin".into();
        draft.plot_kind = "draft_cabin".into();
        draft.dev = true;
        starts.starts.push(draft);
        starts.validate().expect("a draft for developers keeps the file's rules");
        let id = "draft_cabin";
        assert!(starts.offered().all(|s| s.id != id), "a server offers the draft {id}");
        assert!(starts.for_plot_kind("draft_cabin").is_none(), "a draft_cabin plot is given as the draft {id}");
        assert_eq!(starts.resolve(Some(id)).id, id, "a save naming the draft {id} loads it");
        let mut wrong = starts.clone();
        wrong.default = id.into();
        assert!(wrong.validate().unwrap_err().contains("a draft for developers"), "a draft is never the default");
    }

    /// Each refusal in plain words: what was asked, what is free instead, and never a key.
    #[test]
    fn a_refusal_says_what_is_free_instead() {
        let starts = with_two_more();
        let (cabin, apartment) = (starts.get("cabin").unwrap(), starts.get("apartment").unwrap());
        assert_eq!(refusal_words(HomeRefusal::Full, cabin, None, &[]), "No cabin is free on this ship right now.");
        assert_eq!(
            refusal_words(HomeRefusal::Full, cabin, None, &["Homestead"]),
            "No cabin is free on this ship right now. You can have a homestead instead."
        );
        assert_eq!(
            refusal_words(HomeRefusal::Full, cabin, None, &["Homestead", "Apartment", "Farm"]),
            "No cabin is free on this ship right now. You can have a homestead, an apartment or a farm instead."
        );
        assert_eq!(refusal_words(HomeRefusal::NotOffered, apartment, None, &[]), apartment.not_offered_why);
        assert_eq!(refusal_words(HomeRefusal::NoShip, cabin, None, &[]), "This server's ship did not load, so there is no home to choose.");
        assert_eq!(refusal_words(HomeRefusal::Again, cabin, None, &[]), "The server is busy; try again in a moment.");
    }
}
