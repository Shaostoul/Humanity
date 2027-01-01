//! Where the weight a recipe loses goes (data/recipe_mass_notes.ron, docs/design/ore-to-parts.md
//! section 8, 2026-12-22): steam, smoke, gas, peel, what runs off. A recipe's card shows the line.
//! `tests/recipe_mass_lint.rs` holds the file to the recipes.

use humanity_core::embedded_data::load_text_or_embedded;
use serde::Deserialize;

/// The file, in the data folder.
pub const FILE: &str = "recipe_mass_notes.ron";
/// Where the notes are in the data store.
pub const KEY: &str = "recipe_mass_notes";

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct Losses {
    pub lost: Vec<Loss>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Loss {
    /// The line's key in data/i18n/en.json.
    pub words: String,
    /// The recipes it is said for.
    pub recipes: Vec<String>,
}

impl Losses {
    /// The data folder's file, or the copy built into the exe; none said when neither reads.
    pub fn load(data_dir: &std::path::Path) -> Self {
        load_text_or_embedded(data_dir, FILE, |text| ron::from_str(text).map_err(|e| e.to_string())).unwrap_or_else(|e| {
            log::warn!("{e}; no recipe says where its weight went");
            Self::default()
        })
    }

    /// The keys of the lines a recipe's card shows, in the file's order.
    pub fn of(&self, recipe: &str) -> Vec<String> {
        self.lost.iter().filter(|l| l.recipes.iter().any(|r| r == recipe)).map(|l| l.words.clone()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The shipped file reads, every line it names is in the word file, and a recipe in two lists shows
    /// both.
    #[test]
    fn the_shipped_notes_read_and_their_words_are_written() {
        let notes = Losses::load(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        assert!(notes.lost.len() >= 5, "{notes:?}");
        for l in &notes.lost {
            assert_ne!(crate::words::t_dyn(&l.words), l.words, "words for {}", l.words);
            // A card may show two of them, so none may say that it is all of the rest (GitHub 117).
            assert!(!crate::words::t_dyn(&l.words).contains("The rest"), "{}", l.words);
        }
        assert_eq!(notes.of("fire_brick"), ["crafting.lost.steam", "crafting.lost.smoke"]);
        assert!(notes.of("craft_ring_gold").is_empty());
    }
}
