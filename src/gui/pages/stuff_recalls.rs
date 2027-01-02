//! Was one of your things recalled? (2027-01-01, rung 2 of docs/design/real-products.md.) The Stuff page looks up
//! the model number on each thing in the US agency's list of recalls.
//!
//! **Compared here, never asked.** The server hands everybody the same whole list (src/relay/recalls.rs), and it
//! is asked for once a thing has a number. So no server learns what anybody owns. It is kept for this run only.
//!
//! **A reason to compare, never a verdict.** A number can be another maker's too, so a match says that a recall
//! names it, in the agency's own title and with its page. Where none does, the day of the list stands there and
//! never the word "safe". The website's twin is web/shared/recalls.js with web/pages/stuff-app.js.

use std::time::Duration;

use egui::RichText;
use humanity_core::i18n::{t, tf, tn};
use humanity_protocol::recalls::{self, List, Recall};

use super::money::day_words;
use super::people::{self, Asked};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, AlertKind, Button};
use crate::gui::GuiState;

/// The first to ask a server that day waits until it has read the agency's 28 MB.
const WITHIN: Duration = Duration::from_secs(60);

/// The list of this run (`GuiState.tools.recalls`).
#[derive(Default)]
pub struct Recalls {
    pub list: Asked<List>,
    /// When the page was last drawn (egui seconds): a list that did not come is asked for again at the next visit.
    drawn_at: f64,
}

/// Where the server of `base` keeps the list.
pub(super) fn ask(base: &str) -> Asked<List> {
    people::ask_within(format!("{base}/api/recalls"), WITHIN)
}

/// Ask for the list once a thing has a number that can be compared. A test asks nobody but a stand-in on this computer.
pub fn look(ctx: &egui::Context, state: &mut GuiState) {
    let now = ctx.input(|i| i.time);
    let base = people::base(state);
    let wanted = state.tools.stuff.items.iter().any(|i| recalls::key(&i.model).is_some());
    let r = &mut state.tools.recalls;
    r.list.take_in(ctx);
    if super::devlog::new_visit(r.drawn_at, now) && matches!(r.list, Asked::Done(Err(_))) {
        r.list = Asked::Idle;
    }
    r.drawn_at = now;
    let may = !base.is_empty() && (!cfg!(test) || base.starts_with("http://127.0.0.1:"));
    if wanted && may && matches!(r.list, Asked::Idle) {
        r.list = ask(&base);
    }
}

impl Recalls {
    /// The recalls that name `model`, the newest first.
    pub fn naming(&self, model: &str) -> Vec<&Recall> {
        match &self.list {
            Asked::Done(Ok(list)) => list.naming(model),
            _ => Vec::new(),
        }
    }
}

/// Above the list: how many of your things a recall names.
pub fn notice(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let named = state.tools.stuff.items.iter().filter(|i| !state.tools.recalls.naming(&i.model).is_empty()).count();
    if named > 0 {
        widgets::alert(ui, theme, AlertKind::Warning, &tn("stuff.recall.notice", named as i64, &[]));
    }
}

/// On a thing's own line.
pub fn tag(ui: &mut egui::Ui, theme: &Theme, recalls: &Recalls, model: &str) {
    if !recalls.naming(model).is_empty() {
        ui.label(RichText::new(t("stuff.recall.tag")).size(theme.font_size_small).color(theme.warning()));
    }
}

/// Under the number of an open thing: what the list says of it.
pub fn draw(ui: &mut egui::Ui, theme: &Theme, recalls: &Recalls, model: &str) {
    let say = |ui: &mut egui::Ui, text: &str, color: egui::Color32| {
        ui.add(egui::Label::new(RichText::new(text).size(theme.font_size_small).color(color)).wrap());
    };
    if model.trim().is_empty() {
        return;
    }
    if recalls::key(model).is_none() {
        return say(ui, t("stuff.recall.short"), theme.text_muted());
    }
    let list = match &recalls.list {
        Asked::Asking(_) => return say(ui, t("stuff.recall.looking"), theme.text_muted()),
        Asked::Done(Ok(list)) => list,
        Asked::Idle | Asked::Done(Err(_)) => return say(ui, t("stuff.recall.unread"), theme.text_muted()),
    };
    let named = list.naming(model);
    if named.is_empty() {
        return say(ui, &tf("stuff.recall.none", &[("day", &day_words(&list.read))]), theme.text_muted());
    }
    say(ui, t("stuff.recall.compare"), theme.warning());
    for r in named {
        say(ui, &tf("stuff.recall.title", &[("day", &day_words(&r.day)), ("title", &r.title)]), theme.text_primary());
        if Button::secondary(t("stuff.recall.open")).hint("stuff.recall.open_hint").show(ui, theme) {
            ui.ctx().open_url(egui::OpenUrl::new_tab(&r.link));
        }
    }
    say(ui, t("stuff.recall.credit"), theme.text_muted());
}

#[cfg(test)]
#[path = "stuff_recalls_tests.rs"]
mod tests;
