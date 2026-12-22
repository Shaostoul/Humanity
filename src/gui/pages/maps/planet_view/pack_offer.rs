//! The Planet view's offer of the map packs this device lacks (2026-12-09, docs/design/platforms.md S8):
//! the phone app comes without them, so the view says in plain words what it needs and how big it is,
//! whether this connection is mobile data, and downloads only when the person taps Download (or, with
//! Settings > Data's "Download them by themselves on Wi-Fi", by itself on Wi-Fi). Progress, Stop, the
//! failure line and Try again are Settings > Data's own ([`controls`]), and the other views of the page
//! work without the packs, which the card says.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use crate::gui::pages::settings::map_packs::{controls, size};
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::map_packs::ui::MapPacksUi;

/// Does the view offer the packs? The catalog lists packs and this device lacks one of them (not held
/// whole, or held and refused when the view read it).
pub(super) fn wanted(packs: &MapPacksUi) -> bool {
    packs.catalog.as_ref().is_some_and(|c| !c.packs.is_empty()) && !packs.needed().is_empty()
}

/// The card, above the map (or in its place while no pack is held).
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, packs: &mut MapPacksUi, phone: bool) {
    packs.shown = true;
    packs.wanted_by_maps = true;
    ui.add_space(theme.spacing_sm);
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("map_packs.offer_title")).size(theme.font_size_heading).color(theme.text_primary()));
        ui.add_space(theme.spacing_xs);
        let words = tf("map_packs.offer_body", &[("size", &size(packs.needed_bytes()))]);
        ui.add(egui::Label::new(RichText::new(words).color(theme.text_secondary())).wrap());
        if !packs.refused.is_empty() {
            let list = packs.refused.iter().cloned().collect::<Vec<_>>().join(t("common.list_separator"));
            ui.add(egui::Label::new(RichText::new(tf("map_packs.refused", &[("list", &list)])).color(theme.warning()).size(theme.font_size_small)).wrap());
        }
        ui.add_space(theme.spacing_xs);
        controls(ui, theme, packs, phone);
        ui.add_space(theme.spacing_xs);
        let note = |ui: &mut egui::Ui, words: &str| {
            ui.add(egui::Label::new(RichText::new(words).color(theme.text_muted()).size(theme.font_size_small)).wrap());
        };
        note(ui, t("map_packs.others_work"));
        note(ui, t("map_packs.settings_pointer"));
    });
}
