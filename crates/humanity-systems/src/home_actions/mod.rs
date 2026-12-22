//! THE HOME'S ACTIONS AND THE ONE JUDGE (companion play rung 2, 2026-11-29;
//! docs/design/companion-play.md sections 3, 4.3, 4.4 and 4.6): what a person may set on their home's
//! machines, from the walk-up card standing at a machine, the Mining panel or the Your home page, and
//! the one judge every one of those goes through.
//!
//! WHY ONE JUDGE. The operator, 2026-11-24: "We also need to think of how players could do some
//! gameplay stuff in a non-3D game wise." The plan's rule (section 3): without the 3D world you do what
//! your home's machines can do, and nothing a panel does may skip anything the world makes you pay. If
//! the walk-up card set a machine one way and the Your home page another, the page would become a
//! second, cheaper path. So every sender builds an [`Action`] and hands it to [`act`], which asks the
//! same questions of all of them, applies it the same way and answers in the same words (by key,
//! [`Reason::key`]). In rung 6 the server runs this very function for a phone's press; only where the
//! press comes from changes.
//!
//! ACTIONS ARE TARGET STATES, NEVER TOGGLES (section 4.3): "the pump on", "the mill makes flour and
//! keeps 20", "the drone keeps mining asteroid A-3". A target sent twice is the same target, so a resend
//! after a dropped connection does nothing more, and a target already true is answered done and
//! unchanged, never refused (section 4.6). Each carries an `id`: the host answers the OWNER's resend of
//! an id with its first answer, kept [`ANSWER_KEEP_MS`] (ten minutes). Nobody else's answer is kept:
//! a stranger's resend changes nothing either way, and keeping it would let a stranger fill the host's
//! memory (the review of 2026-11-29).
//!
//! WHAT THERE IS TO SET (the operator's answer of 2026-11-28 holds: actions only for what the home's
//! machines can do), each read off the machine's own components, which its data made (infinite of X: a
//! new machine row with a power draw gets a switch, one with a thermostat range gets a setpoint, with no
//! code here):
//! - [`Act::Makes`]: what an automated machine (`AutoRefine`) makes and the number it keeps on hand, a
//!   recipe of its own station only: the station of the recipe its data runs it on ([`AutoDefault`]),
//!   never of the recipe it happens to run now;
//! - [`Act::Order`]: how many of one of those recipes are still to be made, on the machine's own list
//!   (2026-12-22, docs/design/ore-to-parts.md rung 3: the printers). The machine works through its list
//!   before what it is set to make, here and through the time away, and takes one off as it starts it;
//! - [`Act::Power`]: a machine on or off (any placed machine with a power draw, and a generator that
//!   burns fuel), kept as [`SwitchedOff`], which the electrical, crafting and time-away code obey;
//! - [`Act::Setpoint`]: a heater's thermostat, within its data's range ([`Thermostat`]);
//! - [`Act::DroneTrip`] and [`Act::KeepMining`]: the drone's trip to a known asteroid and its standing
//!   order.
//! Hands jobs (sowing, harvesting, collecting, carrying, refuelling, repairing) are not actions at all:
//! they need the person's character in the world (section 3), and the page says so where a person would
//! look for them.
//!
//! THE JUDGE ([`act`]), in this order:
//! 0. **Shape.** An id, key or device past [`MAX_ID_LEN`] / [`MAX_KEY_LEN`] (or empty) is refused
//!    before anything is counted or kept, so a malformed press costs a length check and nothing else.
//! 1. **Rate.** EVERY press takes a token from its sender's bucket, whatever becomes of it: [`BURST`] at
//!    once, then one every second (section 5). A refused press is metered like any other, so neither a
//!    stranger nor the owner can make the host do more work than the bucket allows. At most
//!    [`MAX_BUCKETS`] senders are counted at once; a bucket that has refilled is the same as none and is
//!    dropped to make room.
//! 2. **Who.** The sender's key owns this home ([`Host::owner`]). A server's admins do not act on
//!    players' homes (the operator, 2026-11-28: "Agreed"; they can release a plot, which ends it), so an
//!    admin who is not the owner is refused in words that say so.
//! 3. **What.** Every machine named is this home's ([`home_machine`]: the ship's machines merged into
//!    every household's layout are not) and takes this control, and the target makes sense: a recipe of
//!    the machine's own station, a keep within [`MAX_KEEP`], a setpoint within the type's range, a known
//!    asteroid. The same checks decide what [`enforce`] may put back.
//! 4. **Already true?** Then it is done and nothing changes (section 4.6: "never a refusal").
//! 5. **Fresh.** Refused ONCE when another device changed the same target since the view the press was
//!    made on (`seen_v`), saying what it is now and when; pressing again applies it (section 4.6).
//! Then it is applied, at the host's now, and the change recorded. Who does it (the plan's step 4):
//! every action here is a machine's job, reached through the home's network, which Simplified treats as
//! always up; rung 11 adds Realistic's network check here and rung 5b the hands actions.
//! Costs are not checked at the press, because a setting costs nothing: the machine pays its power and
//! inputs as it runs (section 4.4).
//!
//! THE PERSON'S SETTINGS ARE THE HOST'S RECORD, AND THE ONLY ONE ([`Host`]'s settings, saved in
//! `WorldSave::machine_settings`): a machine respawned from its layout (a world reload, a layout edit)
//! comes back as its data made it, so [`enforce`], run on every step and right after world entry's
//! respawn, puts the record back on it, checked by the judge's own rules. Until the review of 2026-11-29
//! `machine_levels` also saved and restored each machine's recipe, unchecked, so a save could make a
//! smelter a mill; that path is gone (BUG-433). A removed machine's settings go with it
//! ([`forget`], where the engine despawns a machine the layout no longer has), because a new machine
//! of the same type is given the lowest free id and would otherwise inherit them.
//!
//! No feature gate: the relay compiles it (`cargo check --features relay --no-default-features`),
//! beside `home_view` and `construction::shared`. It speaks in word keys and arguments, never English.

