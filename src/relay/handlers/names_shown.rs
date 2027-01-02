//! WHO IS TOLD SOMEBODY'S NAME IN THE SHARED WORLD (2026-12-25; docs/design/names-in-the-world.md). The operator, 2026-12-23:
//! "Yeah, people can be anonymous by default."
//!
//! Each person chooses who sees their name in the world: nobody, their friends (until they choose), or everybody. It is one more
//! row of "Who can reach me" (reach.rs, `Kind::Name`), and it holds wherever the world speaks of a person: over the head, in the list of
//! people near, in what is held out, put down or borrowed, at the knock on a door and in the list of who is in a home.
//!
//! WHOEVER MAY NOT SEE A NAME IS NOT SENT IT, so no changed program can read it. Nor are they sent the KEY: the list of members has
//! every name beside its key. What they are sent is a CODE ([`Names::code`]; `humanity_core::person::Person` is what goes out), made from the two people and a secret of this server's:
//! - it is the same tomorrow, so that somebody who is blocked by it stays blocked, on every device of whoever blocked them;
//! - it is another one for every other person, so that two people cannot put together what each of them knows;
//! - nobody can work it out from a key, so it does not say whose it is.
//! Everything one person's game asks for about another it asks by this code, whether it knows the name or not ([`GameWorld::person_meant`]).
//!
//! FRIENDS are those whom somebody gave a friendship pass. The server keeps no list of them: a game shows the passes it holds after
//! each welcome (home_guests.rs `friends_homes`), and while that person is in the world it is kept here, in memory, whose they were.
//!
//! WHO SAYS IT. Who comes into view is said by the crowd's beats (crowd/beat.rs), for each pair of people and with the world's
//! lock free, so what is known here has a lock of its own ([`KnownNames`]). Whoever may know somebody in view is told their short id
//! (`WhoIs`) in place of the key, 3,904 letters (docs/design/flood-defense.md section 21): the list of members gives the key for it.
//!
//! WHAT THIS DOES NOT HIDE. How somebody looks goes to everybody who sees them. And whoever watches the list of who is online beside
//! the world may guess who just came in.

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use humanity_core::person::Person;
use humanity_protocol::pq_crypto::FriendPass;
use humanity_systems::giving::Lying;
use serde_json::{json, Value};

use super::game_interest::send_all;
use super::game_state::{GameEntity, GameWorld};
use super::reach::{audience, Audience, Kind};
use crate::relay::crowd::walker::Walker;
use crate::relay::flood::{key_id, KeyId};
use crate::relay::relay::RelayState;
use crate::relay::storage::lying::Laid;

/// The letters of a code: 16 bytes in hex.
const CODE_LEN: usize = 32;

/// What is known of the people in the world, to tell each what they may know of the others. Never saved.
pub struct Names {
    secret: [u8; 32],
    /// Whom each person in the world shows their name.
    shown_to: HashMap<KeyId, Audience>,
    /// The friendship passes each of them has shown, by who gave them.
    passes: HashMap<KeyId, HashMap<KeyId, FriendPass>>,
}

/// [`Names`], as the world and the crowd's beats share them. Held for a moment only: nobody waits for anything with them in hand.
#[derive(Default)]
pub struct KnownNames(RwLock<Names>);

impl KnownNames {
    pub fn now(&self) -> RwLockReadGuard<'_, Names> {
        self.0.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn change(&self) -> RwLockWriteGuard<'_, Names> {
        self.0.write().unwrap_or_else(PoisonError::into_inner)
    }
}

/// With a secret of its own: `RelayState::new` gives it the server's (storage/erased_accounts.rs `names_secret`).
impl Default for Names {
    fn default() -> Self {
        Self::new(rand::random())
    }
}

impl Names {
    pub fn new(secret: [u8; 32]) -> Self {
        Self { secret, shown_to: HashMap::new(), passes: HashMap::new() }
    }

    /// What `viewer` is told instead of who `person` is.
    pub fn code(&self, viewer: &str, person: &str) -> String {
        self.code_of(&key_id(viewer), &key_id(person))
    }

    fn code_of(&self, viewer: &KeyId, person: &KeyId) -> String {
        let mut h = blake3::Hasher::new_keyed(&self.secret);
        h.update(viewer);
        h.update(person);
        h.finalize().to_hex()[..CODE_LEN].to_string()
    }

    /// `person`, who is in the world, shows their name to `whom`. False when they did before.
    pub fn shows(&mut self, person: &str, whom: Audience) -> bool {
        self.shown_to.insert(key_id(person), whom) != Some(whom)
    }

    /// `viewer` has shown the pass that `giver` gave them. False when it was known.
    pub fn knows(&mut self, viewer: &str, giver: &str, pass: &FriendPass) -> bool {
        self.passes.entry(key_id(viewer)).or_default().insert(key_id(giver), pass.clone()).as_ref() != Some(pass)
    }

