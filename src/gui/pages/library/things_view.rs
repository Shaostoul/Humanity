//! The Library's catalog of things: the list and its three views (docs/design/library-catalog.md,
//! rung 1, 2026-12-08). The operator: "Maybe a way to view each list as a tiled list, detailed
//! list, spreadsheet, etc."
//!
//! One toolbar for all three (the search, real or made up, the lists by shelf, the kinds within
//! a list, the order), then CARDS (a tile each), a LIST (a row each with its sentence and its main
//! numbers) or a TABLE (the list's columns with their units, a click on a heading sorting by it).
//! All three draw [`Things::visible`] for the same query and nothing else, so they show the same
//! things in the same order (`things_view_tests.rs` proves it by reading back what each drew).
//! Every row is the same height, so only the rows on screen are drawn: a list of thousands costs
//! what a screenful costs. A click opens the thing's entry (things_entry.rs).
//!
//! The web twin is web/pages/library-things.js, reading the same data/things/ files.

use std::cell::RefCell;

use egui::{Align, Color32, Layout, Pos2, Rect, RichText, Sense, Stroke, TextEdit, Ui, UiBuilder, Vec2};
use humanity_core::i18n::{has, t, t_dyn, t_marked, tf, tn};

use super::things::{value_word, Column, Kind, Query, Ref, SortBy, Things};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, data_table, view_toggle, Hint};

/// How the list is shown.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum View {
    /// A tile each.
    #[default]
    Cards,
    /// A row each: its name and kind, its sentence, its main numbers.
    List,
    /// A spreadsheet: the list's columns, sortable.
    Table,
}

impl View {
    const ALL: [View; 3] = [View::Cards, View::List, View::Table];
}

/// What the Library does for the catalog after the frame.
pub enum Act {
    /// Open the Dictionary on this word.
    Dictionary(String),
}

pub(super) struct State {
    // reuse: data read once per run (and again on "Read the files again"), not a copy kept of
    // something that changes under it; a new reading is a new generation.
    pub(super) catalog: Things,
    /// The language it was read in: another one reads it again.
    language: &'static str,
    pub(super) query: Query,
    pub(super) view: View,
    /// The open entry: its list's id and its key.
    pub(super) open: Option<(String, String)>,
    // reuse: site: the visible order, kept while the catalog's reading and the query are unchanged;
    // with reuse off (Dev > Performance, HUMANITY_NO_REUSE=1) it is worked out on every frame.
    kept_order: Option<((u64, Query), Vec<Ref>)>,
    /// Scroll the list back to its top on the next frame (a new list, kind or search).
    to_top: bool,
}

thread_local! {
    static STATE: RefCell<State> = RefCell::new(State {
        catalog: Things::default(),
        language: "en",
        query: Query::default(),
        view: View::Cards,
        open: None,
        kept_order: None,
        to_top: false,
    });
}

pub(super) fn with<R>(f: impl FnOnce(&mut State) -> R) -> R {
    STATE.with(|s| f(&mut s.borrow_mut()))
}

/// Read the catalog from the data folder if nothing has been read yet this run, or it was read in
/// another language than the one in use now.
fn ensure_read(s: &mut State) {
    let language = humanity_core::i18n::language();
    if !s.catalog.read || s.language != language {
        s.catalog = Things::from_dir(&humanity_core::storage::data_dir());
        s.language = language;
        s.kept_order = None;
    }
}

/// Use this catalog instead of reading the data folder (the tests and the snapshots).
pub fn use_catalog(things: Things) {
    with(|s| {
        s.catalog = things;
        s.language = humanity_core::i18n::language();
        s.kept_order = None;
        s.open = None;
        s.query = Query::default();
    });
}

/// Show the list this way (the snapshots).
pub fn set_view(view: View) {
    with(|s| s.view = view);
}

/// Search for these words (the snapshots and the tests).
pub fn set_search(text: &str) {
    with(|s| s.query.text = text.to_string());
}