use std::collections::{BTreeMap, BTreeSet, HashMap, VecDeque};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use humanity_core::ecs::components::{
    AsteroidBody, AutoDefault, AutoRefine, Drone, MachineInstanceId, MachineType, PowerConsumer, PowerGenerator, SpaceHeater, SwitchedOff,
    Thermostat,
};
use humanity_core::hot_reload::data_store::DataStore;

use crate::crafting::RecipeRegistry;
use crate::ship_power::ShipMachine;

#[cfg(test)]
mod tests;

/// The DataStore key the home's host lives under on this computer (`Mutex<Host>`, [`register`]).
pub const KEY: &str = "home_actions";

/// How long the host keeps an answer to answer a resend of its id with, milliseconds (section 4.3).
pub const ANSWER_KEEP_MS: u64 = 10 * 60 * 1000;
/// Actions one sender may send at once before the bucket meters them (section 5).
pub const BURST: f64 = 10.0;
/// Actions a second the bucket gives back (section 5: "then one a second").
pub const REFILL_PER_S: f64 = 1.0;
/// The highest keep target a machine takes: more than any home stores of one thing (of a material,
/// this many kilograms).
pub const MAX_KEEP: u32 = 9_999;

/// The highest keep target for a machine that makes `item_id`, in what it is counted in.
pub fn max_keep(item_id: &str) -> u32 {
    MAX_KEEP * humanity_core::amount::price_unit(item_id)
}
/// The most different things one machine's list may name.
pub const MAX_ORDERS: usize = 50;
/// The most machines one action names, and the longest id or recipe it carries, bytes.
pub const MAX_MACHINES: usize = 256;
pub const MAX_ID_LEN: usize = 96;
/// The longest sender key or device a press may carry, bytes (a server's `did:hum:` key is far
/// shorter; this computer's is [`THIS_COMPUTER`]).
pub const MAX_KEY_LEN: usize = 128;
/// The most senders whose buckets are counted at once (section 5's per-identity buckets).
pub const MAX_BUCKETS: usize = 1024;
/// The most answers kept for resends at once. The owner's bucket already holds them to about 610 in
/// ten minutes; this bounds them whatever the bucket says.
pub const MAX_ANSWERS: usize = 1024;

/// Whoever is at this computer: on the desktop the home and every sender are the person at it. Rung 4
/// gives a server's home its plot's owner, and rung 6 each socket its signed-in key.
pub const THIS_COMPUTER: &str = "this_computer";

// ── The actions ─────────────────────────────────────────────────────────────────────────────

/// Which machines an action sets.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Machines {
    /// These machines, by instance id: the one the walk-up card stands at, a Your home row's fold.
    Ids(Vec<String>),
    /// Every machine of this type in the home: a Your home row of switches.
    Every(String),
}

/// What an action sets: a target state (the module notes).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "act", rename_all = "snake_case")]
pub enum Act {
    /// The automated machines make `recipe` and rest while `keep` of its first output are on hand
    /// (None: they run while they can).
    Makes { machines: Machines, recipe: String, keep: Option<u32> },
    /// The machine's list has `count` of `recipe` still to be made (0 takes it off the list).
    Order { machine: String, recipe: String, count: u32 },
    /// The machines on, or off.
    Power { machines: Machines, on: bool },
    /// The heaters' thermostats at `celsius`.
    Setpoint { machines: Machines, celsius: f32 },
    /// The drone out to this asteroid for a load of its rock (or waiting at its dock for a trip's
    /// charge for it), and back there after each delivery or not.
    DroneTrip { target: String, keep: bool },
    /// The drone's standing order: back to this asteroid after each delivery, or none.
    KeepMining { target: Option<String> },
}

/// One press (section 4.3): its id, the view version it was pressed on and what it sets. `seen_v`
/// None: pressed on the machine itself (the walk-up card, the Mining panel), which shows it as it is
/// this very moment, so it cannot be stale.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Action {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen_v: Option<u64>,
    pub act: Act,
}

/// Who pressed: their key (on the desktop, [`THIS_COMPUTER`]), the device they pressed on (the fresh
/// rule compares devices) and whether the server gave them its admin rank.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Sender {
    pub key: String,
    pub device: String,
    #[serde(default)]
    pub admin: bool,
}

impl Sender {
    /// The person at this computer, on this computer.
    pub fn this_computer() -> Self {
        Sender { key: THIS_COMPUTER.into(), device: THIS_COMPUTER.into(), admin: false }
    }
}

/// Why the judge refused an action, as it goes on the wire; [`Reason::key`] names its words.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "reason", rename_all = "snake_case")]
pub enum Reason {
    /// The sender does not own this home.
    NotYours,
    /// The sender is a server admin, not this home's owner: admins do not act on homes.
    AdminsDoNotAct,
    /// Another device changed the same target since the press's view: it is `now`, since game time
    /// `at`. Said once; pressing again applies the press.
    Stale { now: Act, at: f64 },
    /// No machine with this id (or of this type) in this home.
    NoSuchMachine { machine: String },
    /// The machine (`machine`, its type) is there but is not this home's: one of the ship's, merged
    /// into every household's layout and run by its crew.
    NotInThisHome { machine: String },
    /// The machine (`machine`, its type) does not take this control.
    NoSuchControl { machine: String },
    /// The recipe is not one the machine's own station makes.
    NotItsRecipe { recipe: String },
    /// A keep target past 1 to `max` of `item`, what the machine makes (grams for a material).
    KeepOutOfRange { item: String, max: u32 },
    /// A setpoint outside the thermostat's range, C.
    SetpointOutOfRange { min: f32, max: f32 },
    /// No asteroid with this id is known.
    NoSuchAsteroid { target: String },
    /// The machine's list already names `max` different things.
    ListFull { max: u32 },
    /// The drone is out on another trip (one drone per home).
    DroneBusy { target: String },
    /// The action is malformed: nothing named, a field past its cap, a number that is not one.
    /// The pages never send one.
    BadShape,
    /// Too many actions too fast; it goes again in a moment.
    RateLimited,
}

