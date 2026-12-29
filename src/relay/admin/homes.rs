//! The registry's actions for the homes on this server's ship (2026-12-24, handlers/homes_away.rs `Rules`): whether they are open,
//! whether the map of them is shown, how long one is kept, which are held for somebody and which numbers are kept aside:
//! `homes.status`, `homes.set`, `homes.hold`, `homes.aside` and `homes.start_over`. Both apps' panels run these, and an AI can.

use std::sync::Arc;

use humanity_ship::home_cells::{plain_address, PlotKey};
use serde_json::{json, Map, Value};

use super::{Caller, Inputs, Ran, Refusal};
use crate::relay::handlers::homes_away::{self, HeldFor, Rules};
use crate::relay::owner_rules::OwnerRules;
use crate::relay::relay::RelayState;

/// `homes.status`
pub async fn status(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let rules = Rules::load(&state.db);
    Ok(Ran::said(said(&rules)).with_data(view(&state, &rules).await))
}

/// `homes.set`'s yes-or-no inputs.
pub const SWITCHES: [&str; 3] = ["open", "may_reset", "map"];

/// `homes.set`: what is left out keeps what it has.
pub async fn set(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let changes = changes(&inputs);
    let rules = Rules::change(&state.db, &changes).map_err(Refusal::failed)?;
    let mut world = state.game_world.write().await;
    // The first time homes are open their numbers are written down; and the map is told anew at the next look, not a minute later.
    homes_away::numbers_stay(&mut world, &state.db);
    world.lived_in.read_again();
    drop(world);
    Ok(Ran::said(said(&rules)).logged_as(said(&rules)).with_data(view(&state, &rules).await))
}

/// What `homes.set` changes. Opening homes shows the map of them too, since that is where people pick one, unless the same change says otherwise.
fn changes(inputs: &Inputs) -> Map<String, serde_json::Value> {
    let mut changes = Map::new();
    if let Some(days) = inputs.number("away_days") {
        changes.insert("away_days".into(), json!(days.max(0)));
    }
    for name in SWITCHES {
        if let Some(on) = inputs.flag(name) {
            changes.insert(name.into(), json!(on));
        }
    }
    if changes.get("open") == Some(&json!(true)) && !changes.contains_key("map") {
        changes.insert("map".into(), json!(true));
    }
    changes
}

/// `homes.hold`: a home of the ship is held for one person, or, with nobody named, for nobody any more. One home for one person: the
/// one held for them before is let go. The admin log names the home and never the person.
pub async fn hold(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let home = inputs.text("home").unwrap_or_default().trim().to_string();
    let person = match inputs.text("person").unwrap_or_default().trim() {
        "" => None,
        who => Some(person_named(&state, who)?),
    };
    let mut world = state.game_world.write().await;
    let ship = &world.ship_plots;
    // One this ship does not have can still be let go, and one nobody can live in yet can be promised.
    let found = ship.home_named(&home);
    let rules = Rules::load(&state.db);
    let mut held = rules.held;
    held.retain(|h| if found.is_some() { ship.home_named(&h.home) != found } else { h.home != home });
    let Some(person) = person else {
        let rules = keep(&state, held)?;
        world.lived_in.read_again();
        drop(world);
        let words = format!("{} is held for nobody.", found.map_or_else(|| format!("Home {home}"), |f| said_home(&f)));
        return Ok(Ran::said(&words).logged_as(&words).with_data(view(&state, &rules).await));
    };
    let Some(found) = found else {
        return Err(Refusal::bad(format!("This ship has no home \"{home}\". Give its number, 1 for the nearest to the first town hall, or its address, such as 2 Street 18. On another ring: ring 2, home 1.")));
    };
    if rules.never.contains(&found.1) {
        return Err(Refusal::bad(format!("Home {} is given to nobody (`never` in data/server/homes.ron).", found.1)));
    }
    let new = HeldFor { home, person };
    let owner = new.owner();
    held.retain(|h| h.owner() != owner);
    held.push(new);
    let rules = keep(&state, held)?;
    world.lived_in.read_again();
    let (ship, plot) = (world.ship_plots.ship_id.clone(), found.2.to_string());
    let failed = |e: rusqlite::Error| Refusal::failed(e.to_string());
    let (lives_there, theirs) = (state.db.plot_holder(&ship, &plot).map_err(failed)?, state.db.held_by(&ship, &owner).map_err(failed)?);
    let open = world.ship_plots.plot(&plot).is_some();
    drop(world);
    let home = said_home(&found);
    let mut words = format!("{home} is held for them.");
    if !open {
        words.push_str(" Nobody can live there yet; it is theirs once somebody can.");
    }
    if lives_there.is_some_and(|l| l != owner) {
        words.push_str(" Somebody else lives there now, and keeps it until they move.");
    }
    if theirs.is_some_and(|t| t != plot) {
        words.push_str(" They have another home here: they can move to this one on the map of homes.");
    }
    Ok(Ran::said(words).logged_as(format!("{home} is held for somebody.")).with_data(view(&state, &rules).await))
}

