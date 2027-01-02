//! Stuff (`GuiPage::Stuff`, 2026-12-10, docs/design/stuff.md rung 1): the things you own in real
//! life, how many, and where each one is kept. The page the Stuff category opens (its row: Files,
//! Wallet and Market). The real side of the game's Inventory (docs/design/two-realities.md): the
//! game's backpack is reached from inside the world, this is your actual garage.
//!
//! ONE COLUMN, so the same page reads on a phone held upright and on a television: the add box at
//! the top, a search and the filters (All, Lasts, Runs out, Lent out), then your things grouped by
//! where they are kept, a place's things together and "No place yet" last. A tap on a thing opens
//! it in place to change its name, its model number, how many, where it is kept, whether it lasts or runs out, who has
//! it, and its notes; every change is kept as it is made.
//!
//! The number on a thing's label is looked up in the US agency's list of recalls, here on this device
//! (stuff_recalls.rs, 2027-01-01).
//!
//! The list is kept encrypted on this device and never sent (src/gui/stuff_store.rs); locked, the
//! page says so and shows nothing. Web mirror: web/pages/stuff.html + stuff-app.js.

use egui::{Frame, RichText, Stroke};
use humanity_core::sealed_file::Problem;
use std::cell::RefCell;

use crate::gui::stuff_store::{self, Item, COUNT_MAX, LENT_MAX, MODEL_MAX, NAME_MAX, NOTES_MAX, PLACE_MAX};
use super::stuff_recalls::{self, Recalls};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, AlertKind, Button, Hint};
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf, tn};

/// Which things the list shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
enum Filter {
    #[default]
    All,
    Lasts,
    RunsOut,
    Lent,
}

impl Filter {
    /// Each filter's word and hint keys, in the order the row shows them.
    const ALL: [(Filter, &'static str, &'static str); 4] = [
        (Filter::All, "stuff.filter_all", "stuff.filter_all_hint"),
        (Filter::Lasts, "stuff.filter_lasts", "stuff.filter_lasts_hint"),
        (Filter::RunsOut, "stuff.filter_runs_out", "stuff.filter_runs_out_hint"),
        (Filter::Lent, "stuff.filter_lent", "stuff.filter_lent_hint"),
    ];

    fn keeps(self, item: &Item) -> bool {
        match self {
            Filter::All => true,
            Filter::Lasts => !item.runs_out,
            Filter::RunsOut => item.runs_out,
            Filter::Lent => !item.lent_to.trim().is_empty(),
        }
    }
}

/// What the page remembers between frames and keeps out of the saved list.
#[derive(Default)]
struct PageState {
    new_name: String,
    search: String,
    filter: Filter,
    /// The thing opened for changing.
    open: Option<String>,
    /// Where the open thing was kept when it was opened (filled at its first draw, `None` until
    /// then). It stays in that group, and shown whatever the filter or search, until it closes, so
    /// typing a new place never moves it out from under the cursor (the review of rung 1: regrouped
    /// live, the thing jumped to another group and the field lost the keyboard mid-word).
    open_place: Option<String>,
    /// The thing whose Delete was pressed, waiting for Delete it or Keep it.
    confirm_delete: Option<String>,
    /// A thing another page brings (the Market's "I own one"). It waits here while the list is locked.
    brought: Option<Item>,
}

thread_local! {
    static LOCAL: RefCell<PageState> = RefCell::new(PageState::default());
}

impl PageState {
    /// Whether the list shows `item`: the open thing always, the rest by the filter and the search
    /// (`needle` lower-cased).
    fn shows(&self, item: &Item, needle: &str) -> bool {
        self.open.as_deref() == Some(item.id.as_str()) || (self.filter.keeps(item) && item.matches(needle))
    }
}

fn with_local<R>(f: impl FnOnce(&mut PageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    stuff_store::sync(state);
    stuff_recalls::look(ctx, state);
    ctx.root_ui(|root| {
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| {
                // A finger's flick keeps the list scrolling on a phone (widgets/fling.rs).
                let reduce_motion = state.prefs.settings.reduce_motion;
                widgets::single_column::scroll(ui, theme, "stuff_page", reduce_motion, |ui| draw_body(ui, theme, state));
            })
    });
    stuff_store::save_if_changed(state);
}