impl Reason {
    /// Its words' key in data/i18n/en.json, the same words on every surface (the GUI fills the
    /// arguments: `machine`, `recipe`, `max`, `min`, `target`, and for a stale press `what` and `when`).
    pub fn key(&self) -> &'static str {
        match self {
            Reason::NotYours => "home_actions.not_yours",
            Reason::AdminsDoNotAct => "home_actions.admins_do_not_act",
            Reason::Stale { .. } => "home_actions.stale",
            Reason::NoSuchMachine { .. } => "home_actions.no_such_machine",
            Reason::NotInThisHome { .. } => "home_actions.not_in_this_home",
            Reason::NoSuchControl { .. } => "home_actions.no_such_control",
            Reason::NotItsRecipe { .. } => "home_actions.not_its_recipe",
            Reason::KeepOutOfRange { .. } => "home_actions.keep_out_of_range",
            Reason::SetpointOutOfRange { .. } => "home_actions.setpoint_out_of_range",
            Reason::ListFull { .. } => "home_actions.list_full",
            Reason::NoSuchAsteroid { .. } => "home_actions.no_such_asteroid",
            Reason::DroneBusy { .. } => "home_actions.drone_busy",
            Reason::BadShape => "home_actions.bad_shape",
            Reason::RateLimited => "home_actions.rate_limited",
        }
    }
}

/// The host's answer to an action (section 4.3's `game_home_act_result`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "answer", rename_all = "snake_case")]
pub enum Answer {
    /// Applied; `changed` false when the target was already true (a no-op, never a refusal).
    Done { changed: bool },
    Refused { reason: Reason },
}

// ── The person's settings ───────────────────────────────────────────────────────────────────

/// One line of a machine's list: a recipe, and how many batches of it are still to be started.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Order {
    pub recipe: String,
    pub left: u32,
}

/// What the person set on one machine (the host's record, saved with the home).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct MachineSetting {
    /// The machine's instance id.
    pub machine: String,
    /// What it makes and keeps (an automated machine).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub makes: Option<(String, Option<u32>)>,
    /// Switched off.
    #[serde(default, skip_serializing_if = "is_false")]
    pub off: bool,
    /// Its thermostat, C.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub celsius: Option<f32>,
    /// Its list, in the order it was made.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub orders: Vec<Order>,
}

fn is_false(b: &bool) -> bool {
    !*b
}

// ── The host's state ────────────────────────────────────────────────────────────────────────

/// One target's last change: the view version current when it changed, the device that changed it,
/// the game time, what it was set to, and the devices already told of it by a refusal.
#[derive(Debug, Clone, PartialEq)]
struct Change {
    at_v: u64,
    device: String,
    at: f64,
    act: Act,
    told: BTreeSet<String>,
}

/// The home's host, as far as actions go (rung 3's `HomeHost` holds it with the home): whose home
/// this is, the latest view version issued, the owner's answers kept for resends, each target's last
/// change, each sender's bucket, and the person's settings.
///
/// reuse: none: every field is the host's own state, never a copy of something kept elsewhere.
#[derive(Debug, Clone)]
pub struct Host {
    /// The key that owns this home.
    pub owner: String,
    /// The latest view version the host issued (`HomeView::version`); a change is recorded at it.
    pub version: u64,
    /// The owner's answers by press id (when, what), at most [`MAX_ANSWERS`], for a resend.
    answers: HashMap<String, (u64, Answer)>,
    /// The same ids oldest first, to let them go after [`ANSWER_KEEP_MS`] or past the cap.
    answer_order: VecDeque<(u64, String)>,
    changes: BTreeMap<String, Change>,
    /// Each sender's bucket by key: (tokens, when last counted), at most [`MAX_BUCKETS`].
    buckets: HashMap<String, (f64, u64)>,
    settings: BTreeMap<String, MachineSetting>,
}

impl Default for Host {
    fn default() -> Self {
        Host::new(THIS_COMPUTER)
    }
}

impl Host {
    pub fn new(owner: &str) -> Self {
        Host {
            owner: owner.to_string(),
            version: 0,
            answers: HashMap::new(),
            answer_order: VecDeque::new(),
            changes: BTreeMap::new(),
            buckets: HashMap::new(),
            settings: BTreeMap::new(),
        }
    }

    /// The person's settings, for the save (by machine id).
    pub fn settings(&self) -> Vec<MachineSetting> {
        self.settings.values().cloned().collect()
    }

    /// Put back the settings a save carried (the save is authoritative: none clears them).
    pub fn restore(&mut self, saved: &[MachineSetting]) {
        self.settings = saved.iter().map(|s| (s.machine.clone(), s.clone())).collect();
    }

    /// Let go of the answers older than [`ANSWER_KEEP_MS`], and of the oldest past [`MAX_ANSWERS`].
    fn expire(&mut self, now_ms: u64) {
        while let Some((at, id)) = self.answer_order.front() {
            if now_ms.saturating_sub(*at) < ANSWER_KEEP_MS && self.answer_order.len() <= MAX_ANSWERS {
                break;
            }
            if self.answers.get(id).is_some_and(|(t, _)| t == at) {
                self.answers.remove(id);
            }
            self.answer_order.pop_front();
        }
    }

