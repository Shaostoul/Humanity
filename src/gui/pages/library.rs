//! Library: the in-app home for everything you READ. A top-level tab.
//!
//! Its faces:
//! - DOCUMENTS: the Humanity Accord + companions (data/library/), a collapsible
//!   nested tree on the left, rendered in the right pane via widgets::markdown. The Library
//!   opens on the one the catalog names as its default (`default_view`): "HumanityOS on One
//!   Page", docs/OVERVIEW.md, at /library#overview (the operator, 2026-12-20).
//! - DICTIONARY: every glossary term, searchable and category-filtered.
//! - CURRICULUM ("What there is to learn"): the syllabus (data/curriculum/syllabus.json), which
//!   is the Library's map of ITSELF: every subject a person needs, and honestly how far each one
//!   has got. Showing the gaps is the point, because a library that only displays what it has
//!   cannot tell you what it is missing.
//! - THINGS: every thing the data holds (things_view.rs).
//!
//! The external tools/websites directory that used to live here as a third face
//! moved to the Tools page in v0.1063, so the two pages split by what you DO
//! with them: Library is what you read, Tools is what you go use. The web mirror
//! is `web/pages/library.html`, reading the same `data/library/` manifest.

use egui::{Align, CursorIcon, Frame, Label, Layout, RichText, ScrollArea, Sense, Stroke, TextEdit, Vec2};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets::markdown;
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)
use crate::gui::widgets::Hint as _;

// THINGS (2026-12-08, docs/design/library-catalog.md): the catalog of every thing the data holds,
// read generically through data/things/categories.csv. The model, the list's three views and an
// entry each have a file of their own beside this one.
mod things;
mod things_entry;
mod things_view;
pub use things::Things;
pub use things_view::{set_search as set_things_search, set_view as set_things_view, use_catalog as use_things, View as ThingsView};

/// Which view the right pane shows.
#[derive(Clone, PartialEq)]
enum Sel {
    /// A document (section, category, entry) rendered as markdown.
    Doc(usize, usize, usize),
    /// The Dictionary: every glossary term, searchable + category-filtered
    /// (v0.989, operator: "assume people aren't going to know all the
    /// words so we should have a way of quickly learning words").
    Dictionary,
    /// The syllabus ("What there is to learn"): every subject a person needs, and how far each
    /// one has got. The Library's own map of itself.
    Curriculum,
    /// Things: every thing the data holds, what it is and how it connects
    /// (things_view.rs; docs/design/library-catalog.md).
    Things,
}

struct LibState {
    sel: Sel,
    initialized: bool,
    /// Dictionary search text.
    dict_query: String,
    /// Dictionary category filter (glossary category id).
    dict_cat: Option<String>,
    /// "Define words" toggle for the doc pane: on = every word in the open
    /// document is clickable for a definition.
    define_mode: bool,
    /// A word the reader clicked in define mode - drives the popup.
    define_popup: Option<String>,
    /// Document search text. Native searches the in-memory bodies directly:
    /// every document is already loaded, so unlike web there is no index to
    /// fetch and no cost to searching.
    search: String,
    /// A heading slug to scroll to on the next frame, then cleared. Set by the
    /// Contents outline and by opening a search hit. One frame only: holding it
    /// would fight the reader every time they scrolled away.
    scroll_to: Option<String>,
    /// Whether the Contents outline is expanded. Remembered across documents,
    /// because a reader who wants an outline wants it for the next one too.
    toc_open: bool,
    /// Which slice of the curriculum the Curriculum view shows: empty for
    /// everything, else one of written / absent / lethal / locale.
    cur_filter: String,
    /// Active document tag filter (a tag id from `data/library/tags.json`).
    /// None shows everything. Narrows the rail without changing what is open,
    /// so filtering never yanks the document you are reading out from under you.
    tag_filter: Option<String>,
    /// The selection the rail last scrolled into view. When `sel` changes from
    /// outside the rail (a cross-reference, Back, a search hit), the rail
    /// scrolls the new entry into view once, then leaves the reader alone.
    /// Mirrors keepActiveInView() in web/pages/library-app.js.
    revealed: Option<Sel>,
    /// Rail folds the reader chose by hand: sections by index, categories by
    /// (section, category). Anything absent follows the default, which is
    /// unfolded only on the PATH to the open document (or everywhere while a
    /// tag filter is on), so the tree shows where you are instead of all 125
    /// titles at once. Mirrors openSecs/openCats in web/pages/library-app.js,
    /// where the fold is what lets the web rail drop its second scrollbar;
    /// here the rail keeps its own ScrollArea, as panes in a desktop app do.
    fold_secs: std::collections::HashMap<usize, bool>,
    fold_cats: std::collections::HashMap<(usize, usize), bool>,
    /// The selection whose path was last unfolded. Opening a document inside a
    /// branch folded by hand unfolds that branch once, then leaves it to the
    /// reader (web: the openDoc() hunk that deletes a `false` entry).
    path_shown: Option<Sel>,
    /// The document open in the reader and when it was opened (`ui.input` time), and whether
    /// reading it to its end has been noted this opening (`note_read`, skills rung 2).
    opened: Option<(String, f64)>,
    read_noted: bool,
}

/// Open the document with this slug, if the Library has one.
///
/// The same resolution a `/library#<slug>` cross-reference performs, exposed so
/// the snapshot harness can open a document that has siblings. Without it the
/// page snapshot always opens whatever happens to be first, and a footer that
/// only appears on a document with siblings would never be photographed, which
/// is a guard that cannot fail.
pub fn show_doc(state: &GuiState, slug: &str) -> bool {
    for (si, sec) in state.tools.library.iter().enumerate() {
        for (ci, c) in sec.categories.iter().enumerate() {
            if let Some(di) = c.entries.iter().position(|e| e.slug == slug) {
                lib_state(|s| {
                    s.sel = Sel::Doc(si, ci, di);
                    s.initialized = true;
                });
                return true;
            }
        }
    }
    false
}

/// The slug of the document open in the reader, when a document is open (not the Dictionary or
/// the Curriculum). Read by the pages that open a document here (the Files page's "Open in the
/// Library", 2026-10-20) to check where they sent the reader.
pub fn shown_doc(state: &GuiState) -> Option<String> {
    lib_state(|s| match s.sel {
        Sel::Doc(si, ci, di) if s.initialized => state.tools.library.get(si)?.categories.get(ci)?.entries.get(di).map(|e| e.slug.clone()),
        _ => None,
    })
}

/// The place the reader shows, for the app's history (gui/history.rs): the open document's slug,
/// or `what-there-is-to-learn` or `dictionary` (the website's `/library#<id>`); None before the first frame
/// has picked one. Since navigation rung 4 (2026-11-04) the reader's own Back list is gone: every
/// document opened (a link followed, a rail entry, Next) is a step of the app's history, so the
/// mouse's back button, Alt+Left, the top menu's Back and the reader's Back all walk one list.
pub fn shown_place(state: &GuiState) -> Option<String> {
    choose_default(state);
    let view = lib_state(|s| match s.sel {
        _ if !s.initialized => Some(None),
        Sel::Curriculum => Some(Some(CURRICULUM_PLACE.to_string())),
        Sel::Dictionary => Some(Some("dictionary".to_string())),
        Sel::Things => Some(Some(things_view::place())),
        Sel::Doc(..) => None,
    });
    match view {
        Some(v) => v,
        None => shown_doc(state),
    }
}

/// Open a place [`shown_place`] named (Back and Forward).
pub fn show_place(state: &GuiState, id: &str) {
    match id {
        CURRICULUM_PLACE => show_curriculum(),
        "dictionary" => lib_state(|s| {
            s.sel = Sel::Dictionary;
            s.initialized = true;
        }),
        place if things_view::open_place(place) => lib_state(|s| {
            s.sel = Sel::Things;
            s.initialized = true;
        }),
        slug => {
            show_doc(state, slug);
        }
    }
}

/// The Curriculum view's place, its name in the app's history and the website's address
/// (`/library#what-there-is-to-learn`, the words a person sees on it). A view's place must never
/// be a document's slug, or the view hides the document: `curriculum` hid the Accord's
/// "Curriculum: How Humans Learn" (curriculum.md) until 2026-12-20, and `overview` that day hid
/// "HumanityOS on One Page" (OVERVIEW.md). A test opens every document by its own slug
/// (library_tests.rs), and so does the website's (library-default-web.test.js).
pub const CURRICULUM_PLACE: &str = "what-there-is-to-learn";

