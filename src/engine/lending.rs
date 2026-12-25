//! BORROWING WHAT SOMEBODY HAD IN THEIR HANDS WHEN THEY WENT DOWN, IN THE GAME (2026-12-23; docs/design/game-modes.md, section 7.7,
//! rung G3). The operator, that day: "if players die in combat, other players could pick up a downed players equipment in case of an
//! emergency."
//!
//! The server says who has what (src/relay/handlers/lending.rs, which has the rules). A loan is a mark on the outfit and nothing
//! more, so that no loan can be lost or kept:
//!   - WHOEVER BORROWED IT has it in their hand like any other (`Outfit::borrowed`), but it goes into no backpack and into no save.
//!     Whichever way it leaves the hand, put down, put off or something else taken in it, the server hears of it (`frame`).
//!   - WHOEVER LENT IT has it in `Outfit::lent` until it is back, and their save has it in their hand all along (`Outfit::own`).
//! Out of that world, every loan is over (`leave`).

use humanity_core::ecs::components::{Borrowed, Controllable, Lent, Outfit};
use humanity_core::hot_reload::data_store::DataStore;
use humanity_core::i18n;
use humanity_core::input::bindings::{pretty_key_name, GameAction};
use humanity_systems::equipment::EquipmentRegistry;
use humanity_systems::giving::{self, Goods, Lying, HANDS};
use humanity_systems::inventory::{Inventory, ItemRegistry};
use serde::Deserialize;
use humanity_core::person::Person;
use serde_json::{json, Value};

use crate::engine::state::EngineState;
use crate::gui::{GuiState, ToastKind};

/// Two things out of two hands lie this far to each side, metres.
const ASIDE_M: f32 = 0.2;

/// Something of this person's that somebody has, as the server says it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
struct Theirs {
    id: String,
    hand: String,
    goods: Goods,
    /// Whoever has it. Not in a welcome.
    #[serde(default)]
    to: Person,
}

/// The grips that take both hands (data/characters/grips.ron's rows with a second hand: two_handed, staff).
pub(crate) fn two_hand_grips(state: &EngineState) -> Vec<String> {
    let library = state.animation.library();
    library.map(|l| l.grips.grips.iter().filter(|g| g.second_hand_m.is_some()).map(|g| g.id.clone()).collect()).unwrap_or_default()
}

/// Where `item` goes when it is put on or taken in the hand: its slot, and the other hand too when it takes both. Why not, as
/// the key of the words for it: it goes nowhere, or the hand it wants is the second one on what the right holds.
pub(crate) fn goes_to<'a>(reg: Option<&'a EquipmentRegistry>, two: &[String], outfit: &Outfit, item: &str) -> Result<(&'a str, Option<&'static str>), &'static str> {
    let def = reg.and_then(|r| r.get(item)).ok_or("inventory.wear.no_stats")?;
    let takes_both = |id: &str| reg.and_then(|r| r.get(id)).is_some_and(|d| two.contains(&d.grip));
    if def.slot == "grip_l" && outfit.equipped.get("grip_r").is_some_and(|h| takes_both(h)) {
        return Err("inventory.wear.both_hands");
    }
    Ok((&def.slot, (def.slot == "grip_r" && takes_both(item)).then_some("grip_l")))
}

/// What this person has in their hands and is theirs, for others to borrow while they are down: each hand, and what is in it.
fn in_hands(outfit: &Outfit, items: &ItemRegistry) -> Vec<(&'static str, Goods)> {
    let theirs = |hand: &&str| !outfit.borrowed.contains_key(*hand);
    HANDS.into_iter().filter(theirs).filter_map(|hand| {
        let item = outfit.equipped.get(hand).filter(|id| items.items.contains_key(*id))?.clone();
        let (wear, quality) = outfit.worn.get(hand).copied().unwrap_or_default();
        Some((hand, Goods { item, qty: 1, wear, quality, age_s: 0.0 }))
    }).collect()
}

/// The same for the server, with where each lies: what they fell with, at their feet.
pub(crate) fn hands_word(state: &EngineState) -> Value {
    let world = &state.game_world.world;
    let Some(items) = state.data_store.get::<ItemRegistry>("item_registry") else { return json!([]) };
    let held = world.query::<(&Outfit, &Controllable)>().iter().next().map(|(o, _)| in_hands(o, items)).unwrap_or_default();
    let feet = state.home_frame().to_home(state.camera.position) - glam::Vec3::Y * state.controller.eye_height();
    let at = giving_spot(state).unwrap_or(feet);
    let look = state.camera.forward();
    let side = glam::Vec3::new(-look.z, 0.0, look.x).normalize_or_zero() * ASIDE_M;
    json!(held.into_iter().map(|(hand, goods)| {
        let at = if hand == HANDS[0] { at + side } else { at - side };
        json!({ "hand": hand, "goods": goods, "at": at.to_array() })
    }).collect::<Vec<_>>())
}