fn draw_body(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.label(RichText::new(t("stuff.title")).size(theme.font_size_title).color(theme.text_primary()));
    ui.label(RichText::new(t("stuff.intro")).color(theme.text_secondary()));
    ui.label(RichText::new(t("stuff.private_note")).size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_md);

    if !stuff_store::ready(state) {
        widgets::alert(ui, theme, AlertKind::Info, t("stuff.locked"));
        return;
    }
    if let Some(item) = with_local(|l| l.brought.take()) {
        put(item, state);
    }
    match &state.tools.stuff.problem {
        Some(Problem::KeptAside(path)) => {
            widgets::alert(ui, theme, AlertKind::Warning, &tf("stuff.kept_aside", &[("path", &path.display())]));
        }
        Some(Problem::Unreadable(why)) => {
            widgets::alert(ui, theme, AlertKind::Error, &tf("stuff.unreadable", &[("why", why)]));
        }
        None => {}
    }
    if let Some((_, why)) = &state.tools.stuff.failed {
        widgets::alert(ui, theme, AlertKind::Error, &tf("stuff.not_saved", &[("why", why)]));
    }

    stuff_recalls::notice(ui, theme, state);
    draw_add(ui, theme, state);
    ui.add_space(theme.spacing_sm);
    draw_filters(ui, theme, state);
    ui.add_space(theme.spacing_sm);
    draw_list(ui, theme, state);
}

/// Put `item` on the list and open it.
fn put(item: Item, state: &mut GuiState) {
    with_local(|l| {
        l.open = Some(item.id.clone());
        l.open_place = None;
        l.confirm_delete = None;
        l.filter = Filter::All;
        l.search.clear();
    });
    state.tools.stuff.items.push(item);
}

/// Take a thing from another page along: it is on the list once the page draws unlocked. The caller opens the page.
pub fn bring(name: &str, model: &str) {
    let mut item = Item::new(name, now_secs());
    item.model = model.to_string();
    with_local(|l| l.brought = item.clamped());
}

/// The add box: a name, then Add, which puts it on the list and opens it.
fn draw_add(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let added = with_local(|local| {
        ui.horizontal_wrapped(|ui| {
            let field = ui
                .add(
                    egui::TextEdit::singleline(&mut local.new_name)
                        .desired_width((ui.available_width() - 120.0).clamp(160.0, 420.0))
                        .char_limit(NAME_MAX)
                        .hint_text(t("stuff.add_placeholder")),
                )
                .hint("stuff.add_field_hint");
            let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let empty = local.new_name.trim().is_empty();
            let pressed = Button::primary(t("stuff.add")).disabled(empty).hint("stuff.add_hint").show(ui, theme);
            ((pressed || entered) && !empty).then(|| {
                let item = Item::new(local.new_name.trim(), now_secs());
                local.new_name.clear();
                item
            })
        })
        .inner
    });
    if let Some(item) = added {
        put(item, state);
    }
}

/// The search, the filter row, and how many things are shown.
fn draw_filters(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    with_local(|local| {
        with_hint(ui, "stuff.search_hint", |ui| widgets::search_bar(ui, theme, &mut local.search, t("stuff.search_placeholder")));
        ui.add_space(theme.spacing_xs);
        ui.horizontal_wrapped(|ui| {
            for (filter, word, hint) in Filter::ALL {
                if Button::secondary(t(word)).active(local.filter == filter).hint(hint).show(ui, theme) {
                    local.filter = filter;
                }
            }
            let needle = local.search.trim().to_lowercase();
            let shown = state.tools.stuff.items.iter().filter(|i| local.shows(i, &needle)).count();
            ui.label(RichText::new(tn("stuff.count", shown as i64, &[])).color(theme.text_muted()));
        });
    });
}

