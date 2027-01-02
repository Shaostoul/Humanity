//! Profile, your own page (`GuiPage::Profile`): your character / identity tab (page carve v0.358;
//! its label became Profile in v0.378, and on 2026-11-27 its variant, this file and its state field
//! followed, from `Real`, `real.rs` and `active_real_section`: CLAUDE.md 2026-10-19, internals take
//! the name people see).
//!
//! What others see comes first (2027-01-01, docs/design/page-walk-2027-01.md): You, Social links and Streaming, then
//! what only you see, measurements last. Market and Organisations stood in this list too until then; each is a page with
//! a button of its own in the rails, and the website's Profile never had them.
//!
//! This IS the profile editor, the only one. A second page-level editor over the same GuiState
//! fields (the old `GuiPage::Profile`, an alias by then) was deleted on 2026-11-27 (page audit
//! 2026-11-24, section 4); the sections it drew live in `pages::profile`.
//!
//! **A page draw does not navigate.** The bedroom's standing mirror (`screen_source: "profile"`,
//! data/machines/home.ron) draws this page on a wall screen through the same dispatch against the
//! same `GuiState`; when the old alias set `active_page` from inside its draw, entering the world
//! drew the mirror and threw the player straight back onto this page (v0.1322.1). Nothing here
//! touches `active_page`.

use egui::{Frame, RichText, ScrollArea, Stroke};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint, SectionNavItem};
use super::profile;
use humanity_core::i18n::t;

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    super::profile_picture::step(ctx, theme, state); // the picture being chosen, or on its way

    // ── Unified left section-nav sidebar (the TOC) ──
    ctx.root_ui(|root| egui::Panel::left("profile_section_nav")
        .default_size(210.0)
        .min_size(170.0)
        .max_size(280.0)
        .frame(
            Frame::NONE
                .fill(theme.bg_sidebar())
                .inner_margin(egui::Margin::symmetric(8, 12))
                .stroke(Stroke::new(1.0_f32, theme.border())),
        )
        .show(root, |ui| {
            // Green: what others see. Red: kept on this device, encrypted, never sent (gui/private_profile.rs).
            let (public, private) = (theme.success(), theme.nav_legacy_red());
            let items = [
                SectionNavItem::new("you", t("profile.you_title"), public).group(t("profile.group_public")), // i18n-exempt: a section id, never shown
                SectionNavItem::new("social", t("profile.social_title"), public), // i18n-exempt: a section id, never shown
                // Streaming is back in the nav (UI audit section 5): Studio's right panel edits the SAME two GuiState
                // fields as a broadcast-context shortcut, so the two surfaces cannot disagree, they are one value.
                SectionNavItem::new("streaming", t("profile_links.streaming_title"), public), // i18n-exempt: a section id, never shown
                SectionNavItem::new("interests", t("profile.interests_title"), private).group(t("profile.group_private")), // i18n-exempt: a section id, never shown
                SectionNavItem::new("notes", t("profile.notes_title"), private), // i18n-exempt: a section id, never shown
                SectionNavItem::new("body", t("profile.body_title"), private), // i18n-exempt: a section id, never shown
            ];
            if let Some(clicked) =
                widgets::section_nav(ui, theme, Some(t("nav.profile")), &items, &state.profile.active_profile_section)
            {
                state.profile.active_profile_section = clicked;
            }
            ui.add_space(theme.spacing_md);
            draw_profile_selector(ui, theme);
        }));

    // ── Content: the chosen section ──
    state.profile.profile_section = profile::section_from_id(&state.profile.active_profile_section);
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            ScrollArea::vertical().show(ui, |ui| {
                profile::draw_section_content(ui, theme, state);
            });
        }));
}

/// The profile/character selector under the page's sections (at their top until 2027-01-01: with one to choose it is not
/// what anybody came for). One base
/// character today (the operator wants exactly one identity, typed once); when the
/// home/character model lands, per-server AUGMENTED versions appear here as extra
/// options while the base stays shared, so your look/biography carry across
/// servers. See docs/design/homes-as-profiles.md (Characters section).
fn draw_profile_selector(ui: &mut egui::Ui, theme: &Theme) {
    use std::cell::RefCell;
    thread_local! {
        static SELECTED: RefCell<usize> = RefCell::new(0);
    }
    // One option for now; this slice is the seam the per-server versions slot into.
    let options = [t("profile.base_character")];
    Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(RichText::new(t("profile.character_heading")).size(theme.font_size_small).color(theme.text_muted()));
            SELECTED.with(|sel| {
                let mut idx = *sel.borrow();
                egui::ComboBox::from_id_salt("profile_character_selector")
                    .selected_text(options[idx])
                    .width(ui.available_width())
                    .show_ui(ui, |ui| {
                        for (i, opt) in options.iter().enumerate() {
                            ui.selectable_value(&mut idx, i, *opt);
                        }
                    })
                    .response
                    .hint("profile.base_character_hint");
                *sel.borrow_mut() = idx;
            });
        });
}