/// The place the catalog shows, for the app's history and the deep links (`/library#things`,
/// `/library#things/<list>`, `/library#thing/<list>/<id>`, the website's grammar too).
pub fn place() -> String {
    with(|s| match (&s.open, s.query.category) {
        (Some((c, k)), _) => format!("thing/{c}/{k}"),
        (None, Some(ci)) => s.catalog.categories.get(ci).map_or_else(|| "things".to_string(), |c| format!("things/{}", c.id)),
        (None, None) => "things".to_string(),
    })
}

/// Open a place [`place`] named. False when `frag` is not one of the catalog's.
pub fn open_place(frag: &str) -> bool {
    let mut parts = frag.split('/');
    match (parts.next(), parts.next(), parts.next()) {
        (Some("things"), list, None) => {
            with(|s| {
                ensure_read(s);
                s.open = None;
                s.query.category = list.and_then(|l| s.catalog.category(l));
                s.query.group = None;
            });
            true
        }
        (Some("thing"), Some(list), Some(key)) => {
            with(|s| s.open = Some((list.to_string(), key.to_string())));
            true
        }
        _ => false,
    }
}

/// A list's name: things.cat.<id>, else its id.
pub(super) fn cat_word(id: &str) -> &'static str {
    let key = format!("things.cat.{id}");
    if has(&key) {
        t_dyn(&key)
    } else {
        t_dyn(id)
    }
}

/// A column's words: things.field.<list>.<field>, else things.field.<field>, else the column's
/// own name in the file.
pub(super) fn field_word(cat: &str, field: &str) -> &'static str {
    let own = format!("things.field.{cat}.{field}");
    if has(&own) {
        return t_dyn(&own);
    }
    let shared = format!("things.field.{field}");
    if has(&shared) {
        t_dyn(&shared)
    } else {
        t_dyn(field)
    }
}

/// The key of a column's hint, when the words have one.
pub(super) fn field_hint(cat: &str, field: &str) -> Option<String> {
    [format!("things.field.{cat}.{field}_hint"), format!("things.field.{field}_hint")].into_iter().find(|k| has(k))
}

/// A column's heading with its unit: "Weight (kg)".
fn heading(cat: &str, col: &Column) -> String {
    if col.unit.is_empty() {
        field_word(cat, &col.field).to_string()
    } else {
        tf("things.with_unit", &[("label", &field_word(cat, &col.field)), ("unit", &col.unit)])
    }
}

/// A cell as words: a link's names (its id where no list holds it), a list's words, a flag's yes
/// or no, an id's words (`value_word`), else the cell as the file writes it (never reformatted: these
/// are the data's numbers).
pub(super) fn cell_words(things: &Things, r: Ref, col: &Column) -> String {
    let cell = things.cell(r, &col.field);
    match col.kind {
        Kind::Link => things.links(r, col).into_iter().map(|(id, to)| to.map_or(id, |to| things.thing(to).name.clone())).collect::<Vec<_>>().join(t("common.list_separator")),
        Kind::List => col.values(cell).iter().map(|v| value_word(&col.field, v)).collect::<Vec<_>>().join(t("common.list_separator")),
        Kind::Flag => match cell.trim() {
            "true" => t("things.yes").to_string(),
            "false" => t("things.no").to_string(),
            other => other.to_string(),
        },
        Kind::Text => value_word(&col.field, cell.trim()),
        Kind::Number => cell.trim().to_string(),
    }
}

/// "Label: value unit" for a tile or a list row, None when the cell is empty.
fn fact(things: &Things, r: Ref, col: &Column) -> Option<String> {
    let words = cell_words(things, r, col);
    if words.is_empty() {
        return None;
    }
    let cat = &things.categories[r.cat].id;
    let value = if col.unit.is_empty() || col.kind != Kind::Number { words } else { format!("{words} {}", col.unit) };
    Some(tf("things.fact", &[("label", &field_word(cat, &col.field)), ("value", &value)]))
}

/// A thing's kind within its list and its narrower kind, as words; what it has none of is left out.
pub(super) fn kind_words(things: &Things, r: Ref) -> Vec<String> {
    let (cat, t_) = (&things.categories[r.cat], things.thing(r));
    [(&cat.group, &t_.group), (&cat.sub, &t_.sub)].into_iter().filter(|(_, k)| !k.is_empty()).map(|(field, k)| value_word(field, k)).collect()
}

