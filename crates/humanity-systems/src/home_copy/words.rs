//! THE GAME'S OWN WORDS, for a copy of a home (home_copy.rs): every name a home's data may hold, read from the files the
//! app is built with. What is not among them was typed by a person or came with a mod, and stays out of a copy.
//!
//! The files built into the app, never the ones in the data folder: a data folder is a person's own to change, and a word
//! they wrote there is theirs.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use humanity_core::embedded_data::{get_embedded, SHIPPED_HOMES};

use crate::farming::PlantRegistry;

/// The files a home's words come from, of those `get_embedded` answers for.
const EMBEDDED: [&str; 10] = [
    "machines/catalog.ron",
    "machines/home_cell.ron",
    "machines/ship.ron",
    "homes/finishes.ron",
    "homes/greenhouses.ron",
    "homes/starts.ron",
    "homes/variety/homestead.ron",
    "blueprints/trim_profiles.ron",
    "gui/navigation.json",
    "rooms.ron",
];

/// Words a home's data holds that no file spells out: its two zones, and a meeting point of cables.
const IN_CODE: [&str; 3] = ["home", "home-pod", super::NODE];

/// The most digits a numbered name ends in ("ntower_3"): more than the largest copy has things.
const MOST_DIGITS: usize = 6;

/// The quoted words of a RON or JSON text, its comments left out.
fn quoted(text: &str, into: &mut BTreeSet<String>) {
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        match c {
            '/' if rest.peek() == Some(&'/') => while rest.next().is_some_and(|c| c != '\n') {},
            '"' => {
                let mut word = String::new();
                while let Some(c) = rest.next() {
                    match c {
                        '"' => break,
                        '\\' => word.extend(rest.next()),
                        c => word.push(c),
                    }
                }
                into.insert(word);
            }
            _ => {}
        }
    }
}

/// Every word of the game's own that a home may hold.
fn words() -> &'static BTreeSet<String> {
    // And the files read where they are used.
    const BESIDE: [&str; 7] = [
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/opening_styles.ron")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/room_finishes.ron")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/structure_types.ron")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/zone_types.ron")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/blueprints/road_types.ron")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/lighting/light_types.ron")),
        include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/piping/pipe_materials.ron")),
    ];
    static WORDS: OnceLock<BTreeSet<String>> = OnceLock::new();
    WORDS.get_or_init(|| {
        let mut all = BTreeSet::new();
        for text in EMBEDDED.iter().filter_map(|f| get_embedded(f)).chain(BESIDE).chain(SHIPPED_HOMES.iter().map(|(_, text)| *text)) {
            quoted(text, &mut all);
        }
        // What grows, and the names of its stages.
        for plant in PlantRegistry::from_csv(get_embedded("plants.csv").unwrap_or_default().as_bytes()).unwrap_or_default().plants.into_values() {
            all.insert(plant.id);
            all.extend(plant.growth_stages);
        }
        all.extend(humanity_core::ecs::components::DEFAULT_GROWTH_STAGES.iter().chain(&IN_CODE).map(|s| s.to_string()));
        all
    })
}

/// Whether `word` is one of the game's own.
pub(super) fn known(word: &str) -> bool {
    word.is_empty() || words().contains(word)
}

/// Whether `id` is a name the game gives: a word of its own, or one with a number after it ("ntower_3").
pub(super) fn names(id: &str) -> bool {
    known(id)
        || id.rsplit_once('_').is_some_and(|(stem, n)| !stem.is_empty() && known(stem) && (1..=MOST_DIGITS).contains(&n.len()) && n.bytes().all(|b| b.is_ascii_digit()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_games_words_are_read_from_its_files_without_their_comments() {
        let mut all = BTreeSet::new();
        quoted("// \"typed in a comment\"\n(id: \"sink\", at: \"a \\\"b\\\"\", web: \"https://x\") // \"no\"", &mut all);
        assert_eq!(all.into_iter().collect::<Vec<_>>(), ["a \"b\"", "https://x", "sink"]);
        for w in EMBEDDED {
            assert!(get_embedded(w).is_some(), "{w} is not built in");
        }
        for w in ["homestead", "power", "water", "tomato", "seed", "tuber_fill"] {
            assert!(known(w), "{w} is a word of the game");
        }
        assert!(names("tomato_12") && !names("tomato_1234567") && !names("tomato_1a") && !names("Ada's room") && !names("_3"));
    }
}
