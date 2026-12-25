//! The recipe book's list drawn headless (2026-12-22): its columns stand under their headings, and it stays
//! where it is when a recipe is chosen, though only the rows in view are drawn.

use super::*;
use crate::gui::theme::load_theme;

/// About the width of the Crafting column on his TV.
const SCREEN: egui::Vec2 = egui::Vec2::new(860.0, 900.0);

struct Page {
    ctx: egui::Context,
    theme: Theme,
    state: GuiState,
}

impl Page {
    /// The recipe book on the shipped recipes, every kind shown.
    fn open() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.acting.craft_recipes = crate::gui::load_crafting_recipes(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        let mut page = Self { ctx, theme, state };
        page.frame(Vec::new());
        page
    }

    /// One frame, and every text it drew where it can be seen, with its rectangle.
    fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, egui::Rect)> {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        let out = self.ctx.run_pass(input, |ctx| {
            let stations: Vec<String> = state.acting.craft_recipes.iter().map(|r| station_of(r).to_string()).collect();
            let scope = Scope { stations: stations.iter().map(String::as_str).collect(), structures: true };
            ctx.root_ui(|root| {
                egui::CentralPanel::default().show(root, |ui| {
                    ui.set_max_height(700.0);
                    draw_recipes(ui, theme, state, &scope)
                })
            });
        });
        out.shapes
            .iter()
            .filter_map(|s| match &s.shape {
                egui::Shape::Text(t) => Some((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()), s.clip_rect)),
                _ => None,
            })
            .filter(|(_, at, clip)| clip.contains_rect(*at))
            .map(|(words, at, _)| (words, at))
            .collect()
    }

    /// The recipes in view, each with the top of its name.
    fn rows(&mut self) -> Vec<(String, f32)> {
        let names: std::collections::HashSet<String> = self.state.acting.craft_recipes.iter().map(|r| r.name.clone()).collect();
        self.frame(Vec::new()).into_iter().filter(|(words, _)| names.contains(words)).map(|(words, at)| (words, at.top())).collect()
    }

    fn choose(&mut self, name: &str) {
        self.state.acting.craft_selected = self.state.acting.craft_recipes.iter().position(|r| r.name == name);
        assert!(self.state.acting.craft_selected.is_some(), "{name} is in the book");
    }
}

/// THE COLUMNS LINE UP (the operator, 2026-07-13: one aligned row a recipe): every station and every time
/// starts where its heading does. Seen red 2026-12-22 with each cell as wide as its words: "Smelter" at eleven
/// places from 115 to 202, its heading at 89.
#[test]
fn every_column_stands_under_its_heading() {
    let mut page = Page::open();
    let drawn = page.frame(Vec::new());
    let left_of = |words: &str| drawn.iter().filter(|(w, _)| w == words).map(|(_, at)| at.left()).collect::<Vec<_>>();
    let smelter = names::station(&page.state, "smelter");
    for (heading, cell) in [(t("crafting.col_station"), smelter.as_str()), (t("crafting.col_time"), "10s")] {
        let (head, cells) = (left_of(heading), left_of(cell));
        assert_eq!(head.len(), 1, "one {heading:?}");
        assert!(cells.len() > 2, "{} rows say {cell:?}", cells.len());
        assert!(cells.iter().all(|x| (x - head[0]).abs() < 0.6), "{cell:?} at {cells:?}, its heading at {}", head[0]);
    }
}

/// CHOOSING A RECIPE MOVES NOTHING. The rows out of view are given the first row's height, so with the
/// first recipe chosen and the list scrolled far down, choosing another must leave every row where it was.
/// Seen red 2026-12-22 with an outline on the chosen row alone: the first recipe chosen, the rows under it 2 points
/// lower; and without that first look, another chosen far down, "Bake Whey Bread" from 325 to 93.
#[test]
fn choosing_a_recipe_does_not_move_the_list() {
    let mut page = Page::open();
    let top = page.rows();
    assert!((10..40).contains(&top.len()), "{} rows in view of {}", top.len(), page.state.acting.craft_recipes.len());
    page.choose(&top[0].0.clone());
    assert_eq!(page.rows(), top, "the first recipe chosen");

    page.frame(vec![egui::Event::PointerMoved(egui::pos2(300.0, 400.0))]);
    for _ in 0..10 {
        page.frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -500.0),
            phase: egui::TouchPhase::Move,
            source: egui::MouseWheelSource::Wheel,
            modifiers: egui::Modifiers::default(),
        }]);
    }
    page.frame(vec![egui::Event::PointerGone]);
    for _ in 0..60 {
        page.frame(Vec::new());
    }
    let down = page.rows();
    assert_eq!(page.rows(), down, "the scroll has come to rest");
    assert!(down.len() > 10 && down.iter().all(|(name, _)| top.iter().all(|(t, _)| t != name)), "far down the list: {down:?}");
    page.choose(&down[5].0.clone());
    assert_eq!(page.rows(), down, "another chosen, far down");
}

/// HOW LONG IT TAKES READS THE WAY A PERSON SAYS IT, here and on the website (scripts/tests/crafting-web.test.js reads
/// these very examples). Seen in the game 2026-12-22 with the number as it came: "14.436s" for a jerrycan.
#[test]
fn a_craft_time_reads_the_way_a_person_says_it() {
    for (secs, want) in [
        (0.02, "0.1s"),
        (0.252, "0.3s"),
        (6.012, "6s"),
        (14.436, "14s"),
        (30.0, "30s"),
        (60.036, "60s"),
        (258.0, "4.3 min"),
        (1800.0, "30 min"),
        (63000.0, "18 h"),
    ] {
        assert_eq!(time_words(secs), want, "{secs} seconds");
    }
}