fn giving_spot(state: &EngineState) -> Option<glam::Vec3> {
    match crate::engine::giving::place_ahead(state)? {
        humanity_systems::death_pack::PackPlace::Aboard { at } => Some(glam::Vec3::from_array(at)),
        _ => None,
    }
}

/// Take `thing` in the hand, for now: what was there goes into the backpack, as when something is put on. False, and nothing has
/// changed, when that has no room.
fn take_in_hand(pack: &mut Inventory, outfit: &mut Outfit, thing: &Lying, (slot, other): (&str, Option<&str>), items: Option<&ItemRegistry>) -> bool {
    let (mut new_pack, mut new_outfit) = (pack.clone(), outfit.clone());
    if ![Some(slot), other].into_iter().flatten().all(|s| giving::put_away(&mut new_pack, &mut new_outfit, s, items)) {
        return false;
    }
    new_outfit.put_on(slot, thing.goods.item.clone(), thing.goods.wear, thing.goods.quality);
    new_outfit.borrowed.insert(slot.to_string(), Borrowed { id: thing.id.clone(), from: thing.by.called().to_string() });
    (*pack, *outfit) = (new_pack, new_outfit);
    true
}

/// Somebody has `t`, which was in this person's hand. False when it is not there: then what the other has is a copy that ends with
/// the loan, and nothing here is missing.
fn lend(outfit: &mut Outfit, t: &Theirs) -> bool {
    let worn = outfit.worn.get(&t.hand).copied().unwrap_or_default();
    if outfit.borrowed.contains_key(&t.hand) || outfit.equipped.get(&t.hand) != Some(&t.goods.item) || worn != (t.goods.wear, t.goods.quality) {
        return false;
    }
    let Some(thing) = outfit.take_off(&t.hand) else { return false };
    outfit.lent.push(Lent { id: t.id.clone(), slot: t.hand.clone(), thing });
    true
}

/// What a loan that is over comes to.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Over {
    /// It was borrowed from somebody by this name, who has it again.
    Theirs { item: String, from: String },
    /// It is in this person's hand again, or in their backpack when the hand holds something else by now.
    Mine { item: String, in_hand: bool },
}

/// The loan `id` is over.
fn ends(pack: &mut Inventory, outfit: &mut Outfit, id: &str, items: Option<&ItemRegistry>) -> Option<Over> {
    if let Some(slot) = outfit.borrowed.iter().find(|(_, b)| b.id == id).map(|(slot, _)| slot.clone()) {
        let from = outfit.borrowed.get(&slot).map(|b| b.from.clone()).unwrap_or_default();
        let item = outfit.equipped.get(&slot).cloned().unwrap_or_default();
        outfit.take_off(&slot);
        return Some(Over::Theirs { item, from });
    }
    let i = outfit.lent.iter().position(|l| l.id == id)?;
    let l = outfit.lent.remove(i);
    let item = l.thing.0.clone();
    let left = outfit.take_back(l);
    let in_hand = left.is_none();
    if let Some((item, wear, quality)) = left {
        let g = Goods { item, qty: 1, wear, quality, age_s: 0.0 };
        if g.put_in(pack, items) > 0 {
            // It is theirs, whether there is room or not.
            pack.ensure_slots(pack.slots.len() + 1);
            g.put_in(pack, None);
        }
    }
    Some(Over::Mine { item, in_hand })
}

/// Make the loans here the ones that the server tells of: `borrowed` by their ids, and `lent`. What it does not tell of is over.
fn agree(pack: &mut Inventory, outfit: &mut Outfit, borrowed: &[String], lent: &[Theirs], items: Option<&ItemRegistry>) {
    let here = outfit.borrowed.values().map(|b| b.id.clone()).filter(|id| !borrowed.contains(id));
    let there = outfit.lent.iter().map(|l| l.id.clone()).filter(|id| lent.iter().all(|t| t.id != *id));
    for id in here.chain(there).collect::<Vec<_>>() {
        ends(pack, outfit, &id, items);
    }
    for t in lent {
        if outfit.lent.iter().all(|l| l.id != t.id) {
            lend(outfit, t);
        }
    }
}

