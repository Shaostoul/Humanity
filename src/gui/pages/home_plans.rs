//! Home plans: real homes, one shown large (2027-01-01, docs/design/homes-as-profiles.md). Each plan of
//! `data/homes/plans.json` is a house the game builds. The one chosen stands large, from above or from the street; beside
//! it are four tanks, food, water, power and air, filled by what its day makes out of what its day needs; and two buttons:
//! walk through it, in the game, and build it for real, in the Library's books. The others are small pictures to press.
//!
//! No number is written here. The tanks are `data/homes/figures.json`, which the game's own measured day writes and holds
//! true (engine/crossing_tests/farming_life_support.rs `the_home_plans_page_shows_what_the_game_measures`). The pictures
//! from above are drawn from the files the game builds the houses from (`scripts/gen-home-pictures.js`); those from the
//! street are photographs of the game. The website shows the same page (`web/pages/home-app.js`).

use std::collections::BTreeMap;

use crate::gui::theme::Theme;
use crate::gui::widgets::level::{self, Shape};
use crate::gui::widgets::{self, cards, drawing, press_tiles, touch, Hint};
use crate::gui::GuiState;
use egui::{Color32, Rect, RichText, Sense, Stroke, StrokeKind, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf, tn};
use humanity_core::platform::device::{self, Capability};
use humanity_core::spec_sheet::number;

/// How high a picture is for its width: a plot of 55 by 34 m and the strip of street before it.
const TALL: f32 = 434.0 / 660.0;
/// Narrower than this, in lines of body text, the words go under the large picture.
const BESIDE: f32 = 58.0;
/// How high a small picture is, as a part of the page one sees at once.
const SMALL: f32 = 0.14;

#[derive(Debug, Clone, Default, serde::Deserialize)]
pub struct HomePlans {
    pub plans: Vec<HomePlan>,
    /// The Library's documents about building one for real, by slug, in the order one needs them.
    #[serde(default)]
    pub build: Vec<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
pub struct HomePlan {
    /// A file of `data/homes/shipped/`; the picture is `data/gui/pictures/home_<design>.svg`.
    pub design: String,
    /// The garden of `data/homes/gardens/` it stands in, in the picture and when one walks through it.
    pub garden: String,
    /// How many people it is made for, and its figures are measured with.
    pub people: u32,
    /// Its photograph from the street is there: `data/gui/pictures/home_<design>_street.webp`.
    #[serde(default)]
    pub street: bool,
    /// Keys of `data/i18n/en.json`.
    pub name: String,
    pub line: String,
}

/// One tank of one home: what a day needs, and what the home makes of it itself.
#[derive(Debug, Clone, Copy, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct DayOf {
    pub needs: f64,
    pub makes: f64,
}

/// `data/homes/figures.json`: each plan's tanks by their ids ([`TANKS`]).
pub type HomeFigures = BTreeMap<String, BTreeMap<String, DayOf>>;

/// The four tanks in their order: the id in the figures, its name, "so much of so much", and what its hint says.
const TANKS: [(&str, &str, &str, &str); 4] = [
    ("food", "home_plans.food", "home_plans.food_of", "home_plans.food_hint"),
    ("water", "home_plans.water", "home_plans.water_of", "home_plans.water_hint"),
    ("power", "home_plans.power", "home_plans.power_of", "home_plans.power_hint"),
    ("air", "home_plans.air", "home_plans.air_of", "home_plans.air_hint"),
];

/// What fills the tank `id`. The website's are the same four (`web/pages/home.html`).
fn ink(theme: &Theme, id: &str) -> Color32 {
    match id {
        "food" => theme.success(),
        "water" => theme.info(),
        "power" => theme.warning(),
        _ => theme.section_cyan(),
    }
}

/// `data/homes/plans.json`, the built-in copy where that cannot be read; without either the page opens with what follows.
pub fn load(data_dir: &std::path::Path) -> HomePlans {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, "homes/plans.json", humanity_core::data_parse::parse_json::<HomePlans>)
        .unwrap_or_else(|e| {
            log::warn!("{e}; the house plans are not shown");
            HomePlans::default()
        })
}

/// `data/homes/figures.json`, the same way; a home without figures is shown without its tanks.
pub fn figures(data_dir: &std::path::Path) -> HomeFigures {
    humanity_core::embedded_data::load_data_or_embedded(data_dir, "homes/figures.json", humanity_core::data_parse::parse_json::<HomeFigures>)
        .unwrap_or_else(|e| {
            log::warn!("{e}; the house plans are shown without their tanks");
            HomeFigures::new()
        })
}