/// "Plants  ·  Vegetable": a thing's list and kind on one line.
fn where_line(things: &Things, r: Ref, with_list: bool) -> String {
    let t_ = things.thing(r);
    let mut parts: Vec<String> = Vec::new();
    if with_list {
        parts.push(cat_word(&things.categories[r.cat].id).to_string());
    }
    parts.extend(kind_words(things, r));
    parts.join("  \u{00b7}  ")
}

/// The main columns of the thing's list that have a value, up to `n`, as facts.
fn facts(things: &Things, r: Ref, n: usize) -> Vec<String> {
    let cat = &things.categories[r.cat];
    cat.table_columns()
        .filter(|c| c.field != cat.group && c.field != cat.sub)
        .filter_map(|c| fact(things, r, c))
        .take(n)
        .collect()
}

/// Draw the catalog. Returns what the Library must do after the frame.
pub(super) fn draw(ui: &mut Ui, theme: &Theme, reduce: bool) -> Option<Act> {
    with(|s| {
        ensure_read(s);
        if let Some((c, k)) = s.open.clone() {
            if let Some(r) = s.catalog.find(&c, &k) {
                return super::things_entry::draw(ui, theme, reduce, s, r);
            }
            // An entry the data no longer has (a reading after an edit): back to the list.
            s.open = None;
        }
        list(ui, theme, reduce, s);
        None
    })
}

/// The order the views draw, kept while nothing it depends on changed.
fn order(s: &mut State) -> Vec<Ref> {
    let key = (s.catalog.generation, s.query.clone());
    if !humanity_core::reuse::keeps(s.kept_order.as_ref().map(|k| &k.0), &key, humanity_core::reuse::enabled()) {
        let order = s.catalog.visible(&s.query);
        s.kept_order = Some((key, order));
    }
    s.kept_order.as_ref().map(|k| k.1.clone()).unwrap_or_default()
}

