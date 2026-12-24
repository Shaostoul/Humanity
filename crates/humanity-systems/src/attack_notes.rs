//! WHAT THE CREW KNOW OF WHOEVER ATTACKS (alien invasions rung 6c, 2026-12-23; docs/design/alien-invasions.md, section 10). A species
//! is one part from each of its family's lists, and each list says when people learn which part it is (`species::Learnt`, a
//! word in the list's own file): at first sight, when one is struck, when one turns on somebody, when something drives them off or
//! draws them, when one takes what it came for. What is known is in the attack (`Attack::known`, the lists' names), so it is on everybody's card, and
//! when the attack is over the ship keeps it with the species (`Attacks::met`), for when that kind comes again.
//!
//! WHAT ALWAYS HOLDS
//!   - Nothing is known that nobody could have seen.
//!   - A drill teaches the ship nothing: whoever plays them knows whom they play, so all of it is on the card from the start.
//!   - With Fighting on Forgiving a person is shown all of it at once (`shown`). It is learnt all the same.

use std::collections::BTreeSet;

use humanity_core::ecs::components::AIBehavior;

use crate::attack_gifts::Drawn;
use crate::attack_jobs::Fighting;
use crate::attacks::{Attack, Body, BodyIs, Stage};
use crate::species::{Answer, Had, Learnt, Met, Parts, Sheet};

/// Everything there is to know of `kind`.
pub(crate) fn all_of(kind: &Sheet) -> BTreeSet<String> {
    kind.parts.iter().map(|h| h.slot.clone()).collect()
}

/// What is learnt goes into the attack at once. Given back, once each: the lists by name that one does not see at a glance.
pub(crate) fn step(now: &mut Attack, parts: &Parts, world: &hecs::World) -> Vec<String> {
    let Some(kind) = &now.kind else { return Vec::new() };
    if now.stage == Stage::Warning || kind.parts.iter().all(|h| now.known.contains(&h.slot)) {
        return Vec::new();
    }
    let any = |is: &dyn Fn(&Body) -> bool| now.bodies.iter().any(is);
    let on_somebody = |b: &Body| b.entity.is_some_and(|e| world.get::<&AIBehavior>(e).is_ok_and(|ai| ai.target.is_some()));
    let seen = |when: Learnt| match when {
        Learnt::Sight => true,
        Learnt::Struck => any(&|b| b.is == BodyIs::Down || b.out || b.health < b.whole),
        Learnt::Turned => any(&|b| b.is == BodyIs::Here && on_somebody(b)),
        Learnt::Driven => now.scares.drove,
        Learnt::Lured => any(&|b| b.lured),
        Learnt::Taking => any(&|b| b.took_s > 0.0 || b.drawn == Drawn::Had),
    };
    let new: Vec<String> = kind.parts.iter().filter(|h| !now.known.contains(&h.slot) && seen(parts.learnt(&h.slot))).map(|h| h.slot.clone()).collect();
    now.known.extend(new.iter().cloned());
    new.into_iter().filter(|slot| parts.learnt(slot) != Learnt::Sight).collect()
}

/// The attack is over: the ship keeps what was learnt of them.
pub(crate) fn keep(met: &mut [Met], now: &Attack) {
    let Some(kind) = now.kind.as_ref().filter(|_| !now.drill) else { return };
    if let Some(m) = met.iter_mut().find(|m| m.kind.is_same(kind)) {
        m.known.extend(now.known.iter().cloned());
    }
}

/// A kind comes, and what is known of it already: `kind` is the newest the ship has met, and only `most` are remembered.
pub(crate) fn meet(met: &mut Vec<Met>, kind: &Sheet, most: usize) -> BTreeSet<String> {
    let mut m = match met.iter().position(|m| m.kind.is_same(kind)) {
        Some(i) => met.remove(i),
        None => Met { kind: kind.clone(), known: BTreeSet::new(), times: 0 },
    };
    m.times += 1;
    let known = m.known.clone();
    met.push(m);
    met.drain(..met.len().saturating_sub(most));
    known
}

/// Is this part of theirs shown to a person who fights like `mode`?
pub fn shown(now: &Attack, slot: &str, mode: Fighting) -> bool {
    mode == Fighting::Forgiving || now.drill || now.known.contains(slot)
}

/// What a person who fights like `mode` reads can be done about them, and how many parts that something could be done about are not
/// known yet.
pub fn answers<'a>(now: &'a Attack, parts: Option<&'a Parts>, mode: Fighting) -> (Vec<&'a Answer>, usize) {
    let of = |h: &'a Had| parts.map_or(h.answers.as_slice(), |p| p.answers(h));
    let all = || now.kind.iter().flat_map(|k| &k.parts).filter(move |h| !of(h).is_empty());
    let known = all().filter(|h| shown(now, &h.slot, mode)).flat_map(of).collect();
    (known, all().filter(|h| !shown(now, &h.slot, mode)).count())
}
