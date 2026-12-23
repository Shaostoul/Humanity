// Child of search.rs (#[path]): the Library's search over the shipped documents (2026-12-22).

use super::*;

#[derive(serde::Deserialize)]
struct Cases {
    library: Vec<Case>,
}

/// One line of tests/fixtures/plain-search-cases.json, which the website's searches are held to too.
#[derive(serde::Deserialize)]
struct Case {
    q: String,
    finds: Vec<String>,
    first: Option<String>,
}

fn shipped() -> (Vec<LibrarySection>, PlainWords) {
    let data = humanity_core::storage::data_dir();
    (crate::gui::load_library(&data).sections, PlainWords::load(&data))
}

fn slug<'a>(library: &'a [LibrarySection], hit: &Hit) -> &'a str {
    &library[hit.at.0].categories[hit.at.1].entries[hit.at.2].slug
}

/// WHAT PEOPLE TYPE FINDS THE GUIDE FOR IT: a visitor's basil was dying (2026-12-22), and the search
/// looked for "basil dying" standing in a document in just those words. Seen red on that matching:
/// "my basil is dying: found [], wants ["watering-and-irrigation", "pests-and-disease"]".
#[test]
fn a_sick_plant_in_the_words_people_use_finds_its_guides() {
    let (library, words) = shipped();
    let cases: Cases = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/tests/fixtures/plain-search-cases.json"))).unwrap();
    let mut missed = Vec::new();
    for c in &cases.library {
        let found = find(&library, &words, &c.q);
        let got: Vec<&str> = found.shown.iter().take(5).map(|h| slug(&library, h)).collect();
        if c.finds.iter().any(|want| !got.contains(&want.as_str())) || c.first.as_ref().is_some_and(|want| got.first() != Some(&want.as_str())) {
            missed.push(format!("{}: found {got:?}, wants {:?}, first {:?}", c.q, c.finds, c.first));
        }
    }
    assert!(missed.is_empty(), "{}", missed.join("\n"));
}

/// A RESULT OPENS WHERE THE MOST OF THE WORDS ARE, not at the first place that has one of them.
#[test]
fn a_result_opens_at_the_passage_that_answers_the_most() {
    let body = "# Pots\n\n## About water\nWater is wet.\n\n## Wilting\nToo much water makes a pot plant wilt.\n\n## Sources\nWater.";
    let groups = PlainWords::default().groups("water wilt");
    assert_eq!(heading_for(body, &groups).map(|h| h.text).as_deref(), Some("Wilting"));
    assert!(heading_for(body, &PlainWords::default().groups("basil")).is_none(), "nothing of it in the text: the top");
}