    /// Keep the owner's answer to press `id`, for a resend.
    fn keep(&mut self, id: &str, now_ms: u64, answer: Answer) {
        self.answers.insert(id.to_string(), (now_ms, answer));
        self.answer_order.push_back((now_ms, id.to_string()));
        self.expire(now_ms);
    }
}

/// Register this computer's host (sim_boot, beside the systems' channels).
pub fn register(data: &mut DataStore) {
    data.insert(KEY, Mutex::new(Host::default()));
}

/// The person's settings as the host holds them (empty with no host).
pub fn settings_for_save(data: &DataStore) -> Vec<MachineSetting> {
    data.get::<Mutex<Host>>(KEY).and_then(|m| m.lock().ok().map(|h| h.settings())).unwrap_or_default()
}

/// Every machine's list that has something on it, by instance id (empty with no host).
pub fn orders(data: &DataStore) -> HashMap<String, Vec<Order>> {
    let Some(Ok(h)) = data.get::<Mutex<Host>>(KEY).map(|m| m.lock()) else { return HashMap::new() };
    h.settings.values().filter(|s| !s.orders.is_empty()).map(|s| (s.machine.clone(), s.orders.clone())).collect()
}

/// A machine started one of what is on its list (its inputs are spent): one fewer to go.
pub fn order_started(data: &DataStore, machine: &str, recipe: &str) {
    if let Some(Ok(mut h)) = data.get::<Mutex<Host>>(KEY).map(|m| m.lock()) {
        if let Some(s) = h.settings.get_mut(machine) {
            take_one(&mut s.orders, recipe);
        }
    }
}

/// Take one of `recipe` off `list`, and its line with the last.
pub fn take_one(list: &mut Vec<Order>, recipe: &str) {
    if let Some(o) = list.iter_mut().find(|o| o.recipe == recipe) {
        o.left = o.left.saturating_sub(1);
    }
    list.retain(|o| o.left > 0);
}

/// Put back the settings a save carried (save_load::resume_home); [`enforce`] puts them on the machines.
pub fn restore_settings(data: &DataStore, saved: &[MachineSetting]) {
    if let Some(Ok(mut h)) = data.get::<Mutex<Host>>(KEY).map(|m| m.lock()) {
        h.restore(saved);
    }
}

// ── What a machine takes ────────────────────────────────────────────────────────────────────

/// The controls one machine takes, and how each stands now: read off its components, which its data
/// made. What the walk-up card and Your home draw, so they draw only what the judge accepts.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Controls {
    /// It is automated: the recipe it runs and its keep target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub makes: Option<(String, Option<u32>)>,
    /// It has a switch: whether it is on.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<bool>,
    /// It has a thermostat its owner sets: (setpoint, lowest, highest), C.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setpoint: Option<(f32, f32, f32)>,
}

impl Controls {
    pub fn any(&self) -> bool {
        self.makes.is_some() || self.on.is_some() || self.setpoint.is_some()
    }
}

/// Is `e` one of this home's machines: a placed machine (an instance id) that is not the ship's? The
/// ship's own machines are merged into every household's layout (`MachineHome::merge_ship_machines`)
/// and marked `ShipMachine` when they spawn; the editor locks them, and nothing here sets them.
pub fn home_machine(world: &hecs::World, e: hecs::Entity) -> bool {
    world.get::<&MachineInstanceId>(e).is_ok() && world.get::<&ShipMachine>(e).is_err()
}

/// The controls `e` takes (none for an entity that is not one of this home's machines).
pub fn controls_of(world: &hecs::World, e: hecs::Entity) -> Controls {
    if !home_machine(world, e) {
        return Controls::default();
    }
    let mut q = world.query_one::<(Option<&AutoRefine>, Option<&PowerConsumer>, Option<&PowerGenerator>, Option<&SpaceHeater>, Option<&Thermostat>, Option<&SwitchedOff>)>(e);
    let Ok((auto, pc, generator, heater, thermostat, off)) = q.get() else { return Controls::default() };
    Controls {
        makes: auto.map(|a| (a.recipe_id.clone(), a.keep)),
        on: takes_switch(pc, generator).then_some(off.is_none()),
        setpoint: heater.zip(thermostat).map(|(h, t)| (h.setpoint_c, t.min_c, t.max_c)),
    }
}

/// A machine with a power draw has a switch, and so does a generator that burns fuel (it starts and
/// stops); a solar panel, which the sun runs, has none.
fn takes_switch(pc: Option<&PowerConsumer>, generator: Option<&PowerGenerator>) -> bool {
    pc.is_some() || generator.is_some_and(|g| g.fuel_per_second > 0.0)
}

/// The placed machine with instance id `id` (the home's or the ship's: [`home_machine`] tells which).
pub fn machine(world: &hecs::World, id: &str) -> Option<hecs::Entity> {
    world.query::<(hecs::Entity, &MachineInstanceId)>().iter().find(|(_, m)| m.0 == id).map(|(e, _)| e)
}

/// The station an automated machine may make recipes of: the station of the recipe its data runs it
/// on ([`AutoDefault`]). None for a machine with no data recipe or a recipe with no station.
fn own_station(world: &hecs::World, recipes: Option<&RecipeRegistry>, e: hecs::Entity) -> Option<String> {
    let default = world.get::<&AutoDefault>(e).ok()?;
    recipes?.recipes.get(&default.0)?.required_station.clone()
}