/// Open the Curriculum view.
///
/// Exists because callers need to reach it without a click: the
/// `/library#what-there-is-to-learn` deep link, so any document or page can point a reader at
/// the map, and the snapshot harness, which has no cursor.
pub fn show_curriculum() {
    lib_state(|s| {
        s.sel = Sel::Curriculum;
        s.initialized = true;
    });
}

/// The one-time choice of what the Library shows when nothing asked for a place (`default_view`),
/// made the first time anything asks: the page's first frame, or the history noting the page as it
/// opens (gui/history.rs `go`, which runs before the page draws). So a visit is one step, at the
/// default document; chosen only by the first frame, it was a step at the bare page and a second one at the
/// view, and the first Back did nothing a person could see. Nothing is chosen before the Library's
/// documents are loaded (engine_boot.rs loads them, and the syllabus, before any page shows).
fn choose_default(state: &GuiState) {
    if state.tools.library.is_empty() {
        return;
    }
    lib_state(|s| {
        if !s.initialized {
            s.initialized = true;
            s.sel = default_view(&state.tools.library, state.tools.library_default.as_deref());
        }
    });
}

/// What the Library shows when nothing asked for a place: the document the catalog names as its
/// default (data/library/catalog.json `default`, carried into index.json; "overview", "HumanityOS
/// on One Page"). The operator, 2026-12-20: "Can we have the library default to the overview
/// instead of https://united-humanity.us/library#silverdale-wa", and "it's the word from this
/// page https://united-humanity.us/library#overview". The first document of the first shelf that
/// has one when the default names no document (scripts/build-library.js refuses to build that,
/// so only a hand-edited manifest gets here). The website's twin: library-app.js `openDefault`.
fn default_view(library: &[crate::gui::LibrarySection], default: Option<&str>) -> Sel {
    if let Some(slug) = default {
        for (si, sec) in library.iter().enumerate() {
            for (ci, c) in sec.categories.iter().enumerate() {
                if let Some(di) = c.entries.iter().position(|e| e.slug == slug) {
                    return Sel::Doc(si, ci, di);
                }
            }
        }
    }
    for (si, sec) in library.iter().enumerate() {
        for (ci, c) in sec.categories.iter().enumerate() {
            if !c.entries.is_empty() {
                return Sel::Doc(si, ci, 0);
            }
        }
    }
    // A Library with no documents at all.
    Sel::Dictionary
}