fn list(ui: &mut Ui, theme: &Theme, reduce: bool, s: &mut State) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("things.title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
        if widgets::Button::secondary(t("things.reload")).hint("things.reload_hint").show(ui, theme) {
            s.catalog = Things::from_dir(&humanity_core::storage::data_dir());
            s.kept_order = None;
        }
    });
    widgets::glossary_words(ui, theme, t_marked("things.intro"), theme.font_size_small, theme.text_muted());
    ui.add_space(theme.spacing_xs);

    let before = s.query.clone();
    ui.add(TextEdit::singleline(&mut s.query.text).hint_text(t("things.search")).desired_width(ui.available_width().min(420.0))).hint("things.search_hint");

    // Real things, or the things made up for the game: never both in one list (the Library shows
    // what is made up only where it says so, docs/design/respawn-and-revival.md 4.4).
    ui.horizontal_wrapped(|ui| {
        for (made_up, word, hint) in [(false, "things.real", "things.real_hint"), (true, "things.made_up", "things.made_up_hint")] {
            let on = s.query.made_up == made_up;
            if super::tag_chip_resp(ui, theme, t(word), on).hint(hint).clicked() && !on {
                s.query.made_up = made_up;
                s.query.group = None;
            }
        }
    });

    // The lists, a row of buttons per shelf; "All" first.
    let made_up = s.query.made_up;
    let total = s.catalog.count_all(made_up);
    let mut shelves: Vec<&str> = Vec::new();
    for c in s.catalog.categories.iter().filter(|c| c.listed) {
        if !shelves.contains(&c.shelf.as_str()) {
            shelves.push(c.shelf.as_str());
        }
    }
    let mut pick: Option<Option<usize>> = None;
    ui.horizontal_wrapped(|ui| {
        let all = tf("things.cat_count", &[("name", &t("things.all")), ("n", &total)]);
        if super::tag_chip_resp(ui, theme, &all, s.query.category.is_none()).hint("things.all_hint").clicked() {
            pick = Some(None);
        }
    });
    for shelf in shelves {
        ui.horizontal_wrapped(|ui| {
            let key = format!("things.shelf.{shelf}");
            ui.label(RichText::new(if has(&key) { t_dyn(&key) } else { t_dyn(shelf) }).size(theme.font_size_small).color(theme.text_muted()));
            for (ci, c) in s.catalog.categories.iter().enumerate().filter(|(_, c)| c.listed && c.shelf == shelf) {
                let n = s.catalog.count(ci, made_up);
                if n == 0 && c.problem.is_none() {
                    continue;
                }
                let on = s.query.category == Some(ci);
                let label = tf("things.cat_count", &[("name", &cat_word(&c.id)), ("n", &n)]);
                let hint = format!("things.cat.{}_hint", c.id);
                let resp = super::tag_chip_resp(ui, theme, &label, on);
                let resp = if has(&hint) { resp.hint_dyn(&hint) } else { resp.hint("things.cat_hint") };
                if resp.clicked() {
                    pick = Some(if on { None } else { Some(ci) });
                }
            }
        });
    }
    if let Some(c) = pick {
        if s.query.category != c {
            s.query.category = c;
            s.query.group = None;
            // A column of one list means nothing in another.
            if matches!(s.query.sort, SortBy::Field(_)) || (c.is_some() && matches!(s.query.sort, SortBy::List | SortBy::Kind)) {
                s.query.sort = SortBy::Best;
                s.query.descending = false;
            }
        }
    }

    // The kinds within the chosen list.
    if let Some(ci) = s.query.category {
        let groups = s.catalog.groups(ci, made_up);
        if groups.len() > 1 {
            ui.horizontal_wrapped(|ui| {
                if super::tag_chip_resp(ui, theme, t("things.every_kind"), s.query.group.is_none()).hint("things.every_kind_hint").clicked() {
                    s.query.group = None;
                }
                for (g, n) in &groups {
                    let on = s.query.group.as_deref() == Some(g.as_str());
                    let label = tf("things.cat_count", &[("name", &value_word(&s.catalog.categories[ci].group, g)), ("n", n)]);
                    if super::tag_chip_resp(ui, theme, &label, on).hint("things.kind_hint").clicked() {
                        s.query.group = if on { None } else { Some(g.clone()) };
                    }
                }
            });
        }
    }

    // The view and the order.
    let order_now = order(s);
    ui.horizontal_wrapped(|ui| {
        let choices = [
            view_toggle::Choice { word: t("things.view_cards"), hint: "things.view_cards_hint", picture: view_toggle::Picture::Cards },
            view_toggle::Choice { word: t("things.view_list"), hint: "things.view_list_hint", picture: view_toggle::Picture::List },
            view_toggle::Choice { word: t("things.view_table"), hint: "things.view_table_hint", picture: view_toggle::Picture::Table },
        ];
        let mut chosen = View::ALL.iter().position(|v| *v == s.view).unwrap_or(0);
        if view_toggle::show_choices(ui, theme, "things_view", &choices, &mut chosen) {
            s.view = View::ALL[chosen];
        }
        if s.view != View::Table {
            sort_menu(ui, theme, s);
        }
        ui.label(RichText::new(tn("things.count", order_now.len() as i64, &[])).size(theme.font_size_small).color(theme.text_muted()));
    });
    problems(ui, theme, &s.catalog);
    ui.add_space(theme.spacing_xs);

    if s.query != before {
        s.to_top = true;
    }
    let to_top = std::mem::take(&mut s.to_top);
    if order_now.is_empty() {
        ui.label(RichText::new(t("things.empty")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    }
    let clicked = match s.view {
        View::Cards => tiles(ui, theme, reduce, &s.catalog, &order_now, to_top),
        View::List => rows(ui, theme, reduce, &s.catalog, &order_now, s.query.category.is_none(), to_top),
        View::Table => table(ui, theme, reduce, s, &order_now, to_top),
    };
    if let Some(r) = clicked {
        let t_ = s.catalog.thing(r);
        s.open = Some((s.catalog.categories[r.cat].id.clone(), t_.key.clone()));
    }
}

/// The order's drop-down, for the cards and the list (the table sorts by a click on a heading).
fn sort_menu(ui: &mut Ui, theme: &Theme, s: &mut State) {
    let mut options: Vec<(SortBy, String)> = vec![(SortBy::Best, t("things.sort_best").to_string()), (SortBy::Name, t("things.sort_name").to_string())];
    match s.query.category {
        None => {
            options.push((SortBy::List, t("things.sort_list").to_string()));
            options.push((SortBy::Kind, t("things.sort_kind").to_string()));
        }
        Some(ci) => {
            let cat = &s.catalog.categories[ci];
            for c in cat.table_columns() {
                options.push((SortBy::Field(c.field.clone()), field_word(&cat.id, &c.field).to_string()));
            }
        }
    }
    let current = options.iter().find(|(o, _)| *o == s.query.sort).map(|(_, w)| w.clone()).unwrap_or_default();
    let label = tf("things.sort_by", &[("by", &current)]);
    egui::ComboBox::from_id_salt("things_sort")
        .selected_text(RichText::new(label).size(theme.font_size_small))
        .show_ui(ui, |ui| {
            for (o, w) in &options {
                if ui.selectable_label(*o == s.query.sort, w.as_str()).hint("things.sort_pick_hint").clicked() {
                    s.query.sort = o.clone();
                }
            }
        })
        .response
        .hint("things.sort_hint");
    let dir = if s.query.descending { t("things.descending") } else { t("things.ascending") };
    if widgets::Button::ghost(dir).hint("things.direction_hint").show(ui, theme) {
        s.query.descending = !s.query.descending;
    }
}

/// The lines saying which files could not be read, folded under one line.
fn problems(ui: &mut Ui, theme: &Theme, things: &Things) {
    if things.problems.is_empty() {
        return;
    }
    let title = tn("things.problems", things.problems.len() as i64, &[]);
    if cards::fold(ui, theme, "things_problems", &title, "things.problems_hint") {
        for p in &things.problems {
            ui.label(RichText::new(p).size(theme.font_size_small).color(theme.warning()));
        }
    }
}

/// Rows of one height in a scrolling area, only those on screen drawn: `row(ui, i, rect)` draws
/// row `i` in `rect`. Returns what a row returned when clicked.
fn virtual_rows<R>(ui: &mut Ui, reduce: bool, salt: &str, row_h: f32, count: usize, to_top: bool, mut row: impl FnMut(&mut Ui, usize, Rect) -> Option<R>) -> Option<R> {
    let mut area = egui::ScrollArea::vertical().auto_shrink([false, false]);
    if to_top {
        area = area.vertical_scroll_offset(0.0);
    }
    let mut out = None;
    crate::gui::widgets::fling::vertical(ui, salt, reduce, area, |ui| {
        let width = ui.available_width();
        let top = ui.cursor().min;
        ui.allocate_exact_size(Vec2::new(width, row_h * count as f32), Sense::hover());
        let clip = ui.clip_rect();
        let first = (((clip.top() - top.y) / row_h).floor().max(0.0) as usize).min(count);
        let last = ((((clip.bottom() - top.y) / row_h).ceil().max(0.0)) as usize).min(count);
        for i in first..last {
            let rect = Rect::from_min_size(Pos2::new(top.x, top.y + row_h * i as f32), Vec2::new(width, row_h));
            if let Some(r) = row(ui, i, rect) {
                out = Some(r);
            }
        }
    });
    out
}

/// A child Ui laid out top-down inside `rect`, clipped to it.
fn inside(ui: &mut Ui, rect: Rect, salt: impl egui::AsIdSalt) -> Ui {
    let mut child = ui.new_child(UiBuilder::new().id_salt(salt).max_rect(rect).layout(Layout::top_down(Align::Min)));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    child
}

/// The made-up mark: a small pill in the warning colour.
pub(super) fn made_up_mark(ui: &mut Ui, theme: &Theme) {
    let r = ui.scope(|ui| cards::status_badge(ui, theme, t("things.made_up_mark"), theme.warning())).response;
    r.hint("things.made_up_mark_hint");
}

/// CARDS: a tile each, as many to a row as fit.
fn tiles(ui: &mut Ui, theme: &Theme, reduce: bool, things: &Things, order: &[Ref], to_top: bool) -> Option<Ref> {
    let gap = theme.spacing_md;
    let width = ui.available_width().max(1.0);
    let across = cards::columns_for(width, 200.0, gap, 6).max(1);
    let tile_w = ((width - gap * (across as f32 - 1.0)) / across as f32).floor().max(1.0);
    let pad = theme.card_padding;
    let tile_h = (pad * 2.0 + theme.font_size_body * 2.6 + theme.font_size_small * 4.6 + theme.spacing_xs * 3.0).ceil();
    let grid_rows = order.len().div_ceil(across);
    virtual_rows(ui, reduce, "things_tiles", tile_h + gap, grid_rows, to_top, |ui, row, rect| {
        let mut clicked = None;
        for j in 0..across {
            let i = row * across + j;
            let Some(&r) = order.get(i) else { break };
            let tile = Rect::from_min_size(Pos2::new(rect.left() + j as f32 * (tile_w + gap), rect.top()), Vec2::new(tile_w, tile_h));
            let resp = ui.interact(tile, egui::Id::unique(("things_tile", r)), Sense::click()).hint("things.open_hint");
            let (fill, edge) = if resp.hovered() { (theme.hover_over(theme.bg_card()), theme.hover_stroke()) } else { (theme.bg_card(), Stroke::new(1.0_f32, theme.border())) };
            let corners = egui::CornerRadius::same(theme.border_radius.round().clamp(0.0, 255.0) as u8);
            ui.painter().rect(tile, corners, fill, edge, egui::StrokeKind::Inside);
            let mut c = inside(ui, tile.shrink(pad), ("things_tile_in", r));
            let t_ = things.thing(r);
            cards::clamped(&mut c, theme, &t_.name, theme.font_size_body, theme.text_primary(), 2);
            c.add(egui::Label::new(RichText::new(where_line(things, r, true)).size(theme.font_size_small).color(theme.accent())).truncate());
            for f in facts(things, r, 2) {
                c.add(egui::Label::new(RichText::new(f).size(theme.font_size_small).color(theme.text_secondary())).truncate());
            }
            if t_.made_up {
                made_up_mark(&mut c, theme);
            }
            if resp.clicked() {
                clicked = Some(r);
            }
        }
        clicked
    })
}

/// LIST: a row each, its name and where it sits, its sentence on one line, its main numbers.
fn rows(ui: &mut Ui, theme: &Theme, reduce: bool, things: &Things, order: &[Ref], with_list: bool, to_top: bool) -> Option<Ref> {
    // Three lines as the font draws them (a line is taller than its font size), the gaps between
    // them and the row's own margin: sized from the font sizes alone, the third line was cut off.
    let (body, small) = ui.fonts_mut(|f| (f.row_height(&egui::FontId::proportional(theme.font_size_body)), f.row_height(&egui::FontId::proportional(theme.font_size_small))));
    let gap = ui.spacing().item_spacing.y;
    let row_h = (body + small * 2.0 + gap * 2.0 + theme.spacing_xs * 2.0 + theme.spacing_sm).ceil().max(theme.row_height * 2.0);
    virtual_rows(ui, reduce, "things_rows", row_h, order.len(), to_top, |ui, i, rect| {
        let r = order[i];
        let resp = ui.interact(rect, egui::Id::unique(("things_row", r)), Sense::click()).hint("things.open_hint");
        let stripe = if resp.hovered() { Some(theme.hover_fill()) } else if i % 2 == 1 { Some(theme.row_stripe()) } else { None };
        if let Some(fill) = stripe {
            ui.painter().rect_filled(rect, egui::CornerRadius::same(theme.border_radius as u8), fill);
        }
        if resp.hovered() {
            ui.painter().rect_stroke(rect, egui::CornerRadius::same(theme.border_radius as u8), theme.hover_stroke(), egui::StrokeKind::Inside);
        }
        let mut c = inside(ui, rect.shrink2(Vec2::new(theme.spacing_sm, theme.spacing_xs)), ("things_row_in", r));
        let t_ = things.thing(r);
        c.horizontal(|ui| {
            ui.add(egui::Label::new(RichText::new(&t_.name).size(theme.font_size_body).strong().color(theme.text_primary())).truncate());
            if t_.made_up {
                made_up_mark(ui, theme);
            }
            ui.add(egui::Label::new(RichText::new(where_line(things, r, with_list)).size(theme.font_size_small).color(theme.accent())).truncate());
        });
        if !t_.text.is_empty() {
            c.add(egui::Label::new(RichText::new(&t_.text).size(theme.font_size_small).color(theme.text_secondary())).truncate());
        }
        let line = facts(things, r, 5).join("   ");
        if !line.is_empty() {
            c.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_muted())).truncate());
        }
        resp.clicked().then_some(r)
    })
}