/// The recipes this home's automated machine `e` may be set to make, (id, name) by name: its own
/// station's (the walk-up card's Auto-build list). Empty for any other machine.
pub fn recipes_for(world: &hecs::World, data: &DataStore, e: hecs::Entity) -> Vec<(String, String)> {
    let recipes = data.get::<RecipeRegistry>("recipe_registry");
    if !home_machine(world, e) {
        return Vec::new();
    }
    let (Some(reg), Some(station)) = (recipes, own_station(world, recipes, e)) else { return Vec::new() };
    let mut out: Vec<(String, String)> = reg.recipes_for_station(&station).iter().filter(|r| !r.takes_a_whole_thing_apart()).map(|r| (r.id.clone(), r.name.clone())).collect();
    out.sort_by(|a, b| a.1.cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    out
}

/// THE CHECKS ON ONE MACHINE, shared by the judge and [`enforce`] so the record is never put back in a
/// way a press could not set (the review of 2026-11-29: enforce put back a keep of 0, which rests a
/// machine for ever). Each assumes `e` is one of this home's machines.
///
/// What it makes: an automated machine, a recipe of its own station, a keep of 1 to [`max_keep`] or
/// none.
fn makes_ok(world: &hecs::World, recipes: Option<&RecipeRegistry>, e: hecs::Entity, recipe: &str, keep: Option<u32>) -> Result<(), Reason> {
    if recipe.is_empty() || recipe.len() > MAX_ID_LEN {
        return Err(Reason::BadShape);
    }
    // The keep watches the recipe's first output (crafting::auto_lines), a choice's by its first.
    let item = recipes.and_then(|r| r.choices(recipe).first()?.outputs.first()).map_or("", |(id, _)| id.as_str());
    let max = max_keep(item);
    if keep.is_some_and(|k| k == 0 || k > max) {
        return Err(Reason::KeepOutOfRange { item: item.to_string(), max });
    }
    if world.get::<&AutoRefine>(e).is_err() {
        return Err(no_control(world, e));
    }
    let wanted = recipes.and_then(|r| r.recipes.get(recipe)).filter(|r| !r.takes_a_whole_thing_apart()).and_then(|r| r.required_station.clone());
    match own_station(world, recipes, e) {
        Some(own) if wanted.as_deref() == Some(own.as_str()) => Ok(()),
        _ => Err(Reason::NotItsRecipe { recipe: recipe.to_string() }),
    }
}

/// A line of its list: an automated machine, a recipe of its own station that makes something (a
/// choice between recipes, and the recipe that stands for the list itself, do not), and at most
/// [`MAX_KEEP`] of it.
fn order_ok(world: &hecs::World, recipes: Option<&RecipeRegistry>, e: hecs::Entity, recipe: &str, count: u32) -> Result<(), Reason> {
    if recipe.is_empty() || recipe.len() > MAX_ID_LEN || count > MAX_KEEP {
        return Err(Reason::BadShape);
    }
    if world.get::<&AutoRefine>(e).is_err() {
        return Err(no_control(world, e));
    }
    let wanted = recipes.and_then(|r| r.recipes.get(recipe)).filter(|r| r.one_of.is_empty() && !r.to_order());
    match (own_station(world, recipes, e), wanted) {
        (Some(own), Some(r)) if r.required_station.as_deref() == Some(own.as_str()) => Ok(()),
        // Taking a line off is always allowed: a mod may have taken its recipe away.
        _ if count == 0 => Ok(()),
        _ => Err(Reason::NotItsRecipe { recipe: recipe.to_string() }),
    }
}

/// A switch: a machine with a power draw, or a generator that burns fuel.
fn power_ok(world: &hecs::World, e: hecs::Entity) -> Result<(), Reason> {
    if controls_of(world, e).on.is_some() { Ok(()) } else { Err(no_control(world, e)) }
}

/// A thermostat its owner sets, and a setpoint within its range.
fn setpoint_ok(world: &hecs::World, e: hecs::Entity, celsius: f32) -> Result<(), Reason> {
    if !celsius.is_finite() {
        return Err(Reason::BadShape);
    }
    let Some((_, lo, hi)) = controls_of(world, e).setpoint else { return Err(no_control(world, e)) };
    if celsius < lo || celsius > hi {
        return Err(Reason::SetpointOutOfRange { min: lo, max: hi });
    }
    Ok(())
}

/// The machines of one type that have a switch or a thermostat, folded: how many, how many are on
/// (None: the type has no switch), the setpoint they hold (the highest of them: several heaters in one
/// air share one thermostat, set at the highest, farming::heat) and the type's range. Your home's
/// switches; an action for a fold names `Machines::Every(machine)`.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct SwitchFold {
    pub machine: String,
    pub count: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub on: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setpoint: Option<(f32, f32, f32)>,
}

/// Every type of machine in the home with a switch or a thermostat, folded by type, in type order (the
/// ship's machines left out: they are not the home's).
pub fn switch_folds(world: &hecs::World) -> Vec<SwitchFold> {
    let mut folds: BTreeMap<String, SwitchFold> = BTreeMap::new();
    for (e, (_, mt)) in world.query::<(hecs::Entity, (&MachineInstanceId, Option<&MachineType>))>().without::<&ShipMachine>().iter() {
        let c = controls_of(world, e);
        if c.on.is_none() && c.setpoint.is_none() {
            continue;
        }
        let t = mt.map(|m| m.0.clone()).unwrap_or_default();
        let f = folds.entry(t.clone()).or_insert_with(|| SwitchFold { machine: t, ..Default::default() });
        f.count += 1;
        if let Some(on) = c.on {
            *f.on.get_or_insert(0) += u32::from(on);
        }
        if let Some((set, lo, hi)) = c.setpoint {
            let (s, _, _) = f.setpoint.get_or_insert((set, lo, hi));
            *s = s.max(set);
        }
    }
    folds.into_values().collect()
}

// ── The judge ───────────────────────────────────────────────────────────────────────────────

