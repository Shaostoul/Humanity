//! The chat page's half of "Who can reach me" (step B of docs/design/blocking-and-safe-mode.md,
//! section 10c, 2026-10-09): the notice shown where a message was refused, and the Requests
//! section of the left rail. The list itself is drawn by `pages::safety::draw_requests_list`,
//! which Settings > Safety shows too.
//!
//! The notice has no button since 2026-12-20 (10c, "Changed 2026-12-20"): the contact request goes
//! by itself when the person's own Follow or message is refused (engine/reach.rs `ask_by_itself`),
//! so the notice only says what happened, and what becomes of what they write.
//!
//! Takes `use super::*` like the page's other children.

use super::*;

/// The words of the notice about `peer` (`name`, as the member list knows them), or None when
/// nothing of ours to them was refused: what was refused, whether a contact request went, and what
/// becomes of their messages. A refused message is kept only on this device, marked Not sent
/// (chat/outbox.rs), so the words say to send it again once they accept.
pub(super) fn refusal_words(state: &GuiState, peer: &str, name: &str) -> Option<String> {
    use crate::net::reach::Refusal;
    let named = [("name", &name as &dyn std::fmt::Display)];
    Some(match state.chat.reach.refused.get(peer)? {
        Refusal::NotTakingRequests => crate::net::reach::not_taking_requests(name),
        // Their voice-message setting said no (2026-12-08): nothing to send them instead of it but
        // typed words, which their message setting decides on its own.
        Refusal::VoiceRefused => humanity_core::i18n::t("voice_note.refused").to_string(),
        Refusal::RequestSent => humanity_core::i18n::tf("chat.reach.request_sent", &named),
        Refusal::Refused => humanity_core::i18n::tf("chat.reach.refused", &named),
    })
}

/// When `peer`'s gate refused something from us (`reach_refused`): the notice's words, and under
/// them why a contact request could not go, when one could not. Drawn at the top of the
/// conversation with them and on their profile card; nothing when nothing was refused.
pub(super) fn draw_refusal_notice(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, peer: &str) {
    let name = crate::engine::dm::dm_display_name(state, peer);
    let Some(words) = refusal_words(state, peer, &name) else { return };
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(Stroke::new(1.0_f32, theme.warning()))
        .inner_margin(egui::Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_body).color(theme.text_primary())).wrap());
            if !state.chat.reach.status.is_empty() {
                ui.label(RichText::new(&state.chat.reach.status).size(theme.font_size_small).color(theme.warning()));
            }
        });
}

/// The left rail's Requests section, under DMs: only when someone has asked, so it stays quiet
/// otherwise (10a: "a quiet Requests list").
pub(super) fn draw_requests_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let count = state.chat.dm_store.as_ref().map_or(0, |s| s.requests().len());
    if count == 0 {
        return;
    }
    Frame::NONE
        .fill(theme.dm_bg())
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_min_width(ui.available_width());
            ui.label(
                RichText::new(humanity_core::i18n::tf("chat.reach.requests_section", &[("count", &count)]))
                    .size(theme.font_size_body)
                    .color(theme.text_primary())
                    .strong(),
            );
            ui.label(
                RichText::new(humanity_core::i18n::t("chat.reach.requests_body"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.add_space(theme.spacing_xs);
            crate::gui::pages::safety::draw_requests_list(ui, theme, state);
        });
}

#[cfg(test)]
#[path = "reach_tests.rs"]
mod tests;