/// The things shown, grouped by where they are kept: each place in the order it was first used,
/// then "No place yet".
fn draw_list(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.tools.stuff.items.is_empty() {
        ui.label(RichText::new(t("stuff.empty")).color(theme.text_secondary()));
        return;
    }
    // The open thing's group is where it was kept when it was opened (PageState::open_place).
    let open_place = with_local(|l| {
        let open = l.open.clone()?;
        let item = state.tools.stuff.items.iter().find(|it| it.id == open)?;
        Some((open, l.open_place.get_or_insert_with(|| item.place.trim().to_string()).clone()))
    });
    let shown: Vec<usize> = with_local(|l| {
        let needle = l.search.trim().to_lowercase();
        (0..state.tools.stuff.items.len()).filter(|&i| l.shows(&state.tools.stuff.items[i], &needle)).collect()
    });
    if shown.is_empty() {
        ui.label(RichText::new(t("stuff.none_match")).color(theme.text_secondary()));
        return;
    }
    let mut groups: Vec<(String, Vec<usize>)> = Vec::new();
    for &i in &shown {
        let item = &state.tools.stuff.items[i];
        let place = match &open_place {
            Some((id, kept)) if *id == item.id => kept.clone(),
            _ => item.place.trim().to_string(),
        };
        match groups.iter_mut().find(|(p, _)| p.eq_ignore_ascii_case(&place)) {
            Some((_, list)) => list.push(i),
            None => groups.push((place, vec![i])),
        }
    }
    // "No place yet" last.
    groups.sort_by_key(|(p, _)| p.is_empty());
    let places = state.tools.stuff.places();
    let mut delete: Option<String> = None;
    for (place, list) in groups {
        let heading = if place.is_empty() { t("stuff.no_place").to_string() } else { place.clone() };
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(heading).strong().color(theme.text_primary()));
        for i in list {
            if let Some(gone) = draw_item(ui, theme, &mut state.tools.stuff.items[i], &places, &state.tools.recalls) {
                delete = Some(gone);
            }
        }
    }
    if let Some(id) = delete {
        state.tools.stuff.items.retain(|it| it.id != id);
    }
}

/// One thing: its line, and when it is open, its fields. Returns its id when it is to be deleted.
fn draw_item(ui: &mut egui::Ui, theme: &Theme, item: &mut Item, places: &[String], recalls: &Recalls) -> Option<String> {
    let is_open = with_local(|l| l.open.as_deref() == Some(item.id.as_str()));
    let stroke = if is_open { Stroke::new(1.0_f32, theme.accent()) } else { Stroke::new(1.0_f32, theme.border()) };
    let mut gone = None;
    Frame::NONE
        .fill(theme.bg_card())
        .stroke(stroke)
        .corner_radius(egui::CornerRadius::same(theme.border_radius as u8))
        .inner_margin(egui::Margin::symmetric(8, 6))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal_wrapped(|ui| {
                let name = if item.name.trim().is_empty() { t("stuff.unnamed") } else { item.name.as_str() };
                if Button::ghost(name).hint("stuff.open_hint").show(ui, theme) {
                    with_local(|l| {
                        l.open = if is_open { None } else { Some(item.id.clone()) };
                        l.open_place = None;
                        l.confirm_delete = None;
                    });
                }
                stuff_recalls::tag(ui, theme, recalls, &item.model);
                if item.count != 1 {
                    ui.label(RichText::new(tf("stuff.count_tag", &[("n", &item.count)])).color(theme.text_secondary()));
                }
                if item.runs_out {
                    ui.label(RichText::new(t("stuff.runs_out_tag")).size(theme.font_size_small).color(theme.warning()));
                }
                if !item.lent_to.trim().is_empty() {
                    ui.label(RichText::new(tf("stuff.lent_to_tag", &[("who", &item.lent_to.trim())])).size(theme.font_size_small).color(theme.info()));
                }
            });
            if is_open {
                ui.add_space(theme.spacing_xs);
                gone = draw_fields(ui, theme, item, places, recalls);
            }
        });
    ui.add_space(theme.spacing_xs);
    gone
}

