//! THE WORKSHOP: one place to make things (2026-12-24, docs/design/top-menu-and-game-pages.md section 11).
//!
//! WHY. The operator, 2026-12-24, once every page was listed and two were named Market: "For play, let's change
//! the market to the laboratory. That'll make it less confusing. Or even the workshop that's in ever player home.
//! We could have a communal lab for bigger projects too." So the game's trading went to Colony (pages/trading.rs),
//! and Avatar's Crafting column came here.
//!
//! TWO PARTS, by the switch at the top ([`Part`]): Your workshop, what a person makes by hand and what a home's
//! benches and printers make; and The colony's laboratory, the machines the ship shares (`shared` in
//! data/machines/catalog.ron), today the dock's printer with the vehicles. A bench is in one part or the
//! other by that word in the file, so a machine a mod marks shared moves over by itself.
//!
//! THREE COLUMNS, as data/gui/workshop.json gives them: the benches (each with what it is doing), the recipes
//! (crafting.rs `draw_recipes`), and the recipe chosen over what is under way (`draw_making`). A window with no
//! room for all three picks the bench from a list over the recipes; one with no room for two shows one at a
//! time (widgets/one_pane.rs).
//!
//! WHAT A MACHINE KEEPS IN STOCK is set on the Home page, with the rest of the home's loops; a button leads there.
//!
//! COST: one pass over the recipes to count each bench's, and the recipes' list draws only the rows in view. The
//! machines' file is read again only when saved.
//!
//! THE WEBSITE: /workshop is an example of this page, read only (web/pages/workshop.html, workshop-app.js).

use std::collections::BTreeMap;

use egui::{Color32, RichText, Ui};
use humanity_core::i18n::{t, t_dyn, tf, tn};
use humanity_core::platform::device::{self, Capability};
use humanity_ship::machines::MachineCatalog;
use humanity_systems::construction::StationsWhere;
use serde::Deserialize;

use crate::gui::kept_json::{KeptJson, KeptRon};
use crate::gui::pages::crafting::{self, Scope};
use crate::gui::theme::Theme;
use crate::gui::widgets::tint_section::{self, Tint};
use crate::gui::widgets::{self, one_pane, Hint};
use crate::gui::{names, GuiState, How};

/// The page's name in egui's memory (which column a narrow window shows).
const PAGE: &str = "workshop";

/// The columns the page knows how to draw, by the id the file names them with.
const COLUMNS: [&str; 3] = ["benches", "recipes", "making"];

/// The least height the columns can be used at, points: a heading, the pickers, the search box and a few rows. In a
/// window with less (a phone held sideways, its keyboard up) the page scrolls.
const LEAST_TALL: f32 = 320.0;

/// Which of the page's parts is shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    /// What a person makes by hand, and what the machines of a home make.
    #[default]
    Home,
    /// What the machines the ship shares make.
    Colony,
}

/// The page's columns, as the file says.
#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Layout {
    columns: Vec<Column>,
}

#[derive(Clone, Debug, Deserialize, PartialEq)]
struct Column {
    /// One of [`COLUMNS`].
    id: String,
    /// Its heading and what it holds: keys of data/i18n/en.json.
    title: String,
    hint: String,
    /// The least width it can be read at, points.
    least: f32,
}

impl Layout {
    /// Each column once, wide enough to read, its words known.
    fn usable(&self) -> bool {
        COLUMNS.iter().all(|id| self.columns.iter().filter(|c| c.id == *id).count() == 1)
            && self.columns.iter().all(|c| {
                COLUMNS.contains(&c.id.as_str()) && (200.0..=2000.0).contains(&c.least) && [&c.title, &c.hint].iter().all(|k| humanity_core::i18n::has(k))
            })
    }

    /// The columns that stand side by side in a window `room` points wide: all of them, else all but the
    /// benches, else none (one at a time).
    fn beside(&self, room: f32) -> Vec<&Column> {
        let least = |cols: &[&Column]| cols.iter().map(|c| c.least).sum::<f32>();
        let all: Vec<&Column> = self.columns.iter().collect();
        if room >= least(&all) {
            return all;
        }
        let two: Vec<&Column> = self.columns.iter().filter(|c| c.id != "benches").collect();
        if room >= least(&two) { two } else { Vec::new() }
    }

