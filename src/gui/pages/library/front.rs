//! The Library's front (2027-01-01, docs/design/page-walk-2027-01.md: "Four rows with twenty filters stand between a
//! newcomer and the first book"): the shelves as pictures, over the document the Library opens on, and the filters
//! behind one button. A shelf has a card when its category names a `picture` (data/library/catalog.json); the
//! Dictionary, Things and what there is to learn have theirs here. The website's twins: `frontHtml` and
//! `renderTagBar` in web/pages/library-app.js.

use egui::{RichText, Ui};

use super::{lib_state, tag_chip, Sel};
use crate::gui::areas::tools::ToolsArea;
use crate::gui::theme::Theme;
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::widgets::{lively, with_hint, Button};
use humanity_core::i18n::{t, tf};

/// The narrowest a card is, so a common laptop's reader has six beside each other (web: the same).
const CARD: f32 = 120.0;

/// What each card opens, its drawing and its name: the catalog's shelves in the catalog's order, each at its first
/// guide, then the three other faces.
pub(super) fn cards(tools: &ToolsArea) -> Vec<(Sel, String, String)> {
    let mut all: Vec<(Sel, String, String)> = Vec::new();
    for (si, section) in tools.library.iter().enumerate() {
        for (ci, shelf) in section.categories.iter().enumerate().filter(|(_, c)| !c.picture.is_empty() && !c.entries.is_empty()) {
            all.push((Sel::Doc(si, ci, 0), shelf.picture.clone(), shelf.name.clone()));
        }
    }
    all.push((Sel::Dictionary, "shelf_dictionary".into(), t("library.dictionary").into()));
    all.push((Sel::Things, "shelf_things".into(), t("library.things").into()));
    if !tools.curriculum.is_empty() {
        all.push((Sel::Curriculum, "shelf_what_there_is_to_learn".into(), t("library.curriculum").into()));
    }
    all
}

/// The shelves as pictures. The one pressed, if any.
pub(super) fn shelves(ui: &mut Ui, theme: &Theme, tools: &ToolsArea) -> Option<Sel> {
    ui.label(RichText::new(t("library.front")).size(theme.font_size_heading).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    let mut all = cards(tools);
    let drawn: Vec<Card> = all
        .iter()
        .map(|(_, picture, name)| Card { picture: lively::drawing(ui.ctx(), picture), name, note: "", tag: "", cost: "" })
        .collect();
    let pressed = with_hint(ui, "library.front_shelf_hint", |ui| picture_cards::press(ui, theme, "library_front", CARD, 200.0, &drawn));
    ui.add_space(theme.spacing_md);
    pressed.map(|at| all.swap_remove(at).0)
}

/// The page's title and, where there are `filters`, the button that opens them: it names the one that is on.
pub(super) fn title(ui: &mut Ui, theme: &Theme, tools: &ToolsArea, filters: bool) {
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = theme.spacing_md;
        ui.label(RichText::new(t("nav.library")).size(theme.font_size_title).color(theme.text_primary()));
        if !filters {
            return;
        }
        let on = lib_state(|s| s.tag_filter.clone());
        let words = on.as_ref().map_or_else(|| t("library.filter").to_string(), |id| tf("library.filter_on", &[("tag", &tag_label(tools, id))]));
        if Button::secondary(&words).hint("library.filter_hint").show(ui, theme) {
            lib_state(|s| s.filters_open = !s.filters_open);
        }
    });
}

/// The filters, once opened: a wrapping row of chips for each kind. Tags run across the shelves: a document stands on one
/// shelf and has as many tags as apply, so this is the only way to ask "show me everything safety-critical". Choosing
/// one closes them again; choosing the one that is on takes it off.
pub(super) fn filters(ui: &mut Ui, theme: &Theme, tools: &ToolsArea) {
    let (open, active) = lib_state(|s| (s.filters_open, s.tag_filter.clone()));
    if !open || tools.library_tags.is_empty() {
        return;
    }
    let mut picked = None;
    for group in tools.library_tags.iter() {
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(group.label.as_str()).size(theme.font_size_small).color(theme.text_muted()));
            for tag in group.tags.iter() {
                let on = active.as_deref() == Some(tag.id.as_str());
                if tag_chip(ui, theme, tag.label.as_str(), on) {
                    picked = Some((!on).then(|| tag.id.clone()));
                }
            }
        });
    }
    if let Some(next) = picked {
        lib_state(|s| (s.tag_filter, s.filters_open) = (next, false));
    }
    ui.add_space(theme.spacing_xs);
    ui.separator();
}

/// Over the list while a filter is on: which, and the way back to every document. A short list with no word of why
/// reads as documents that are missing.
pub(super) fn filter_note(ui: &mut Ui, theme: &Theme, tools: &ToolsArea) {
    let Some(id) = lib_state(|s| s.tag_filter.clone()) else { return };
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(tf("library.showing_only", &[("tag", &tag_label(tools, &id))])).size(theme.font_size_small).color(theme.text_secondary()));
        if Button::ghost(t("library.show_all")).hint("library.clear_filter_hint").show(ui, theme) {
            lib_state(|s| s.tag_filter = None);
        }
    });
    ui.add_space(theme.spacing_xs);
}

/// A tag's words, or its id where data/library/tags.json has none, so a tag nobody registered is seen and not dropped.
pub(super) fn tag_label(tools: &ToolsArea, id: &str) -> String {
    tools.library_tags.iter().flat_map(|g| g.tags.iter()).find(|x| x.id == id).map_or_else(|| id.to_string(), |x| x.label.clone())
}

#[cfg(test)]
#[path = "front_tests.rs"]
mod tests;
