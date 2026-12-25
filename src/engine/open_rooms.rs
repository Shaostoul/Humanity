//! My real rooms go to the server while others may come into my home there (docs/design/who-may-come-in.md, rung 3): which
//! home that is, who may see it and what stands in it, once a frame. When it is looked at and sent: net/open_rooms.rs.
//!
//! WHO MAY SEE IT: everybody, while it is open to everybody. Otherwise whoever holds a permit of mine for it, and while it is open to
//! friends whoever holds a friendship pass of mine, which is whom the gate lets in; nobody I blocked, and nobody whose key card this app
//! has not checked. Somebody I let in after a knock sees a plain home of its kind.
//!
//! THE COPY IS THE ONE THE HOME SHOWCASE MAKES (engine/home_look.rs `as_it_stands`), but for its name, which a home on a
//! street has none of: no key, no name, nothing out of a cupboard, and nothing of a room its person keeps closed.

use std::time::Instant;

use humanity_core::build_permission::HomeGuests;
use humanity_core::i18n;
use humanity_protocol::home_seal::MOST_PEOPLE;
use humanity_protocol::strict_json::canonical_b64;

use crate::engine::state::EngineState;
use crate::gui::GuiState;
use crate::net::household::GivenPermit;
use crate::net::open_rooms::{Seen, To, Went};

/// Where the copy of my home goes now, and whom the server says its door is open to; or None: my home here is not what stands in this
/// world, or nobody but me may come in. On an app that is set up to protect a person none goes, whatever the server says of their door.
fn goes_to(gs: &GuiState) -> Option<(To, HomeGuests)> {
    let who = gs.homes.home_answer.as_ref().filter(|_| gs.chat.protected.setup.home_copy_allowed())?.guests?;
    let plot = gs.homes.my_home_stands().filter(|_| crate::engine::household::somebody_may_come_in(gs))?;
    let token = crate::gui::pages::chat::upload_token_here(gs)?;
    let to = To { server: crate::gui::pages::chat::norm_server_url(&gs.servers.server_url), token, plot: plot.to_string() };
    Some((to, who))
}

/// Who may see the copy of my home on `plot`, whose door is open to `who`; None: nobody a copy can be sealed to.
pub(crate) fn seen_by(gs: &GuiState, plot: &str, who: HomeGuests, now_s: u64) -> Option<Seen> {
    if who == HomeGuests::Everybody {
        return Some(Seen::ByEverybody);
    }
    let store = gs.chat.dm_store.as_ref()?;
    // Whoever holds a permit first: when there are more people than one copy may be sealed to, the last are left out.
    let mut people: Vec<&String> = Vec::new();
    let holds = |g: &&GivenPermit| g.plot == plot && g.expiry > now_s && gs.homes.household.given_state(g).may_stand();
    let mut holders: Vec<&String> = store.permits_given().iter().filter(holds).map(|g| &g.to).collect();
    let mut friends: Vec<&String> = match who {
        HomeGuests::Friends => store.holders_of_my_passes().collect(),
        _ => Vec::new(),
    };
    holders.sort();
    friends.sort();
    for key in holders.into_iter().chain(friends) {
        if !people.contains(&key) && !crate::engine::block::is_blocked(gs, key) {
            people.push(key);
        }
    }
    let card = |key: &String| canonical_b64(gs.identity.peer_kyber_keys.get(key)?);
    let keys: Vec<Vec<u8>> = people.into_iter().filter_map(card).take(MOST_PEOPLE).collect();
    let me = gs.identity.identity_keys.clone().filter(|_| !keys.is_empty())?;
    Some(Seen::By { keys, me })
}

/// Once a frame, with the homes I may walk into (engine/shared_build.rs `tick`).
pub(crate) fn tick(state: &mut EngineState) {
    let stands = state.game_welcomed && state.world_loaded && !humanity_systems::persistence::live_save::restored_save_waiting();
    let Some((to, who)) = goes_to(&state.gui_state).filter(|_| stands) else { return state.gui_state.homes.open_rooms.shut() };
    state.gui_state.homes.open_rooms.opened(who == HomeGuests::Everybody);
    let now = Instant::now();
    let (due, went) = state.gui_state.homes.open_rooms.due(now);
    let rooms = &mut state.gui_state.homes.open_rooms;
    match went {
        Some(Went::TooLarge) if !std::mem::replace(&mut rooms.told_too_large, true) => {
            state.gui_state.shell.pending_notices.push(i18n::t("household.too_large_to_show").to_string());
        }
        Some(Went::Kept(_)) => rooms.told_too_large = false,
        _ => {}
    }
    if due {
        let Some(seen) = seen_by(&state.gui_state, &to.plot, who, crate::engine::household::now_s()) else {
            return state.gui_state.homes.open_rooms.nobody_yet(now);
        };
        match crate::engine::home_look::as_it_stands(state) {
            Ok(home) => state.gui_state.homes.open_rooms.look(to, seen, now, move || home.copy("").ok()),
            Err(why) => log::info!("Homes: no copy of my home for its visitors: {why}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::starts::{HeldHome, HomeAnswer};

    /// MY HOME LEAVES THIS COMPUTER ONLY WHILE SOMEBODY ELSE MAY COME IN, is the one standing here, and the app does not protect
    /// its person; looking round a copy of somebody's home, that is not sent as mine. (Whom it is sealed to:
    /// household_tests.rs `my_rooms_are_sealed_to_those_who_may_come_in`.)
    #[test]
    fn only_a_home_that_somebody_may_come_into_goes() {
        let mut gs = GuiState::default();
        gs.servers.server_url = "https://a.example/".into();
        gs.chat.upload_token = Some(("https://a.example".into(), "tok".into()));
        let plot = HeldHome { id: "r0-32-0".into(), kind: "homestead".into(), start: "homestead".into() };
        gs.homes.household.my_plot = Some("r0-32-0".into());
        for who in HomeGuests::ALL {
            gs.homes.home_answer = Some(HomeAnswer { plot: Some(plot.clone()), guests: Some(who), ..Default::default() });
            assert_eq!(goes_to(&gs).map(|(_, who)| who), Some(who).filter(|w| *w != HomeGuests::Nobody), "{who:?}");
        }
        let to = To { server: "https://a.example".into(), token: "tok".into(), plot: "r0-32-0".into() };
        assert_eq!(goes_to(&gs), Some((to, HomeGuests::Everybody)));

        gs.homes.household.my_plot = Some("r0-46-0".into());
        assert_eq!(goes_to(&gs), None, "another home stands here");
        gs.homes.household.my_plot = Some("r0-32-0".into());
        gs.chat.upload_token = None;
        assert_eq!(goes_to(&gs), None, "not signed in");
        gs.chat.upload_token = Some(("https://a.example".into(), "tok".into()));
        assert!(goes_to(&gs).is_some() && crate::engine::protected::ensure_preset(&mut gs));
        let pin = crate::net::protected::PinVerifier::with_salt("1234", &[3u8; 16], 1_000);
        gs.chat.protected.setup = crate::net::protected::ProtectedSetup::applied(gs.chat.protected.preset.as_ref().unwrap(), pin, "me", Vec::new());
        assert_eq!(goes_to(&gs), None, "set up to protect a person");
    }
}
