//! My real rooms go to the server while others may come into my home there (docs/design/who-may-come-in.md, rung 3): which
//! home that is, who may see it and what stands in it, once a frame. When it is looked at and sent: net/open_rooms.rs.
//!
//! WHO MAY SEE IT (engine/household.rs `seen_by`): everybody, while it is open to everybody. Otherwise whoever holds a permit of mine for it, and while it is open to
//! friends whoever holds a friendship pass of mine, which is whom the gate lets in; nobody I blocked, and nobody whose key card this app
//! has not checked. Somebody I let in after a knock sees a plain home of its kind. Once nobody is left, the server is asked to let go of
//! the copy it has.
//!
//! THE SERVER'S WORD ALONE OPENS NOTHING: it says whom the home is open to, and that counts only as far as I chose it on this computer
//! (engine/household.rs `i_chose`).
//!
//! THE COPY IS THE ONE THE HOME SHOWCASE MAKES (engine/home_look.rs `as_it_stands`), but for its name, which a home on a
//! street has none of: no key, no name, nothing out of a cupboard, and nothing of a room its person keeps closed.

use std::time::Instant;

use humanity_core::build_permission::HomeGuests;
use humanity_core::i18n;
use humanity_systems::home_copy::HomeCopy;

use crate::engine::household::seen_by;
use crate::engine::state::EngineState;
use crate::gui::GuiState;
use crate::net::open_rooms::{Seen, To, Went, Whose};
use crate::relay::home_copies::{pack, unpack};

/// The copy a server keeps of the home `to.plot`, which is `whose`, as net/open_rooms.rs `fetch` brings it and read by the copy's own rules.
/// Err: why there is none to show, for the log.
pub(crate) fn rooms_of(to: &To, whose: &Whose) -> Result<HomeCopy, String> {
    unpack(&crate::net::open_rooms::fetch(to, whose)?).map_err(|why| format!("{why:?}"))
}

/// Where the copy of my home goes, and whom its door is open to; or None: my home here is not what stands in this world, or the server says
/// it is open to more people than I opened it to.
fn goes_to(gs: &GuiState) -> Option<(To, HomeGuests)> {
    let who = gs.homes.home_answer.as_ref()?.guests.filter(|who| crate::engine::household::i_chose(gs, *who))?;
    let plot = gs.homes.my_home_stands()?;
    let token = crate::gui::pages::chat::upload_token_here(gs)?;
    let to = To { server: crate::gui::pages::chat::norm_server_url(&gs.servers.server_url), token, plot: plot.to_string() };
    Some((to, who))
}

/// Once a frame, with the homes I may walk into (engine/shared_build.rs `tick`).
pub(crate) fn tick(state: &mut EngineState) {
    let stands = state.game_welcomed && state.world_loaded && !humanity_systems::persistence::live_save::restored_save_waiting();
    let Some((to, who)) = goes_to(&state.gui_state).filter(|_| stands) else { return state.gui_state.homes.open_rooms.shut() };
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
            return state.gui_state.homes.open_rooms.not_yet(now);
        };
        if seen == Seen::ByNobody {
            return state.gui_state.homes.open_rooms.look(to, seen, now, || None);
        }
        match crate::engine::home_look::as_it_stands(state) {
            Ok(home) => state.gui_state.homes.open_rooms.look(to, seen, now, move || home.copy("").ok().map(|copy| pack(&copy))),
            Err(why) => log::info!("Homes: no copy of my home for its visitors: {why}"),
        }
    }
}

#[cfg(test)]
#[path = "open_rooms_tests.rs"]
mod sent;

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::starts::{HeldHome, HomeAnswer};

    /// MY HOME LEAVES THIS COMPUTER ONLY AS FAR AS I OPENED IT HERE, whatever a server says, and only while it is the one standing here;
    /// looking round a copy of somebody's home, that is not sent as mine. (Whom it goes to: household_tests.rs
    /// `my_rooms_are_sealed_to_those_who_may_come_in`.)
    /// Seen red 2026-12-25 with the server's word taken for it: "I chose Nobody, the server says Friends".
    #[test]
    fn a_home_goes_only_as_far_as_i_opened_it() {
        crate::config::keep_saves_off_disk();
        let mut gs = GuiState::default();
        gs.servers.server_url = "https://a.example/".into();
        gs.chat.upload_token = Some(("https://a.example".into(), "tok".into()));
        let me = crate::net::keys::IdentityKeys::from_seed(&[241; 32]).expect("32 bytes");
        gs.chat.dm_store = Some(crate::net::dm_store::DmStore::load(&me, &me.public_key_hex(), &format!("https://open-rooms-{}.example", std::process::id())));
        let i_open_it = |gs: &mut GuiState, who| gs.chat.dm_store.as_mut().unwrap().open_home_to(who);
        let plot = HeldHome { id: "r0-32-0".into(), kind: "homestead".into(), start: "homestead".into(), number: None };
        gs.homes.household.my_plot = Some("r0-32-0".into());
        for mine in HomeGuests::ALL {
            i_open_it(&mut gs, mine);
            for who in HomeGuests::ALL {
                gs.homes.home_answer = Some(HomeAnswer { plot: Some(plot.clone()), guests: Some(who), ..Default::default() });
                assert_eq!(goes_to(&gs).map(|(_, who)| who), Some(who).filter(|who| *who <= mine), "I chose {mine:?}, the server says {who:?}");
            }
        }
        let to = To { server: "https://a.example".into(), token: "tok".into(), plot: "r0-32-0".into() };
        assert_eq!(goes_to(&gs), Some((to, HomeGuests::Everybody)));

        gs.homes.household.my_plot = Some("r0-46-0".into());
        assert_eq!(goes_to(&gs), None, "another home stands here");
        gs.homes.household.my_plot = Some("r0-32-0".into());
        gs.chat.upload_token = None;
        assert_eq!(goes_to(&gs), None, "not signed in");
        gs.chat.upload_token = Some(("https://a.example".into(), "tok".into()));
        assert!(goes_to(&gs).is_some());
        gs.chat.dm_store.take().unwrap().remove_file_for_test();
        assert_eq!(goes_to(&gs), None, "what I chose is not known");
    }
}
