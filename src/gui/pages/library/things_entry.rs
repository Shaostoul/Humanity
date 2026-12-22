//! One thing's entry in the Library's catalog (docs/design/library-catalog.md, rung 1,
//! 2026-12-08): everything the data knows about it, and every way it connects to the rest.
//!
//! In order: its name, its list and kind, and the mark when it is made up for the game; the data's
//! sentence; THE REAL THING (the columns columns.csv marks real, each number with its place among
//! others of its kind); IN THE GAME (the rules of the game); the rest of its listed columns; the
//! same thing's numbers in the other lists that share its id (an item's equipment and attachment
//! rows); what mounts on it and what it mounts on; WHERE IT IS USED (every row of every list that
//! names it: the recipes that make it and use it, the plants it is harvested from, the creatures
//! that drop it); the Dictionary's words found in its name and sentence; and, folded, every value
//! its files hold, so nothing the data knows is hidden. Links open the entry they name; an id no
//! list holds is shown as plain words, never as a link that goes nowhere.
//!
//! No word here is written about the thing by the app: what it IS comes from the data, and cited
//! prose is a later rung (the design's section 5).

use egui::{RichText, Ui, Vec2};
use humanity_core::i18n::{has, t, t_dyn, tf};

use super::things::{BackLink, Column, Kind, Ref, Side, Things};
use super::things_view::{cat_word, cell_words, field_hint, field_word, made_up_mark, Act, State};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cards, cover_tile, Hint};

/// What a click in the entry asks for.
enum Go {
    Open(Ref),
    Word(String),
}