/// One heading of the table: what it sorts by, its words, and its column's least width.
struct Head {
    sort: SortBy,
    words: String,
    hint: Option<String>,
    weight: f32,
    min: f32,
}

/// TABLE: the list's columns with their units, one row a thing; a click on a heading sorts by it,
/// a second click reverses it. "All" shows each thing's name, list and kind.
fn table(ui: &mut Ui, theme: &Theme, reduce: bool, s: &mut State, order: &[Ref], to_top: bool) -> Option<Ref> {
    let things = &s.catalog;
    let mut heads = vec![Head { sort: SortBy::Name, words: t("things.col_name").to_string(), hint: None, weight: 2.0, min: 160.0 }];
    let cols: Vec<Column> = match s.query.category {
        None => {
            heads.push(Head { sort: SortBy::List, words: t("things.col_list").to_string(), hint: None, weight: 1.0, min: 110.0 });
            heads.push(Head { sort: SortBy::Kind, words: t("things.col_kind").to_string(), hint: None, weight: 1.0, min: 110.0 });
            Vec::new()
        }
        Some(ci) => {
            let cat = &things.categories[ci];
            let cols: Vec<Column> = cat.table_columns().cloned().collect();
            for c in &cols {
                let (weight, min) = if c.kind == Kind::Number { (0.6, 90.0) } else { (1.0, 120.0) };
                heads.push(Head { sort: SortBy::Field(c.field.clone()), words: heading(&cat.id, c), hint: field_hint(&cat.id, &c.field), weight, min });
            }
            cols
        }
    };
    let pad = theme.spacing_sm;
    // Each column at least as wide as its whole heading, the sort arrow beside it: a heading cut
    // short hid its unit ("Time to gro..."). Wider than the room, the table scrolls sideways, as
    // the website's does.
    let head_font = egui::FontId::proportional(theme.font_size_small);
    let arrow = theme.font_size_small * 0.7 + pad;
    for h in heads.iter_mut() {
        let w = ui.painter().layout_no_wrap(h.words.clone(), head_font.clone(), theme.text_secondary()).size().x;
        h.min = h.min.max((w + pad * 2.0 + arrow).ceil());
    }
    let columns: Vec<data_table::Column> = heads.iter().map(|h| data_table::Column::new(&h.words, h.weight, h.min)).collect();
    let room = ui.available_width();
    let ws = data_table::widths(room, &columns);
    let total: f32 = ws.iter().sum();
    let row_h = (theme.font_size_body + theme.spacing_md).max(theme.row_height);
    let head_h = theme.font_size_small + theme.spacing_md;
    let mut sort_pick: Option<SortBy> = None;
    let mut clicked = None;
    let mut draw = |ui: &mut Ui| {
        // The heading row: each a click to sort by it.
        let top = ui.cursor().min;
        let (band, _) = ui.allocate_exact_size(Vec2::new(total, head_h), Sense::hover());
        let mut x = top.x;
        for (k, h) in heads.iter().enumerate() {
            let cell = Rect::from_min_size(Pos2::new(x, band.top()), Vec2::new(ws[k], head_h));
            x += ws[k];
            let on = s.query.sort == h.sort;
            // The column's own hint says what it holds; once sorted by, how to reverse it.
            let hint_key = match &h.hint {
                Some(key) if !on => key.as_str(),
                _ if on => "things.sorted_hint",
                _ => "things.sort_column_hint",
            };
            let resp = ui.interact(cell, egui::Id::unique(("things_head", k)), Sense::click()).hint_dyn(hint_key);
            let ink = if on { theme.accent() } else { theme.text_secondary() };
            let mut c = inside(ui, cell.shrink2(Vec2::new(pad, 0.0)), ("things_head_in", k));
            c.with_layout(Layout::left_to_right(Align::Center), |ui| {
                ui.add(egui::Label::new(RichText::new(&h.words).size(theme.font_size_small).strong().color(ink)).truncate().selectable(false));
            });
            if on {
                sort_arrow(ui, theme, cell, s.query.descending);
            }
            if resp.clicked() {
                sort_pick = Some(h.sort.clone());
            }
        }
        ui.painter().hline(top.x..=top.x + total, band.bottom(), Stroke::new(1.0_f32, theme.border()));
        // The rows, only those on screen.
        let body_top = ui.cursor().min;
        ui.allocate_exact_size(Vec2::new(total, row_h * order.len() as f32), Sense::hover());
        let clip = ui.clip_rect();
        let first = (((clip.top() - body_top.y) / row_h).floor().max(0.0) as usize).min(order.len());
        let last = ((((clip.bottom() - body_top.y) / row_h).ceil().max(0.0)) as usize).min(order.len());
        for (i, &r) in order.iter().enumerate().take(last).skip(first) {
            let rect = Rect::from_min_size(Pos2::new(body_top.x, body_top.y + row_h * i as f32), Vec2::new(total, row_h));
            let resp = ui.interact(rect, egui::Id::unique(("things_trow", r)), Sense::click()).hint("things.open_hint");
            let fill = if resp.hovered() { Some(theme.hover_fill()) } else if i % 2 == 1 { Some(theme.row_stripe()) } else { None };
            if let Some(fill) = fill {
                ui.painter().rect_filled(rect, egui::CornerRadius::same(theme.border_radius as u8), fill);
            }
            if resp.hovered() {
                ui.painter().rect_stroke(rect, egui::CornerRadius::same(theme.border_radius as u8), theme.hover_stroke(), egui::StrokeKind::Inside);
            }
            let t_ = things.thing(r);
            let mut x = rect.left();
            for k in 0..heads.len() {
                let cell = Rect::from_min_size(Pos2::new(x, rect.top()), Vec2::new(ws[k], row_h));
                x += ws[k];
                let mut c = inside(ui, cell.shrink2(Vec2::new(pad, 0.0)), ("things_cell", r, k));
                c.with_layout(Layout::left_to_right(Align::Center), |ui| {
                    let (words, strong, color): (String, bool, Color32) = match k {
                        0 => (t_.name.clone(), true, theme.text_primary()),
                        _ if s.query.category.is_none() => {
                            if k == 1 {
                                (cat_word(&things.categories[r.cat].id).to_string(), false, theme.text_secondary())
                            } else {
                                (value_word(&things.categories[r.cat].group, &t_.group), false, theme.text_secondary())
                            }
                        }
                        _ => (cell_words(things, r, &cols[k - 1]), false, theme.text_secondary()),
                    };
                    if k == 0 && t_.made_up {
                        made_up_mark(ui, theme);
                    }
                    data_table::text_cell(ui, theme, &words, color, strong);
                });
            }
            if resp.clicked() {
                clicked = Some(r);
            }
        }
    };
    let mut area = egui::ScrollArea::both().auto_shrink([false, false]);
    if to_top {
        area = area.vertical_scroll_offset(0.0);
    }
    crate::gui::widgets::fling::vertical(ui, "things_table", reduce, area, |ui| draw(ui));
    if let Some(by) = sort_pick {
        if s.query.sort == by {
            s.query.descending = !s.query.descending;
        } else {
            s.query.sort = by;
            s.query.descending = false;
        }
    }
    clicked
}

/// A small painted triangle at a sorted heading's right end: up A to Z, down Z to A.
fn sort_arrow(ui: &Ui, theme: &Theme, cell: Rect, descending: bool) {
    let size = theme.font_size_small * 0.35;
    let c = Pos2::new(cell.right() - theme.spacing_sm - size, cell.center().y);
    let pts = if descending {
        vec![c + Vec2::new(-size, -size * 0.6), c + Vec2::new(size, -size * 0.6), c + Vec2::new(0.0, size * 0.7)]
    } else {
        vec![c + Vec2::new(-size, size * 0.6), c + Vec2::new(size, size * 0.6), c + Vec2::new(0.0, -size * 0.7)]
    };
    ui.painter().add(egui::Shape::convex_polygon(pts, theme.accent(), Stroke::NONE));
}

#[cfg(test)]
#[path = "things_view_tests.rs"]
mod tests;
