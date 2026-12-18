// Child of pages/rules.rs (#[path]): the Rules page read from the shipped data/rules/page.json,
// drawn and clicked headlessly. No network: no server is connected, so nothing is asked and the
// legal-notices line says the owner has not said.

use super::*;
use crate::gui::pages::test_clicks::Kit;

/// Every key the page names, in order, and every link's target.
fn walk(list: &[Block], keys: &mut Vec<String>, links: &mut Vec<String>) {
    let part = |p: &Part, keys: &mut Vec<String>, links: &mut Vec<String>| match p {
        Part::Words(k) | Part::Bold { b: k } => keys.push(k.clone()),
        Part::Link { link, to, hint } => {
            keys.push(link.clone());
            keys.push(hint.clone());
            links.push(to.clone());
        }
    };
    for b in list {
        match b {
            Block::H1 { h1: k } | Block::H2 { h2: k } | Block::H3 { h3: k } => keys.push(k.clone()),
            Block::Para { p: ps } | Block::Note { note: ps } => ps.iter().for_each(|p| part(p, keys, links)),
            Block::Rule { rule: (a, b) } => keys.extend([a.clone(), b.clone()]),
            Block::List { list } => list.iter().flatten().for_each(|p| part(p, keys, links)),
            Block::Callout { blocks, .. } => walk(blocks, keys, links),
            Block::Powers { powers } => powers.iter().for_each(|p| keys.extend([p.action.clone(), p.who.clone(), p.does.clone(), p.undo.clone()])),
            Block::TakedownLog { .. } | Block::Notices { .. } => {}
        }
    }
}

/// The shipped page reads; every word it names is a key of en.json; every link goes somewhere real
/// (a Library page that ships, a page of the app, an https address); rule 7 is the hosting paragraph
/// both apps show beside Add to Files, word for word.
///
/// Seen red 2026-12-17 with a note's key misspelt in data/rules/page.json: "rules.publishedx is not
/// a key of data/i18n/en.json".
#[test]
fn the_shipped_page_reads_and_every_word_and_link_is_real() {
    let page = page().expect("data/rules/page.json reads");
    let (mut keys, mut links) = (Vec::new(), Vec::new());
    walk(&page.blocks, &mut keys, &mut links);
    assert!(keys.len() > 80 && links.len() >= 6, "the page is nearly empty: {} keys, {} links", keys.len(), links.len());
    for k in &keys {
        assert_ne!(t_dyn(k), k.as_str(), "{k} is not a key of data/i18n/en.json");
    }
    let library = crate::gui::load_library(std::path::Path::new("data")).sections;
    for to in &links {
        match target_of(to) {
            Some(Target::Library(slug)) => assert!(
                library.iter().flat_map(|s| s.categories.iter()).flat_map(|c| c.entries.iter()).any(|e| e.slug == slug),
                "{to}: the Library ships no such page"
            ),
            Some(_) => {}
            None => panic!("{to} goes nowhere"),
        }
    }
    let licences: serde_json::Value = serde_json::from_str(&std::fs::read_to_string("data/files/licences.json").expect("licences.json")).expect("JSON");
    let hosting = &licences["hosting"];
    assert_eq!(t("rules.rule_7"), hosting["text"].as_str().expect("hosting.text"), "rule 7 is the hosting paragraph");
    assert_eq!(t("rules.rule_7_title"), format!("7. {}", hosting["heading"].as_str().expect("hosting.heading")), "and its heading");
}

/// Seen red 2026-12-17 with `target_of` taking any address that starts "http": "only https leaves
/// the app", left: Some(Web("http://example.org/")).
#[test]
fn a_link_goes_only_where_it_says() {
    assert_eq!(target_of("library:content-policy"), Some(Target::Library("content-policy".into())));
    assert_eq!(target_of("page:files"), Some(Target::Page(GuiPage::Files)));
    assert_eq!(target_of("page:no-such-page"), None);
    assert_eq!(target_of("https://example.org/x"), Some(Target::Web("https://example.org/x".into())));
    assert_eq!(target_of("http://example.org/"), None, "only https leaves the app");
    assert_eq!(target_of("javascript:alert(1)"), None);
}

/// Seen red 2026-12-17 with a failed question showing its error to the person: left: "down".
#[test]
fn the_notices_line_says_who_or_that_nobody_said() {
    let mut said = Served::default();
    said.operator.responsible = "River Co-op".into();
    said.operator.contact = "notices@example.org".into();
    assert_eq!(notices_words(&None, true), t("rules.notices_loading"));
    assert_eq!(notices_words(&Some(Ok(said)), false), tf("server_operator.notices_to", &[("responsible", &"River Co-op"), ("contact", &"notices@example.org")]));
    assert_eq!(notices_words(&Some(Ok(Served::default())), false), t("server_operator.not_said"));
    assert_eq!(notices_words(&Some(Err("down".into())), false), t("server_operator.not_said"));
}

/// The page shows its rules, its table and the notices line; each link and button does what it
/// says: a Library link opens that Library page, a page link opens that page, a web link opens the
/// browser, the takedown log and the copyright form open on the Files page.
///
/// Seen red 2026-12-17 twice: with the log button only changing page, "the takedown log opens on
/// the Files page"; and in the first draft, whose button repeated the heading above it word for
/// word, so the press found the heading and nothing opened (left: Governance). The button now says
/// "Open the log".
#[test]
fn the_rules_show_and_every_link_does_what_it_says() {
    let mut kit = Kit::new(draw);
    kit.size = egui::vec2(1400.0, 12_000.0);
    let mut state = GuiState::default();
    state.servers.server_url = String::new(); // no server connected: nothing is asked
    state.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
    assert!(kit.drawn(&mut state, t("rules.title")));
    assert!(kit.drawn(&mut state, t("rules.rule_1_title")) && kit.drawn(&mut state, t("rules.rule_csam_title")), "the rules");
    assert!(kit.drawn(&mut state, t("rules.hide_keep")), "the table of powers");
    assert!(kit.drawn(&mut state, t("server_operator.not_said")), "no server: nobody said");

    kit.click(&mut state, t("rules.lede_accord"));
    assert_eq!(state.shell.active_page, GuiPage::Library, "the Accord link opens the Library");
    assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), Some("communication-and-association"));

    kit.click(&mut state, t("rules.change_governance"));
    assert_eq!(state.shell.active_page, GuiPage::Governance, "governance opens Governance");

    assert_eq!(kit.click_opens(&mut state, t("rules.appeal_issues")), vec!["https://github.com/Shaostoul/Humanity/issues".to_string()], "the issues link opens the browser");

    kit.click(&mut state, t("rules.log_open"));
    assert_eq!(state.shell.active_page, GuiPage::Files);
    assert!(state.tools.files.takedown.log.is_some(), "the takedown log opens on the Files page");
    kit.click(&mut state, t("files.takedown.button"));
    assert!(state.tools.files.takedown.form.is_some(), "and the copyright form");
}
