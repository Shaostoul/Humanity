//! WHAT SOMEBODY HAD IN THEIR HANDS WHEN THEY WENT DOWN, LENT UNTIL THE FIGHT IS OVER (2026-12-23; docs/design/game-modes.md,
//! section 7.7, rung G3). The operator, that day: "if players die in combat, other players could pick up a downed players equipment
//! in case of an emergency."
//!
//! NOTHING IS GIVEN. The thing stays in its owner's own save all the while, and whoever borrows it has a marked copy that no save
//! keeps (engine/lending.rs). So nothing here has to outlive the server: when it stops, every loan is over and every owner has
//! what is theirs.
//!
//! WHILE ITS OWNER IS DOWN it lies where they fell, among what people have put down (lying.rs), and anybody near may borrow it. Once they
//! are up again, what nobody has borrowed is back in their hand. What somebody has is back when the attack is over; after
//! `lend_minutes`, if none is under way; and at once when the borrower goes down, leaves or lets go of it. Let go of while its owner is
//! still down, it lies there for the next. Only where people can be hurt: in Peaceful nothing brings anybody down in a fight.
//!
//! ```text
//! game -> server   game_attack_down {down, hands: [{hand, goods, at}]}     game_pick_up {id, home}, as for anything that lies there
//!                  game_lend_back {id, at}                                 the borrower has let go of it
//! server -> game   game_lying {things: [{.., lent: true}], gone}           to everybody there, as for the rest
//!                  game_loan {borrowed: thing}                             to the borrower
//!                  game_loan {lent: {id, hand, goods, to}}                 to the owner; `to`: who has it, as far as they may know that
//!                  game_loan {over: id}                                    to both
//! ```

use std::collections::HashSet;
use std::sync::{Arc, MutexGuard};

use glam::Vec3;
use humanity_systems::giving::{Goods, HANDS};
use serde::Deserialize;
use serde_json::{json, Value};

use super::game_interest::send_to;
use super::game_state::GameWorld;
use super::lying::{reaches, there, RULES};
use super::names_shown::{tell_things, things_told};
use crate::relay::relay::RelayState;
use crate::relay::storage::lying::Laid;

/// How often it is looked whether a loan is over, seconds.
const LOOKED_EVERY_S: u64 = 1;

/// Everything that is lent, and who is down.
#[derive(Debug, Default)]
pub struct Lending {
    things: Vec<Thing>,
    down: HashSet<String>,
}

#[derive(Debug, Clone)]
struct Thing {
    lying: Laid,
    hand: String,
    with: Option<With>,
}

/// Somebody has it: their key, since when, and whether an attack has been on meanwhile.
#[derive(Debug, Clone)]
struct With {
    key: String,
    since_s: i64,
    fight: bool,
}

/// One thing in a hand, as its owner's game tells of it.
#[derive(Debug, Clone, Deserialize)]
struct InHand {
    hand: String,
    goods: Goods,
    at: [f32; 3],
}

/// What there is to say after something changed: what lies there now, what no longer does, and each word to one person.
#[derive(Debug, Default, PartialEq)]
pub struct Became {
    lies: Vec<Laid>,
    gone: Vec<String>,
    words: Vec<(String, Word)>,
}

/// What one person is told of a loan.
#[derive(Debug, Clone, PartialEq)]
enum Word {
    /// They have borrowed this.
    Borrowed(Laid),
    /// This of theirs was in that hand, and whoever has this key has it now.
    Lent(Laid, String, String),
    /// The loan with this id is over.
    Over(String),
}

impl Became {
    /// The loan of `t` to `with` is over.
    fn over(&mut self, t: &Thing, with: &With) {
        for key in [&with.key, &t.lying.by_key] {
            self.words.push((key.clone(), Word::Over(t.lying.id.clone())));
        }
    }
}

impl Lending {
    /// `owner`, called `name`, is down with this in their hands.
    fn goes_down(&mut self, owner: &str, name: &str, hands: Vec<InHand>) -> Became {
        let mut b = self.gets_up(owner);
        self.down.insert(owner.to_string());
        for h in hands {
            let lying = Laid { id: format!("{:016x}", rand::random::<u64>()), goods: h.goods, at: h.at, by: name.to_string(), by_key: owner.to_string(), lent: true };
            b.lies.push(lying.clone());
            self.things.push(Thing { lying, hand: h.hand, with: None });
        }
        b
    }