    /// The pass that `giver` gave `viewer`, if they have shown one since they came in.
    pub fn pass(&self, viewer: &str, giver: &str) -> Option<&FriendPass> {
        self.passes.get(&key_id(viewer))?.get(&key_id(giver))
    }

    /// `giver` has taken back the pass with this `serial`: whoever had shown it.
    fn taken_back(&mut self, giver: &str, serial: &str) -> HashSet<KeyId> {
        let giver = key_id(giver);
        let had = |shown: &mut HashMap<KeyId, FriendPass>| shown.get(&giver).is_some_and(|p| p.serial == serial) && shown.remove(&giver).is_some();
        self.passes.iter_mut().filter_map(|(viewer, shown)| had(shown).then_some(*viewer)).collect()
    }

    /// `person` has left the world.
    pub fn forget(&mut self, person: &str) {
        self.shown_to.remove(&key_id(person));
        self.passes.remove(&key_id(person));
    }

    /// `person` for `viewer`, who may know their `name`, or may not (None).
    fn person(&self, viewer: &str, person: &str, name: Option<String>) -> Person {
        Person { who: self.code(viewer, person), key: name.is_some().then(|| person.to_string()), name, visitor: false }
    }

    /// May `viewer` be told the name of `person`, who shows it to `whom`?
    fn may(&self, viewer: &str, person: &str, whom: Audience) -> bool {
        self.may_be_told(&key_id(viewer), &key_id(person), whom)
    }

    fn may_be_told(&self, viewer: &KeyId, person: &KeyId, whom: Audience) -> bool {
        viewer == person
            || match whom {
                Audience::Anyone => true,
                Audience::Friends => self.passes.get(viewer).is_some_and(|shown| shown.contains_key(person)),
                Audience::Nobody | Audience::Chosen | Audience::Groups => false,
            }
    }

    /// May `viewer` be told the name of `person`, who is in the world? Nobody is told of somebody whose choice is not known.
    pub fn told(&self, viewer: &str, person: &str) -> bool {
        self.is_told(&key_id(viewer), &key_id(person))
    }

    fn is_told(&self, viewer: &KeyId, person: &KeyId) -> bool {
        self.may_be_told(viewer, person, self.shown_to.get(person).copied().unwrap_or(Audience::Nobody))
    }

    /// Who `person` is, for `viewer` who sees them: the code, and only if they may know it the name and the short id. Both
    /// are in `seen`, what the server knows of `person`. That they are a visitor (visitors.rs) everybody who sees them is told.
    pub fn person_seen(&self, viewer: &KeyId, person: &KeyId, seen: &Value) -> Value {
        let mut told = json!({ "who": self.code_of(viewer, person) });
        for known in ["name", "is"].iter().filter(|_| self.is_told(viewer, person)) {
            told[known] = seen[known].clone();
        }
        if seen["visitor"] == true {
            told["visitor"] = json!(true);
        }
        told
    }
}

impl GameWorld {
    /// Who in the world `viewer`'s game means by `code`.
    pub fn person_meant(&self, viewer: &str, code: &str) -> Option<Arc<Walker>> {
        let (names, viewer) = (self.crowd.names.now(), key_id(viewer));
        self.walkers.values().find(|w| names.code_of(&viewer, &w.key_id) == code).cloned()
    }

    /// `person`, as `viewer` is told of them.
    pub fn person_told(&self, viewer: &str, person: &str) -> Person {
        let name = || self.entities[&self.find_player_entity(person)?].components["name"].as_str().map(str::to_string);
        let names = self.crowd.names.now();
        names.person(viewer, person, name().filter(|_| names.told(viewer, person)))
    }

    /// What `viewer` is told of the player `e`: who they are, as far as they may know that, and how they look.
    pub fn player_told(&self, viewer: &str, e: &GameEntity) -> Value {
        let person = key_id(e.owner.as_deref().unwrap_or_default());
        let mut told = self.crowd.names.now().person_seen(&key_id(viewer), &person, &e.components);
        if let Some(look) = e.components.get("appearance") {
            told["appearance"] = look.clone();
        }
        told
    }

    /// Everybody in the world, by their keys.
    pub fn everybody(&self) -> impl Iterator<Item = &str> {
        self.entities.people().values().filter_map(|e| e.owner.as_deref())
    }
}