/// Judge `action` from `from` and, when it passes, apply it to the home at game time now; answer it.
/// The ONE path every sender takes (the module notes). `now_ms` is the host's wall clock, for the
/// answers kept and the buckets.
pub fn act(host: &mut Host, world: &mut hecs::World, data: &DataStore, from: &Sender, action: &Action, now_ms: u64) -> Answer {
    let refused = |reason: Reason| Answer::Refused { reason };
    // 0. Shape, before anything is counted or kept.
    let too_long = |s: &str, max: usize| s.is_empty() || s.len() > max;
    if too_long(&action.id, MAX_ID_LEN) || too_long(&from.key, MAX_KEY_LEN) || too_long(&from.device, MAX_KEY_LEN) {
        return refused(Reason::BadShape);
    }
    // 1. Rate: every press, whatever becomes of it, a resend too.
    if !take_token(host, &from.key, now_ms) {
        return refused(Reason::RateLimited);
    }
    // A resend of one of the owner's presses gets its first answer; nobody else's is kept.
    host.expire(now_ms);
    let owner = from.key == host.owner;
    if owner {
        if let Some((_, kept)) = host.answers.get(&action.id) {
            return kept.clone();
        }
    }
    let answer = judge_and_apply(host, world, data, from, action);
    if owner {
        host.keep(&action.id, now_ms, answer.clone());
    }
    answer
}

/// [`act`] with this computer's host from the DataStore ([`register`]); refused as not yours with
/// none registered (a tool with no home).
pub fn act_here(world: &mut hecs::World, data: &DataStore, from: &Sender, action: &Action, now_ms: u64, version: Option<u64>) -> Answer {
    let Some(Ok(mut host)) = data.get::<Mutex<Host>>(KEY).map(|m| m.lock()) else {
        return Answer::Refused { reason: Reason::NotYours };
    };
    if let Some(v) = version {
        host.version = host.version.max(v);
    }
    act(&mut host, world, data, from, action, now_ms)
}

fn judge_and_apply(host: &mut Host, world: &mut hecs::World, data: &DataStore, from: &Sender, action: &Action) -> Answer {
    let refused = |reason: Reason| Answer::Refused { reason };
    // 2. Who.
    if from.key != host.owner {
        return refused(if from.admin { Reason::AdminsDoNotAct } else { Reason::NotYours });
    }
    // 3. What.
    let plan = match what(world, data, &action.act) {
        Ok(p) => p,
        Err(r) => return refused(r),
    };
    // 4. Already true: done, nothing changed.
    if already_true(host, world, data, &action.act, &plan) {
        return Answer::Done { changed: false };
    }
    if let Act::Order { machine, recipe, count: 1.. } = &action.act {
        let list = host.settings.get(machine).map_or(&[][..], |s| &s.orders);
        if list.len() >= MAX_ORDERS && !list.iter().any(|o| o.recipe == *recipe) {
            return refused(Reason::ListFull { max: MAX_ORDERS as u32 });
        }
    }
    // 5. Fresh: refused once per change per device.
    if let Some(seen) = action.seen_v {
        let stale: Vec<String> = plan
            .targets
            .iter()
            .filter(|k| host.changes.get(*k).is_some_and(|c| seen <= c.at_v && c.device != from.device && !c.told.contains(&from.device)))
            .cloned()
            .collect();
        if let Some(first) = stale.first() {
            let c = host.changes[first].clone();
            for k in &stale {
                if let Some(ch) = host.changes.get_mut(k) {
                    ch.told.insert(from.device.clone());
                }
            }
            return refused(Reason::Stale { now: c.act, at: c.at });
        }
    }
    apply(host, world, data, &action.act, &plan);
    let at = crate::time::elapsed_now(data);
    for k in plan.targets {
        host.changes.insert(k, Change { at_v: host.version, device: from.device.clone(), at, act: action.act.clone(), told: BTreeSet::new() });
    }
    Answer::Done { changed: true }
}

/// The bucket: [`BURST`] tokens, [`REFILL_PER_S`] back each second. A new sender past
/// [`MAX_BUCKETS`] makes room by dropping the buckets that have refilled (the same as no bucket);
/// with none to drop it is refused, so a crowd of senders cannot grow the map either.
fn take_token(host: &mut Host, key: &str, now_ms: u64) -> bool {
    if !host.buckets.contains_key(key) && host.buckets.len() >= MAX_BUCKETS {
        host.buckets.retain(|_, (tokens, last)| *tokens + now_ms.saturating_sub(*last) as f64 / 1000.0 * REFILL_PER_S < BURST);
        if host.buckets.len() >= MAX_BUCKETS {
            return false;
        }
    }
    let (tokens, last) = host.buckets.entry(key.to_string()).or_insert((BURST, now_ms));
    let back = now_ms.saturating_sub(*last) as f64 / 1000.0 * REFILL_PER_S;
    *tokens = (*tokens + back).min(BURST);
    *last = now_ms;
    if *tokens >= 1.0 {
        *tokens -= 1.0;
        true
    } else {
        false
    }
}

/// What a passing action will touch: its machines and its targets' keys (`makes/<id>`,
/// `order/<id>/<recipe>`, `power/<id>`, `setpoint/<id>`, `drone/trip`, `drone/keep`).
struct Plan {
    machines: Vec<(hecs::Entity, String)>,
    targets: Vec<String>,
}