    /// `owner` is up again, or has gone: whatever of theirs nobody has is no longer there to borrow.
    fn gets_up(&mut self, owner: &str) -> Became {
        self.down.remove(owner);
        let (theirs, rest) = std::mem::take(&mut self.things).into_iter().partition(|t| t.with.is_none() && t.lying.by_key == owner);
        self.things = rest;
        Became { gone: theirs.into_iter().map(|t: Thing| t.lying.id).collect(), ..Default::default() }
    }

    fn is_empty(&self) -> bool {
        self.things.is_empty() && self.down.is_empty()
    }

    /// Where `id` lies to be borrowed.
    fn at(&self, id: &str) -> Option<[f32; 3]> {
        self.things.iter().find(|t| t.with.is_none() && t.lying.id == id).map(|t| t.lying.at)
    }

    /// `key` takes `id`. None: it is not there for them, or they are down themselves or have as many as they have hands.
    fn borrow(&mut self, key: &str, id: &str, now_s: i64, fight: bool) -> Option<Became> {
        let has = self.things.iter().filter(|t| t.with.as_ref().is_some_and(|w| w.key == key)).count();
        if has >= HANDS.len() || self.down.contains(key) {
            return None;
        }
        let t = self.things.iter_mut().find(|t| t.with.is_none() && t.lying.id == id)?;
        t.with = Some(With { key: key.to_string(), since_s: now_s, fight });
        let to_owner = Word::Lent(t.lying.clone(), t.hand.clone(), key.to_string());
        let words = vec![(key.to_string(), Word::Borrowed(t.lying.clone())), (t.lying.by_key.clone(), to_owner)];
        Some(Became { gone: vec![id.to_string()], words, ..Default::default() })
    }

    /// `key` lets go of `id` at `at`: while its owner is down it lies there for the next one, and otherwise it is theirs again.
    fn let_go(&mut self, key: &str, id: &str, at: Option<[f32; 3]>) -> Became {
        let mut b = Became::default();
        let Some(i) = self.things.iter().position(|t| t.lying.id == id && t.with.as_ref().is_some_and(|w| w.key == key)) else { return b };
        let mut t = self.things.remove(i);
        if let Some(with) = t.with.take() {
            b.over(&t, &with);
        }
        if let (Some(at), true) = (at, self.down.contains(&t.lying.by_key)) {
            t.lying.at = at;
            b.lies.push(t.lying.clone());
            self.things.push(t);
        }
        b
    }

    /// Everything that `key` has borrowed is its owner's again.
    fn takes_none(&mut self, key: &str) -> Became {
        self.ends(|w| w.key == key)
    }

    /// The loans for which `over` holds end.
    fn ends(&mut self, over: impl Fn(&With) -> bool) -> Became {
        let mut b = Became::default();
        self.things.retain(|t| match &t.with {
            Some(w) if over(w) => {
                b.over(t, w);
                false
            }
            _ => true,
        });
        b
    }

    /// Look whether any is over, now that it is `now_s`, an attack is under way or not, and only these are in the world.
    fn look(&mut self, now_s: i64, fight: bool, here: impl Fn(&str) -> bool, lend_s: i64) -> Became {
        for w in self.things.iter_mut().filter_map(|t| t.with.as_mut()) {
            w.fight |= fight;
        }
        let mut b = self.ends(|w| !here(&w.key) || if w.fight { !fight } else { now_s - w.since_s >= lend_s });
        let left: Vec<String> = self.down.iter().filter(|o| !here(o)).cloned().collect();
        for owner in left {
            b.gone.extend(self.gets_up(&owner).gone);
        }
        b
    }
}

fn lent(state: &RelayState) -> MutexGuard<'_, Lending> {
    state.lending.lock().unwrap_or_else(|e| e.into_inner())
}

/// All that lies there to be borrowed, for the welcome of somebody who joins.
pub fn lying(state: &RelayState) -> Vec<Laid> {
    lent(state).things.iter().filter(|t| t.with.is_none()).map(|t| t.lying.clone()).collect()
}

/// For the welcome of `key`: what they have borrowed, and what of theirs somebody has. Whoever comes in is up, until their game says
/// that they are not. (The world is locked here, so the others hear of it from a task of its own.)
pub fn welcome_field(state: &Arc<RelayState>, world: &GameWorld, key: &str) -> Value {
    let up = lent(state).gets_up(key);
    if up != Became::default() {
        let state = state.clone();
        tokio::spawn(async move { tell(&state, up).await });
    }
    let l = lent(state);
    let out = || l.things.iter().filter_map(|t| Some((t, t.with.as_ref()?)));
    let borrowed: Vec<Laid> = out().filter(|(_, w)| w.key == key).map(|(t, _)| t.lying.clone()).collect();
    let theirs: Vec<Value> = out().filter(|(t, _)| t.lying.by_key == key).map(|(t, _)| json!({ "id": t.lying.id, "hand": t.hand, "goods": t.lying.goods })).collect();
    json!({ "borrowed": things_told(state, world, &borrowed)(key), "lent": theirs })
}