/// `things`, as each person is told of them. Whose they were may be somebody who has left the world: what they chose is read again.
pub fn things_told<'a>(state: &RelayState, world: &'a GameWorld, things: &'a [Laid]) -> impl Fn(&str) -> Vec<Lying> + 'a {
    let shown: Vec<Audience> = things.iter().map(|t| audience(state, &t.by_key, Kind::Name)).collect();
    move |viewer| {
        let names = world.crowd.names.now();
        let told = |(t, whom): (&Laid, &Audience)| Lying {
            id: t.id.clone(),
            goods: t.goods.clone(),
            at: t.at,
            by: names.person(viewer, &t.by_key, names.may(viewer, &t.by_key, *whom).then(|| t.by.clone())),
            mine: viewer == t.by_key,
            lent: t.lent,
        };
        things.iter().zip(&shown).map(told).collect()
    }
}

/// Tell everybody in the world that `things` lie there and that those with the ids `gone` do not.
pub fn tell_things(state: &RelayState, world: &GameWorld, things: &[Laid], gone: &[String]) {
    if things.is_empty() && gone.is_empty() {
        return;
    }
    let word = |things: Vec<Lying>| json!({ "type": "game_lying", "things": things, "gone": gone });
    if things.is_empty() {
        return send_all(state, vec![(world.everybody().map(str::to_string).collect(), word(Vec::new()))]);
    }
    let told = things_told(state, world, things);
    send_all(state, world.everybody().map(|key| (HashSet::from([key.to_string()]), word(told(key)))).collect());
}

/// What `viewers` may know of `people` has changed: the next beat tells each of them anew of those they see, and here they are told of
/// what those have put down.
fn tell_again(state: &RelayState, world: &GameWorld, viewers: &[&str], people: &[&str]) {
    let walker = |key: &&str| world.crowd.walker(&key_id(key));
    let ids: Vec<u64> = people.iter().filter_map(walker).map(|w| w.id).collect();
    viewers.iter().filter_map(walker).for_each(|viewer| viewer.meets_again(&ids));
    let mut things = super::lying::all(state);
    things.retain(|t| people.contains(&t.by_key.as_str()));
    if !things.is_empty() {
        let told = things_told(state, world, &things);
        send_all(state, viewers.iter().map(|v| (HashSet::from([v.to_string()]), json!({ "type": "game_lying", "things": told(v), "gone": [] }))).collect());
    }
}

/// `viewer` has just shown these good passes, by who gave them: they are told who those friends are.
pub fn passes_shown(state: &RelayState, world: &GameWorld, viewer: &str, good: &[(String, FriendPass)]) {
    let mut new: Vec<&str> = good.iter().filter(|(giver, pass)| world.crowd.names.change().knows(viewer, giver, pass)).map(|(giver, _)| giver.as_str()).collect();
    // One that was taken back since it was checked is not kept: whoever took it back looks for it here after that is written
    // down (`taken_back`), so one of the two finds it.
    new.retain(|giver| {
        let Some((_, pass)) = good.iter().find(|(key, _)| key == giver) else { return false };
        let good = !state.db.friend_cert_withdrawn(giver, &pass.serial);
        if !good {
            world.crowd.names.change().taken_back(giver, &pass.serial);
        }
        good
    });
    if !new.is_empty() {
        tell_again(state, world, &[viewer], &new);
    }
}

/// `giver` has taken back the pass with this `serial`: whoever had shown it is no longer told who they are.
pub async fn taken_back(state: &RelayState, giver: &str, serial: &str) {
    let world = state.game_world.read().await;
    let had = world.crowd.names.change().taken_back(giver, serial);
    let viewers: Vec<&str> = world.everybody().filter(|key| had.contains(&key_id(key))).collect();
    if !viewers.is_empty() {
        tell_again(state, &world, &viewers, &[giver]);
    }
}

/// `person` may have chosen anew who sees their name: everybody is told of them as it is now.
pub async fn chosen(state: &RelayState, person: &str) {
    let world = state.game_world.read().await;
    let here = world.find_player_entity(person).is_some();
    if here && !world.crowd.names.change().shows(person, audience(state, person, Kind::Name)) {
        return;
    }
    let viewers: Vec<&str> = world.everybody().filter(|key| *key != person).collect();
    tell_again(state, &world, &viewers, &[person]);
}

/// Whose code is `code` for `viewer`, among those in the world and the members of this server? For a report, which may
/// come after they have left.
pub async fn whose(state: &RelayState, viewer: &str, code: &str) -> Option<String> {
    if code.len() != CODE_LEN {
        return None;
    }
    let world = state.game_world.read().await;
    if let Some(w) = world.person_meant(viewer, code) {
        return Some(w.key.clone());
    }
    let members = state.db.member_keys().unwrap_or_default();
    let names = world.crowd.names.now();
    members.into_iter().find(|key| names.code(viewer, key) == code)
}

#[cfg(test)]
#[path = "names_shown_tests.rs"]
mod tests;
#[cfg(test)]
pub(super) use tests::heard;