/// All of one person's that a loan changes. The tests of two games and a server have nothing else (giving_together_tests.rs).
pub(crate) struct Mine<'a> {
    pub world: &'a mut hecs::World,
    pub gui: &'a mut GuiState,
    /// What they have borrowed, by the server's ids.
    pub loans: &'a mut Vec<String>,
    pub data: &'a DataStore,
}

fn mine(state: &mut EngineState) -> Mine<'_> {
    Mine { world: &mut state.game_world.world, gui: &mut state.gui_state, loans: &mut state.giving.loans, data: &state.data_store }
}

/// What a word of the server's about a loan comes to, for whoever plays to be told: names are those of items, `by` and `to` of people.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Says {
    Lent { item: String, to: String },
    Borrowed { item: String, by: String },
    Over(Over),
}

impl Mine<'_> {
    /// Do `f` with their backpack and outfit, and show what they wear then.
    fn with<R>(&mut self, f: impl FnOnce(&mut Inventory, &mut Outfit, Option<&ItemRegistry>) -> R) -> Option<R> {
        let items = self.data.get::<ItemRegistry>("item_registry");
        let (pack, outfit, _) = self.world.query_mut::<(&mut Inventory, &mut Outfit, &Controllable)>().into_iter().next()?;
        let r = f(pack, outfit, items);
        self.gui.player.outfit = outfit.clone();
        Some(r)
    }

    /// The server's `game_loan`. `two`: the grips that take both hands.
    pub(crate) fn hears(&mut self, v: &Value, two: &[String]) -> Option<Says> {
        if let Ok(thing) = serde_json::from_value::<Lying>(v["borrowed"].clone()) {
            return self.borrowed(&thing, two).then(|| Says::Borrowed { by: thing.by.called().to_string(), item: thing.goods.item });
        }
        if let Ok(t) = serde_json::from_value::<Theirs>(v["lent"].clone()) {
            return (self.with(|_, outfit, _| lend(outfit, &t)) == Some(true)).then(|| Says::Lent { to: t.to.called().to_string(), item: t.goods.item });
        }
        let id = v["over"].as_str()?;
        self.loans.retain(|l| l != id);
        self.with(|pack, outfit, items| ends(pack, outfit, id, items)).flatten().map(Says::Over)
    }

    /// It is theirs to use for now, and in the hand if there is one for it. If there is none by the time the server says so, it goes back
    /// (`let_go_of`).
    fn borrowed(&mut self, thing: &Lying, two: &[String]) -> bool {
        self.loans.push(thing.id.clone());
        let reg = self.data.get::<EquipmentRegistry>("equipment_registry");
        let to = {
            let mut q = self.world.query::<(&Outfit, &Controllable)>();
            q.iter().next().and_then(|(o, _)| goes_to(reg, two, o, &thing.goods.item).ok()).map(|(slot, other)| (slot.to_string(), other))
        };
        to.and_then(|(slot, other)| self.with(|pack, outfit, items| take_in_hand(pack, outfit, thing, (&slot, other), items))) == Some(true)
    }

    /// The loans that are in their hand no longer, which the server is to hear of.
    pub(crate) fn let_go_of(&mut self) -> Vec<String> {
        if self.loans.is_empty() {
            return Vec::new();
        }
        let kept: Vec<String> = {
            let mut q = self.world.query::<(&Outfit, &Controllable)>();
            q.iter().next().map(|(o, _)| o.borrowed.values().map(|b| b.id.clone()).collect()).unwrap_or_default()
        };
        let (stay, gone) = std::mem::take(self.loans).into_iter().partition(|id| kept.contains(id));
        *self.loans = stay;
        gone
    }

    /// A welcome to a shared world, or none (`Value::Null`) out of it: the loans are the ones that it tells of.
    pub(crate) fn welcomed(&mut self, v: &Value) {
        let borrowed: Vec<Lying> = serde_json::from_value(v["loans"]["borrowed"].clone()).unwrap_or_default();
        let lent: Vec<Theirs> = serde_json::from_value(v["loans"]["lent"].clone()).unwrap_or_default();
        let ids: Vec<String> = borrowed.into_iter().map(|t| t.id).collect();
        self.with(|pack, outfit, items| agree(pack, outfit, &ids, &lent, items));
        *self.loans = ids;
    }
}

