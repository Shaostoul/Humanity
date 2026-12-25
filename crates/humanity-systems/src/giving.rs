//! PUTTING A THING DOWN, PICKING ONE UP, AND HOLDING ONE OUT TO SOMEBODY (2026-12-23; docs/design/game-modes.md, section 7.6,
//! rungs G1 and G2). The operator, that day: "let's make sure people can still give each other stuff freely." And: "We could also allow dropping the weapon."
//!
//! In a world of your own the thing is a `Dropped` in it, saved with it. In a server's shared world the server keeps it
//! (src/relay/handlers/lying.rs), and a `Dropped` with a `Shared` is how it is seen. Nothing here has a window, so the relay
//! compiles it.
//!
//! WHAT ALWAYS HOLDS
//!   - A thing is as worn, as good and as old when it is picked up as it was when it was put down.
//!   - Nothing is lost by putting it down: what nobody takes goes to its owner's storage (`too_long`, and the oldest from
//!     `put_down`).
//!   - One that a server keeps is never written into a save of somebody's own.

use glam::Vec3;
use humanity_core::ecs::components::Outfit;
use humanity_core::person::Person;
use serde::{Deserialize, Serialize};

use crate::death_pack::PackPlace;
use crate::inventory::{Inventory, ItemRegistry, ItemStack, TransferOp};

/// data/world/giving.ron.
pub const FILE: &str = "world/giving.ron";
/// The longest id of one thing.
pub const MOST_ID: usize = 40;
/// Nothing that is put down is older than this, seconds: a year. (No food keeps as long and is still good.)
const OLDEST_S: f64 = 365.0 * 86_400.0;

/// data/world/giving.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rules {
    pub hold_s: f32,
    pub ahead_m: f32,
    pub reach_m: f64,
    pub facing_cos: f64,
    pub again_s: f64,
    pub lies_minutes: f64,
    pub offer_s: f64,
    pub lend_minutes: f64,
    pub most_own: usize,
    pub most_all: usize,
    pub most_a_day: u32,
    pub remember_days: i64,
}

/// For a file that cannot be read: its shipped numbers.
impl Default for Rules {
    fn default() -> Rules {
        Rules { hold_s: 0.5, ahead_m: 0.5, reach_m: 3.0, facing_cos: 0.7, again_s: 60.0, lies_minutes: 10.0, offer_s: 60.0, lend_minutes: 10.0, most_own: 20, most_all: 200, most_a_day: 300, remember_days: 14 }
    }
}

impl Rules {
    pub fn from_ron(bytes: &[u8]) -> Result<Rules, String> {
        let r: Rules = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let fits = (0.0..=5.0).contains(&r.hold_s)
            && (0.0..=2.0).contains(&r.ahead_m)
            && (0.5..=10.0).contains(&r.reach_m)
            && (-1.0..=1.0).contains(&r.facing_cos)
            && (0.0..=3600.0).contains(&r.again_s)
            && (0.1..=1440.0).contains(&r.lies_minutes)
            && (5.0..=600.0).contains(&r.offer_s)
            && (0.5..=120.0).contains(&r.lend_minutes)
            && (1..=200).contains(&r.most_own)
            && (r.most_own..=2000).contains(&r.most_all)
            && r.most_a_day >= 1
            && (1..=365).contains(&r.remember_days);
        fits.then_some(r).ok_or_else(|| {
            "hold_s is 0 to 5 seconds, ahead_m 0 to 2 metres, reach_m 0.5 to 10, facing_cos -1 to 1, again_s up to an hour, lies_minutes 0.1 to 1440, offer_s 5 to 600, lend_minutes 0.5 to 120, most_own 1 to 200, most_all most_own to 2000, most_a_day 1 or more and remember_days 1 to 365".to_string()
        })
    }

    /// How long one lies there, seconds.
    pub fn lies_s(&self) -> f64 {
        self.lies_minutes * 60.0
    }
}

/// So many of one item, each as it is.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct Goods {
    pub item: String,
    pub qty: u32,
    /// Uses worn off it, its grade, and for food how long it has aged, as `ItemStack` has them.
    #[serde(default)]
    pub wear: u32,
    #[serde(default)]
    pub quality: u8,
    #[serde(default)]
    pub age_s: f64,
}

impl Goods {
    pub fn of(s: &ItemStack) -> Goods {
        Goods { item: s.item_id.clone(), qty: s.quantity, wear: s.wear, quality: s.quality, age_s: s.age_s }
    }

    /// Can there be such a thing: one that `items` knows, no more of it than fill one slot, and no number out of all reason?
    pub fn are_real(&self, items: &ItemRegistry) -> bool {
        let known = items.items.get(&self.item);
        known.is_some_and(|d| (1..=d.max_stack).contains(&self.qty)) && (0.0..=OLDEST_S).contains(&self.age_s)
    }