    fn place(&self, id: &str) -> usize {
        self.columns.iter().position(|c| c.id == id).unwrap_or(0)
    }
}

// reuse: site: the page's columns, read again when the file is saved; with the "turn off all reuse" switch off,
// read every frame (gui/kept_json.rs).
static LAYOUT: KeptJson<Layout> = KeptJson::new("gui/workshop.json");

// reuse: site: the machines' file, for which of them the ship shares (the page opens before any world does, and a
// home's own copy is there only in one); read again when saved, and every frame with the switch off.
static MACHINES: KeptRon<MachineCatalog> = KeptRon::new();

/// One place things are made: a station the recipes name, or by hand.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Bench {
    /// What the recipes call it ([`crafting::station_of`]).
    pub station: String,
    pub name: String,
    /// How many recipes it has to show.
    pub recipes: usize,
    /// What it is doing, or whether it can be used here, in words; none before any world is open.
    pub standing: Option<(Mood, String)>,
}

/// How a bench's line reads: well, needing something, or only a fact.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Mood {
    Good,
    Bad,
    Plain,
}

/// Is `station` a machine the whole ship shares, which no home has one of?
pub(crate) fn shared(station: &str) -> bool {
    MACHINES.get("machines/catalog.ron").is_some_and(|m| m.machines.get(station.strip_suffix("_0").unwrap_or(station)).is_some_and(|d| d.shared))
}

/// The benches of `part`: by hand first, then those that can be used here, then the rest, each A to Z.
pub(crate) fn benches(state: &GuiState, part: Part) -> Vec<Bench> {
    let mut counts: BTreeMap<&str, usize> = BTreeMap::new();
    for r in &state.acting.craft_recipes {
        *counts.entry(crafting::station_of(r)).or_default() += usize::from(crafting::listed(state, r, true));
    }
    let mut out: Vec<Bench> = counts
        .into_iter()
        .filter(|(station, _)| shared(station) == (part == Part::Colony))
        .map(|(station, recipes)| Bench {
            station: station.to_string(),
            name: if station == crafting::BY_HAND { t("workshop.by_hand").to_string() } else { names::station(state, station) },
            recipes,
            standing: standing(state, station, part),
        })
        .collect();
    let rank = |b: &Bench| match &b.standing {
        _ if b.station == crafting::BY_HAND => 0,
        Some((Mood::Plain, _)) | None => 2,
        _ => 1,
    };
    out.sort_by_cached_key(|b| (rank(b), b.name.to_lowercase()));
    out
}

/// What `station` is doing, or whether it can be used where the player is.
fn standing(state: &GuiState, station: &str, part: Part) -> Option<(Mood, String)> {
    use crate::gui::pages::your_home::{auto_words, Standing};
    if station == crafting::BY_HAND {
        return Some((Mood::Good, t("workshop.anywhere").to_string()));
    }
    let machine = station.strip_suffix("_0").unwrap_or(station);
    if let Some(m) = state.homes.makers.iter().find(|m| m.machine == machine) {
        let (how, words) = auto_words(m);
        let words = if m.doing.is_empty() { words } else { tf("crafting.line", &[("recipe", &m.doing), ("doing", &words)]) };
        return Some((if how == Standing::Good { Mood::Good } else { Mood::Bad }, words));
    }
    // A machine the ship shares stands in no home, so nothing is said of it before it reports.
    if part == Part::Colony {
        return None;
    }
    // No world is open: nothing is known of any home.
    state.homes.home_machines.as_ref()?;
    Some(if !state.world.stations_here.contains(machine) {
        let key = if state.world.stations_where == StationsWhere::Home { "workshop.not_home" } else { "workshop.not_here" };
        (Mood::Plain, t(key).to_string())
    } else if state.world.unpowered_station_types.contains(machine) {
        (Mood::Bad, t("workshop.no_power").to_string())
    } else {
        (Mood::Good, t("workshop.ready").to_string())
    })
}