/// Step 2: every machine named is here and takes the control, and the target makes sense.
fn what(world: &hecs::World, data: &DataStore, act: &Act) -> Result<Plan, Reason> {
    match act {
        Act::Makes { machines, recipe, keep } => {
            let ms = resolve(world, machines)?;
            let recipes = data.get::<RecipeRegistry>("recipe_registry");
            for (e, _) in &ms {
                makes_ok(world, recipes, *e, recipe, *keep)?;
            }
            let targets = ms.iter().map(|(_, id)| format!("makes/{id}")).collect();
            Ok(Plan { machines: ms, targets })
        }
        Act::Order { machine, recipe, count } => {
            let ms = resolve(world, &Machines::Ids(vec![machine.clone()]))?;
            for (e, _) in &ms {
                order_ok(world, data.get::<RecipeRegistry>("recipe_registry"), *e, recipe, *count)?;
            }
            Ok(Plan { machines: ms, targets: vec![format!("order/{machine}/{recipe}")] })
        }
        Act::Power { machines, .. } => {
            let ms = resolve(world, machines)?;
            for (e, _) in &ms {
                power_ok(world, *e)?;
            }
            let targets = ms.iter().map(|(_, id)| format!("power/{id}")).collect();
            Ok(Plan { machines: ms, targets })
        }
        Act::Setpoint { machines, celsius } => {
            let ms = resolve(world, machines)?;
            for (e, _) in &ms {
                setpoint_ok(world, *e, *celsius)?;
            }
            let targets = ms.iter().map(|(_, id)| format!("setpoint/{id}")).collect();
            Ok(Plan { machines: ms, targets })
        }
        Act::DroneTrip { target, .. } => {
            known_asteroid(world, target)?;
            // One drone per home: out on another trip, it cannot take this one.
            if let Some((_, d)) = world.query::<(hecs::Entity, &Drone)>().iter().next() {
                if d.target != *target {
                    return Err(Reason::DroneBusy { target: d.target.clone() });
                }
            }
            Ok(Plan { machines: Vec::new(), targets: vec!["drone/trip".into(), "drone/keep".into()] })
        }
        Act::KeepMining { target } => {
            if let Some(target) = target {
                known_asteroid(world, target)?;
            }
            Ok(Plan { machines: Vec::new(), targets: vec!["drone/keep".into()] })
        }
    }
}

/// The machines an action names, each with its instance id: all there and all this home's, at least
/// one, at most [`MAX_MACHINES`]. `Every(type)` names this home's machines of the type, never the
/// ship's of the same type (the Commons' CO2 fan is a `tent_co2_fan` too).
fn resolve(world: &hecs::World, machines: &Machines) -> Result<Vec<(hecs::Entity, String)>, Reason> {
    match machines {
        Machines::Ids(ids) => {
            if ids.is_empty() || ids.len() > MAX_MACHINES || ids.iter().any(|i| i.is_empty() || i.len() > MAX_ID_LEN) {
                return Err(Reason::BadShape);
            }
            let mut out = Vec::new();
            for id in ids {
                let Some(e) = machine(world, id) else { return Err(Reason::NoSuchMachine { machine: id.clone() }) };
                if !home_machine(world, e) {
                    return Err(Reason::NotInThisHome { machine: world.get::<&MachineType>(e).map(|m| m.0.clone()).unwrap_or_default() });
                }
                if !out.iter().any(|(_, i): &(hecs::Entity, String)| i == id) {
                    out.push((e, id.clone()));
                }
            }
            Ok(out)
        }
        Machines::Every(kind) => {
            if kind.is_empty() || kind.len() > MAX_ID_LEN {
                return Err(Reason::BadShape);
            }
            let mut out: Vec<(hecs::Entity, String)> = world
                .query::<(hecs::Entity, (&MachineInstanceId, &MachineType))>()
                .without::<&ShipMachine>()
                .iter()
                .filter(|(_, (_, mt))| mt.0 == *kind)
                .map(|(e, (id, _))| (e, id.0.clone()))
                .collect();
            out.sort_by(|a, b| a.1.cmp(&b.1));
            if out.is_empty() {
                return Err(Reason::NoSuchMachine { machine: kind.clone() });
            }
            Ok(out)
        }
    }
}

/// "This machine does not take that": named by its type.
fn no_control(world: &hecs::World, e: hecs::Entity) -> Reason {
    Reason::NoSuchControl { machine: world.get::<&MachineType>(e).map(|m| m.0.clone()).unwrap_or_default() }
}

/// A trip the drone can fly: one to an asteroid that is there.
fn known_asteroid(world: &hecs::World, target: &str) -> Result<(), Reason> {
    if target.is_empty() || target.len() > MAX_ID_LEN {
        return Err(Reason::BadShape);
    }
    if !world.query::<&AsteroidBody>().iter().any(|a| a.id == target) {
        return Err(Reason::NoSuchAsteroid { target: target.to_string() });
    }
    Ok(())
}

/// The asteroid the drone is commissioned to, waiting for its next tick.
fn commission(data: &DataStore) -> Option<String> {
    data.get::<Mutex<Option<String>>>("commission_drone").and_then(|m| m.lock().ok().and_then(|s| s.clone()))
}

/// Step 4: is the target already what the action asks?
fn already_true(host: &Host, world: &hecs::World, data: &DataStore, act: &Act, plan: &Plan) -> bool {
    let each = |f: fn(&Controls, &Act) -> bool| plan.machines.iter().all(|(e, _)| f(&controls_of(world, *e), act));
    match act {
        Act::Makes { .. } => each(|c, a| matches!(a, Act::Makes { recipe, keep, .. } if c.makes.as_ref().is_some_and(|(r, k)| r == recipe && k == keep))),
        Act::Order { machine, recipe, count } => {
            let left = host.settings.get(machine).and_then(|s| s.orders.iter().find(|o| o.recipe == *recipe)).map_or(0, |o| o.left);
            left == *count
        }
        Act::Power { .. } => each(|c, a| matches!(a, Act::Power { on, .. } if c.on == Some(*on))),
        Act::Setpoint { .. } => each(|c, a| matches!(a, Act::Setpoint { celsius, .. } if c.setpoint.is_some_and(|(s, _, _)| s == *celsius))),
        Act::DroneTrip { target, keep } => {
            let flying = world.query::<&Drone>().iter().next().is_some_and(|d| d.target == *target);
            let waiting = crate::mining::unit(data).and_then(|u| u.waiting_for).as_ref() == Some(target);
            let out = flying || waiting || commission(data).as_ref() == Some(target);
            out && crate::mining::standing_order(data) == keep.then(|| target.clone())
        }
        Act::KeepMining { target } => crate::mining::standing_order(data) == *target,
    }
}