fn lib_state<R>(f: impl FnOnce(&mut LibState) -> R) -> R {
    use std::cell::RefCell;
    thread_local! {
        static S: RefCell<LibState> = RefCell::new(LibState {
            // Replaced on the first frame by `default_view`.
            sel: Sel::Dictionary,
            initialized: false,
            dict_query: String::new(),
            dict_cat: None,
            define_mode: false,
            define_popup: None,
            search: String::new(),
            scroll_to: None,
            cur_filter: String::new(),
            toc_open: false,
            tag_filter: None,
            revealed: None,
            fold_secs: std::collections::HashMap::new(),
            fold_cats: std::collections::HashMap::new(),
            path_shown: None,
            opened: None,
            read_noted: false,
        });
    }
    S.with(|s| f(&mut s.borrow_mut()))
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // A finger's flick keeps each of the page's lists going, off with Reduce motion (widgets/fling.rs).
    let reduce = state.prefs.settings.reduce_motion;
    // The reader's Back is the app's (gui/history.rs): shown while the step before is a Library
    // place, counting the Library places in a row behind this one.
    let behind = {
        let places: Vec<_> = state.shell.history.places().take(state.shell.history.position()).collect();
        places.iter().rev().take_while(|p| p.page == crate::gui::GuiPage::Library).count()
    };
    let mut want_back = false;
    let mut guide_read: Option<String> = None;
    // A phone (2026-12-08): the rail and the reader side by side need RAIL_W + 24 + 320 points, more
    // than a phone held upright has, so there the page shows one at a time with a row of buttons
    // naming each (widgets/one_pane.rs, as Crafting does). None on a desktop: both, as before.
    let pane = crate::gui::widgets::one_pane::chosen(ctx, theme, "library", &LIBRARY_PANES, &[RAIL_W + 24.0, 320.0], 1);
    let sel_before = lib_state(|s| s.sel.clone());
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0))
        .show(root, |ui| {
            ui.label(RichText::new(humanity_core::i18n::t("nav.library")).size(theme.font_size_title).color(theme.text_primary()));
            ui.label(
                RichText::new(humanity_core::i18n::t("library.about"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()),
            );
            ui.separator();

            if state.tools.library.is_empty() {
                ui.label(
                    RichText::new(humanity_core::i18n::t("library.nothing_loaded"))
                        .color(theme.text_muted()),
                );
                return;
            }

            // One-time selection default, when nothing asked for a place: the catalog's default document.
            choose_default(state);

            // ── Tag filter: one wrapping row of chips per axis ──
            // Full width, above both panes, because the 250px rail cannot hold
            // four groups of chips. Tags cross-cut the categories: a doc sits in
            // exactly one category but carries as many tags as apply, so this is
            // the only way to ask "show me everything safety-critical".
            // On a phone they filter the shelves, so they show with the Shelves pane, not above the
            // reading (four rows of chips took half of an upright phone's screen, 2026-12-08).
            if !state.tools.library_tags.is_empty() && pane != Some(1) {
                let active = lib_state(|s| s.tag_filter.clone());
                let mut picked: Option<Option<String>> = None;
                for group in state.tools.library_tags.iter() {
                    ui.horizontal_wrapped(|ui| {
                        ui.label(
                            RichText::new(group.label.as_str())
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                        );
                        for t in group.tags.iter() {
                            let is_on = active.as_deref() == Some(t.id.as_str());
                            if tag_chip(ui, theme, t.label.as_str(), is_on) {
                                // Clicking the active chip clears the filter.
                                picked = Some(if is_on { None } else { Some(t.id.clone()) });
                            }
                        }
                    });
                }
                if active.is_some() {
                    ui.horizontal(|ui| {
                        if crate::gui::widgets::Button::secondary(humanity_core::i18n::t("library.clear_filter")).show(ui, theme) {
                            picked = Some(None);
                        }
                    });
                }
                if let Some(next) = picked {
                    lib_state(|s| s.tag_filter = next);
                }
                ui.add_space(theme.spacing_xs);
                ui.separator();
            }

            // One pane at a time on a phone: the one shown takes the whole width.
            let (show_rail, show_reader) = (pane != Some(1), pane != Some(0));
            let rail_w = if show_reader { RAIL_W } else { ui.available_width() };
            let content_w = if show_rail { (ui.available_width() - rail_w - 24.0).max(320.0) } else { ui.available_width() };
            let body_h = ui.available_height();

            // Set by a click on an inline link in the doc pane; resolved after
            // the panes are drawn, because resolving needs the whole library and
            // the pane closure only has the open document.
            let mut nav_request: Option<String> = None;

            ui.horizontal_top(|ui| {
                // ── Left rail: document tree + the Dictionary entry ──
                if show_rail { ui.allocate_ui_with_layout(Vec2::new(rail_w, body_h), Layout::top_down(Align::Min), |ui| {
                    // ── Document search ──
                    // The Library had none: the only search box on this page
                    // searched the Dictionary's glossary terms. Browsing a
                    // 17-category rail works at 83 documents and not at 500.
                    // Keyboard: "/" focuses the box from anywhere on the page,
                    // Escape empties it and gives focus back. The same two keys
                    // web uses (web/pages/library-app.js), because a reader who
                    // learns them in one client should not have to learn them
                    // again in the other. Read BEFORE the widget so the "/" that
                    // triggered the focus is not also typed into it.
                    // Only when nothing else already has the keyboard, so "/"
                    // typed into the Dictionary box stays a "/" there.
                    let typing_elsewhere = ui.memory(|m| m.focused()).is_some();
                    let focus_search = !typing_elsewhere
                        && ui.input(|i| {
                            i.events.iter().any(|e| match e {
                                egui::Event::Text(t) => t.as_str() == "/",
                                _ => false,
                            })
                        });
                    let clear_search = ui.input(|i| i.key_pressed(egui::Key::Escape));
                    lib_state(|s| {
                        if clear_search && !s.search.is_empty() {
                            s.search.clear();
                        }
                        let r = ui.add(
                            TextEdit::singleline(&mut s.search)
                                .hint_text(humanity_core::i18n::t("library.search_placeholder"))
                                .desired_width(rail_w - 8.0),
                        );
                        if focus_search && !r.has_focus() {
                            r.request_focus();
                        }
                    });
                    ui.add_space(theme.spacing_xs);

                    // ── Order: A to Z, or the suggested reading order ──
                    // A to Z by default (operator, 2026-10-10: "it's hard to
                    // search through while not alphabetical"); Suggested is the
                    // catalog's own order, the learning path, for someone walking
                    // it rung by rung. Only with the tree: search results keep
                    // their relevance order. Kept in AppConfig, so it survives a
                    // restart. Mirrors the .lib-order chips in library-app.js.
                    if lib_state(|s| s.search.trim().is_empty()) {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(humanity_core::i18n::t("library.order")).size(theme.font_size_small).color(theme.text_muted()));
                            for (label, suggested, tip) in [
                                (humanity_core::i18n::t("library.order_az"), false, humanity_core::i18n::t("library.order_az_hint")),
                                (humanity_core::i18n::t("library.order_suggested"), true, humanity_core::i18n::t("library.order_suggested_hint")),
                            ] {
                                let on = state.tools.library_suggested_order == suggested;
                                if tag_chip_resp(ui, theme, label, on).on_hover_text(tip).clicked() && !on {
                                    state.tools.library_suggested_order = suggested;
                                    state.save_settings();
                                }
                            }
                        });
                        ui.add_space(theme.spacing_xs);
                    }

                    crate::gui::widgets::fling::vertical(ui, "library_rail", reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                        // Results REPLACE the tree while searching, so the rail
                        // shows one thing at a time rather than two competing
                        // navigations.
                        let q = lib_state(|s| s.search.trim().to_lowercase());
                        if !q.is_empty() {
                            // (section, category, entry, title, score, heading)
                            // The heading is which SECTION of the document the
                            // match sits in, so opening a hit lands the reader on
                            // the passage instead of at the top of a long file.
                            let mut hits: Vec<(usize, usize, usize, &str, i32, Option<markdown::Heading>)> =
                                Vec::new();
                            for (si, sec) in state.tools.library.iter().enumerate() {
                                for (ci, c) in sec.categories.iter().enumerate() {
                                    for (ei, e) in c.entries.iter().enumerate() {
                                        let t = e.title.to_lowercase();
                                        let b = e.body.to_lowercase();
                                        // Title beats body: somebody searching
                                        // "botulism" wants the document about it,
                                        // not one that mentions it in passing.
                                        let score = if t.contains(&q) { 10 } else { 0 }
                                            + if b.contains(&q) { 1 } else { 0 };
                                        if score > 0 {
                                            let head = heading_for_match(&e.body, &q);
                                            hits.push((si, ci, ei, e.title.as_str(), score, head));
                                        }
                                    }
                                }
                            }
                            hits.sort_by(|a, b| b.4.cmp(&a.4));
                            ui.label(
                                RichText::new(humanity_core::i18n::tn("library.results", hits.len() as i64, &[]))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                            );
                            ui.add_space(theme.spacing_xs);
                            let mut picked: Option<(Sel, Option<String>)> = None;
                            for (si, ci, ei, title, _, head) in hits.into_iter().take(40) {
                                let label = match &head {
                                    Some(h) if h.text != title => {
                                        format!("{title}  \u{203a} {}", h.text)
                                    }
                                    _ => title.to_string(),
                                };
                                if ui
                                    .selectable_label(
                                        false,
                                        RichText::new(label)
                                            .size(theme.font_size_small)
                                            .color(theme.text_primary()),
                                    )
                                    .clicked()
                                {
                                    picked = Some((Sel::Doc(si, ci, ei), head.map(|h| h.slug)));
                                }
                            }
                            if let Some((next, anchor)) = picked {
                                lib_state(|s| {
                                    s.sel = next;
                                    s.scroll_to = anchor;
                                });
                            }
                            return;
                        }

                        // The shelves in the order the reader chose. Indices into
                        // the unsorted library, so Sel::Doc, the folds and the
                        // Next footer keep addressing the catalog as loaded.
                        let shelves = rail_order(&state.tools.library, state.tools.library_suggested_order);
                        lib_state(|s| {
                            // A newly opened document unfolds its own path, even
                            // through a branch the reader folded by hand. Once per
                            // selection, so folding it again afterwards sticks.
                            if s.path_shown.as_ref() != Some(&s.sel) {
                                if let Sel::Doc(a, b, _) = s.sel {
                                    if s.fold_secs.get(&a) == Some(&false) {
                                        s.fold_secs.remove(&a);
                                    }
                                    if s.fold_cats.get(&(a, b)) == Some(&false) {
                                        s.fold_cats.remove(&(a, b));
                                    }
                                }
                                s.path_shown = Some(s.sel.clone());
                            }
                            let filtering = s.tag_filter.is_some();
                            for (si, section) in state.tools.library.iter().enumerate() {
                                // Never render a section header with nothing under
                                // it, which an active tag filter can easily cause.
                                let has_docs = section.categories.iter().any(|c| {
                                    c.entries.iter().any(|e| {
                                        s.tag_filter.as_ref().map_or(true, |t| e.tags.iter().any(|x| x == t))
                                    })
                                });
                                if !has_docs {
                                    continue;
                                }
                                // Open state is driven from LibState every frame
                                // (`open(Some(..))`) rather than left to egui's own
                                // memory, because the default FOLLOWS the selection:
                                // the path to the open document is unfolded, the rest
                                // folded, and only a hand-made choice overrides that.
                                let sec_open = s.fold_secs.get(&si).copied().unwrap_or(
                                    filtering || matches!(s.sel, Sel::Doc(a, _, _) if a == si),
                                );
                                let sec_resp = egui::CollapsingHeader::new(
                                    RichText::new(section.name.as_str()).size(theme.font_size_body).strong().color(theme.text_primary()),
                                )
                                .id_salt(("libsec", si))
                                .open(Some(sec_open))
                                .show(ui, |ui| {
                                    for shelf in shelves[si].iter() {
                                        let ci = shelf.ci;
                                        let cat = &section.categories[ci];
                                        let docs: Vec<(usize, &str)> = shelf
                                            .docs
                                            .iter()
                                            .map(|&ei| (ei, &cat.entries[ei]))
                                            .filter(|(_, e)| {
                                                s.tag_filter
                                                    .as_ref()
                                                    .map_or(true, |t| e.tags.iter().any(|x| x == t))
                                            })
                                            .map(|(ei, e)| (ei, e.title.as_str()))
                                            .collect();
                                        if docs.is_empty() {
                                            continue;
                                        }
                                        let cat_open = s.fold_cats.get(&(si, ci)).copied().unwrap_or(
                                            filtering || matches!(s.sel, Sel::Doc(a, b, _) if a == si && b == ci),
                                        );
                                        let cat_resp = egui::CollapsingHeader::new(RichText::new(cat.name.as_str()).color(theme.accent()))
                                            .id_salt(("libcat", si, ci))
                                            .open(Some(cat_open))
                                            .show(ui, |ui| {
                                                for (ei, title) in docs {
                                                    let is_sel = s.sel == Sel::Doc(si, ci, ei);
                                                    let entry = rail_entry(ui, theme, title, is_sel, false);
                                                    if is_sel && s.revealed.as_ref() != Some(&s.sel) {
                                                        entry.scroll_to_me(None);
                                                        s.revealed = Some(s.sel.clone());
                                                    }
                                                    if entry.clicked() {
                                                        s.sel = Sel::Doc(si, ci, ei);
                                                    }
                                                }
                                            });
                                        if cat_resp.header_response.clicked() {
                                            s.fold_cats.insert((si, ci), !cat_open);
                                        }
                                    }
                                });
                                if sec_resp.header_response.clicked() {
                                    s.fold_secs.insert(si, !sec_open);
                                }
                            }

                            // A filter that matches nothing would otherwise leave
                            // a rail containing only "Dictionary", which reads as
                            // a broken page rather than an empty result.
                            if let Some(tag) = s.tag_filter.clone() {
                                let none = !state.tools.library.iter().any(|sec| {
                                    sec.categories.iter().any(|c| {
                                        c.entries.iter().any(|e| e.tags.iter().any(|x| *x == tag))
                                    })
                                });
                                if none {
                                    ui.label(
                                        RichText::new(humanity_core::i18n::t("library.no_tagged"))
                                            .size(theme.font_size_small)
                                            .color(theme.text_muted()),
                                    );
                                }
                            }

                            ui.add_space(theme.spacing_sm);
                            let dict_active = s.sel == Sel::Dictionary;
                            let dict_entry = rail_entry(ui, theme, humanity_core::i18n::t("library.dictionary"), dict_active, true);
                            if dict_active && s.revealed.as_ref() != Some(&s.sel) {
                                dict_entry.scroll_to_me(None);
                                s.revealed = Some(s.sel.clone());
                            }
                            if dict_entry.clicked() {
                                s.sel = Sel::Dictionary;
                            }
                            // Things: what every thing in the data truly is.
                            let things_active = s.sel == Sel::Things;
                            let things_entry = rail_entry(ui, theme, humanity_core::i18n::t("library.things"), things_active, true).hint("library.things_hint");
                            if things_active && s.revealed.as_ref() != Some(&s.sel) {
                                things_entry.scroll_to_me(None);
                                s.revealed = Some(s.sel.clone());
                            }
                            if things_entry.clicked() {
                                s.sel = Sel::Things;
                            }
                            // The syllabus, in the app. It is what makes "how
                            // complete is this Library" answerable, and until
                            // now the only way to read it was a command line,
                            // which the GUI-first rule in CLAUDE.md says is not
                            // good enough for anything a user might want to see.
                            if !state.tools.curriculum.is_empty() {
                                let cur_active = s.sel == Sel::Curriculum;
                                let cur_entry = rail_entry(ui, theme, humanity_core::i18n::t("library.curriculum"), cur_active, true).hint("library.curriculum_hint");
                                if cur_active && s.revealed.as_ref() != Some(&s.sel) {
                                    cur_entry.scroll_to_me(None);
                                    s.revealed = Some(s.sel.clone());
                                }
                                if cur_entry.clicked() {
                                    s.sel = Sel::Curriculum;
                                }
                            }
                        });
                    });
                }); }

                if show_rail && show_reader {
                    ui.separator();
                }

                // ── Right pane ──
                if show_reader { ui.allocate_ui_with_layout(Vec2::new(content_w, body_h), Layout::top_down(Align::Min), |ui| {
                    lib_state(|s| match s.sel.clone() {
                        Sel::Things => {
                            if let Some(things_view::Act::Dictionary(word)) = things_view::draw(ui, theme, reduce) {
                                s.dict_query = word;
                                s.dict_cat = None;
                                s.sel = Sel::Dictionary;
                            }
                        }
                        Sel::Doc(si, ci, ei) => {
                            let entry = state
                                .tools.library
                                .get(si)
                                .and_then(|sec| sec.categories.get(ci))
                                .and_then(|c| c.entries.get(ei));
                            let body = entry.map(|e| e.body.as_str());

                            // The open document's own tags, clickable so a reader
                            // who likes this doc can find its siblings in one tap.
                            if let Some(e) = entry {
                                if !e.tags.is_empty() && !state.tools.library_tags.is_empty() {
                                    let mut jump: Option<String> = None;
                                    ui.horizontal_wrapped(|ui| {
                                        for id in e.tags.iter() {
                                            // Show the human label, fall back to the
                                            // raw id so an unregistered tag is visible
                                            // rather than silently dropped.
                                            let label = state
                                                .tools.library_tags
                                                .iter()
                                                .flat_map(|g| g.tags.iter())
                                                .find(|t| t.id == *id)
                                                .map(|t| t.label.as_str())
                                                .unwrap_or(id.as_str());
                                            let is_on = s.tag_filter.as_deref() == Some(id.as_str());
                                            if tag_chip(ui, theme, label, is_on) {
                                                jump = Some(id.clone());
                                            }
                                        }
                                    });
                                    if let Some(id) = jump {
                                        s.tag_filter =
                                            if s.tag_filter.as_deref() == Some(id.as_str()) { None } else { Some(id) };
                                    }
                                    ui.add_space(theme.spacing_xs);
                                }
                            }
                            // What this document is FOR. A guide sitting on a
                            // shelf does not tell you which real-life question
                            // it answers or what you should already know; the
                            // syllabus does, and this is where the two meet.
                            if let Some(e) = entry {
                                let taught = state.tools.curriculum.topics_for_slug(&e.slug);
                                if !taught.is_empty() {
                                    ui.horizontal_wrapped(|ui| {
                                        ui.label(
                                            RichText::new(humanity_core::i18n::t("library.teaches"))
                                                .size(theme.font_size_small)
                                                .color(theme.text_muted()),
                                        );
                                        for t in taught.iter() {
                                            let subject = state
                                                .tools.curriculum
                                                .subjects
                                                .iter()
                                                .find(|x| x.id == t.subject)
                                                .map(|x| x.title.as_str())
                                                .unwrap_or(t.subject.as_str());
                                            ui.label(
                                                RichText::new(humanity_core::i18n::aside(&t.title, subject))
                                                    .size(theme.font_size_small)
                                                    .color(theme.text_secondary()),
                                            );
                                            if t.hazard == "lethal" {
                                                ui.label(
                                                    RichText::new(format!("\u{26a0} {}", humanity_core::i18n::t("library.hazard_lethal")))
                                                        .size(theme.font_size_small)
                                                        .color(theme.danger()),
                                                );
                                            }
                                        }
                                    });
                                    ui.add_space(theme.spacing_xs);
                                }
                            }
                            // Define-words toggle (v0.989): on = click any word
                            // in the document for its definition; dictionary
                            // hits show underlined. Plain fast rendering when off.
                            ui.horizontal(|ui| {
                                // Back first, so following a cross-reference is
                                // visibly reversible. Only shown when there is
                                // somewhere to go in the Library, rather than a dead
                                // control; it is the app's Back (gui/history.rs).
                                if behind > 0 {
                                    let label = if behind == 1 {
                                        humanity_core::i18n::t("nav.back").to_string()
                                    } else {
                                        humanity_core::i18n::tf("library.back_count", &[("count", &behind.to_string())])
                                    };
                                    if crate::gui::widgets::Button::secondary(&label).hint("library.back_hint").show(ui, theme) {
                                        want_back = true;
                                    }
                                }
                                let label = if s.define_mode {
                                    humanity_core::i18n::t("library.define_on")
                                } else {
                                    humanity_core::i18n::t("library.define_off")
                                };
                                if crate::gui::widgets::Button::secondary(label).show(ui, theme) {
                                    s.define_mode = !s.define_mode;
                                    if !s.define_mode {
                                        s.define_popup = None;
                                    }
                                }
                                if s.define_mode {
                                    ui.label(
                                        RichText::new(humanity_core::i18n::t("library.define_note"))
                                            .size(theme.font_size_small)
                                            .color(theme.text_muted()),
                                    );
                                }
                            });
                            ui.add_space(theme.spacing_xs);

                            // ── Contents ──
                            // A document the length of the Constitution or
                            // SELF-HOSTING had exactly one way in: scroll. The
                            // outline is collapsed by default so it costs a
                            // reader who does not want it a single line, and the
                            // open/closed choice carries to the next document.
                            if let Some(body) = body {
                                let heads = markdown::headings(body);
                                // One or two headings is not an outline, it is
                                // the title. Below three this is noise.
                                if heads.len() >= 3 {
                                    let mut jump: Option<String> = None;
                                    let label = humanity_core::i18n::tf("library.contents_sections", &[("n", &heads.len())]);
                                    let resp = egui::CollapsingHeader::new(
                                        RichText::new(label)
                                            .size(theme.font_size_small)
                                            .color(theme.text_muted()),
                                    )
                                    .id_salt("library_toc")
                                    .open(Some(s.toc_open))
                                    .show(ui, |ui| {
                                        for h in heads.iter() {
                                            // Indent by level so the shape of the
                                            // document is visible, not just its
                                            // section names.
                                            ui.horizontal(|ui| {
                                                ui.add_space(theme.spacing_sm * (h.level.saturating_sub(1)) as f32);
                                                let color = if h.level == 1 {
                                                    theme.text_primary()
                                                } else {
                                                    theme.text_secondary()
                                                };
                                                if ui
                                                    .add(
                                                        Label::new(
                                                            RichText::new(&h.text)
                                                                .size(theme.font_size_small)
                                                                .color(color),
                                                        )
                                                        .sense(Sense::click()),
                                                    )
                                                    .on_hover_cursor(CursorIcon::PointingHand)
                                                    .clicked()
                                                {
                                                    jump = Some(h.slug.clone());
                                                }
                                            });
                                        }
                                    });
                                    if resp.header_response.clicked() {
                                        s.toc_open = !s.toc_open;
                                    }
                                    if jump.is_some() {
                                        s.scroll_to = jump;
                                    }
                                    ui.add_space(theme.spacing_xs);
                                }
                            }

                            // One frame only. Holding the target would re-scroll
                            // every frame and the reader could never scroll away.
                            let scroll_to = s.scroll_to.take();
                            crate::gui::widgets::fling::vertical(ui, "library_doc", reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                                if let Some(body) = body {
                                    if s.define_mode {
                                        let mut clicked: Option<String> = None;
                                        markdown::render_markdown_defining(ui, theme, body, &mut clicked);
                                        if clicked.is_some() {
                                            s.define_popup = clicked;
                                        }
                                    } else {
                                        let mut link: Option<String> = None;
                                        markdown::render_markdown_linked_scrolled(
                                            ui,
                                            theme,
                                            body,
                                            &mut link,
                                            scroll_to.as_deref(),
                                        );
                                        if let Some(target) = link {
                                            nav_request = Some(target);
                                        }
                                    }
                                    // Read to its end (skills rung 2): the Skills page's guide bonus.
                                    let end = ui.allocate_response(Vec2::new(1.0, 1.0), Sense::hover()).rect;
                                    if let Some(e) = entry {
                                        // Opened just now (a new slug in the reader): a quest's Learn step
                                        // (2026-11-20, E3) counts the opening, by the guide's file stem.
                                        if s.opened.as_ref().is_none_or(|(open, _)| open != &e.slug) {
                                            state.player.quest_learned.push(format!("library:{}", e.slug.replace('-', "_")));
                                        }
                                        if note_read(ui, s, &e.slug, body, state.player.practice.reading.as_ref(), end) {
                                            guide_read = Some(e.slug.clone());
                                        }
                                    }

                                    // ── Where to go next ──
                                    // A document used to end at its last full
                                    // stop and offer nothing. The categories in
                                    // Learn are ORDERED ladders, so the next rung
                                    // is a real answer and not a guess: finish
                                    // Your First Tomato and the thing to read is
                                    // Starting Seeds, not whatever shares a tag.
                                    // So this follows the SUGGESTED order even
                                    // when the rail shows A to Z: the next rung of
                                    // the ladder is still the next thing to read.
                                    if let Sel::Doc(si, ci, di) = s.sel.clone() {
                                        let entries = state
                                            .tools.library
                                            .get(si)
                                            .and_then(|sec| sec.categories.get(ci))
                                            .map(|c| &c.entries);
                                        if let Some(entries) = entries {
                                            if entries.len() > 1 {
                                                ui.add_space(theme.spacing_md);
                                                ui.separator();
                                                let mut go: Option<Sel> = None;
                                                ui.horizontal_wrapped(|ui| {
                                                    if di > 0 {
                                                        let t = &entries[di - 1].title;
                                                        if crate::gui::widgets::Button::secondary(
                                                            &format!("\u{2039} {t}"),
                                                        )
                                                        .show(ui, theme)
                                                        {
                                                            go = Some(Sel::Doc(si, ci, di - 1));
                                                        }
                                                    }
                                                    if di + 1 < entries.len() {
                                                        let t = &entries[di + 1].title;
                                                        if crate::gui::widgets::Button::secondary(
                                                            &humanity_core::i18n::tf("library.next", &[("title", t)]),
                                                        )
                                                        .show(ui, theme)
                                                        {
                                                            go = Some(Sel::Doc(si, ci, di + 1));
                                                        }
                                                    } else {
                                                        ui.label(
                                                            RichText::new(
                                                                humanity_core::i18n::t("library.last_on_shelf"),
                                                            )
                                                            .size(theme.font_size_small)
                                                            .color(theme.text_muted()),
                                                        );
                                                    }
                                                });
                                                if let Some(next) = go {
                                                    s.sel = next;
                                                }
                                            }
                                        }
                                    }
                                } else {
                                    ui.label(RichText::new(humanity_core::i18n::t("library.select_document")).size(theme.font_size_small).color(theme.text_muted()));
                                }
                            });
                            // Definition popup: whatever word was last clicked.
                            if let Some(word) = s.define_popup.clone() {
                                let gl = crate::gui::glossary::glossary();
                                let hit = gl.lookup_word(&word).cloned();
                                let mut open = true;
                                // The page's own window (layer 40, gui/layers.rs), beside the word.
                                crate::gui::layers::window(ui.ctx(), egui::Id::unique("library_define_popup"), RichText::new(humanity_core::i18n::t("library.definition")).strong(), crate::gui::layers::Layer::PageFloat)
                                    .collapsible(false)
                                    .resizable(false)
                                    .open(&mut open)
                                    .anchor(egui::Align2::CENTER_CENTER, [0.0, 0.0])
                                    .show_fitted(ui.ctx(), |ui| {
                                        ui.set_max_width(420.0);
                                        match hit {
                                            Some(e) => {
                                                ui.label(RichText::new(&e.term).size(theme.font_size_heading).strong().color(theme.accent()));
                                                if let Some(cat) = gl.category_name(&e.category) {
                                                    ui.label(RichText::new(cat).size(theme.font_size_small).color(theme.text_muted()));
                                                }
                                                ui.add_space(theme.spacing_xs);
                                                ui.label(RichText::new(&e.definition).size(theme.font_size_body).color(theme.text_primary()));
                                            }
                                            None => {
                                                let bare: String = word
                                                    .trim_matches(|c: char| !c.is_alphanumeric())
                                                    .to_string();
                                                ui.label(RichText::new(humanity_core::i18n::tf("library.not_in_dictionary", &[("word", &bare)]))
                                                    .size(theme.font_size_body)
                                                    .color(theme.text_primary()));
                                                ui.add_space(theme.spacing_xs);
                                                if crate::gui::widgets::Button::secondary(humanity_core::i18n::t("library.search_dictionary")).show(ui, theme) {
                                                    s.dict_query = bare;
                                                    s.sel = Sel::Dictionary;
                                                    s.define_popup = None;
                                                }
                                            }
                                        }
                                    });
                                if !open {
                                    s.define_popup = None;
                                }
                            }
                        }
                        Sel::Curriculum => {
                            // The syllabus as a reader sees it: what there is to
                            // learn, and honestly how far each subject has got.
                            // Showing the gaps is the point. A Library that only
                            // displays what it HAS cannot tell you what it is
                            // missing, and "how complete is this" was the
                            // question that started this whole arc.
                            let cur = &state.tools.curriculum;
                            let total = cur.topics.len();
                            let written = cur.topics.iter().filter(|t| t.status != "absent").count();
                            let graded = cur.topics.iter().filter(|t| t.status == "verified").count();
                            ui.label(
                                RichText::new(humanity_core::i18n::t("library.curriculum"))
                                    .size(theme.font_size_heading)
                                    .strong()
                                    .color(theme.text_primary()),
                            );
                            ui.label(
                                RichText::new(humanity_core::i18n::tf(
                                    "library.curriculum_counts",
                                    &[("topics", &total), ("subjects", &cur.subjects.len()), ("written", &written), ("checked", &graded)],
                                ))
                                .size(theme.font_size_small)
                                .color(theme.text_muted()),
                            );
                            ui.add_space(theme.spacing_xs);

                            let mut jump: Option<String> = None;
                            ui.horizontal_wrapped(|ui| {
                                for (label, key) in [
                                    (humanity_core::i18n::t("library.filter_everything"), ""),
                                    (humanity_core::i18n::t("library.filter_written"), "written"),
                                    (humanity_core::i18n::t("library.filter_absent"), "absent"),
                                    (humanity_core::i18n::t("library.filter_lethal"), "lethal"),
                                    (humanity_core::i18n::t("library.filter_locale"), "locale"),
                                ] {
                                    let on = s.cur_filter == key;
                                    if tag_chip(ui, theme, label, on) {
                                        s.cur_filter = if on { String::new() } else { key.to_string() };
                                    }
                                }
                            });
                            ui.separator();

                            let keep = |t: &crate::gui::CurriculumTopic| match s.cur_filter.as_str() {
                                "written" => t.status != "absent",
                                "absent" => t.status == "absent",
                                "lethal" => t.hazard == "lethal",
                                "locale" => t.locale_dependent,
                                _ => true,
                            };

                            crate::gui::widgets::fling::vertical(ui, "library_curriculum", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                                    for subj in cur.subjects.iter() {
                                        let topics: Vec<_> = cur
                                            .topics
                                            .iter()
                                            .filter(|t| t.subject == subj.id && keep(t))
                                            .collect();
                                        if topics.is_empty() {
                                            continue;
                                        }
                                        let done = topics.iter().filter(|t| t.status != "absent").count();
                                        egui::CollapsingHeader::new(
                                            RichText::new(format!(
                                                "{}   {}/{}",
                                                subj.title,
                                                done,
                                                topics.len()
                                            ))
                                            .size(theme.font_size_body)
                                            .strong()
                                            .color(theme.text_primary()),
                                        )
                                        .id_salt(("libsubj", subj.id.as_str()))
                                        .default_open(done > 0)
                                        .show(ui, |ui| {
                                            for t in topics {
                                                ui.horizontal_top(|ui| {
                                                    ui.add_space(theme.spacing_sm);
                                                    // Status first, because it is
                                                    // what the reader is asking.
                                                    let (mark, mc) = match t.status.as_str() {
                                                        "verified" => ("\u{2713}", theme.success()),
                                                        "sourced" => ("\u{00b7}", theme.accent()),
                                                        "stub" => ("\u{00b7}", theme.warning()),
                                                        _ => (" ", theme.text_muted()),
                                                    };
                                                    ui.label(RichText::new(mark).size(theme.font_size_body).color(mc));
                                                    ui.vertical(|ui| {
                                                        ui.set_max_width(ui.available_width());
                                                        let tcolor = if t.status == "absent" {
                                                            theme.text_muted()
                                                        } else {
                                                            theme.text_primary()
                                                        };
                                                        ui.horizontal_wrapped(|ui| {
                                                            ui.label(
                                                                RichText::new(&t.title)
                                                                    .size(theme.font_size_small)
                                                                    .strong()
                                                                    .color(tcolor),
                                                            );
                                                            if t.hazard == "lethal" {
                                                                ui.label(
                                                                    RichText::new(format!("\u{26a0} {}", humanity_core::i18n::t("library.hazard_lethal")))
                                                                        .size(theme.font_size_small)
                                                                        .color(theme.danger()),
                                                                );
                                                            } else if t.hazard == "serious" {
                                                                ui.label(
                                                                    RichText::new(format!("\u{26a0} {}", humanity_core::i18n::t("library.hazard_serious")))
                                                                        .size(theme.font_size_small)
                                                                        .color(theme.warning()),
                                                                );
                                                            }
                                                            if t.locale_dependent {
                                                                ui.label(
                                                                    RichText::new(humanity_core::i18n::t("library.locale_dependent"))
                                                                        .size(theme.font_size_small)
                                                                        .color(theme.text_muted()),
                                                                );
                                                            }
                                                        });
                                                        if !t.summary.is_empty() {
                                                            ui.label(
                                                                RichText::new(&t.summary)
                                                                    .size(theme.font_size_small)
                                                                    .color(theme.text_secondary()),
                                                            );
                                                        }
                                                        // The link that makes this
                                                        // a map rather than a list.
                                                        for slug in t.reading.iter() {
                                                            if ui
                                                                .add(
                                                                    Label::new(
                                                                        RichText::new(humanity_core::i18n::tf("library.read", &[("document", slug)]))
                                                                            .size(theme.font_size_small)
                                                                            .underline()
                                                                            .color(theme.accent()),
                                                                    )
                                                                    .sense(Sense::click()),
                                                                )
                                                                .on_hover_cursor(CursorIcon::PointingHand)
                                                                .clicked()
                                                            {
                                                                jump = Some(format!("/library#{slug}"));
                                                            }
                                                        }
                                                    });
                                                });
                                                ui.add_space(theme.spacing_xs);
                                            }
                                        });
                                    }
                                });
                            if jump.is_some() {
                                nav_request = jump;
                            }
                        }
                        Sel::Dictionary => {
                            let gl = crate::gui::glossary::glossary();
                            ui.horizontal(|ui| {
                                ui.add(
                                    TextEdit::singleline(&mut s.dict_query)
                                        .hint_text(humanity_core::i18n::t("library.dict_placeholder"))
                                        .desired_width(320.0),
                                );
                                if !s.dict_query.is_empty() && ui.button(humanity_core::i18n::t("library.dict_clear")).clicked() {
                                    s.dict_query.clear();
                                }
                                ui.label(
                                    RichText::new(humanity_core::i18n::tf("library.dict_terms", &[("n", &gl.len())]))
                                        .size(theme.font_size_small)
                                        .color(theme.text_muted()),
                                );
                            });
                            ui.add_space(theme.spacing_xs);
                            ui.horizontal_wrapped(|ui| {
                                if tag_chip(ui, theme, humanity_core::i18n::t("library.dict_all"), s.dict_cat.is_none()) {
                                    s.dict_cat = None;
                                }
                                for id in gl.category_ids() {
                                    let name = gl.category_name(id).unwrap_or(id);
                                    let active = s.dict_cat.as_deref() == Some(id);
                                    if tag_chip(ui, theme, name, active) {
                                        s.dict_cat = if active { None } else { Some(id.to_string()) };
                                    }
                                }
                            });
                            ui.separator();

                            let q = s.dict_query.trim().to_lowercase();
                            crate::gui::widgets::fling::vertical(ui, "library_dict", reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                                let mut shown = 0usize;
                                for e in gl.entries_sorted() {
                                    if let Some(cat) = &s.dict_cat {
                                        if &e.category != cat {
                                            continue;
                                        }
                                    }
                                    if !q.is_empty()
                                        && !e.term.to_lowercase().contains(&q)
                                        && !e.definition.to_lowercase().contains(&q)
                                    {
                                        continue;
                                    }
                                    shown += 1;
                                    Frame::NONE
                                        .fill(theme.bg_card())
                                        .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
                                        .stroke(Stroke::new(1.0_f32, theme.border()))
                                        .inner_margin(egui::Margin::symmetric(14, 10))
                                        .show(ui, |ui| {
                                            ui.set_width(ui.available_width());
                                            ui.label(RichText::new(&e.term).size(theme.font_size_body).strong().color(theme.text_primary()));
                                            if let Some(cat) = gl.category_name(&e.category) {
                                                ui.label(RichText::new(cat).size(theme.font_size_small).color(theme.accent()));
                                            }
                                            ui.label(RichText::new(&e.definition).size(theme.font_size_small).color(theme.text_secondary()));
                                        });
                                    ui.add_space(8.0);
                                }
                                if shown == 0 {
                                    ui.label(
                                        RichText::new(humanity_core::i18n::t("library.dict_no_matches"))
                                            .size(theme.font_size_small)
                                            .color(theme.text_muted()),
                                    );
                                }
                            });
                        }
                    });
                }); }
            });

            // ── Follow a cross-reference ──
            // `/library#some-slug` is the Library's own deep-link grammar, the
            // same one the web client uses, so one link form works in both. An
            // external http link is left alone: opening a browser from here is a
            // separate decision and is not what these links are for.
            if let Some(target) = nav_request {
                if let Some(frag) = target.strip_prefix("/library#") {
                    // `/library#<doc>` opens a document; `/library#<doc>/<heading>`
                    // opens it at a section. The second form is what lets one
                    // document link into the middle of another, rather than
                    // dropping the reader at the top and leaving them to hunt.
                    let (slug, anchor) = match frag.split_once('/') {
                        Some((d, h)) => (d, Some(h.to_string())),
                        None => (frag, None),
                    };
                    // Two reserved fragments that are views rather than
                    // documents, so a document can send a reader to the map or
                    // to the words without either becoming a fake .md file.
                    if slug == CURRICULUM_PLACE {
                        lib_state(|s| s.sel = Sel::Curriculum);
                        return;
                    }
                    if slug == "dictionary" {
                        lib_state(|s| s.sel = Sel::Dictionary);
                        return;
                    }
                    // The catalog's places: `things`, `things/<list>`, `thing/<list>/<id>`.
                    if things_view::open_place(frag) {
                        lib_state(|s| s.sel = Sel::Things);
                        return;
                    }
                    let found = state.tools.library.iter().enumerate().find_map(|(si, sec)| {
                        sec.categories.iter().enumerate().find_map(|(ci, c)| {
                            c.entries.iter().position(|e| e.slug == slug
                                )
                                .map(|ei| Sel::Doc(si, ci, ei))
                        })
                    });
                    if let Some(next) = found {
                        lib_state(|s| {
                            s.sel = next;
                            if anchor.is_some() {
                                s.scroll_to = anchor;
                            }
                        });
                    }
                }
            }
        }));
    if want_back {
        state.back();
    }
    if guide_read.is_some() {
        state.player.practice.guide_read = guide_read;
    }
    // A pick on the shelves of a phone opens the reader to show it.
    if pane == Some(0) && lib_state(|s| s.sel != sel_before) {
        crate::gui::widgets::one_pane::show_pane(ctx, "library", 1);
    }
}