/// `key` is down, with `hands` as their game says, or up again (None), which it also is where nobody can be hurt.
pub async fn on_down(state: &Arc<RelayState>, key: &str, hands: Option<&Value>) {
    let became = match hands {
        None => lent(state).gets_up(key),
        Some(hands) => {
            let (_, [eye]) = there(state, [key]).await;
            let name = super::task_notice::name_of(state, key).await;
            let mut free = HANDS.to_vec();
            let mut hands: Vec<InHand> = serde_json::from_value(hands.clone()).unwrap_or_default();
            let world = state.game_world.read().await;
            hands.retain(|h| {
                let real = h.goods.qty == 1 && h.goods.are_real(&world.fleet_ledger.items) && h.at.iter().all(|v| v.is_finite());
                let near = eye.is_some_and(|eye| reaches(eye, h.at));
                // The hand last: what could not be in it does not fill it.
                real && near && free.iter().position(|f| *f == h.hand).map(|i| free.remove(i)).is_some()
            });
            drop(world);
            let mut l = lent(state);
            let ended = l.takes_none(key);
            let mut b = l.goes_down(key, &name, hands);
            b.words.extend(ended.words);
            b
        }
    };
    tell(state, became).await;
}

/// `key`, whose eyes are at `eye`, reaches for `id`. None: nothing lies there under it to be borrowed.
pub(super) async fn borrow(state: &Arc<RelayState>, key: &str, id: &str, eye: Option<Vec3>) -> Option<Result<(), &'static str>> {
    let at = lent(state).at(id)?;
    if !eye.is_some_and(|eye| reaches(eye, at)) {
        return Some(Err("too_far"));
    }
    let fight = under_attack(state).await;
    let (now, []) = there(state, []).await;
    let became = lent(state).borrow(key, id, now.real_s, fight);
    let Some(became) = became else { return Some(Err("gone")) };
    tell(state, became).await;
    Some(Ok(()))
}

/// A `game_lend_back`: the one who had it has let go of it.
pub(super) async fn let_go(state: &RelayState, key: &str, raw: &Value) {
    let (_, [eye]) = there(state, [key]).await;
    let at = serde_json::from_value::<[f32; 3]>(raw["at"].clone()).ok().filter(|at| at.iter().all(|v| v.is_finite()) && eye.is_some_and(|eye| reaches(eye, *at)));
    let became = lent(state).let_go(key, raw["id"].as_str().unwrap_or_default(), at);
    tell(state, became).await;
}

async fn under_attack(state: &RelayState) -> bool {
    state.attacks.lock().await.as_ref().is_some_and(|ship| ship.under_way())
}

async fn tell(state: &RelayState, b: Became) {
    let world = state.game_world.read().await;
    tell_things(state, &world, &b.lies, &b.gone);
    for (to, word) in b.words {
        let said = match word {
            Word::Borrowed(thing) => json!({ "type": "game_loan", "borrowed": things_told(state, &world, &[thing])(&to)[0] }),
            Word::Lent(thing, hand, with) => json!({ "type": "game_loan", "lent": { "id": thing.id, "hand": hand, "goods": thing.goods, "to": world.person_told(&to, &with) } }),
            Word::Over(id) => json!({ "type": "game_loan", "over": id }),
        };
        send_to(state, HashSet::from([to]), &said);
    }
}

/// End the loans that are over, for as long as the server runs.
pub async fn run(state: Arc<RelayState>) {
    let mut every = tokio::time::interval(std::time::Duration::from_secs(LOOKED_EVERY_S));
    loop {
        every.tick().await;
        look(&state).await;
    }
}

async fn look(state: &RelayState) {
    if lent(state).is_empty() {
        return;
    }
    let fight = under_attack(state).await;
    let (now, []) = there(state, []).await;
    let here: HashSet<String> = state.game_world.read().await.entities.values().filter(|e| e.entity_type == "player").filter_map(|e| e.owner.clone()).collect();
    let became = lent(state).look(now.real_s, fight, |key| here.contains(key), (RULES.lend_minutes * 60.0) as i64);
    tell(state, became).await;
}

#[cfg(test)]
#[path = "lending_tests.rs"]
mod tests;
