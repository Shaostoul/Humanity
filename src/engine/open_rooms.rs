//! My real rooms go to the server while my home there is open to everybody (docs/design/who-may-come-in.md, rung 3): which
//! home that is and what stands in it, once a frame. When it is looked at and sent: net/open_rooms.rs.
//!
//! THE COPY IS THE ONE THE HOME SHOWCASE MAKES (engine/home_look.rs `as_it_stands`), but for its name, which a home on a
//! street has none of: no key, no name, nothing out of a cupboard, and nothing of a room its person keeps closed.

use std::time::Instant;

use humanity_core::build_permission::HomeGuests;
use humanity_core::i18n;

use crate::engine::state::EngineState;
use crate::gui::GuiState;
use crate::net::open_rooms::{To, Went};

/// Where the copy of my home goes now, or None: my home here is not open to everybody, or is not what stands in this world.
/// On an app that is set up to protect a person none goes, whatever the server says of their door.
fn goes_to(gs: &GuiState) -> Option<To> {
    let answer = gs.homes.home_answer.as_ref().filter(|a| a.guests == Some(HomeGuests::Everybody))?;
    let plot = answer.plot.as_ref().map(|p| p.id.clone()).filter(|p| gs.homes.household.my_plot.as_ref() == Some(p))?;
    if !gs.chat.protected.setup.home_copy_allowed() || gs.homes.look.now.is_some() {
        return None;
    }
    let token = crate::gui::pages::chat::upload_token_here(gs)?;
    Some(To { server: crate::gui::pages::chat::norm_server_url(&gs.servers.server_url), token, plot })
}

/// Once a frame, with the homes I may walk into (engine/shared_build.rs `tick`).
pub(crate) fn tick(state: &mut EngineState) {
    let stands = state.game_welcomed && state.world_loaded && !humanity_systems::persistence::live_save::restored_save_waiting();
    let Some(to) = goes_to(&state.gui_state).filter(|_| stands) else { return state.gui_state.homes.open_rooms.shut() };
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
        match crate::engine::home_look::as_it_stands(state) {
            Ok(home) => state.gui_state.homes.open_rooms.look(to, now, move || home.copy("").ok()),
            Err(why) => log::info!("Homes: no copy of my open home: {why}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::starts::{HeldHome, HomeAnswer};

    /// MY HOME LEAVES THIS COMPUTER ONLY WHILE IT IS OPEN TO EVERYBODY, is the one standing here, and the app does not protect
    /// its person; looking round a copy of somebody's home, that is not sent as mine.
    #[test]
    fn only_a_home_open_to_everybody_goes() {
        let mut gs = GuiState::default();
        gs.servers.server_url = "https://a.example/".into();
        gs.chat.upload_token = Some(("https://a.example".into(), "tok".into()));
        let plot = HeldHome { id: "r0-32-0".into(), kind: "homestead".into(), start: "homestead".into() };
        gs.homes.household.my_plot = Some("r0-32-0".into());
        for who in HomeGuests::ALL {
            gs.homes.home_answer = Some(HomeAnswer { plot: Some(plot.clone()), guests: Some(who), ..Default::default() });
            assert_eq!(goes_to(&gs).is_some(), who == HomeGuests::Everybody, "{who:?}");
        }
        let to = To { server: "https://a.example".into(), token: "tok".into(), plot: "r0-32-0".into() };
        assert_eq!(goes_to(&gs), Some(to.clone()));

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