/// What the page was asked for this frame, done once its panel is drawn.
#[derive(Debug, Clone, PartialEq)]
enum Press {
    Part(Part),
    /// Show one bench's recipes, or every bench's.
    Bench(Option<String>),
    /// To Your home's machines, where what each keeps in stock is set.
    YourHome,
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    crafting::begin(ctx);
    let layout = LAYOUT.get().filter(|l| l.usable());
    let part = state.acting.workshop_part;
    let all = benches(state, part);
    // The bench chosen, when this part has it (a machine's file edited may move one to the other part).
    let bench = state.acting.craft_bench.clone().filter(|b| all.iter().any(|x| x.station == *b));
    let beside = layout.as_ref().map(|l| l.beside(ctx.content_rect().width())).unwrap_or_default();
    // One column at a time: the recipes first, the page's main column.
    let one = layout.as_ref().filter(|_| beside.is_empty()).and_then(|l| {
        let keys: Vec<(&str, &str)> = l.columns.iter().map(|c| (c.title.as_str(), c.hint.as_str())).collect();
        let widths: Vec<f32> = l.columns.iter().map(|c| c.least).collect();
        one_pane::chosen_keys(ctx, theme, PAGE, &keys, &widths, l.place("recipes")).map(|i| &l.columns[i])
    });
    let chosen_before = state.acting.craft_selected;
    let reduce = state.prefs.settings.reduce_motion;
    let mut press = None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding)).show(root, |ui| {
            let window_h = ui.available_height();
            scrolling(ui, "workshop_page", reduce, |ui| {
                title_row(ui, theme, part, &mut press);
                ui.add_space(theme.spacing_sm);
                if layout.is_none() {
                    widgets::alert(ui, theme, widgets::AlertKind::Error, t("workshop.layout_unread"));
                    return;
                }
                // The columns reach down to the window's foot, and are never lower than they can be used at.
                let below = ui.available_rect_before_wrap();
                let tall = (window_h - (below.top() - ui.min_rect().top())).floor().max(LEAST_TALL);
                let room = egui::Rect::from_min_size(below.min, egui::vec2(below.width(), tall));
                let mut columns = ui.new_child(egui::UiBuilder::new().id_salt("workshop_columns").max_rect(room));
                let mut body = Body { theme, state, part, all: &all, bench: bench.as_deref(), picker: beside.len() < COLUMNS.len(), press: &mut press };
                match one {
                    Some(c) => body.column(&mut columns, &c.id),
                    None => side_by_side(&mut columns, theme, &beside, |ui, c| {
                        ui.label(RichText::new(t_dyn(&c.title)).size(theme.font_size_heading).strong().color(theme.text_primary())).hint_dyn(&c.hint);
                        ui.add_space(theme.spacing_xs);
                        body.column(ui, &c.id);
                    }),
                }
                ui.advance_cursor_after_rect(room);
            });
        })
    });
    crafting::end(ctx);
    // A recipe pressed where one column shows at a time opens it, as a bench pressed opens its recipes.
    let show = |id: &str| {
        if let (Some(l), Some(_)) = (&layout, one) {
            one_pane::show_pane(ctx, PAGE, l.place(id));
        }
    };
    if state.acting.craft_selected != chosen_before && state.acting.craft_selected.is_some() {
        show("making");
    }
    match press {
        Some(Press::Part(p)) => {
            state.acting.workshop_part = p;
            choose(state, None);
        }
        Some(Press::Bench(b)) => {
            choose(state, b);
            show("recipes");
        }
        Some(Press::YourHome) => state.go_your_home_at("machines", How::From),
        None => {}
    }
}

/// Show `bench`'s recipes, every kind of them (or every bench's); a recipe open that is not among them closes.
fn choose(state: &mut GuiState, bench: Option<String>) {
    let in_view = match &bench {
        Some(b) => vec![b.clone()],
        None => benches(state, state.acting.workshop_part).into_iter().map(|b| b.station).collect(),
    };
    state.acting.craft_selected = state.acting.craft_selected.filter(|i| {
        state.acting.craft_recipes.get(*i).is_some_and(|r| in_view.iter().any(|b| b == crafting::station_of(r)))
    });
    state.acting.craft_selected_category = None;
    state.acting.craft_bench = bench;
}