    /// The move that puts them into a backpack.
    pub fn into_pack(&self) -> TransferOp {
        TransferOp { item_id: self.item.clone(), qty: self.qty, add: true, wear: self.wear, quality: self.quality, age_s: self.age_s }
    }

    /// Is there room in `pack` for all of them? Tried on a copy, so that it is always what `put_in` finds.
    pub fn fit(&self, pack: &Inventory, items: Option<&ItemRegistry>) -> bool {
        self.put_in(&mut pack.clone(), items) == 0
    }

    /// Put them into `pack`; how many had no room.
    pub fn put_in(&self, pack: &mut Inventory, items: Option<&ItemRegistry>) -> u32 {
        let most = crate::inventory::stack_limit(items, &self.item);
        let each = items.map_or(0.0, |r| r.volume_for(&self.item));
        pack.add_item_worn(&self.item, self.qty, most, each, self.wear, self.quality, self.age_s)
    }
}

/// A thing lying where somebody put it down (an entity of its own).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Dropped {
    pub goods: Goods,
    pub place: PackPlace,
    /// How long it has lain there, in seconds of play.
    #[serde(default)]
    pub lay_s: f64,
    /// For one that a server keeps.
    #[serde(skip)]
    pub shared: Option<Shared>,
}

/// What a server says of one that it keeps.
#[derive(Debug, Clone, PartialEq)]
pub struct Shared {
    pub id: String,
    /// Whose it was.
    pub by: Person,
    /// This person's own.
    pub mine: bool,
    /// It can only be borrowed.
    pub lent: bool,
    /// This person has asked for it and has no answer yet.
    pub asked: bool,
}

/// One that lies in a server's shared world, as the server tells one person of it (src/relay/handlers/names_shown.rs): in the ship's metres.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Lying {
    pub id: String,
    pub goods: Goods,
    pub at: [f32; 3],
    /// Whose it was, and whether that is this person themselves.
    pub by: Person,
    pub mine: bool,
    /// It is its owner's still, who is down, and can only be borrowed (src/relay/handlers/lending.rs).
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lent: bool,
}

/// How a thing came or went, for the list of one's own that a server keeps (src/relay/storage/lying.rs).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Way {
    /// They put it down.
    Down,
    /// They picked it up.
    Up,
    /// Nobody had picked it up, so it was brought to their storage.
    Home,
    /// They held it out to somebody who did not take it.
    Back,
}

impl Way {
    pub fn as_str(self) -> &'static str {
        match self {
            Way::Down => "down",
            Way::Up => "up",
            Way::Home => "home",
            Way::Back => "back",
        }
    }

    pub fn parse(s: &str) -> Option<Way> {
        [Way::Down, Way::Up, Way::Home, Way::Back].into_iter().find(|w| w.as_str() == s)
    }
}

/// The hands, the one a thing leaves first.
pub const HANDS: [&str; 2] = ["grip_r", "grip_l"];

/// Take what is in `slot` off and put it into `pack`, as worn and as good as it is. False, and it stays where it is, when
/// there is no room.
pub fn put_away(pack: &mut Inventory, outfit: &mut Outfit, slot: &str, items: Option<&ItemRegistry>) -> bool {
    let Some(item) = outfit.equipped.get(slot).cloned() else { return true };
    // What is borrowed is let go of (engine/lending.rs).
    if outfit.borrowed.contains_key(slot) {
        outfit.take_off(slot);
        return true;
    }
    let (wear, quality) = outfit.worn.get(slot).copied().unwrap_or_default();
    let goods = Goods { item, qty: 1, wear, quality, age_s: 0.0 };
    let fits = goods.put_in(pack, items) == 0;
    if fits {
        outfit.take_off(slot);
    }
    fits
}

/// Why nothing was put on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum NotOn {
    /// There is none in the backpack.
    NotThere,
    /// What is worn there has no room in the backpack.
    NoRoom,
    /// Nor has what is in the other hand, which it needs too.
    NoRoomOther,
}

/// Put one `item` out of `pack` on in `slot`, and what was there, and in `other`, into the backpack. All of it or nothing.
pub fn put_on(pack: &mut Inventory, outfit: &mut Outfit, item: &str, slot: &str, other: Option<&str>, items: Option<&ItemRegistry>) -> Result<(), NotOn> {
    let (mut new_pack, mut new_outfit) = (pack.clone(), outfit.clone());
    // It leaves the backpack before the other goes in: of two of a kind it could be that one again.
    let (wear, quality) = new_pack.take_one(item).ok_or(NotOn::NotThere)?;
    if !put_away(&mut new_pack, &mut new_outfit, slot, items) {
        return Err(NotOn::NoRoom);
    }
    if !other.is_none_or(|o| put_away(&mut new_pack, &mut new_outfit, o, items)) {
        return Err(NotOn::NoRoomOther);
    }
    new_outfit.put_on(slot, item.to_string(), wear, quality);
    (*pack, *outfit) = (new_pack, new_outfit);
    Ok(())
}