pub(super) fn draw(ui: &mut Ui, theme: &Theme, reduce: bool, s: &mut State, r: Ref) -> Option<Act> {
    let mut go: Option<Go> = None;
    let mut back = false;
    if widgets::Button::secondary(t("things.back_to_list")).hint("things.back_to_list_hint").show(ui, theme) {
        back = true;
    }
    ui.add_space(theme.spacing_xs);
    let things = &s.catalog;
    crate::gui::widgets::fling::vertical(ui, "things_entry", reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        cards::readable(ui, theme, |ui| {
            let t_ = things.thing(r);
            let cat = &things.categories[r.cat];
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(&t_.name).size(theme.font_size_title).strong().color(theme.text_primary()));
                if t_.made_up {
                    made_up_mark(ui, theme);
                }
            });
            let mut kinds = vec![cat_word(&cat.id).to_string()];
            kinds.extend([t_.group.clone(), t_.sub.clone()].into_iter().filter(|k| !k.is_empty()));
            ui.label(RichText::new(kinds.join("  \u{00b7}  ")).size(theme.font_size_small).color(theme.accent()));
            if t_.made_up {
                ui.label(RichText::new(t("things.made_up_note")).size(theme.font_size_small).color(theme.warning()));
            }
            if !t_.text.is_empty() {
                ui.add_space(theme.spacing_xs);
                cards::prose(ui, theme, &t_.text, theme.text_primary());
            }

            // Its own columns, by side.
            for (side, title) in [(Side::Real, "things.side_real"), (Side::Game, "things.side_game"), (Side::Either, "things.side_details")] {
                let cols: Vec<&Column> = cat.columns.iter().filter(|c| c.side == side && c.field != cat.group && c.field != cat.sub).collect();
                if cols.iter().any(|c| !things.cell(r, &c.field).trim().is_empty()) {
                    section(ui, theme, t(title));
                    for c in cols {
                        field_row(ui, theme, things, r, c, &mut go);
                    }
                }
            }

            // The same thing in the other lists that share its id.
            for other in things.same_thing(r).into_iter().skip(1) {
                let ocat = &things.categories[other.cat];
                let cols: Vec<&Column> = ocat.columns.iter().filter(|c| !things.cell(other, &c.field).trim().is_empty()).collect();
                let text = &things.thing(other).text;
                if cols.is_empty() && text.is_empty() {
                    continue;
                }
                section(ui, theme, &tf("things.also_in", &[("list", &cat_word(&ocat.id))]));
                if !text.is_empty() && *text != t_.text {
                    cards::prose(ui, theme, text, theme.text_secondary());
                }
                for c in cols {
                    field_row(ui, theme, things, other, c, &mut go);
                }
            }

            // Pairs: what mounts on it, what it mounts on.
            for s_ref in things.same_thing(r) {
                let scat = &things.categories[s_ref.cat];
                for c in scat.columns.iter().filter(|c| c.pair.is_some()) {
                    let found = things.pairs(s_ref, c);
                    if found.is_empty() {
                        continue;
                    }
                    let key = format!("things.pair.{}.{}", scat.id, c.field);
                    section(ui, theme, if has(&key) { t_dyn(&key) } else { field_word(&scat.id, &c.field) });
                    chips(ui, theme, things, &found, &mut go);
                }
            }

            // Where it is used: every row that names it.
            let back_links = things.back_links(r);
            section(ui, theme, t("things.used"));
            if back_links.is_empty() {
                ui.label(RichText::new(t("things.no_links")).size(theme.font_size_small).color(theme.text_muted()));
            }
            for (label, refs) in grouped(things, &back_links) {
                ui.label(RichText::new(label).size(theme.font_size_small).strong().color(theme.text_secondary()));
                chips(ui, theme, things, &refs, &mut go);
                ui.add_space(theme.spacing_xs);
            }

            // The Dictionary's words in its name and sentence.
            let words = glossary_words_in(&format!("{} {}", t_.name, t_.text));
            if !words.is_empty() {
                section(ui, theme, t("things.words"));
                ui.horizontal_wrapped(|ui| {
                    for w in words {
                        if super::tag_chip_resp(ui, theme, &w, false).hint("things.word_hint").clicked() {
                            go = Some(Go::Word(w.clone()));
                        }
                    }
                });
            }

            // Every value its files hold, folded.
            ui.add_space(theme.spacing_sm);
            if cards::fold(ui, theme, ("things_every", r), t("things.every_value"), "things.every_value_hint") {
                for s_ref in things.same_thing(r) {
                    let scat = &things.categories[s_ref.cat];
                    let row = &scat.table.rows[things.thing(s_ref).row];
                    ui.label(RichText::new(tf("things.from_file", &[("file", &scat.file)])).size(theme.font_size_small).color(theme.text_muted()));
                    egui::Grid::new(("things_every_grid", s_ref)).num_columns(2).striped(true).spacing([theme.spacing_md, theme.spacing_xs]).show(ui, |ui| {
                        for (h, v) in scat.table.headers.iter().zip(row.iter()) {
                            ui.label(RichText::new(h).size(theme.font_size_small).color(theme.text_muted()));
                            ui.label(RichText::new(v).size(theme.font_size_small).color(theme.text_primary()));
                            ui.end_row();
                        }
                    });
                    ui.add_space(theme.spacing_xs);
                }
            }
            ui.label(RichText::new(tf("things.from_file", &[("file", &cat.file)])).size(theme.font_size_small).color(theme.text_muted()));
        });
    });
    if back {
        s.open = None;
    }
    match go {
        Some(Go::Open(to)) => {
            let key = s.catalog.thing(to).key.clone();
            s.open = Some((s.catalog.categories[to.cat].id.clone(), key));
            None
        }
        Some(Go::Word(w)) => Some(Act::Dictionary(w)),
        None => None,
    }
}

/// A part's heading.
fn section(ui: &mut Ui, theme: &Theme, title: &str) {
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(title).size(theme.font_size_body).strong().color(theme.text_primary()));
    ui.separator();
}

