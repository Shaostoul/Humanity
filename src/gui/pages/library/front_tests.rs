//! The Library's front, drawn headless with the documents the app ships.

use super::*;
use crate::gui::GuiState;
use egui::{pos2, vec2, Event, PointerButton, Pos2, RawInput, Rect};

fn shipped() -> GuiState {
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let lib = crate::gui::load_library(&data);
    let mut state = GuiState::default();
    (state.tools.library, state.tools.library_tags, state.tools.library_default) = (lib.sections, lib.tag_groups, lib.default_doc);
    state.tools.curriculum = crate::gui::load_curriculum(&data);
    state
}

/// The page in the window of a common laptop, and a press of the words on it.
struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
    time: f64,
}

impl Page {
    fn new() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        ctx.all_styles_mut(|s| s.animation_time = 0.0);
        let mut page = Page { ctx, theme, state: shipped(), time: 0.0 };
        page.frame(vec![]);
        page
    }

    fn frame(&mut self, events: Vec<Event>) -> egui::FullOutput {
        self.time += 0.1;
        let input = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1366.0, 768.0))), time: Some(self.time), events, ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        self.ctx.run_pass(input, |ctx| crate::gui::pages::library::draw(ctx, theme, state))
    }

    /// Where the words are on the screen, if they are.
    fn at(&mut self, words: &str) -> Option<Pos2> {
        fn find(shape: &egui::Shape, clip: Rect, words: &str) -> Option<Pos2> {
            match shape {
                egui::Shape::Text(t) if t.galley.text() == words => {
                    let rect = t.galley.rect.translate(t.pos.to_vec2()).intersect(clip);
                    rect.is_positive().then(|| rect.center())
                }
                egui::Shape::Vec(v) => v.iter().find_map(|s| find(s, clip, words)),
                _ => None,
            }
        }
        self.frame(vec![]).shapes.iter().find_map(|s| find(&s.shape, s.clip_rect, words))
    }

    fn press(&mut self, words: &str) {
        let pos = self.at(words).unwrap_or_else(|| panic!("{words:?} is on the page"));
        let button = |pressed| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(vec![Event::PointerMoved(pos2(1.0, 1.0))]);
    }
}

/// THE OPEN DOCUMENT'S TAGS SAY WHAT THEY ARE FOR, in front of them on their line, and one shortens the list (the
/// website's look of 2027-01-02: "Start here", "Project" and "Reference" alone looked like three pages).
#[test]
fn the_documents_tags_say_what_they_are_for() {
    let mut page = Page::new();
    let words = page.at(t("library.more_like")).expect("the words stand before the tags");
    let all: Vec<(String, String)> = page.state.tools.library_tags.iter().flat_map(|g| g.tags.iter()).map(|x| (x.id.clone(), x.label.clone())).collect();
    let (id, tag) = all.into_iter().find(|(_, label)| page.at(label).is_some_and(|p| (p.y - words.y).abs() < 12.0 && p.x > words.x)).expect("a tag after them");
    page.press(&tag);
    assert_eq!(lib_state(|s| s.tag_filter.take()), Some(id), "pressing {tag} shortens the list to its kind");
}

/// EVERY CARD HAS ITS DRAWING AND OPENS SOMETHING, and every shelf of Learn has a card. Seen red 2027-01-01 with
/// the picture of Where You Are taken out of the catalog: "a card for Where You Are".
#[test]
fn every_shelf_to_learn_from_has_a_card_with_a_drawing() {
    let state = shipped();
    let all = cards(&state.tools);
    for (sel, picture, name) in &all {
        let file = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/gui/pictures").join(format!("{picture}.svg"));
        assert!(file.is_file(), "{name}: {file:?}");
        assert!(!matches!(sel, Sel::Doc(s, c, e) if state.tools.library[*s].categories[*c].entries.get(*e).is_none()), "{name} opens a document");
    }
    for shelf in &state.tools.library.iter().find(|s| s.name == "Learn").expect("Learn").categories {
        assert!(all.iter().any(|(_, _, name)| *name == shelf.name), "a card for {}", shelf.name);
    }
}

/// THE LIBRARY OPENS ON ITS SHELVES, and no filter stands before the first document. A card opens its shelf at its first
/// guide, and the cards are gone there. Seen red 2027-01-01 with the filters open from the start: "no filter yet".
#[test]
fn it_opens_on_pictures_and_a_shelf_opens_at_its_first_guide() {
    let mut page = Page::new();
    assert!(page.at(t("library.front")).is_some(), "the shelves");
    assert!(page.at("Safety critical").is_none(), "no filter yet");
    assert!(page.at("HumanityOS on One Page").is_some(), "the document the operator chose is the one that is open");
    page.press("Water");
    let first = page.state.tools.library.iter().flat_map(|s| &s.categories).find(|c| c.name == "Water").expect("Water").entries[0].slug.clone();
    assert_eq!(crate::gui::pages::library::shown_doc(&page.state), Some(first));
    assert!(page.at(t("library.front")).is_none(), "the cards are the front's");
}

/// THE FILTERS ARE ONE PRESS AWAY: the button opens them, choosing one closes them, the button and the list say which is
/// on, and the list's own button takes it off. Seen red 2027-01-01 with the note left out of the list: "the list says so".
#[test]
fn a_filter_is_chosen_named_and_taken_off() {
    let mut page = Page::new();
    page.press(t("library.filter"));
    page.press("Safety critical");
    let (on, note) = (tf("library.filter_on", &[("tag", &"Safety critical")]), tf("library.showing_only", &[("tag", &"Safety critical")]));
    assert!(page.at(&on).is_some(), "the button names it");
    assert!(page.at(&note).is_some(), "the list says so");
    assert!(page.at("Power").is_none(), "and the rows are closed again");
    page.press(t("library.show_all"));
    assert!(page.at(&note).is_none() && page.at(t("library.filter")).is_some(), "every document again");
}