/// Put `goods` down at `place` in a world of one's own: the thing, and what goes to storage for it, the oldest, when there are
/// more than may lie about.
pub fn put_down(world: &mut hecs::World, goods: Goods, place: PackPlace, rules: &Rules) -> (hecs::Entity, Vec<Goods>) {
    let mut lie: Vec<(hecs::Entity, f64)> = world.query::<(hecs::Entity, &Dropped)>().iter().filter(|(_, d)| d.shared.is_none()).map(|(e, d)| (e, d.lay_s)).collect();
    lie.sort_by(|a, b| b.1.total_cmp(&a.1));
    let over = (lie.len() + 1).saturating_sub(rules.most_own);
    let home = lie.into_iter().take(over).filter_map(|(e, _)| take(world, e)).collect();
    (world.spawn((Dropped { goods, place, lay_s: 0.0, shared: None },)), home)
}

/// Take the thing `e` out of the world.
pub fn take(world: &mut hecs::World, e: hecs::Entity) -> Option<Goods> {
    let goods = world.get::<&Dropped>(e).ok().map(|d| d.goods.clone())?;
    let _ = world.despawn(e);
    Some(goods)
}

/// `secs` more of play in a world of one's own: what has lain there too long, which goes to storage.
pub fn too_long(world: &mut hecs::World, secs: f64, rules: &Rules) -> Vec<Goods> {
    let mut over = Vec::new();
    for (e, d) in world.query_mut::<(hecs::Entity, &mut Dropped)>() {
        if d.shared.is_none() {
            d.lay_s += secs.max(0.0);
            if d.lay_s >= rules.lies_s() {
                over.push(e);
            }
        }
    }
    over.into_iter().filter_map(|e| take(world, e)).collect()
}

/// What lies in this world of one's own, for the save.
pub fn own(world: &hecs::World) -> Vec<Dropped> {
    world.query::<&Dropped>().iter().filter(|d| d.shared.is_none()).cloned().collect()
}

/// Put a save's things into the world in the place of those that are there; a server's stay.
pub fn restore(world: &mut hecs::World, saved: &[Dropped]) {
    let old: Vec<hecs::Entity> = world.query::<(hecs::Entity, &Dropped)>().iter().filter(|(_, d)| d.shared.is_none()).map(|(e, _)| e).collect();
    for e in old {
        let _ = world.despawn(e);
    }
    for d in saved {
        world.spawn((d.clone(),));
    }
}

/// Food goes on aging where it lies, by `secs` at room temperature, as in a pack left behind (`death_pack::age_food`).
pub fn age_food(world: &mut hecs::World, secs: f64, is_food: impl Fn(&str) -> bool) {
    for d in world.query_mut::<&mut Dropped>() {
        if secs > 0.0 && is_food(&d.goods.item) {
            d.goods.age_s += secs;
        }
    }
}

/// The home has moved, and what lies in it goes with it, as a pack does (`death_pack::carry_aboard`). A server's stay.
pub fn carry_aboard(world: &mut hecs::World, inside: impl Fn(Vec3) -> bool, goes: impl Fn(Vec3) -> Vec3) {
    for d in world.query_mut::<&mut Dropped>() {
        if let (None, PackPlace::Aboard { at }) = (&d.shared, &mut d.place) {
            let v = Vec3::from_array(*at);
            if inside(v) {
                *at = goes(v).to_array();
            }
        }
    }
}

/// What a server says lies in its world: `all` of it, or these besides what was there.
pub fn show(world: &mut hecs::World, things: Vec<Lying>, all: bool) {
    let gone: Vec<String> = if all { shared(world) } else { things.iter().map(|t| t.id.clone()).collect() };
    hide(world, &gone);
    for t in things {
        let shared = Shared { id: t.id, by: t.by, mine: t.mine, lent: t.lent, asked: false };
        world.spawn((Dropped { goods: t.goods, place: PackPlace::Aboard { at: t.at }, lay_s: 0.0, shared: Some(shared) },));
    }
}

/// These no longer lie in the server's world.
pub fn hide(world: &mut hecs::World, ids: &[String]) {
    let gone: Vec<hecs::Entity> = world.query::<(hecs::Entity, &Dropped)>().iter().filter(|(_, d)| d.shared.as_ref().is_some_and(|s| ids.contains(&s.id))).map(|(e, _)| e).collect();
    for e in gone {
        let _ = world.despawn(e);
    }
}

/// The ids of all that a server keeps and this world shows.
pub fn shared(world: &hecs::World) -> Vec<String> {
    world.query::<&Dropped>().iter().filter_map(|d| d.shared.as_ref().map(|s| s.id.clone())).collect()
}

#[cfg(test)]
#[path = "giving_tests.rs"]
mod tests;