/// The rail's width beside the reader.
const RAIL_W: f32 = 250.0;

/// The page's two panes on a phone: the shelves (the rail) and the reader.
const LIBRARY_PANES: [crate::gui::widgets::one_pane::Pane; 2] = [
    crate::gui::widgets::one_pane::Pane { word: "library.pane_shelves", hint: "library.pane_shelves_hint" },
    crate::gui::widgets::one_pane::Pane { word: "library.pane_reading", hint: "library.pane_reading_hint" },
];

/// Whether the open document `slug` has just been read to its end (skills rung 2, 2026-11-15,
/// docs/design/skills.md section 3, "Help"): its end (`end`, a mark under the last line) is on
/// screen and it has been open at least as long as `reading` asks for its words, so scrolling
/// straight to the bottom is not reading it. True once per opening; the engine hands the slug to
/// the skills, which start a guide's bonus where it is the guide for the reader's stage.
fn note_read(ui: &egui::Ui, s: &mut LibState, slug: &str, body: &str, reading: Option<&humanity_systems::skills::quality::Reading>, end: egui::Rect) -> bool {
    let now = ui.input(|i| i.time);
    if s.opened.as_ref().is_none_or(|(open, _)| open != slug) {
        s.opened = Some((slug.to_string(), now));
        s.read_noted = false;
    }
    let (Some(reading), Some((_, since))) = (reading, &s.opened) else { return false };
    if s.read_noted || !ui.is_rect_visible(end) {
        return false;
    }
    if ((now - since) as f32) < reading.seconds_for(humanity_core::text::word_count(body)) {
        return false;
    }
    s.read_noted = true;
    true
}