fn shipped() -> &'static (HomePlans, HomeFigures) {
    /// reuse: the house plans and their figures, read once per run from their data files: data read once per run, not a
    /// reuse that can go stale within it.
    static CACHE: std::sync::OnceLock<(HomePlans, HomeFigures)> = std::sync::OnceLock::new();
    CACHE.get_or_init(|| {
        let dir = humanity_core::storage::data_dir();
        (load(&dir), figures(&dir))
    })
}

/// What a person pressed on the page, kept while the app runs.
#[derive(Clone, Copy, Default)]
struct Shown {
    /// Which plan stands large.
    plan: usize,
    /// From the street, not from above.
    street: bool,
    /// The books about building one are open.
    books: bool,
}

fn shown_id() -> egui::Id {
    egui::Id::unique("home_plans_shown")
}

/// What was pressed, for after the page is drawn.
enum Press {
    Walk(String),
    Book(String),
}

pub fn draw(ui: &mut Ui, theme: &Theme, state: &mut GuiState) {
    let (plans, figures) = shipped();
    draw_from(ui, theme, state, plans, figures);
}

/// [`draw`] with the plans and the figures given.
fn draw_from(ui: &mut Ui, theme: &Theme, state: &mut GuiState, all: &HomePlans, figures: &HomeFigures) {
    let plans = &all.plans;
    if plans.is_empty() {
        return;
    }
    let mut shown: Shown = ui.data(|d| d.get_temp(shown_id())).unwrap_or_default();
    shown.plan = shown.plan.min(plans.len() - 1);
    let plan = &plans[shown.plan];
    let mut press = None;
    // What one sees at once of the page: the scroll's window. On a computer all of it fits there, so the large picture is as
    // high as what the words over it and the small ones under it leave.
    let (view, top) = (ui.clip_rect().height(), ui.cursor().top());
    let small = Vec2::new(view * SMALL / TALL, view * SMALL).max(Vec2::splat(theme.touch_target * 1.6));

    cards::group_heading(ui, theme, t("home_plans.title"), None);
    ui.label(RichText::new(t("home_plans.line")).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        let wide = ui.available_width();
        if wide >= theme.font_size_body * BESIDE {
            ui.horizontal_top(|ui| {
                // The two folds homes.rs draws last, closed.
                let folds = (theme.font_size_small * 1.5 + theme.spacing_md) * 2.0;
                let under = small.y + line(theme) + theme.card_padding * 2.0 + theme.spacing_md * 3.0 + folds;
                let room = (view - (ui.cursor().top() - top) - under).max(theme.touch_target * 5.0);
                let picture = (wide * 0.58).min(room / TALL);
                ui.allocate_ui(Vec2::new(picture, 0.0), |ui| ui.vertical(|ui| large(ui, theme, plan, &mut shown, picture)));
                ui.add_space(theme.spacing_lg);
                ui.vertical(|ui| about(ui, theme, view, plan, figures, &mut shown, &mut press));
            });
        } else {
            large(ui, theme, plan, &mut shown, wide);
            ui.add_space(theme.spacing_sm);
            about(ui, theme, view, plan, figures, &mut shown, &mut press);
        }
        if shown.books {
            books(ui, theme, state, &all.build, &mut press);
        }
    });
    ui.add_space(theme.spacing_md);
    if let Some(i) = pick(ui, theme, plans, shown.plan, small.x) {
        shown.plan = i;
    }
    ui.add_space(theme.section_gap);
    ui.data_mut(|d| d.insert_temp(shown_id(), shown));

    match press {
        Some(Press::Walk(design)) => crate::gui::home_look::walk_plan(state, &design),
        Some(Press::Book(slug)) => crate::gui::bottom_strip::open_library_doc(&ui.ctx().clone(), state, &slug, "home_plans.real_hint"),
        None => {}
    }
}

/// How high a small picture's name stands.
fn line(theme: &Theme) -> f32 {
    theme.font_size_body * 1.4
}

/// The photograph of `plan` from the street, where the game's has been taken.
fn photograph(ctx: &egui::Context, plan: &HomePlan) -> Option<egui::TextureHandle> {
    plan.street.then(|| drawing::texture(ctx, &format!("home_{}_street", plan.design))).flatten()
}

