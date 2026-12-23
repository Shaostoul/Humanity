// Child of gui/pages/library.rs (#[path]): where the Library opens, and its views' places
// (2026-12-20).
//
// The operator, 2026-12-20: "Can we have the library default to the overview instead of
// https://united-humanity.us/library#silverdale-wa", and then "it's the word from this page
// https://united-humanity.us/library#overview". With nothing asked for, the page opened the first
// document of the first shelf, and the catalog's first shelf is now "Where You Are", so everyone
// landed on Silverdale, Washington. Now it opens the document the catalog names as its default
// (data/library/catalog.json `default`: "overview", "HumanityOS on One Page"), and the first
// document only when the default names none. The website's twin is
// scripts/tests/library-default-web.test.js. The frames run headless, as lib.rs runs them: the
// history first, then the page.

use super::*;
use crate::gui::history::How;
use crate::gui::theme::Theme;
use crate::gui::{GuiPage, LibrarySection};

/// The shipped Library and syllabus, on no page yet, the reader's choice not yet made (the
/// reader's state is the thread's, so a test that ran before on this thread is forgotten).
fn shipped() -> GuiState {
    let data = humanity_core::storage::data_dir();
    let mut state = GuiState::default();
    let lib = crate::gui::load_library(&data);
    state.tools.library = lib.sections;
    state.tools.library_default = lib.default_doc;
    state.tools.plain_words = humanity_core::plain_words::PlainWords::load(&data);
    state.tools.curriculum = crate::gui::load_curriculum(&data);
    lib_state(|s| {
        s.sel = Sel::Dictionary;
        s.initialized = false;
        s.search.clear();
    });
    state
}

/// Frames headless: the history (gui/history.rs `frame`), then the Library page.
struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
}

impl Page {
    fn new(state: GuiState) -> Self {
        let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
        Page { ctx, theme, state }
    }

    /// A few frames, so the page and the history settle; the words of the last.
    fn frames(&mut self) -> Vec<String> {
        let mut out = None;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(1400.0, 1000.0))), ..Default::default() };
            let (theme, state) = (&self.theme, &mut self.state);
            out = Some(self.ctx.run_pass(input, |ctx| {
                crate::gui::history::frame(ctx, state);
                draw(ctx, theme, state);
            }));
        }
        crate::gui::pages::apps::tests::texts(&out.unwrap()).into_iter().map(|(t, _)| t).collect()
    }

    fn place(&self) -> Option<String> {
        shown_place(&self.state)
    }
}

/// The slug of what `default_view` chose, or the view's name.
fn chosen(lib: &[LibrarySection], sel: &Sel) -> String {
    match sel {
        Sel::Curriculum => CURRICULUM_PLACE.to_string(),
        Sel::Dictionary => "dictionary".to_string(),
        Sel::Things => "things".to_string(),
        Sel::Doc(si, ci, di) => lib[*si].categories[*ci].entries[*di].slug.clone(),
    }
}

/// WITH NOTHING ASKED FOR, THE CATALOG'S DEFAULT: the shipped catalog names "overview" ("HumanityOS
/// on One Page"), and that is what opens; a default that names no document, or none at all, gives
/// the first document of the first shelf that has one; no documents the Dictionary.
///
/// Seen red 2026-12-20 with `default_view` ignoring the default (the first document, as before):
/// "left: "silverdale-wa", right: "overview"".
#[test]
fn with_nothing_asked_for_the_library_opens_the_catalogs_default_document() {
    let s = shipped();
    assert_eq!(s.tools.library_default.as_deref(), Some("overview"), "catalog.json names its default, carried into index.json");
    let lib = &s.tools.library;
    assert_eq!(chosen(lib, &default_view(lib, Some("overview"))), "overview");
    let first = lib.iter().flat_map(|sec| sec.categories.iter()).find_map(|c| c.entries.first()).expect("a shelf with a document");
    assert_ne!(first.slug, "overview", "the default is not simply the first document, or this test proves nothing");
    assert_eq!(chosen(lib, &default_view(lib, Some("no-such-document"))), first.slug, "a default naming no document: the first document");
    assert_eq!(chosen(lib, &default_view(lib, None)), first.slug, "no default: the first document");
    assert!(matches!(default_view(&[], Some("overview")), Sel::Dictionary), "nothing at all: the Dictionary");
}

/// THE PAGE OPENS ON THE DEFAULT DOCUMENT, IN ONE STEP: its place is `overview` (the website's
/// `/library#overview`), the one step the history holds for the visit.
///
/// Seen red 2026-12-20 two ways: with `default_view` ignoring the default (the first document),
/// "the Library opens on HumanityOS on One Page, left: Some("silverdale-wa"), right:
/// Some("overview")"; and with `shown_place` not choosing the default first (so the page chose it
/// on its first frame, after the history had noted the bare page), "the visit is one step, left: 2,
/// right: 1".
#[test]
fn the_page_opens_on_the_default_document_in_one_step() {
    let mut p = Page::new(shipped());
    p.state.go(GuiPage::Library, How::Beside);
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("overview"), "the Library opens on HumanityOS on One Page");
    assert_eq!(p.place().as_deref(), Some("overview"));
    assert_eq!(p.state.shell.history.len(), 1, "the visit is one step");
}

