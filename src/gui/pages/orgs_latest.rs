//! Child of gui/pages/orgs.rs (#[path]): the Latest announcement card on an organisation's page
//! (organisations rung 3g, 2026-12-14, docs/design/organisations.md section 8c.1): the newest
//! announcement's first lines, who posted it and when, and "Open the chat", which opens the
//! organisation's conversation in the one Chat (the operator's rule: no chat page of its own). The
//! announcement comes from the fold (`OrgState.announcements`); the website's twin is
//! web/pages/orgs-app.js (`drawLatest`).

use egui::RichText;
use humanity_core::i18n::{t, tf};
use humanity_protocol::org::OrgState;

use crate::gui::pages::chat::org_chat;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};

/// The card, as `me` reads it. True when "Open the chat" was pressed.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, st: &OrgState, me: &[u8]) -> bool {
    let mut open = false;
    ui.add_space(theme.spacing_sm);
    widgets::card(ui, theme, |ui| {
        ui.set_width(ui.available_width());
        ui.label(RichText::new(t("orgs.latest")).size(theme.font_size_body).color(theme.text_primary()).strong());
        match org_chat::newest_announcement(st) {
            None => {
                ui.label(RichText::new(t("orgs.latest_none")).size(theme.font_size_small).color(theme.text_muted()));
            }
            Some(a) => {
                crate::gui::widgets::emoji::label(ui, RichText::new(org_chat::first_lines(&a.text)).color(theme.text_primary()));
                let by = org_chat::author_word(st, me, &a.by);
                ui.label(RichText::new(tf("orgs.latest_by", &[("name", &by), ("when", &super::when(a.first_at))])).size(theme.font_size_small).color(theme.text_muted()));
            }
        }
        if Button::secondary(t("orgs.open_chat")).hint("orgs.open_chat_hint").show(ui, theme) {
            open = true;
        }
    });
    open
}