/// A clickable tag-filter chip. Returns true when clicked this frame.
/// Which section of `body` the first match for `q` (already lowercased) falls
/// in: the last heading before the matching line.
///
/// The heading list comes from `markdown::headings`, the same call the Contents
/// outline and the renderer's anchors use, so all three agree about which
/// headings exist and what each one's slug is. Deriving it here a second time
/// would be a slug that drifts the moment a document repeats a heading name.
///
/// Matching walks LINES rather than a byte offset into `body.to_lowercase()`,
/// because lowercasing can change a string's byte length and the offset would
/// then point a few bytes off.
fn heading_for_match(body: &str, q: &str) -> Option<markdown::Heading> {
    let heads = markdown::headings(body);
    if heads.is_empty() {
        return None;
    }
    for (n, line) in body.lines().enumerate() {
        let t = line.trim();
        if t.to_lowercase().contains(q) {
            return heads.iter().rev().find(|h| h.line < n).cloned();
        }
    }
    None
}

/// One entry in the Library rail.
///
/// The open entry takes the same "channeling" colour as the active nav button,
/// in whatever style the player picked in Settings (RGB cycle, solid, pulse or
/// off, and the master animations switch), with a bar of that colour on its
/// left edge, so it is easy to find in a long tree. It replaced egui's filled
/// selection, a static accent block that was easy to lose (operator,
/// 2026-09-25). Mirrors `.lib-doc.active` in web/pages/library.html.
///
/// Three details, each from review (2026-09-25):
/// - The TEXT is the channeling colour mixed 40% toward the theme's text
///   colour. The raw cycle passes through pure blue, 2.6:1 on the black panel,
///   and PULSE dims the accent to 2.0:1; mixed, the worst case is about 5:1.
///   The bar keeps the full colour (a non-text indicator needs only 3:1).
/// - A faint tint of the same colour sits behind the row, so with animations
///   off (a static accent) the entry cannot be mistaken for a category header,
///   which is also drawn in the accent.
/// - The caller reveals the entry once when the selection changes from
///   outside the rail (see `LibState::revealed`).
fn rail_entry(ui: &mut egui::Ui, theme: &Theme, text: &str, selected: bool, strong: bool) -> egui::Response {
    if !selected {
        let mut rich = RichText::new(text).color(theme.text_primary());
        if strong {
            rich = rich.strong();
        }
        return ui.selectable_label(false, rich);
    }
    let time = ui.ctx().input(|i| i.time) as f32;
    let chan = crate::gui::pages::escape_menu::channeling_color(theme, time, false, theme.accent());
    if theme.animations_enabled {
        ui.ctx().request_repaint();
    }
    // Reserve the background slot first so the tint is painted UNDER the label.
    let tint_slot = ui.painter().add(egui::Shape::Noop);
    let resp = ui.selectable_label(false, RichText::new(text).color(mix(chan, theme.text_primary(), 0.4)).strong());
    let r = resp.rect;
    ui.painter().set(tint_slot, egui::Shape::rect_filled(r, egui::CornerRadius::same(4), chan.gamma_multiply(0.12)));
    let bar = egui::Rect::from_min_max(r.left_top(), egui::pos2(r.left() + 3.0, r.bottom()));
    ui.painter().rect_filled(bar, egui::CornerRadius::ZERO, chan);
    resp
}

