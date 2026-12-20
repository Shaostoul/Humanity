// Child of gui/pages/library.rs (#[path]): the Library opens on its Overview (2026-12-20).
//
// The operator, 2026-12-20: "Can we have the library default to the overview instead of
// https://united-humanity.us/library#silverdale-wa". With nothing asked for, the page opened the
// first document of the first shelf, and the catalog's first shelf is now "Where You Are", so
// everyone landed on Silverdale, Washington. Now it opens on the Overview (the syllabus, "What
// there is to learn"), and on the first document only when the syllabus is empty. The website's
// twin is scripts/tests/library-overview-web.test.js. The frames run headless, as lib.rs runs
// them: the history first, then the page.

use super::*;
use crate::gui::history::How;
use crate::gui::theme::Theme;
use crate::gui::{GuiPage, LibrarySection};

/// The shipped Library and syllabus, on no page yet.
fn shipped() -> GuiState {
    let data = humanity_core::storage::data_dir();
    let mut state = GuiState::default();
    state.tools.library = crate::gui::load_library(&data).sections;
    state.tools.curriculum = crate::gui::load_curriculum(&data);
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
        Sel::Overview => OVERVIEW_PLACE.to_string(),
        Sel::Dictionary => "dictionary".to_string(),
        Sel::Things => "things".to_string(),
        Sel::Doc(si, ci, di) => lib[*si].categories[*ci].entries[*di].slug.clone(),
    }
}

/// WITH NOTHING ASKED FOR, THE OVERVIEW: the shipped syllabus gives the Overview; an empty one the
/// first document of the first shelf that has one; no documents and no syllabus the Dictionary.
///
/// Seen red 2026-12-20 with `default_view` ignoring the syllabus (the first document, as before):
/// "left: "silverdale-wa", right: "overview"".
#[test]
fn with_nothing_asked_for_the_library_opens_on_its_overview() {
    let s = shipped();
    assert!(!s.tools.curriculum.is_empty(), "the shipped syllabus has topics");
    assert_eq!(chosen(&s.tools.library, &default_view(&s.tools.library, &s.tools.curriculum)), OVERVIEW_PLACE);
    let empty = crate::gui::CurriculumData { subjects: Vec::new(), topics: Vec::new() };
    let first = s.tools.library.iter().flat_map(|sec| sec.categories.iter()).find_map(|c| c.entries.first()).expect("a shelf with a document");
    assert_eq!(chosen(&s.tools.library, &default_view(&s.tools.library, &empty)), first.slug, "an empty syllabus: the first document");
    assert!(matches!(default_view(&[], &empty), Sel::Dictionary), "nothing at all: the Dictionary");
}

/// THE PAGE OPENS ON THE OVERVIEW: its place is `overview` (the website's `/library#overview`),
/// the one step the history holds for the visit; its heading and its rail entry are drawn by key.
///
/// Seen red 2026-12-20 two ways: with `default_view` ignoring the syllabus, "the Library opens on
/// its Overview, left: Some("silverdale-wa"), right: Some("overview")"; and with the default
/// chosen only by the page's first frame, after the history had noted the bare page (as before),
/// "the visit is one step, left: 2, right: 1".
#[test]
fn the_page_opens_on_its_overview_with_its_words_by_key() {
    let mut p = Page::new(shipped());
    p.state.go(GuiPage::Library, How::Beside);
    let words = p.frames();
    assert_eq!(p.place().as_deref(), Some(OVERVIEW_PLACE), "the Library opens on its Overview");
    assert_eq!(p.state.shell.history.len(), 1, "the visit is one step");
    for key in ["library.overview_title", "library.overview"] {
        let w = humanity_core::i18n::t(key);
        assert_ne!(w, key, "{key} has its words in en.json");
        assert!(words.iter().any(|t| t == w), "{key} ({w:?}) is drawn");
    }
    assert_ne!(humanity_core::i18n::t("library.overview_hint"), "library.overview_hint", "the rail entry's hint has its words");
}

/// A LINK OR A STEP STILL OPENS ITS DOCUMENT: a document's slug opens it, `overview` the Overview,
/// and `curriculum` now opens the Accord's own "Curriculum: How Humans Learn" (curriculum.md),
/// which the view's old name hid: a link to it opened the view.
///
/// Seen red 2026-12-20 with the view still named `curriculum`: "curriculum opens the Accord's
/// document, left: None, right: Some("curriculum")" (the view opened, not a document).
#[test]
fn a_link_still_opens_its_document_and_curriculum_is_the_accords() {
    let mut p = Page::new(shipped());
    p.state.go(GuiPage::Library, How::Beside);
    p.frames();
    show_place(&p.state, "starting-seeds");
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("starting-seeds"), "a document's slug opens it");
    show_place(&p.state, OVERVIEW_PLACE);
    p.frames();
    assert_eq!(p.place().as_deref(), Some(OVERVIEW_PLACE));
    show_place(&p.state, "curriculum");
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("curriculum"), "curriculum opens the Accord's document");
}

/// BACK AND FORWARD: a document opened from the Overview is a step, Back returns to the Overview
/// and Forward to the document; the Overview opened from a document is a step too, so Back from it
/// returns to the document.
///
/// Seen red 2026-12-20 two ways: with the default chosen only by the page's first frame (a step at
/// the bare page, then one at the view), "opening a document is a step, left: 3, right: 2"; and
/// with `default_view` ignoring the syllabus, "Back returns to the Overview".
#[test]
fn back_and_forward_walk_the_overview_and_the_documents_opened_from_it() {
    let mut p = Page::new(shipped());
    p.state.go(GuiPage::Library, How::Beside);
    p.frames();
    assert!(show_doc(&p.state, "starting-seeds"), "the Library ships Starting Seeds");
    p.frames();
    assert_eq!(p.state.shell.history.len(), 2, "opening a document is a step");
    assert!(p.state.back());
    p.frames();
    assert_eq!(p.place().as_deref(), Some(OVERVIEW_PLACE), "Back returns to the Overview");
    assert!(p.state.forward());
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("starting-seeds"), "Forward to the document again");
    show_overview();
    p.frames();
    assert_eq!(p.state.shell.history.len(), 3, "opening the Overview is a step");
    assert!(p.state.back());
    p.frames();
    assert_eq!(shown_doc(&p.state).as_deref(), Some("starting-seeds"), "Back from the Overview returns to the document");
}