/// The chosen home's picture, `wide` points wide, and over it the press that turns it from above to the street.
fn large(ui: &mut Ui, theme: &Theme, plan: &HomePlan, shown: &mut Shown, wide: f32) {
    let street = photograph(ui.ctx(), plan);
    let two = street.is_some();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(wide, wide * TALL), Sense::hover());
    match street.filter(|_| shown.street) {
        Some(photo) => {
            let radius = egui::CornerRadius::same(theme.border_radius as u8);
            egui::Image::new(&photo).corner_radius(radius).uv(cut(photo.resolution_vec2(), rect.size())).paint_at(ui, rect);
        }
        None => {
            ui.painter().add(drawing::shape(ui.ctx(), rect, &format!("home_{}", plan.design), drawing::Fit::Stand));
        }
    }
    if !two {
        return;
    }
    let corner = Rect::from_min_max(rect.min + Vec2::splat(theme.spacing_sm), rect.max);
    // Over the picture, so a child of its own: what follows goes under the picture, not under these.
    let mut over = ui.new_child(egui::UiBuilder::new().max_rect(corner));
    egui::Frame::NONE.fill(theme.bg_card()).corner_radius(egui::CornerRadius::same(theme.border_radius as u8)).inner_margin(2.0).show(&mut over, |ui| {
        ui.horizontal(|ui| {
            for (words, hint, is) in [
                (t("home_plans.above"), "home_plans.above_hint", false),
                (t("home_plans.street"), "home_plans.street_hint", true),
            ] {
                if widgets::Button::tab(words, shown.street == is).hint(hint).show(ui, theme) {
                    shown.street = is;
                }
            }
        });
    });
}

/// The part of a photograph of `size` that covers a box of `into`'s shape, its middle kept.
fn cut(size: Vec2, into: Vec2) -> Rect {
    let whole = Rect::from_min_max(egui::Pos2::ZERO, egui::pos2(1.0, 1.0));
    if size.min_elem() <= 0.0 || into.min_elem() <= 0.0 {
        return whole;
    }
    let (have, want) = (size.x / size.y, into.x / into.y);
    let part = if have > want { Vec2::new(want / have, 1.0) } else { Vec2::new(1.0, have / want) };
    Rect::from_center_size(whole.center(), part)
}