/// Mix `a` toward `b` by `t` (0 = all `a`, 1 = all `b`), channel by channel.
fn mix(a: egui::Color32, b: egui::Color32, t: f32) -> egui::Color32 {
    let l = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    egui::Color32::from_rgb(l(a.r(), b.r()), l(a.g(), b.g()), l(a.b(), b.b()))
}

fn tag_chip(ui: &mut egui::Ui, theme: &Theme, label: &str, active: bool) -> bool {
    tag_chip_resp(ui, theme, label, active).clicked()
}

/// The chip itself, returning its response so a caller can add a hover note
/// (the order chips explain what Suggested means).
fn tag_chip_resp(ui: &mut egui::Ui, theme: &Theme, label: &str, active: bool) -> egui::Response {
    let (fill, text) = if active {
        (theme.accent(), theme.bg_primary())
    } else {
        (theme.bg_card(), theme.text_secondary())
    };
    // Measured first and allocated whole, so a wrapping row moves a chip that does not fit to the
    // next line. A frame around a label squeezed its words into a column one letter wide instead,
    // and on a phone the row grew taller than the screen (2026-12-08).
    let galley = ui.painter().layout_no_wrap(label.to_string(), egui::FontId::proportional(theme.font_size_small), text);
    let margin = Vec2::new(11.0, 4.0);
    let (rect, resp) = ui.allocate_exact_size(galley.size() + margin * 2.0, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        painter.rect(rect, egui::CornerRadius::same(10), fill, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
        painter.galley(rect.min + margin, galley, text);
    }
    resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, label));
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    ui.add_space(4.0);
    resp
}

