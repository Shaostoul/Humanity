//! The chat page's Block buttons (step C of docs/design/blocking-and-safe-mode.md, section 10d,
//! 2026-10-09): in the DM conversation header, on a person's profile (the member list's menu
//! opens it), and the Block entry of a member row's right-click menu. The message menu's Block
//! sits beside Report in chat.rs, and a contact request's in pages/safety.rs. What Block and
//! Unblock do is src/engine/block.rs.
//!
//! Takes `use super::*` like the page's other children.

use super::*;
use humanity_core::i18n::t;

/// What a Block button says when hovered, by key (the report dialog's "Also block them" and
/// rows.rs's message menu read it too).
pub(crate) const BLOCK_HINT: &str = "chat.blocking.block_hint";

/// What an Unblock button says when hovered, by key.
pub(crate) const UNBLOCK_HINT: &str = "chat.blocking.unblock_hint";

/// The DM conversation header: Block, or (once blocked) a "Blocked" mark and Unblock.
pub(super) fn draw_dm_header_block(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, peer: &str) {
    if peer.is_empty() || peer == state.profile.profile_public_key {
        return;
    }
    if crate::engine::block::is_blocked(state, peer) {
        ui.label(RichText::new(t("chat.people.blocked")).size(theme.font_size_small).color(theme.warning()));
        if widgets::Button::ghost(t("chat.blocking.unblock")).hint(UNBLOCK_HINT).show(ui, theme) {
            crate::engine::block::unblock(state, peer);
        }
    } else if widgets::Button::ghost(t("chat.block")).hint(BLOCK_HINT).show(ui, theme) {
        crate::engine::block::block(state, peer);
    }
}

/// A person's profile (opened from the member list, a message or a mention): Block, or a line
/// saying they are blocked and Unblock.
pub(super) fn draw_profile_block(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, key: &str) {
    if key.is_empty() || key == state.profile.profile_public_key {
        return;
    }
    ui.add_space(theme.spacing_sm);
    if crate::engine::block::is_blocked(state, key) {
        ui.label(
            RichText::new(t("chat.blocking.you_blocked"))
                .size(theme.font_size_small)
                .color(theme.text_muted()),
        );
        if widgets::Button::secondary(t("chat.blocking.unblock")).full_width().hint(UNBLOCK_HINT).show(ui, theme) {
            crate::engine::block::unblock(state, key);
        }
    } else if widgets::Button::danger(t("chat.block")).full_width().hint(BLOCK_HINT).show(ui, theme) {
        crate::engine::block::block(state, key);
    }
    // Unfollow (above) and Block take back what THIS device gave; the account's other devices gave
    // passes of their own, which stay until the person does the same there (BUG-437).
    if let Some(words) = crate::gui::pages::own_profile::other_devices_words(state) {
        ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted())).hint("person.other_devices_hint");
    }
}

/// The Block (or Unblock) entry of a member row's right-click menu.
pub(super) fn member_menu(ui: &mut egui::Ui, state: &mut GuiState, key: &str) {
    if key.is_empty() || key == state.profile.profile_public_key {
        return;
    }
    if crate::engine::block::is_blocked(state, key) {
        if ui.button(t("chat.blocking.unblock")).hint(UNBLOCK_HINT).clicked() {
            crate::engine::block::unblock(state, key);
        }
    } else if ui.button(t("chat.block")).hint(BLOCK_HINT).clicked() {
        crate::engine::block::block(state, key);
    }
}