/// The page's name and the switch between its parts.
fn title_row(ui: &mut Ui, theme: &Theme, part: Part, press: &mut Option<Press>) {
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("nav.workshop")).size(theme.font_size_title).color(theme.text_primary())).hint("nav.workshop_hint");
        widgets::row_gap(ui, theme.spacing_md);
        if widgets::Button::tab(t("workshop.part_home"), part == Part::Home).hint("workshop.part_home_hint").show(ui, theme) && part != Part::Home {
            *press = Some(Press::Part(Part::Home));
        }
        if widgets::Button::tab(t("workshop.part_colony"), part == Part::Colony).hint("workshop.part_colony_hint").show(ui, theme) && part != Part::Colony {
            *press = Some(Press::Part(Part::Colony));
        }
    });
}

/// The columns side by side down to the window's foot, sharing its width in proportion to their least widths.
fn side_by_side(ui: &mut Ui, theme: &Theme, cols: &[&Column], mut add: impl FnMut(&mut Ui, &Column)) {
    let room = ui.available_rect_before_wrap();
    let gap = theme.spacing_md;
    let share = (room.width() - gap * (cols.len() as f32 - 1.0)) / cols.iter().map(|c| c.least).sum::<f32>();
    let mut x = room.left();
    for c in cols {
        let at = egui::Rect::from_min_size(egui::pos2(x, room.top()), egui::vec2(c.least * share, room.height()));
        x = at.right() + gap;
        let place = egui::UiBuilder::new().id_salt(("workshop_column", &c.id)).max_rect(at).layout(egui::Layout::top_down(egui::Align::Min));
        ui.scope_builder(place, |ui| {
            ui.set_clip_rect(ui.clip_rect().intersect(at));
            add(ui, c);
        });
    }
}

/// What the columns are drawn from.
struct Body<'a> {
    theme: &'a Theme,
    state: &'a mut GuiState,
    part: Part,
    all: &'a [Bench],
    bench: Option<&'a str>,
    /// No benches column stands beside the recipes, so the bench is picked from a list over them.
    picker: bool,
    press: &'a mut Option<Press>,
}