/// EVERY DOCUMENT OPENS BY ITS OWN SLUG: no view's place hides a document of the same name, as
/// `curriculum` hid the Accord's "Curriculum: How Humans Learn" until 2026-12-20, and `overview`
/// that day hid "HumanityOS on One Page". Every document the shipped catalog lists, opened by its
/// slug (a link, Back, Forward, the website's address), is that document.
///
/// Seen red 2026-12-20 with the view's place `overview` (as pushed in 53997e518): "overview opens
/// its document, left: None, right: Some("overview")"; and with it `curriculum`, as before that:
/// "curriculum opens its document, left: None, right: Some("curriculum")".
#[test]
fn every_document_opens_by_its_own_slug() {
    let s = shipped();
    let slugs: Vec<String> = s.tools.library.iter().flat_map(|sec| sec.categories.iter()).flat_map(|c| c.entries.iter()).map(|e| e.slug.clone()).collect();
    assert!(slugs.len() > 100, "the shipped catalog: {} documents", slugs.len());
    for slug in &slugs {
        show_place(&s, slug);
        assert_eq!(shown_doc(&s).as_deref(), Some(slug.as_str()), "{slug} opens its document");
    }
}

/// WHAT THERE IS TO LEARN: its own place (`what-there-is-to-learn`, the words a person sees on it),
/// and its words drawn by key twice, the rail's entry and the heading, with the entry's hint.
///
/// Seen red 2026-12-20 with the rail entry's words written into the code as "Curriculum", as they
/// were before 53997e518: "the rail's entry and the heading, 1 drawn".
#[test]
fn what_there_is_to_learn_has_its_place_and_its_words_by_key() {
    let mut p = Page::new(shipped());
    p.state.go(GuiPage::Library, How::Beside);
    p.frames();
    show_place(&p.state, CURRICULUM_PLACE);
    let words = p.frames();
    assert_eq!(p.place().as_deref(), Some(CURRICULUM_PLACE));
    let w = humanity_core::i18n::t("library.curriculum");
    assert_eq!(w, "What there is to learn");
    let drawn = words.iter().filter(|t| **t == w).count();
    assert!(drawn >= 2, "the rail's entry and the heading, {drawn} drawn");
    assert_ne!(humanity_core::i18n::t("library.curriculum_hint"), "library.curriculum_hint", "the rail entry's hint has its words");
}

/// BACK AND FORWARD: a document opened from the default document is a step, Back returns to the
/// default and Forward to the document; What there is to learn opened from a document is a step
/// too, so Back from it returns to the document.
///
/// Seen red 2026-12-20 three ways: with `shown_place` not choosing the default first (a step at the
/// bare page, then one at the document), "opening a document is a step, left: 3, right: 2"; with
/// `default_view` ignoring the default, "Back returns to the default document, left:
/// Some("silverdale-wa"), right: Some("overview")"; and with the view's place `overview`, the same
/// with "left: None" (Back named `overview`, which opened the view).
#[test]
fn back_and_forward_walk_the_default_and_the_documents_opened_from_it() {
    let mut p = Page::new(shipped());
    p.state.go(GuiPage::Library, How::Beside);
    p.frames();
    assert!(show_doc(&p.state, "starting-seeds"), "the Library ships Starting Seeds");
    p.frames();
    assert_eq!(p.state.shell.history.len(), 2, "opening a document is a step");
    assert!(p.state.back());
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("overview"), "Back returns to the default document");
    assert!(p.state.forward());
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("starting-seeds"), "Forward to the document again");
    show_curriculum();
    p.frames();
    assert_eq!(p.state.shell.history.len(), 3, "opening What there is to learn is a step");
    assert!(p.state.back());
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("starting-seeds"), "Back from it returns to the document");
}

/// TYPING INTO THE PAGE'S SEARCH LISTS THE GUIDES, in a person's own words (2026-12-22): the rail
/// shows them in place of the shelves, and clearing the search brings the shelves back.
#[test]
fn a_dying_basil_typed_into_the_search_lists_the_guides_for_it() {
    let mut p = Page::new(shipped());
    let titles = |words: &[String]| -> Vec<String> {
        ["Watering and Irrigation", "Pests and Disease"].iter().filter(|t| words.iter().any(|w| w == *t)).map(|t| t.to_string()).collect()
    };
    search::type_words("my basil is dying");
    assert_eq!(titles(&p.frames()), ["Watering and Irrigation", "Pests and Disease"]);
    search::type_words("no such words anywhere at all");
    assert!(titles(&p.frames()).is_empty(), "what was found before is not shown for other words");
    search::type_words("");
    p.frames();
}
