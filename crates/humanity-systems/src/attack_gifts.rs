//! WHAT CAN BE PUT OUT FOR THEM (alien invasions rung 6c, 2026-12-23; docs/design/alien-invasions.md, section 10): food, or
//! water, on a mark in the yard, some way from the door. It draws off the ones who came for just that. Which there are, where
//! the marks lie and what of a person's own things will do are data: `data/attacks/gifts.ron`.
//!
//! WHAT ALWAYS HOLDS
//!   - Only a kind that wants it (`Sheet::wants`) minds it, on its way to the door or at it. Each has one, and goes.
//!   - It comes out of what a person carries, and is gone when one of them has had it. What nobody touched is given back when it is
//!     over. In a drill nothing is taken from anybody.
//!   - Nobody can put out more than there are of them.
//!
//! `attacks::AttackSystem` calls `step` each step of an attack; a person puts one out through `attack_jobs` (`Does::Give`).
//! A server never knows what somebody carries: it says that it is done, and their own game takes it from them
//! (`attack_news::tell`).

use std::collections::BTreeMap;

use humanity_core::amount::{amount, in_grams};
use humanity_core::ecs::components::Controllable;
use humanity_core::hot_reload::data_store::DataStore;
use serde::{Deserialize, Serialize};

use crate::attacks::{Attack, Attacks, Body, BodyIs, Stage, ME};
use crate::inventory::{stack_limit, Inventory, ItemDef, ItemRegistry};
use crate::{notices, words};

/// data/attacks/gifts.ron and its key in the data store.
pub const FILE: &str = "attacks/gifts.ron";
pub const KEY: &str = "attack_gifts";

/// data/attacks/gifts.ron; its own words say what each number is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gifts {
    pub takes_s: f32,
    pub gifts: Vec<Gift>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gift {
    pub id: String,
    pub name: String,
    pub way: String,
    pub at: (f32, f32),
    #[serde(default)]
    pub items: Vec<String>,
    #[serde(default)]
    pub any: Option<String>,
    #[serde(default)]
    pub but_not: Vec<String>,
    /// How much of the thing one of them takes: grams of what is counted by weight.
    #[serde(default = "one")]
    pub each: u32,
    pub size: (f32, f32, f32),
    pub colour: (f32, f32, f32),
}

fn one() -> u32 {
    1
}

impl Gifts {
    /// They from their file's bytes. A number none could go by is refused with its row.
    pub fn from_ron(bytes: &[u8]) -> Result<Gifts, String> {
        let all: Gifts = ron::from_str(std::str::from_utf8(bytes).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        if !(all.takes_s.is_finite() && all.takes_s > 0.0) {
            return Err(format!("takes_s is {}", all.takes_s));
        }
        match all.gifts.iter().find(|g| g.items.is_empty() && g.any.is_none() || g.each == 0 || [g.size.0, g.size.1, g.size.2].iter().any(|v| !(v.is_finite() && *v > 0.0))) {
            Some(g) => Err(format!("{} is nothing a person could put down: {g:?}", g.id)),
            None => Ok(all),
        }
    }

    pub fn get(&self, id: &str) -> Option<&Gift> {
        self.gifts.iter().find(|g| g.id == id)
    }

    /// Those that have a mark by the way in `way`.
    pub fn by<'a>(&'a self, way: &'a str) -> impl Iterator<Item = &'a Gift> {
        self.gifts.iter().filter(move |g| g.way == way)
    }

    /// What `now`'s kind would have, if it wants any of it.
    pub fn wanted(&self, now: &Attack) -> Option<&Gift> {
        let wants = now.kind.as_ref()?.wants.as_deref()?;
        self.gifts.iter().find(|g| g.way == now.way && g.id == wants)
    }
}

impl Gift {
    /// Would this do?
    pub fn is(&self, item: &ItemDef) -> bool {
        self.items.contains(&item.id) || self.any.as_ref() == Some(&item.category) && !self.but_not.contains(&item.subcategory)
    }

    /// The first thing a person carries that would do, by its id: what they would give.
    pub fn from_pack(&self, world: &hecs::World, data: &DataStore) -> Option<String> {
        let items = data.get::<ItemRegistry>("item_registry")?;
        let mut q = world.query::<(&Inventory, &Controllable)>();
        let (pack, _) = q.iter().next()?;
        let will_do = |id: &str| items.items.get(id).is_some_and(|i| self.is(i)) && pack.count_item(id) >= self.each;
        pack.slots.iter().flatten().find(|s| will_do(&s.item_id)).map(|s| s.item_id.clone())
    }