/// Could this person take `thing` in the hand now? Why not, as the key of the words for it.
pub(crate) fn could_take(state: &EngineState, item: &str) -> Result<(), &'static str> {
    let world = &state.game_world.world;
    let thing = Lying { id: String::new(), goods: Goods { item: item.into(), qty: 1, ..Default::default() }, at: [0.0; 3], by: Person::default(), mine: false, lent: true };
    let mut q = world.query::<(&Inventory, &Outfit, &Controllable)>();
    let (pack, outfit, _) = q.iter().next().ok_or("giving.loan.no_hand")?;
    let to = goes_to(state.data_store.get::<EquipmentRegistry>("equipment_registry"), &two_hand_grips(state), outfit, item)?;
    take_in_hand(&mut pack.clone(), &mut outfit.clone(), &thing, to, state.data_store.get::<ItemRegistry>("item_registry")).then_some(()).ok_or("giving.loan.no_hand")
}

fn say(state: &mut EngineState, words: String) {
    state.gui_state.shell.pending_toasts.push((words, ToastKind::Info));
}

fn name_of(state: &EngineState, item: &str) -> String {
    let items = state.data_store.get::<ItemRegistry>("item_registry");
    items.and_then(|r| r.items.get(item)).map_or_else(|| item.to_string(), |d| d.name.clone())
}

/// The server's `game_loan`; true when it was one (net_route.rs).
pub(crate) fn on_game_message(state: &mut EngineState, v: &Value, in_shared_world: bool) -> bool {
    if v["type"] != "game_loan" {
        return false;
    }
    if !in_shared_world {
        return true;
    }
    let two = two_hand_grips(state);
    match mine(state).hears(v, &two) {
        Some(Says::Lent { item, to }) => {
            let item = name_of(state, &item);
            say(state, i18n::tf("giving.loan.lent", &[("items", &item), ("name", &to)]));
        }
        Some(Says::Borrowed { item, by }) => {
            state.pending_sfx.push(("sfx.inventory_pickup", "audio/ui/inventory_pickup.ogg"));
            let item = name_of(state, &item);
            let key = pretty_key_name(state.gui_state.prefs.keybinds.pair(GameAction::DropThing).0);
            say(state, i18n::tf("giving.loan.borrowed", &[("items", &item), ("name", &by), ("key", &key)]));
        }
        Some(Says::Over(Over::Theirs { item, from })) => {
            let item = name_of(state, &item);
            say(state, i18n::tf("giving.loan.over", &[("items", &item), ("name", &from)]));
        }
        Some(Says::Over(Over::Mine { item, in_hand })) => {
            let item = name_of(state, &item);
            say(state, i18n::tf(if in_hand { "giving.loan.back_hand" } else { "giving.loan.back_pack" }, &[("items", &item)]));
        }
        None => {}
    }
    true
}

/// Is what is in `which` hand, or in the first that holds anything, borrowed? Then let go of it, and say so.
pub(crate) fn let_go_of_loan(state: &mut EngineState, which: Option<&str>) -> bool {
    let done = mine(state).with(|_, outfit, _| {
        let slot = HANDS.into_iter().filter(|h| which.is_none_or(|w| w == *h)).find(|h| outfit.equipped.contains_key(*h))?;
        let b = outfit.borrowed.get(slot).cloned()?;
        let item = outfit.equipped.get(slot).cloned()?;
        outfit.take_off(slot);
        Some((item, b.from))
    });
    let Some((item, from)) = done.flatten() else { return false };
    state.pending_sfx.push(("sfx.inventory_drop", "audio/ui/inventory_drop.ogg"));
    let item = name_of(state, &item);
    say(state, i18n::tf("giving.loan.let_go", &[("items", &item), ("name", &from)]));
    true
}

/// Once a frame: whatever was borrowed and is in this person's hand no longer, the server hears of.
pub(crate) fn frame(state: &mut EngineState) {
    let gone = mine(state).let_go_of();
    if gone.is_empty() {
        return;
    }
    let at = giving_spot(state).map(|at| at.to_array());
    for id in gone {
        if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
            ws.send(&json!({ "type": "game_lend_back", "id": id, "at": at }).to_string());
        }
    }
}

/// A welcome to a shared world: the loans are the ones that it tells of.
pub(crate) fn on_welcome(state: &mut EngineState, v: &Value) {
    mine(state).welcomed(v);
}

/// Out of the shared world: every loan is over.
pub(crate) fn leave(state: &mut EngineState) {
    mine(state).welcomed(&Value::Null);
}

#[cfg(test)]
#[path = "lending_tests.rs"]
mod tests;