/// One shelf as the rail draws it: the category's index within its section and
/// its documents' indices, both into the library AS LOADED. Sorting never
/// renumbers anything, so `Sel::Doc`, the folds and the Next footer keep
/// addressing the catalog.
#[derive(Debug, PartialEq)]
struct Shelf {
    ci: usize,
    docs: Vec<usize>,
}

/// The rail's order, one list of shelves per section. Sections keep the
/// manifest's order either way. A to Z (`suggested == false`, the default)
/// sorts the shelves within each section by name and the documents on each
/// shelf by title, using `title_sort_key`; Suggested keeps the catalog's own
/// order, which is the learning path. Mirrors `railOrder` in
/// web/pages/library-order.js, which must order the same manifest identically.
fn rail_order(library: &[crate::gui::LibrarySection], suggested: bool) -> Vec<Vec<Shelf>> {
    library
        .iter()
        .map(|sec| {
            let names: Vec<&str> = sec.categories.iter().map(|c| c.name.as_str()).collect();
            order_by_title(&names, suggested)
                .into_iter()
                .map(|ci| {
                    let titles: Vec<&str> = sec.categories[ci].entries.iter().map(|e| e.title.as_str()).collect();
                    Shelf { ci, docs: order_by_title(&titles, suggested) }
                })
                .collect()
        })
        .collect()
}