    /// The thing `item` by its name, and how much of it where it goes by weight.
    pub fn named(&self, item: &str, times: u32, items: Option<&ItemRegistry>) -> String {
        let name = items.and_then(|r| r.items.get(item)).map_or(item, |i| i.name.as_str());
        let much = u64::from(self.each) * u64::from(times);
        if in_grams(item) || times > 1 { words::tf("attack.gift_times", &[("n", &amount(item, much)), ("name", &name)]) } else { name.to_string() }
    }
}

/// What one of them has to do with it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Drawn {
    #[default]
    Not,
    /// On its way there, or at it for so many seconds.
    To(f32),
    /// It has had one, and goes.
    Had,
}

/// `dt` seconds of it: whom it draws, and who has had one and is back where it came from (`there` says whether one has got where
/// it was going). True when every one of them has had one.
pub(crate) fn step(now: &mut Attack, all: &Gifts, there: impl Fn(&Body) -> bool, dt: f32) -> bool {
    let wanted = all.wanted(now).map(|g| g.id.clone());
    let open = matches!(now.stage, Stage::Approach | Stage::Breach);
    let mut left = wanted.as_ref().filter(|_| open).and_then(|id| now.gifts.get(id)).copied().unwrap_or(0);
    // Whoever is at it keeps their place.
    let mut order: Vec<usize> = (0..now.bodies.len()).filter(|i| now.bodies[*i].is == BodyIs::Here && !now.bodies[*i].out).collect();
    order.sort_by_key(|i| !matches!(now.bodies[*i].drawn, Drawn::To(_)));
    let mut gone = 0;
    for i in order {
        let b = &mut now.bodies[i];
        if b.drawn == Drawn::Had {
            if there(b) {
                b.is = BodyIs::Gone;
            }
            continue;
        }
        if b.off || left == 0 {
            b.drawn = Drawn::Not;
            continue;
        }
        left -= 1;
        b.drawn = match b.drawn {
            Drawn::To(s) if there(b) && s + dt >= all.takes_s => {
                gone += 1;
                Drawn::Had
            }
            Drawn::To(s) => Drawn::To(if there(b) { s + dt } else { s }),
            _ => Drawn::To(0.0),
        };
    }
    if let Some(n) = wanted.and_then(|id| now.gifts.get_mut(&id)) {
        *n -= gone;
    }
    let mut here = now.bodies.iter().filter(|b| b.is == BodyIs::Here).peekable();
    here.peek().is_some() && here.all(|b| b.drawn == Drawn::Had)
}

/// One out of the pack of the person at this computer, for the gift `id`, and remembered so it can be given back.
pub(crate) fn out_of_the_pack(a: &mut Attacks, id: &str, world: &mut hecs::World, data: &DataStore) {
    let Some((item, each)) = data.get::<Gifts>(KEY).and_then(|g| g.get(id)).and_then(|g| Some((g.from_pack(world, data)?, g.each))) else { return };
    for (pack, _) in world.query_mut::<(&mut Inventory, &Controllable)>() {
        let (_, age_s) = pack.remove_item_aged(&item, each);
        a.part_mut(ME).gave.entry(id.to_string()).or_default().push((item.clone(), age_s));
    }
}

/// The last `n` they put out for the gift `id` that nobody had, back into the pack, and said so.
pub(crate) fn back_into_the_pack(a: &mut Attacks, id: &str, n: u32, world: &mut hecs::World, data: &DataStore) {
    let items = data.get::<ItemRegistry>("item_registry");
    let Some(gift) = data.get::<Gifts>(KEY).and_then(|g| g.get(id)) else { return };
    let had = a.part_mut(ME).gave.entry(id.to_string()).or_default();
    let back = had.split_off(had.len().saturating_sub(n as usize));
    let mut names: BTreeMap<String, u32> = BTreeMap::new();
    for (item, age_s) in back {
        for (pack, _) in world.query_mut::<(&mut Inventory, &Controllable)>() {
            pack.add_item_aged(&item, gift.each, stack_limit(items, &item), 0, age_s);
        }
        *names.entry(item).or_default() += 1;
    }
    if !names.is_empty() {
        let names: Vec<String> = names.into_iter().map(|(item, n)| gift.named(&item, n, items)).collect();
        notices::world(data, words::tf("attack.gift_back", &[("what", &words::list_and(&names))]));
    }
}