impl Body<'_> {
    fn column(&mut self, ui: &mut Ui, id: &str) {
        let theme = self.theme;
        let reduce = self.state.prefs.settings.reduce_motion;
        match id {
            "benches" => scrolling(ui, "workshop_benches", reduce, |ui| tint_section::frame(ui, theme, Tint::Yellow, |ui| self.benches(ui))),
            "recipes" => {
                if self.picker {
                    self.bench_picker(ui);
                    ui.add_space(theme.spacing_xs);
                }
                let scope = Scope {
                    stations: match self.bench {
                        Some(b) => vec![b],
                        None => self.all.iter().map(|b| b.station.as_str()).collect(),
                    },
                    structures: self.part == Part::Home && self.bench.is_none(),
                };
                crafting::kind_picker(ui, theme, self.state, &scope);
                ui.add_space(theme.spacing_xs);
                crafting::draw_recipes(ui, theme, self.state, &scope);
            }
            _ => scrolling(ui, "workshop_making", reduce, |ui| tint_section::frame(ui, theme, Tint::Cyan, |ui| crafting::draw_making(ui, theme, self.state))),
        }
    }

    fn benches(&mut self, ui: &mut Ui) {
        let (theme, home) = (self.theme, self.part == Part::Home);
        let small = |ui: &mut Ui, words: &str| {
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary())).wrap());
        };
        small(ui, if home { t("workshop.lead_home") } else { t("workshop.lead_colony") });
        // A phone has no 3D world yet: say what making things needs (the hardware-notice rule). A computer
        // with no world open says that instead.
        if !device::has(Capability::World3d) {
            widgets::alert(ui, theme, widgets::AlertKind::Info, t(device::notice_key(Capability::World3d)));
        } else if self.state.homes.home_machines.is_none() {
            widgets::alert(ui, theme, widgets::AlertKind::Info, t("workshop.no_world"));
        }
        ui.add_space(theme.spacing_sm);
        // One bench needs no line for all of them.
        if self.all.len() > 1 && bench_row(ui, theme, self.bench.is_none(), t("workshop.all"), self.all.iter().map(|b| b.recipes).sum(), None, "workshop.all_hint").clicked() {
            *self.press = Some(Press::Bench(None));
        }
        for b in self.all {
            if bench_row(ui, theme, self.bench == Some(b.station.as_str()), &b.name, b.recipes, b.standing.as_ref(), "workshop.bench_hint").clicked() {
                *self.press = Some(Press::Bench(Some(b.station.clone())));
            }
        }
        ui.add_space(theme.spacing_md);
        if home {
            // No money aboard (docs/design/ship-stores.md), said where the game's market used to be.
            small(ui, t("workshop.no_money"));
            small(ui, t("workshop.stock_note"));
            if widgets::Button::secondary(t("workshop.stock_open")).hint("workshop.stock_open_hint").show(ui, theme) {
                *self.press = Some(Press::YourHome);
            }
        } else {
            small(ui, t("workshop.projects"));
        }
    }

    fn bench_picker(&mut self, ui: &mut Ui) {
        // One bench needs no line for all of them, as in the column.
        let only = self.all.len() == 1;
        let chosen = if only { self.all.first() } else { self.bench.and_then(|b| self.all.iter().find(|x| x.station == b)) };
        let shown = chosen.map_or(t("workshop.all"), |b| b.name.as_str());
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("workshop.bench")).size(self.theme.font_size_small).color(self.theme.text_secondary()));
            egui::ComboBox::from_id_salt("workshop_bench")
                .selected_text(shown)
                .show_ui(ui, |ui| {
                    if !only && ui.selectable_label(self.bench.is_none(), t("workshop.all")).hint("workshop.all_hint").clicked() {
                        *self.press = Some(Press::Bench(None));
                    }
                    for b in self.all {
                        if ui.selectable_label(only || self.bench == Some(b.station.as_str()), &b.name).hint("workshop.bench_hint").clicked() {
                            *self.press = Some(Press::Bench(Some(b.station.clone())));
                        }
                    }
                })
                .response
                .hint("workshop.bench_pick_hint");
        });
    }
}

fn scrolling<R>(ui: &mut Ui, id: &str, reduce: bool, add: impl FnOnce(&mut Ui) -> R) -> R {
    widgets::fling::vertical(ui, id, reduce, egui::ScrollArea::vertical().auto_shrink([false, false]), add).inner
}

/// A bench: its name over how many recipes it has and how it stands, a row of the recipes' list's look. `hint`: a word key.
fn bench_row(ui: &mut Ui, theme: &Theme, on: bool, name: &str, recipes: usize, standing: Option<&(Mood, String)>, hint: &'static str) -> egui::Response {
    let count = tn("workshop.recipes", recipes as i64, &[]);
    let row = crafting::row_frame(theme, on).show(ui, |ui| {
        ui.set_width(ui.available_width());
        ui.add(egui::Label::new(RichText::new(name).size(theme.font_size_body).color(theme.text_primary())).wrap());
        ui.horizontal_wrapped(|ui| {
            let small = |words: &str, c: Color32| RichText::new(words).size(theme.font_size_small).color(c);
            ui.label(small(&count, theme.text_secondary()));
            if let Some((mood, words)) = standing {
                let c = match mood {
                    Mood::Good => theme.success(),
                    Mood::Bad => theme.warning(),
                    Mood::Plain => theme.text_muted(),
                };
                ui.label(small(words, c));
            }
        });
    });
    let row = row.response.interact(egui::Sense::click()).hint(hint);
    // What a screen reader says of it.
    row.widget_info(|| {
        let words = standing.map_or_else(|| count.clone(), |(_, s)| format!("{count}, {s}"));
        egui::WidgetInfo::selected(egui::Role::Button, true, on, humanity_core::i18n::labelled(name, words))
    });
    row
}

#[cfg(test)]
#[path = "workshop_tests.rs"]
pub(crate) mod tests;