/// Indices of `titles` in display order: as given when `suggested`, else A to
/// Z by `title_sort_key`, ties broken by the whole title lowercased and then by
/// position, so the order never depends on the sort algorithm.
fn order_by_title(titles: &[&str], suggested: bool) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..titles.len()).collect();
    if !suggested {
        idx.sort_by_cached_key(|&i| (title_sort_key(titles[i]), titles[i].trim().to_lowercase(), i));
    }
    idx
}

/// The key a title sorts by: lowercased, with a leading "The ", "A " or "An "
/// set aside, so "The Climate Where You Live" files under C. Only for sorting:
/// titles are shown as written. Compared as plain strings (code point order),
/// never by locale, so both clients agree.
fn title_sort_key(title: &str) -> String {
    let t = title.trim().to_lowercase();
    for article in ["the ", "a ", "an "] {
        if let Some(rest) = t.strip_prefix(article) {
            return rest.trim_start().to_string();
        }
    }
    t
}

// Where the Library opens, and its views' places (2026-12-20).
#[cfg(test)]
#[path = "library_tests.rs"]
mod default_tests;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::{LibraryCategory, LibraryEntry, LibrarySection};

    fn sec(name: &str, cats: &[(&str, &[&str])]) -> LibrarySection {
        LibrarySection {
            name: name.to_string(),
            categories: cats
                .iter()
                .map(|(n, docs)| LibraryCategory {
                    name: n.to_string(),
                    entries: docs
                        .iter()
                        .map(|t| LibraryEntry {
                            title: t.to_string(),
                            slug: t.to_lowercase().replace(' ', "-"),
                            body: String::new(),
                            tags: Vec::new(),
                        })
                        .collect(),
                })
                .collect(),
        }
    }

    /// The titles in the order the rail would draw them, section by section.
    fn drawn(lib: &[LibrarySection], suggested: bool) -> Vec<(String, Vec<(String, Vec<String>)>)> {
        rail_order(lib, suggested)
            .into_iter()
            .enumerate()
            .map(|(si, shelves)| {
                let s = &lib[si];
                let shelves = shelves
                    .into_iter()
                    .map(|sh| {
                        let c = &s.categories[sh.ci];
                        (c.name.clone(), sh.docs.iter().map(|&d| c.entries[d].title.clone()).collect())
                    })
                    .collect();
                (s.name.clone(), shelves)
            })
            .collect()
    }

    fn sample() -> Vec<LibrarySection> {
        vec![
            sec(
                "Learn",
                &[
                    ("Where You Are", &["Why Seasons Happen", "The Climate Where You Live", "an Ecosystem", "Reading the Tide"]),
                    ("Grow Food", &["Your First Tomato", "Starting Seeds", "A Bed of Soil", "apples"]),
                    ("The Accord", &["Preamble"]),
                ],
            ),
            sec("Build", &[("Zebra Shelf", &["only"]), ("Alpha Shelf", &["Theory", "Then", "Anchors", "The"])]),
        ]
    }

    #[test]
    fn title_key_sets_aside_a_leading_article_and_ignores_case() {
        assert_eq!(title_sort_key("The Climate Where You Live"), "climate where you live");
        assert_eq!(title_sort_key("A Bed of Soil"), "bed of soil");
        assert_eq!(title_sort_key("an Ecosystem"), "ecosystem");
        assert_eq!(title_sort_key("  THE   Accord "), "accord");
        // Only a whole word: these keep their first letters.
        assert_eq!(title_sort_key("Theory"), "theory");
        assert_eq!(title_sort_key("Anchors"), "anchors");
        assert_eq!(title_sort_key("The"), "the");
    }

    #[test]
    fn a_to_z_sorts_shelves_and_documents_and_keeps_sections_in_place() {
        let got = drawn(&sample(), false);
        let names: Vec<&str> = got.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(names, ["Learn", "Build"], "sections keep the manifest's order");

        let learn: Vec<&str> = got[0].1.iter().map(|(n, _)| n.as_str()).collect();
        // "The Accord" files under A.
        assert_eq!(learn, ["The Accord", "Grow Food", "Where You Are"]);
        assert_eq!(got[0].1[1].1, ["apples", "A Bed of Soil", "Starting Seeds", "Your First Tomato"]);
        assert_eq!(
            got[0].1[2].1,
            ["The Climate Where You Live", "an Ecosystem", "Reading the Tide", "Why Seasons Happen"]
        );

        let build: Vec<&str> = got[1].1.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(build, ["Alpha Shelf", "Zebra Shelf"]);
        assert_eq!(got[1].1[0].1, ["Anchors", "The", "Then", "Theory"]);
    }

    #[test]
    fn suggested_is_the_catalog_order() {
        let lib = sample();
        let got = rail_order(&lib, true);
        for (si, shelves) in got.iter().enumerate() {
            let want: Vec<Shelf> = (0..lib[si].categories.len())
                .map(|ci| Shelf { ci, docs: (0..lib[si].categories[ci].entries.len()).collect() })
                .collect();
            assert_eq!(shelves, &want);
        }
    }

    #[test]
    fn sorting_keeps_the_original_indices() {
        // A to Z draws "Grow Food" (catalog index 1) before "Where You Are"
        // (index 0), and must still say so, or a click would open the wrong
        // document.
        let got = rail_order(&sample(), false);
        assert_eq!(got[0][1].ci, 1);
        assert_eq!(got[0][1].docs, [3, 2, 1, 0]);
    }

    /// A row of tag chips narrower than its chips: a chip that does not fit moves whole to the next
    /// line, its words on one line. On a phone the Library squeezed "Materials" into a column one
    /// letter wide, taller than the screen, and the reader went below it (2026-12-08).
    #[test]
    fn a_tag_chip_that_does_not_fit_moves_whole_to_the_next_line() {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let width = 360.0;
        let mut chips: Vec<(String, egui::Rect)> = Vec::new();
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(width, 800.0))), ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.label("Domain");
                        for w in ["Food", "Water", "Power", "Making and repair", "Materials", "Governance", "Health and first aid"] {
                            chips.push((w.to_string(), tag_chip_resp(ui, &theme, w, false).rect));
                        }
                    });
                });
            });
        });
        let line = ctx.fonts_mut(|f| f.row_height(&egui::FontId::proportional(theme.font_size_small)));
        for (w, r) in &chips {
            assert!(r.height() < line * 2.0, "\"{w}\" is drawn on one line ({line} high): {r:?}");
            assert!(r.right() <= width, "\"{w}\" stays inside the window: {r:?}");
        }
        assert!(chips.iter().any(|(_, r)| r.top() > chips[0].1.top()), "the row wraps: {chips:?}");
    }
}
