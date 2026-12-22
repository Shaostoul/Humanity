//! The longer texts the pages keep in memory, read again when the person chooses another language
//! (2026-12-21, docs/design/words-i18n.md section 10): the help topics and the Library's documents,
//! which the start reads once into the pages' state. The app's own words need nothing here
//! (`i18n::t` answers in the language in use), nor do the dictionary and the How-to page's words
//! (`i18n_texts::PerLanguage`) or the how-tos (`pages/how_to.rs` reads them again by itself).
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
        follow_language(&mut state);
        assert_eq!(title(&state), "Your identity", "and back");
    }
}
