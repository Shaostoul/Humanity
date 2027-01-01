//! WHERE YOU LIVE ON THE SERVER YOU ARE ON (ship homes increment 6, docs/design/ship-homes-increment-6-plan.md 3.9), among what
//! the gear on its card opens: the server is asked once each time the page opens (`where_you_live::ask_where_you_live`), and its
//! `game_home` answer (`GuiState.homes.home_answer`) is shown by `where_you_live::draw_server`: "Where you live here: a Cabin,
//! c2.", or "You have no home on this server yet." with the choice, each kind's free count and a Choose button. Choose asks the
//! server for that home (`where_you_live::choose_on_server`, with the household picked on the card); its answer goes into that
//! server's save (engine/save_slot.rs `on_game_message`). The server's owner has their own home from here too
//! (`where_you_live::ask_own_home`).

use std::cell::RefCell;
use std::time::Instant;

use egui::RichText;
use humanity_core::i18n::t;
use humanity_ship::starts::HomeAnswer;

use super::small;
use crate::gui::pages::where_you_live as wyl;
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// How long an answer is waited for before the card stops saying that it is asking, seconds.
const ANSWER_WAIT_S: f32 = 10.0;

/// What was asked, and what is on its way.
#[derive(Default)]
struct Asked {
    /// The server that was asked where you live (its normalized address) since the page opened.
    server: Option<String>,
    /// When a request or a Choose went out, until its answer comes (or [`ANSWER_WAIT_S`] pass).
    since: Option<Instant>,
    /// The answer as it stood when the request or the Choose went out: one that differs is its reply.
    before: Option<HomeAnswer>,
    /// A Choose that could not be sent, in the sentence that says why.
    note: Option<String>,
}

thread_local! {
    static ASKED: RefCell<Asked> = RefCell::new(Asked::default());
}

/// Ask afresh the next time it is drawn: the page opened.
pub(super) fn forget() {
    ASKED.with(|a| *a.borrow_mut() = Asked::default());
}

/// Ask the server, once for each opening of the page. Whether an answer is still on its way.
///
/// An answer kept from before (another server's, or an old one) is not shown: it is dropped as the request goes out. While a Choose
/// waits, the old result is cleared from the answer shown, so any reply differs from it.
pub(super) fn ask(state: &mut GuiState) -> bool {
    if wyl::server_slot(state).is_none() {
        return false;
    }
    let server = state.active_server_key();
    let now = Instant::now();
    ASKED.with(|a| {
        let mut a = a.borrow_mut();
        if a.server.as_deref() != Some(server.as_str()) && wyl::ask_where_you_live(state) {
            log::info!("The Game page asked this server where you live on it");
            state.homes.home_answer = None;
            *a = Asked { server: Some(server.clone()), since: Some(now), before: None, note: None };
        }
        if let Some(since) = a.since {
            if state.homes.home_answer != a.before || now.duration_since(since).as_secs_f32() > ANSWER_WAIT_S {
                (a.since, a.before) = (None, None);
            }
        }
        // Not signed in to it yet: the request goes out once it is.
        a.since.is_some() || a.server.as_deref() != Some(server.as_str())
    })
}

/// The server's answer, and what it offers.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if wyl::server_slot(state).is_none() {
        ui.label(RichText::new(t("where_you_live.needs_identity")).size(theme.font_size_small).color(theme.warning()));
        small(ui, theme, t("where_you_live.server_note"));
        return;
    }
    let asking = ask(state);
    if let Some(pick) = wyl::draw_server(ui, theme, wyl::starts(), state.homes.home_answer.as_ref(), asking) {
        let sent = match &pick {
            wyl::Pick::Home(choice) => wyl::choose_on_server(state, &choice.start),
            wyl::Pick::Own | wyl::Pick::GiveBack => wyl::ask_own_home(state, pick == wyl::Pick::Own),
        };
        if sent.is_ok() {
            if let Some(a) = state.homes.home_answer.as_mut() {
                (a.chose, a.gave_back) = (false, false);
                a.refused = None;
                a.message.clear();
            }
        }
        let before = state.homes.home_answer.clone();
        ASKED.with(|a| {
            let mut a = a.borrow_mut();
            match sent {
                Ok(()) => (a.since, a.before, a.note) = (Some(Instant::now()), before, None),
                Err(why) => a.note = Some(why),
            }
        });
    }
    if let Some(note) = ASKED.with(|a| a.borrow().note.clone()) {
        ui.label(RichText::new(note).size(theme.font_size_small).color(theme.warning()));
    }
}