/// Apply a passing action to the home and to the person's settings.
fn apply(host: &mut Host, world: &mut hecs::World, data: &DataStore, act: &Act, plan: &Plan) {
    for (e, id) in &plan.machines {
        let s = host.settings.entry(id.clone()).or_insert_with(|| MachineSetting { machine: id.clone(), ..Default::default() });
        match act {
            Act::Makes { recipe, keep, .. } => {
                s.makes = Some((recipe.clone(), *keep));
                if let Ok(mut a) = world.get::<&mut AutoRefine>(*e) {
                    a.recipe_id = recipe.clone();
                    a.keep = *keep;
                }
            }
            Act::Order { recipe, count, .. } => {
                match s.orders.iter_mut().find(|o| o.recipe == *recipe) {
                    Some(o) => o.left = *count,
                    None => s.orders.push(Order { recipe: recipe.clone(), left: *count }),
                }
                s.orders.retain(|o| o.left > 0);
            }
            Act::Power { on, .. } => {
                s.off = !on;
                switch(world, *e, *on);
            }
            Act::Setpoint { celsius, .. } => {
                s.celsius = Some(*celsius);
                if let Ok(mut h) = world.get::<&mut SpaceHeater>(*e) {
                    h.setpoint_c = *celsius;
                }
            }
            Act::DroneTrip { .. } | Act::KeepMining { .. } => {}
        }
    }
    match act {
        Act::DroneTrip { target, keep } => {
            if let Some(Ok(mut slot)) = data.get::<Mutex<Option<String>>>("commission_drone").map(|m| m.lock()) {
                *slot = Some(target.clone());
            }
            crate::mining::set_standing_order(data, keep.then(|| target.clone()));
        }
        Act::KeepMining { target } => crate::mining::set_standing_order(data, target.clone()),
        _ => {}
    }
}

/// Switch one machine on or off (the marker its systems obey; the electrical system powers or unpowers
/// it on its next tick).
fn switch(world: &mut hecs::World, e: hecs::Entity, on: bool) {
    let is_off = world.get::<&SwitchedOff>(e).is_ok();
    if on && is_off {
        let _ = world.remove_one::<SwitchedOff>(e);
    } else if !on && !is_off {
        let _ = world.insert_one(e, SwitchedOff);
    }
}

// ── The record put back on the machines ─────────────────────────────────────────────────────

/// Put the person's settings back on this home's machines that carry them (every step, before the
/// systems tick, and right after world entry respawns the machines): a machine respawned as its data
/// made it (a reload, a layout edit) is set again. Only what a press could set is put back, by the
/// judge's own checks (`makes_ok`, `power_ok`, `setpoint_ok`): a recipe of its own station with a keep
/// in range, a switch it has, a setpoint within its range; never on one of the ship's machines.
/// Nothing to do, and nothing read, with no settings.
pub fn enforce(world: &mut hecs::World, data: &DataStore) {
    let Some(Ok(host)) = data.get::<Mutex<Host>>(KEY).map(|m| m.lock()) else { return };
    if host.settings.is_empty() {
        return;
    }
    let found: Vec<(hecs::Entity, MachineSetting)> = world
        .query::<(hecs::Entity, &MachineInstanceId)>()
        .without::<&ShipMachine>()
        .iter()
        .filter_map(|(e, id)| host.settings.get(&id.0).map(|s| (e, s.clone())))
        .collect();
    drop(host);
    let recipes = data.get::<RecipeRegistry>("recipe_registry");
    for (e, s) in found {
        let c = controls_of(world, e);
        if let (Some((recipe, keep)), Some(now)) = (&s.makes, &c.makes) {
            if now != &(recipe.clone(), *keep) && makes_ok(world, recipes, e, recipe, *keep).is_ok() {
                if let Ok(mut a) = world.get::<&mut AutoRefine>(e) {
                    a.recipe_id = recipe.clone();
                    a.keep = *keep;
                }
            }
        }
        if c.on.is_some_and(|on| on == s.off) && power_ok(world, e).is_ok() {
            switch(world, e, !s.off);
        }
        if let (Some(want), Some((set, _, _))) = (s.celsius, c.setpoint) {
            if want != set && setpoint_ok(world, e, want).is_ok() {
                if let Ok(mut h) = world.get::<&mut SpaceHeater>(e) {
                    h.setpoint_c = want;
                }
            }
        }
    }
}

/// Let go of the settings of machines that were removed from the home (the engine calls it where it
/// despawns a machine the layout no longer has, engine/home_meshes.rs `sync_machine_entities`). A new
/// machine of the same type is given the lowest free id (`MachineHome::unique_instance_id`), so a
/// removed smelter's "off" would otherwise switch off the next smelter built. Not done in [`enforce`]:
/// a world load despawns every machine and respawns it later in the frame, and the settings must
/// survive that.
pub fn forget(data: &DataStore, removed: &[String]) {
    if removed.is_empty() {
        return;
    }
    if let Some(Ok(mut h)) = data.get::<Mutex<Host>>(KEY).map(|m| m.lock()) {
        for id in removed {
            h.settings.remove(id);
        }
    }
}