/// Beside the picture: its name and line, for how many people, its four tanks and the two buttons.
fn about(ui: &mut Ui, theme: &Theme, view: f32, plan: &HomePlan, figures: &HomeFigures, shown: &mut Shown, press: &mut Option<Press>) {
    ui.label(RichText::new(t_dyn(&plan.name)).size(theme.font_size_title).color(theme.text_primary()));
    ui.label(RichText::new(t_dyn(&plan.line)).size(theme.font_size_body).color(theme.text_secondary()));
    ui.label(RichText::new(tn("home_plans.people", i64::from(plan.people), &[])).size(theme.font_size_body).color(theme.text_primary()));
    ui.add_space(theme.spacing_sm);
    if let Some(day) = figures.get(&plan.design) {
        // Larger on a larger screen, where there is room for them.
        let most = (theme.touch_target * 4.0).min(ui.available_width() * 0.24);
        let high = (view * 0.12 - theme.touch_target * 0.6).min(most).max(theme.touch_target * 1.2);
        ui.scope(|ui| {
            ui.set_max_width(ui.available_width().min(theme.font_size_body * if large_words(theme, high) { 50.0 } else { 36.0 }));
            cards::Grid::new("home_plans_tanks").plain().min_width(theme.font_size_body * 9.0).max_columns(2).show(ui, theme, TANKS.len(), |ui, i| {
                let (id, name, of, hint) = TANKS[i];
                let Some(day) = day.get(id) else { return };
                tank(ui, theme, *day, high, ink(theme, id), name, of, hint);
            });
        });
        ui.add_space(theme.spacing_xs);
        ui.label(RichText::new(t("home_plans.rest")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
    }
    let walks = device::has(Capability::World3d);
    ui.horizontal_wrapped(|ui| {
        if walks && widgets::Button::primary(t("home_plans.walk")).hint("home_plans.walk_hint").show(ui, theme) {
            *press = Some(Press::Walk(plan.design.clone()));
        }
        if widgets::Button::secondary(t("home_plans.real")).active(shown.books).hint("home_plans.real_hint").show(ui, theme) {
            shown.books = !shown.books;
        }
    });
    if !walks {
        widgets::body_hint(ui, theme, t(device::notice_key(Capability::World3d)));
    }
}

/// Whether a tank `high` points high has larger words beside it: on a television, read from further off.
fn large_words(theme: &Theme, high: f32) -> bool {
    high >= theme.touch_target * 2.5
}

/// One tank `high` points high: how full it is, and at its side its name and how much of how much.
fn tank(ui: &mut Ui, theme: &Theme, day: DayOf, high: f32, ink: Color32, name: &'static str, of: &'static str, hint: &'static str) {
    let size = Vec2::new(high / 1.5, high);
    // The smaller figures have a place after the point; nothing is a plain 0.
    let say = |n: f64| number(n, usize::from(day.needs < 100.0 && n > 0.0));
    let words = tf(of, &[("makes", &say(day.makes)), ("needs", &say(day.needs))]);
    let (named, said) = if large_words(theme, high) { (theme.font_size_heading, theme.font_size_body) } else { (theme.font_size_body, theme.font_size_small) };
    ui.horizontal(|ui| {
        level::show(ui, theme, Shape::Tank, size, day.makes as f32, day.needs as f32, ink);
        ui.add_space(theme.spacing_xs);
        ui.vertical(|ui| {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(t(name)).size(named).color(theme.text_primary()));
            ui.label(RichText::new(words).size(said).color(theme.text_secondary()));
        });
    })
    .response
    .hint(hint);
}

/// The Library's books about building one for real, in their order, each a press that opens it.
fn books(ui: &mut Ui, theme: &Theme, state: &GuiState, slugs: &[String], press: &mut Option<Press>) {
    let title = |slug: &str| {
        let docs = state.tools.library.iter().flat_map(|s| &s.categories).flat_map(|c| &c.entries);
        docs.into_iter().find(|e| e.slug == slug).map(|e| e.title.clone())
    };
    let found: Vec<(&String, String)> = slugs.iter().filter_map(|s| Some((s, title(s)?))).collect();
    ui.add_space(theme.spacing_md);
    ui.label(RichText::new(t("home_plans.books")).size(theme.font_size_body).color(theme.text_primary()));
    ui.add_space(theme.spacing_xs);
    let tiles: Vec<press_tiles::Tile> = found
        .iter()
        .enumerate()
        .map(|(i, (_, title))| press_tiles::Tile {
            icon: "book".into(),
            ink: theme.info(),
            big: None,
            name: format!("{}. {title}", i + 1),
            more: String::new(),
            full: None,
            tip: t("home_plans.book_hint").into(),
        })
        .collect();
    if let Some(i) = press_tiles::grid(ui, theme, "home_plans_books", theme.font_size_body * 16.0, &tiles) {
        *press = Some(Press::Book(found[i].0.clone()));
    }
}

/// The homes as small pictures in a row, each `wide` or as wide as three to a row leave, the one shown framed. The one
/// pressed comes back.
fn pick(ui: &mut Ui, theme: &Theme, plans: &[HomePlan], now: usize, wide: f32) -> Option<usize> {
    let mut pressed = None;
    let gap = theme.spacing_md;
    let wide = wide.min((ui.available_width() - gap * 2.0) / 3.0).floor();
    ui.horizontal_wrapped(|ui| {
        ui.spacing_mut().item_spacing = Vec2::splat(gap);
        for (i, plan) in plans.iter().enumerate() {
            let name = t_dyn(&plan.name);
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(wide, (wide * TALL + theme.spacing_xs + line(theme)).max(touch::min(ui).y)), Sense::click());
            let resp = resp.hint("home_plans.pick_hint");
            resp.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, i == now, name));
            if ui.is_rect_visible(rect) {
                let picture = Rect::from_min_size(rect.min, Vec2::new(wide, wide * TALL));
                ui.painter().add(drawing::shape(ui.ctx(), picture, &format!("home_{}", plan.design), drawing::Fit::Stand));
                let radius = egui::CornerRadius::same(theme.border_radius as u8);
                if i == now || resp.hovered() || resp.has_focus() {
                    let edge = Stroke::new(if i == now { 3.0 } else { 1.0_f32 }, theme.accent());
                    ui.painter().rect_stroke(picture, radius, edge, StrokeKind::Outside);
                }
                let words = if i == now { theme.text_primary() } else { theme.text_secondary() };
                let font = egui::FontId::proportional(theme.font_size_body);
                ui.painter().text(egui::pos2(rect.center().x, rect.max.y), egui::Align2::CENTER_BOTTOM, name, font, words);
            }
            if resp.clicked() {
                pressed = Some(i);
            }
        }
    });
    pressed
}

#[cfg(test)]
#[path = "home_plans_tests.rs"]
mod tests;
