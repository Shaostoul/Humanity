//! The longer texts the pages keep in memory, read again when the person chooses another language
//! (2026-12-21, docs/design/words-i18n.md section 10): the help topics, the Library's documents and
//! the catalogs the start reads once into the pages' state (engine/engine_boot.rs). The app's own words need nothing here
//! (`i18n::t` answers in the language in use), nor do the dictionary and the How-to page's words
//! (`data_words::PerLanguage`) or the how-tos (`pages/how_to.rs` reads them again by itself).
//!
//! Asked once a frame, where it is one comparison; the reading happens on the frame after a
//! language is chosen, a moment a person is waiting for anyway.

use super::GuiState;

/// Read them again if they were read in another language than the one in use now.
pub fn follow_language(state: &mut GuiState) {
    let language = humanity_core::i18n::language();
    if state.shell.texts_language == language {
        return;
    }
    state.shell.texts_language = language;
    let data_dir = humanity_core::storage::data_dir();
    state.shell.help_registry = super::widgets::help_modal::load_help_registry(&data_dir);
    let library = super::load_library(&data_dir);
    state.tools.library = library.sections;
    state.tools.library_tags = library.tag_groups;
    state.tools.library_default = library.default_doc;
    state.tools.plain_words = humanity_core::plain_words::PlainWords::load(&data_dir);
    follow_catalog_words(state, &data_dir);
    follow_safety_words(state, &data_dir);
}

/// The catalogs the start fills the pages with: only their words differ from one language to the
/// next, and no page changes them, so each is simply read again (2026-12-22).
fn follow_catalog_words(state: &mut GuiState, data_dir: &std::path::Path) {
    state.tools.external_catalog = super::load_external_catalog(data_dir);
    state.tools.apps.own_tools = super::pages::apps::own_tools::load(data_dir);
    state.tools.curriculum = super::load_curriculum(data_dir);
    state.tools.web_sites = super::load_web_sites(data_dir);
    state.prefs.keymaps = super::pages::keymap::load_keymaps(data_dir);
    state.prefs.equipment_slots = super::load_equipment_slots(data_dir);
    state.prefs.crafting_category_groups = super::load_crafting_category_groups(data_dir);
    state.prefs.market_categories = super::load_market_categories(data_dir);
    state.market.shelf = super::pages::real_products::load(data_dir);
    state.prefs.credits = humanity_core::credits::Credits::load(data_dir);
    state.homes.homestead_design = super::load_homestead_design(data_dir);
    state.homes.grow_media = humanity_systems::grow_machines::load_grow_media(data_dir);
    state.build.tower_configs = super::load_tower_configs(data_dir);
    state.world_dev.studio_source_presets = super::load_studio_sources(data_dir);
    state.governance.donate_faq = super::load_donate_faq(data_dir);
    state.governance.donate_methods = super::load_donate_methods(data_dir);
    state.governance.donate_giving = super::load_donate_giving(data_dir);
    state.governance.donate_charities = super::load_donate_charities(data_dir);
    if let Some(home) = &mut state.homes.home_machines {
        home.resolve_catalog(&humanity_ship::machines::catalog::MachineCatalog::load(Some(&data_dir.join("machines"))));
    }
}

/// The words of the Report dialog, the warnings under messages and the protected setup, where they
/// are loaded already (each loads on first use, in the language of that moment). Read again in
/// place, never dropped: a lock or a warning must not be missing for a frame. A file that cannot be
/// read now keeps the words it has.
fn follow_safety_words(state: &mut GuiState, data_dir: &std::path::Path) {
    use crate::net::{outside_help, protected, report, warnings};
    let chat = &mut state.chat;
    if !chat.reports.reasons.is_empty() {
        if let Ok(reasons) = report::load_reasons(data_dir) {
            chat.reports.reasons = reasons;
        }
    }
    if chat.reports.outside_help.is_some() {
        chat.reports.outside_help = outside_help::load(data_dir).ok().or(chat.reports.outside_help.take());
    }
    if chat.warnings.list.is_some() {
        chat.warnings.list = warnings::load_warnings(data_dir).ok().or(chat.warnings.list.take());
    }
    if chat.protected.preset.is_some() {
        chat.protected.preset = protected::load_preset(data_dir).ok().or(chat.protected.preset.take());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Choosing a language brings the help and the Library with it, and only then.
    #[test]
    fn the_help_follows_the_language() {
        let mut state = GuiState::default();
        assert!(state.shell.help_registry.is_empty(), "a new state has read nothing");
        humanity_core::i18n::set_language("en");
        follow_language(&mut state);
        assert!(state.shell.help_registry.is_empty(), "English is what the start reads: nothing to do");
        assert!(humanity_core::i18n::set_language("zh"));
        follow_language(&mut state);
        humanity_core::i18n::set_language("en");
        assert!(!state.shell.help_registry.is_empty() && !state.tools.library.is_empty(), "read again in the new language");
        let title = |s: &GuiState| s.shell.help_registry.get("identity").map(|t| t.title.clone()).unwrap_or_default();
        assert_ne!(title(&state), "Your identity", "and shown in it");
        assert!(state.chat.reports.reasons.is_empty(), "what was never loaded is not loaded by a language");
        follow_language(&mut state);
        assert_eq!(title(&state), "Your identity", "and back");
    }

    /// The words that keep a person safe follow the language too, with the same rules behind them.
    #[test]
    fn the_safety_words_follow_the_language() {
        let dir = humanity_core::storage::data_dir();
        let mut state = GuiState::default();
        humanity_core::i18n::set_language("en");
        follow_language(&mut state);
        state.chat.reports.reasons = crate::net::report::load_reasons(&dir).unwrap();
        state.chat.reports.outside_help = Some(crate::net::outside_help::load(&dir).unwrap());
        state.chat.warnings.list = Some(crate::net::warnings::load_warnings(&dir).unwrap());
        state.chat.protected.preset = Some(crate::net::protected::load_preset(&dir).unwrap());
        let said = |s: &GuiState| {
            let money = s.chat.warnings.list.as_ref().unwrap().matching("Send me money", crate::net::warnings::Sender::Stranger)[0].title.clone();
            let risk = crate::net::file_risk::file_type("a.exe", None).label;
            let help = s.chat.reports.outside_help.as_ref().unwrap().default.emergency_text.clone();
            [s.chat.reports.reasons[0].label.clone(), help, money, s.chat.protected.preset.as_ref().unwrap().status_line.clone(), risk]
        };
        let english = said(&state);
        assert!(humanity_core::i18n::set_language("zh"));
        follow_language(&mut state);
        let chinese = said(&state);
        humanity_core::i18n::set_language("en");
        for (en, zh) in english.iter().zip(&chinese) {
            assert_ne!(en, zh);
        }
        assert_eq!(state.chat.reports.reasons[0].id, "spam", "the ids the server checks stay");
        follow_language(&mut state);
        assert_eq!(said(&state), english, "and back");
    }
}