/// The open thing's fields. Every change stamps the thing; returns its id when Delete it was
/// pressed.
fn draw_fields(ui: &mut egui::Ui, theme: &Theme, item: &mut Item, places: &[String], recalls: &Recalls) -> Option<String> {
    let before = item.clone();
    let wide = ui.available_width().min(420.0);
    let label = |ui: &mut egui::Ui, key: &'static str| {
        ui.label(RichText::new(t(key)).color(theme.text_secondary()));
    };

    // Each field's id is the thing's own, not its place in the list, so the keyboard stays in the
    // field whatever moves around it.
    let field_id = |which: &str| egui::Id::unique(("stuff_field", item.id.clone(), which.to_string()));
    let model_id = field_id("model");
    let (name_id, place_id, lent_id, notes_id) = (field_id("name"), field_id("place"), field_id("lent_to"), field_id("notes"));

    label(ui, "stuff.name");
    ui.add(egui::TextEdit::singleline(&mut item.name).id(name_id).desired_width(wide).char_limit(NAME_MAX)).hint("stuff.name_hint");

    label(ui, "stuff.model");
    ui.add(egui::TextEdit::singleline(&mut item.model).id(model_id).desired_width(wide).char_limit(MODEL_MAX).hint_text(t("stuff.model_placeholder")))
        .hint("stuff.model_hint");
    stuff_recalls::draw(ui, theme, recalls, &item.model);

    label(ui, "stuff.how_many");
    ui.horizontal(|ui| {
        if Button::secondary("-").disabled(item.count == 0).called(t("stuff.fewer")).hint("stuff.fewer_hint").show(ui, theme) {
            item.count = item.count.saturating_sub(1);
        }
        ui.add(egui::DragValue::new(&mut item.count).range(0..=COUNT_MAX)).hint("stuff.how_many_hint");
        if Button::secondary("+").disabled(item.count >= COUNT_MAX).called(t("stuff.more")).hint("stuff.more_hint").show(ui, theme) {
            item.count = (item.count + 1).min(COUNT_MAX);
        }
    });

    label(ui, "stuff.place");
    ui.add(egui::TextEdit::singleline(&mut item.place).id(place_id).desired_width(wide).char_limit(PLACE_MAX).hint_text(t("stuff.place_placeholder")))
        .hint("stuff.place_hint");
    let others: Vec<&String> = places.iter().filter(|p| !p.eq_ignore_ascii_case(item.place.trim())).collect();
    if !others.is_empty() {
        ui.horizontal_wrapped(|ui| {
            for p in others {
                if Button::ghost(p).hint("stuff.place_pick_hint").show(ui, theme) {
                    item.place = p.clone();
                }
            }
        });
    }

    label(ui, "stuff.kind");
    ui.horizontal(|ui| {
        if Button::secondary(t("stuff.lasts")).active(!item.runs_out).hint("stuff.lasts_hint").show(ui, theme) {
            item.runs_out = false;
        }
        if Button::secondary(t("stuff.runs_out")).active(item.runs_out).hint("stuff.runs_out_hint").show(ui, theme) {
            item.runs_out = true;
        }
    });

    label(ui, "stuff.lent_to");
    ui.add(egui::TextEdit::singleline(&mut item.lent_to).id(lent_id).desired_width(wide).char_limit(LENT_MAX).hint_text(t("stuff.lent_to_placeholder")))
        .hint("stuff.lent_to_hint");

    label(ui, "stuff.notes");
    ui.add(egui::TextEdit::multiline(&mut item.notes).id(notes_id).desired_width(wide).desired_rows(3).char_limit(NOTES_MAX)).hint("stuff.notes_hint");

    ui.add_space(theme.spacing_sm);
    let mut gone = None;
    let confirming = with_local(|l| l.confirm_delete.as_deref() == Some(item.id.as_str()));
    if confirming {
        let name = if item.name.trim().is_empty() { t("stuff.unnamed").to_string() } else { item.name.trim().to_string() };
        ui.label(RichText::new(tf("stuff.confirm_delete", &[("name", &name)])).color(theme.text_primary()));
        ui.horizontal_wrapped(|ui| {
            if Button::danger(t("stuff.delete_yes")).hint("stuff.delete_yes_hint").show(ui, theme) {
                gone = Some(item.id.clone());
                with_local(|l| {
                    l.confirm_delete = None;
                    l.open = None;
                });
            }
            if Button::secondary(t("stuff.keep")).hint("stuff.keep_hint").show(ui, theme) {
                with_local(|l| l.confirm_delete = None);
            }
        });
    } else {
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("stuff.done")).hint("stuff.done_hint").show(ui, theme) {
                with_local(|l| l.open = None);
            }
            if Button::danger(t("stuff.delete")).hint("stuff.delete_hint").show(ui, theme) {
                with_local(|l| l.confirm_delete = Some(item.id.clone()));
            }
        });
    }

    if *item != before {
        item.updated_at = now_secs().max(before.updated_at + 1);
    }
    gone
}

/// Whether the page holds words kept nowhere yet (src/gui/drafts.rs, so the phone's install by
/// itself waits): a name typed in the add box and not yet added, or a list whose last write failed.
/// A thing's own fields, its notes included, are written as typed (`stuff_store::save_if_changed`,
/// each frame the page draws), so an open thing is not one by itself.
pub(crate) fn unsent(state: &GuiState) -> bool {
    with_local(|l| !l.new_name.trim().is_empty()) || state.tools.stuff.failed.is_some()
}

/// Type `name` into the add box (the drafts test).
#[cfg(test)]
pub(crate) fn set_new_name_for_test(name: &str) {
    with_local(|l| l.new_name = name.to_string());
}

/// Open the thing named `id` (the page snapshots draw an open one).
#[cfg(test)]
pub(crate) fn open_for_test(id: Option<&str>) {
    with_local(|l| {
        l.open = id.map(str::to_string);
        l.open_place = None;
        l.confirm_delete = None;
        l.filter = Filter::All;
        l.search.clear();
    });
}