/// One column of the entry: its words (with a hint where the words have one), its value with its
/// unit, a link's entries as buttons, and a number's place among others of its kind.
fn field_row(ui: &mut Ui, theme: &Theme, things: &Things, r: Ref, col: &Column, go: &mut Option<Go>) {
    let cell = things.cell(r, &col.field);
    if cell.trim().is_empty() {
        return;
    }
    let cat = &things.categories[r.cat].id;
    ui.horizontal_wrapped(|ui| {
        let label = ui.label(RichText::new(field_word(cat, &col.field)).size(theme.font_size_small).color(theme.text_muted()));
        if let Some(h) = field_hint(cat, &col.field) {
            label.hint_dyn(&h);
        }
        match col.kind {
            Kind::Link => {
                for (id, to) in things.links(r, col) {
                    match to {
                        Some(to) => {
                            let thing = things.thing(to);
                            if super::tag_chip_resp(ui, theme, &thing.name, false).hint("things.open_hint").clicked() {
                                *go = Some(Go::Open(to));
                            }
                        }
                        None => {
                            let r = ui.label(RichText::new(tf("things.not_listed", &[("id", &id)])).size(theme.font_size_small).color(theme.text_secondary()));
                            r.hint("things.not_listed_hint");
                        }
                    }
                }
            }
            _ => {
                let words = cell_words(things, r, col);
                let value = if col.unit.is_empty() || col.kind != Kind::Number { words } else { format!("{words} {}", col.unit) };
                ui.label(RichText::new(value).size(theme.font_size_body).color(theme.text_primary()));
            }
        }
    });
    if col.kind == Kind::Number {
        if let Some(range) = things.range(r, &col.field) {
            ui.horizontal(|ui| {
                let span = range.max - range.min;
                let f = if span > 0.0 { ((range.value - range.min) / span) as f32 } else { 1.0 };
                cover_tile::thin_bar(ui, theme, f, 120.0);
                let words = tf("things.range", &[("min", &range.min), ("max", &range.max), ("n", &range.count)]);
                let r = ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
                r.hint("things.range_hint");
            });
        }
    }
    ui.add_space(theme.spacing_xs * 0.5);
}

/// Buttons for entries, each opening its own.
fn chips(ui: &mut Ui, theme: &Theme, things: &Things, refs: &[Ref], go: &mut Option<Go>) {
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(theme.spacing_xs, theme.spacing_xs);
        for &to in refs {
            let thing = things.thing(to);
            if super::tag_chip_resp(ui, theme, &thing.name, false).hint("things.open_hint").clicked() {
                *go = Some(Go::Open(to));
            }
        }
    });
}

/// The rows naming a thing, grouped by the list and column that name it, each group under its
/// words ("Used to make", "Harvested from"), its entries A to Z, each once.
fn grouped(things: &Things, links: &[BackLink]) -> Vec<(String, Vec<Ref>)> {
    let mut out: Vec<((usize, usize), String, Vec<Ref>)> = Vec::new();
    for b in links {
        let at = (b.from.cat, b.column);
        let i = match out.iter().position(|(k, _, _)| *k == at) {
            Some(i) => i,
            None => {
                let cat = &things.categories[b.from.cat];
                let field = &cat.columns[b.column].field;
                let key = format!("things.back.{}.{}", cat.id, field);
                let label = if has(&key) {
                    t_dyn(&key).to_string()
                } else {
                    tf("things.back_named", &[("list", &cat_word(&cat.id)), ("field", &field_word(&cat.id, field))])
                };
                out.push((at, label, Vec::new()));
                out.len() - 1
            }
        };
        if !out[i].2.contains(&b.from) {
            out[i].2.push(b.from);
        }
    }
    out.into_iter()
        .map(|(_, label, mut refs)| {
            refs.sort_by_key(|r| super::title_sort_key(&things.thing(*r).name));
            (label, refs)
        })
        .collect()
}

/// The Dictionary's terms found in `text`: each word, and each run of two or three words, looked
/// up in data/glossary.json; each term once, in the order found.
fn glossary_words_in(text: &str) -> Vec<String> {
    let gl = crate::gui::glossary::glossary();
    let mut out: Vec<String> = Vec::new();
    // Text written without spaces: the terms' own names in it.
    for (name, _) in gl.cut(text).into_iter().filter(|(_, known)| *known) {
        if let Some(e) = gl.lookup(name) {
            if !out.contains(&e.term) {
                out.push(e.term.clone());
            }
        }
    }
    let words: Vec<&str> = text.split(|c: char| !(c.is_alphanumeric() || c == '-' || c == '\'')).filter(|w| w.len() > 1).collect();
    for n in [3usize, 2, 1] {
        for w in words.windows(n) {
            let candidate = w.join(" ");
            if let Some(e) = gl.lookup(&candidate) {
                if !out.iter().any(|o| o.eq_ignore_ascii_case(&e.term)) {
                    out.push(e.term.clone());
                }
            }
        }
    }
    out
}