/// "Home 69, 10 Street 20", "Ring 2, home 69, 10 Street 20".
fn said_home((ring, number, plot): &(usize, u32, PlotKey)) -> String {
    let address = plain_address(&plot.to_string());
    if *ring == 1 { format!("Home {number}, {address}") } else { format!("Ring {ring}, home {number}, {address}") }
}

/// `homes.aside`: the home numbers kept aside, all of them at once; none given: none. The owner gives one with `homes.hold`.
pub async fn aside(state: Arc<RelayState>, _caller: Caller, inputs: Inputs) -> Result<Ran, Refusal> {
    let aside = numbers_in(&inputs.text("numbers").unwrap_or_default())?;
    let mut world = state.game_world.write().await;
    let ship = &world.ship_plots;
    let over: Vec<String> = aside.iter().filter(|n| !ship.rings.is_empty() && ship.homes_numbered(**n).next().is_none()).map(u32::to_string).collect();
    if !over.is_empty() {
        return Err(Refusal::bad(format!("This ship has no home {}.", over.join(", "))));
    }
    let rules = Rules::change(&state.db, &Map::from_iter([("aside".to_string(), json!(aside))])).map_err(Refusal::failed)?;
    world.lived_in.read_again();
    drop(world);
    let words = match aside.len() {
        0 => "No home numbers are kept aside.".to_string(),
        1 => format!("Home number {} is kept aside, on every ring.", aside[0]),
        n => format!("{n} home numbers are kept aside, on every ring."),
    };
    Ok(Ran::said(&words).logged_as(&words).with_data(view(&state, &rules).await))
}

/// `homes.start_over`: before opening day, every home goes but the one lived in by the person it is held for.
pub async fn start_over(state: Arc<RelayState>, _caller: Caller, _inputs: Inputs) -> Result<Ran, Refusal> {
    let rules = Rules::load(&state.db);
    if rules.open {
        return Err(Refusal::bad("Homes are open, and this would take everybody's. Turn \"Homes are open\" off first."));
    }
    let (went, here) = homes_away::start_over(&state, &mut *state.game_world.write().await).map_err(|e| Refusal::failed(e.to_string()))?;
    let mut words = format!("{went} homes were let go. What was built on them is kept for the people who lived there.");
    if here > 0 {
        words.push_str(&format!(" {here} stay, because the people who live there are in the world now: do this again once they have left."));
    }
    Ok(Ran::said(&words).logged_as(&words).with_data(view(&state, &rules).await))
}

/// The home numbers in a list a person typed, in order and each once: "7, 69 420" and "1-13".
fn numbers_in(text: &str) -> Result<Vec<u32>, Refusal> {
    /// More homes than any ring here has: a range typed wrong is refused, not worked through.
    const MOST: u32 = 1_000_000;
    let mut numbers = std::collections::BTreeSet::new();
    for word in text.split([',', ';', ' ', '\n', '\r', '\t']).filter(|w| !w.is_empty()) {
        let (from, to) = word.split_once('-').unwrap_or((word, word));
        match (from.parse::<u32>(), to.parse::<u32>()) {
            (Ok(from), Ok(to)) if from > 0 && from <= to && to <= MOST => numbers.extend(from..=to),
            _ => return Err(Refusal::bad(format!("\"{word}\" is not a home number. Write numbers with commas between them, and 1-13 for all from 1 to 13."))),
        }
    }
    Ok(numbers.into_iter().collect())
}

