//! Profile, your own page (`GuiPage::Profile`): your character / identity tab (page carve v0.358;
//! its label became Profile in v0.378, and on 2026-11-27 its variant, this file and its state field
//! followed, from `Real`, `real.rs` and `active_real_section`: CLAUDE.md 2026-10-19, internals take
//! the name people see).
//!
//! ONE page with a `section_nav` sidebar that folds in Profile's sections
//! (Body / Identity / Notes / Network / Interests / Social /
//! Streaming) PLUS Wallet, Market (its trades too, since 2026-11-27), Organisations — per the operator's call to
//! merge Profile's sidebar in rather than special-case it.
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
//!
//! The content area to the right delegates: Profile sections render Profile's
//! section content directly; the other sections delegate to the existing page's
//! `draw` (its CentralPanel renders beside this sidebar, so no page rewrite was
//! needed). It replaced six separate top-nav buttons with this one page:
//! the sidebar IS the operator's section_nav table-of-contents.

use egui::{Frame, RichText, ScrollArea, Stroke};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, SectionNavItem};
use super::profile;
use super::{wallet, market, orgs};
use humanity_core::i18n::t;

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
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
            let belongings = theme.warning(); // your stuff
            let life = theme.info(); // your activities
            // Privacy-tier dots from theme tokens (were profile.rs consts): private=red,
            // personal=accent orange, public=green.
            let private = theme.nav_legacy_red();
            let personal = theme.accent();
            let public = theme.success();
            let items = [
                // Profile sections (flattened in; the old standalone sidebar is gone).
                // PRIVATE: kept on this device, encrypted, never sent (gui/private_profile.rs).
                // Identity (your name and key, which everyone on a server you use sees) stood here
                // until 2026-11-28 (BUG-427); it is PERSONAL, like the Network Profile.
                SectionNavItem::new("body", t("profile.body_title"), private).group(t("profile.group_private")), // i18n-exempt: a section id, never shown
                SectionNavItem::new("notes", t("profile.notes_title"), private), // i18n-exempt: a section id, never shown
                SectionNavItem::new("identity", t("settings.account.identity"), personal).group(t("profile.nav_group_personal")), // i18n-exempt: a section id, never shown
                SectionNavItem::new("network", t("profile.network_title"), personal), // i18n-exempt: a section id, never shown
                SectionNavItem::new("interests", t("profile.interests_title"), personal), // i18n-exempt: a section id, never shown
                SectionNavItem::new("social", t("profile.social_title"), public).group(t("profile.group_public")), // i18n-exempt: a section id, never shown
                // Streaming is back in the nav (UI audit section 5): it is a PUBLIC
                // profile field pair, and while the standalone Profile page still
                // existed it was the only surface that showed it, which is exactly the
                // drift that made two editors a bug source. Studio's right panel edits
                // the SAME two GuiState fields as a broadcast-context shortcut, so the
                // two surfaces cannot disagree, they are one value.
                SectionNavItem::new("streaming", t("profile_links.streaming_title"), public), // i18n-exempt: a section id, never shown
                // Wallet + Market stay here; Possessions/Tasks/Map became their own
                // top-level tabs (operator 2026-06-07).
                SectionNavItem::new("wallet", t("nav.wallet"), belongings).group(t("profile.group_belongings")), // i18n-exempt: a section id, never shown
                SectionNavItem::new("market", t("nav.market"), life).group(t("profile.group_life")), // i18n-exempt: a section id, never shown
                // Trade + Guilds rejoined the nav here (v0.699): both are P2P
                // social/economy surfaces that fit alongside Market, and both
                // had been stranded (only reachable via the removed category
                // overview pages) since the v0.196 nav rewrite. Guilds retired into
                // Organisations on 2026-11-15 (docs/design/organisations.md, "Decided"),
                // so the place Guilds held leads to the Organisations page; Trade
                // joined the Market on 2026-11-27, so its trades are under Market.
                SectionNavItem::new("orgs", t("nav.orgs"), life), // i18n-exempt: a section id, never shown
            ];
            // Profile selector at the top (operator 2026-06-07: "add a profile
            // selector. I only want one profile"). One base character today; the
            // per-server augmented versions slot in here later (homes-as-profiles.md).
            draw_profile_selector(ui, theme);
            ui.add_space(theme.spacing_sm);

            if let Some(clicked) =
                widgets::section_nav(ui, theme, Some(t("nav.profile")), &items, &state.profile.active_profile_section)
            {
                state.profile.active_profile_section = clicked;
            }
        }));

    // ── Content: delegate to the selected section ──
    // Clone the id so the match doesn't hold a borrow of `state` while the
    // delegate mutates it.
    let section = state.profile.active_profile_section.clone();
    match section.as_str() {
        "wallet" => wallet::draw(ctx, theme, state),
        "market" => market::draw(ctx, theme, state),
        "orgs" => orgs::draw(ctx, theme, state),
        // Anything else is a Profile section — point Profile at it + render.
        other => {
            state.profile.profile_section = profile::section_from_id(other);
            ctx.root_ui(|root| egui::CentralPanel::default()
                .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
                .show(root, |ui| {
                    ScrollArea::vertical().show(ui, |ui| {
                        profile::draw_section_content(ui, theme, state);
                    });
                }));
        }
    }
}

/// The profile/character selector at the top of the Profile sidebar. One base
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
                    });
                *sel.borrow_mut() = idx;
            });
            ui.label(
                RichText::new(t("profile.base_character_note"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
        });
}