fn keep(state: &RelayState, held: Vec<HeldFor>) -> Result<Rules, Refusal> {
    Rules::change(&state.db, &Map::from_iter([("held".to_string(), json!(held))])).map_err(Refusal::failed)
}

/// The person an admin names: by the name they have here, or by their key or `did:hum:` id as it is.
fn person_named(state: &RelayState, who: &str) -> Result<String, Refusal> {
    if who.starts_with("did:hum:") || (who.len() > 64 && who.bytes().all(|b| b.is_ascii_hexdigit())) {
        return Ok(who.to_string());
    }
    let keys = state.db.keys_for_name(who).map_err(|e| Refusal::failed(e.to_string()))?;
    match keys.as_slice() {
        [key] => Ok(key.clone()),
        [] => Err(Refusal::bad(format!("Nobody on this server is called {who}. Give their name here, or their public key."))),
        _ => Err(Refusal::bad(format!("{who} has {} keys here, one for each device. Give the public key they play with.", keys.len()))),
    }
}

/// What the panels draw: the rules; each held home by its ring, its number and its address (null when this ship has no such home) and whose
/// it is, by the name they have here or the start of their key, with `home` as it is named to let it go; the numbers kept aside, as they are
/// typed; and whether the homes' numbers are written down for good.
async fn view(state: &RelayState, rules: &Rules) -> Value {
    let world = state.game_world.read().await;
    let ship = &world.ship_plots;
    let rows = rules.held.iter().map(|h| {
        let name = state.db.current_name_for_key(&h.person).ok().flatten();
        let person = name.unwrap_or_else(|| h.person.chars().take(20).collect::<String>() + "...");
        match ship.home_named(&h.home) {
            Some((ring, number, plot)) => json!({ "home": format!("{ring}, {number}"), "ring": ring, "number": number, "address": plain_address(&plot.to_string()), "person": person }),
            None => json!({ "home": h.home, "address": null, "person": person }),
        }
    });
    let aside: Vec<String> = rules.aside.iter().map(u32::to_string).collect();
    let fixed = !ship.rings.is_empty() && ship.rings.iter().all(|m| m.fixed);
    json!({ "rules": { "open": rules.open, "may_reset": rules.may_reset, "map": rules.map, "away_days": rules.away_days }, "held": rows.collect::<Vec<_>>(), "aside": aside.join(", "), "fixed": fixed })
}

fn said(rules: &Rules) -> String {
    let open = if rules.open { "Homes are open: people can choose one." } else { "Homes are not open yet: nobody is given one, and whoever has one keeps it." };
    let reset = if rules.may_reset { "People are told that homes may still be reset." } else { "Nobody is told that homes may be reset." };
    let map = if rules.map { "The map of homes is shown." } else { "The map of homes is hidden." };
    let kept = match rules.away_days {
        0 => "Every home is kept for good, however long its holder stays away.".to_string(),
        days => format!("Once the ship is full, a home whose holder has been away more than {days} days goes to somebody who asks."),
    };
    format!("{open} {reset} {map} {kept}")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Opening homes shows the map people pick one on; closing them leaves it as it is.
    #[test]
    fn opening_homes_shows_the_map_of_them() {
        let changes = |v: serde_json::Value| json!(changes(&Inputs(v.as_object().unwrap().clone())));
        assert_eq!(changes(json!({ "open": true })), json!({ "open": true, "map": true }));
        assert_eq!(changes(json!({ "open": true, "map": false })), json!({ "open": true, "map": false }));
        assert_eq!(changes(json!({ "open": false })), json!({ "open": false }));
    }

    /// The list as a person types it, or pastes it; and what is no home number is said, not left out.
    #[test]
    fn a_list_of_home_numbers_is_read_as_a_person_writes_it() {
        let read = |text: &str| numbers_in(text).map_err(|e| e.message);
        assert_eq!(read(" 420, 69;7\n1-4 7,"), Ok(vec![1, 2, 3, 4, 7, 69, 420]));
        assert_eq!(read(""), Ok(Vec::new()));
        for wrong in ["seven", "0", "9-3", "-5", "1-2-3", "1-4000000000", "7.5"] {
            assert!(read(wrong).unwrap_err().contains(wrong), "{wrong} is named");
        }
    }
}
