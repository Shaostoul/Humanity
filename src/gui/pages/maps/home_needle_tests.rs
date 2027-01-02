//! The needle home (home_needle.rs): which way it points, that it keeps its words in the picture, what it says, and where a press goes.

use super::*;
use crate::gui::pages::maps::camera::{MapAnchor, MapPose};
use crate::gui::pages::maps::MapView;
use crate::gui::GuiState;

const SCREEN: Vec2 = Vec2::new(1280.0, 900.0);

/// An eye at the origin looking along -Z, up +Y, at a canvas of 800 x 600.
fn looking() -> MapProjector {
    let pose = MapPose { look_at: DVec3::NEG_Z, eye: DVec3::ZERO, forward: DVec3::NEG_Z, right: DVec3::X, up: DVec3::Y, distance: 1.0, fov_y: 0.8 };
    MapProjector::new(pose, Rect::from_min_size(Pos2::ZERO, Vec2::new(800.0, 600.0)))
}

#[test]
fn it_points_the_shortest_way_and_only_out_of_the_picture() {
    let proj = looking();
    let way = |x: f64, y: f64, z: f64, r: f64| way_to(&proj, DVec3::new(x, y, z) * 1.0e9, r).map(|w| [w.x.round(), w.y.round()]);
    assert_eq!(way(0.1, 0.1, -1.0, 6.4e6), None, "in the picture");
    assert_eq!(way(5.0, 0.0, -1.0, 6.4e6), Some([1.0, 0.0]), "to the right");
    assert_eq!(way(0.0, 5.0, -1.0, 6.4e6), Some([0.0, -1.0]), "up is up");
    assert_eq!(way(-0.1, 0.0, 1.0, 6.4e6), Some([-1.0, 0.0]), "behind the eye, a little to the left");
    assert!(way(0.0, 0.0, 1.0, 6.4e6).is_some(), "straight behind: some way");
    // Its middle is out at 45 degrees, its near side is not (the picture ends at 29.4 degrees to the side).
    assert_eq!(way(1.0, 0.0, -1.0, 0.5e9), None, "a part of it is in the picture");
    assert_eq!(way(1.0, 0.0, -1.0, 0.2e9), Some([1.0, 0.0]));
    assert_eq!(way(0.0, 0.0, -1.0, 2.0e9), None, "the eye is inside it");
}

#[test]
fn distances_and_light_are_said_in_units_that_fit() {
    assert_eq!(far_words(384_400_000.0), "384,400 km");
    assert_eq!(light_words(384_400_000.0), tf("maps.needle.light_seconds", &[("n", &"1.3")]));
    assert_eq!(light_words(225.0e9), tf("maps.needle.light_minutes", &[("n", &"13")]));
    assert_eq!(light_words(4.5e12), tf("maps.needle.light_hours", &[("n", &"4.2")]));
    assert_eq!(far_words(2.1 * M_PER_LY), tf("maps.needle.light_years", &[("n", &"2.1")]));
    assert_eq!(light_words(2.1 * M_PER_LY), tf("maps.needle.light_ages", &[("n", &"2.1")]));
}

/// A page and the words on it, each with where it stands.
pub(in crate::gui::pages::maps) struct Page {
    ctx: egui::Context,
    theme: Theme,
    pub state: GuiState,
}

impl Page {
    pub fn new() -> Self {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut state = GuiState::default();
        state.tools.maps.view = MapView::System;
        Self { ctx, theme, state }
    }

    pub fn frame(&mut self, events: Vec<egui::Event>) -> Vec<(String, Rect)> {
        fn walk(shape: &Shape, found: &mut Vec<(String, Rect)>) {
            match shape {
                Shape::Text(t) => found.push((t.galley.text().to_string(), t.galley.rect.translate(t.pos.to_vec2()))),
                Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
                _ => {}
            }
        }
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)), events, ..Default::default() };
        let (theme, state) = (&self.theme, &mut self.state);
        let out = self.ctx.run_pass(input, |ctx| crate::gui::pages::maps::draw(ctx, theme, state));
        let mut found = Vec::new();
        out.shapes.iter().for_each(|s| walk(&s.shape, &mut found));
        found
    }

    /// The needle's words, once the page has settled.
    fn needle(&mut self) -> Option<(String, Rect)> {
        self.frame(Vec::new());
        self.frame(Vec::new());
        let start = labelled(numbers::body_name("earth"), "");
        self.frame(Vec::new()).into_iter().rfind(|(w, _)| w.starts_with(start.trim_end()) && w.contains('\n'))
    }

    pub fn press(&mut self, at: Pos2) {
        let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
    }
}

/// With the map on Mars, Earth is out of the picture: the needle names it, and a press takes the map there. On the whole Solar
/// System Earth is in the picture and there is no needle.
#[test]
fn from_mars_it_leads_home() {
    let mut page = Page::new();
    page.state.tools.maps.camera = crate::gui::pages::maps::MapCamera::overview(11.0 * humanity_core::cosmos::M_PER_AU);
    assert_eq!(page.needle(), None, "Earth is in the picture");
    page.state.tools.maps.camera.anchor = MapAnchor::Body("mars".into());
    page.state.tools.maps.camera.set_distance(1.0e8);
    let (words, at) = page.needle().expect("a needle");
    assert!(words.contains("km") && Rect::from_min_size(Pos2::ZERO, SCREEN).contains_rect(at), "{words:?} at {at:?}");
    page.press(at.center());
    let maps = &page.state.tools.maps;
    let to = maps.camera.fly.as_ref().map_or(&maps.camera.anchor, |f| &f.to);
    assert_eq!(to, &MapAnchor::Body("earth".into()), "a press goes home");
}

/// On the Galaxy view, pushed so far aside that Sol is out of the picture.
#[test]
fn from_among_the_stars_it_leads_home() {
    let mut page = Page::new();
    page.state.tools.maps.view = MapView::Galactic;
    assert_eq!(page.needle(), None, "Sol is in the picture");
    page.state.tools.maps.pan = Vec2::new(-3000.0, 400.0);
    let (words, at) = page.needle().expect("a needle");
    let years = humanity_core::i18n::t("maps.needle.light_ages").split_once("{{n}}").unwrap().1;
    assert!(words.ends_with(years), "{words:?}");
    page.press(at.center());
    assert_eq!(page.state.tools.maps.pan, Vec2::ZERO, "a press goes home");
}

/// WHEREVER IT POINTS, the needle and its words stay in the picture, clear of what stands there already.
#[test]
fn it_stays_in_the_picture_and_clear_of_the_readouts() {
    let page = Page::new();
    let (room, taken) = (Rect::from_min_size(Pos2::new(10.0, 104.0), Vec2::new(620.0, 500.0)), Rect::from_min_size(Pos2::new(380.0, 480.0), Vec2::new(250.0, 124.0)));
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)), ..Default::default() };
    let _ = page.ctx.run_pass(input, |ctx| {
        let paint = ctx.layer_painter(egui::LayerId::background());
        for i in 0..48 {
            let way = Vec2::angled(i as f32 * std::f32::consts::TAU / 48.0);
            let n = Needle::lay_out(&paint, &page.theme, room, way, Some(225.0e9), &[taken]);
            assert!(room.expand(0.5 * LONG).contains_rect(n.block), "{way:?}: {:?}", n.block);
            assert!(room.expand(0.5).contains(n.tip) && !taken.intersects(n.block), "{way:?}: {:?}", n.block);
            assert!((n.tip - room.center()).normalized().dot(way) > 0.999, "{way:?}: it points from the middle outwards");
        }
    });
}

/// From Mars, and from 500 light years off.
#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_needle() {
    crate::gui::pages::maps::set_clock_for_snapshot(Some(843_782_400.0));
    crate::gui::ui_snapshots::render_page_png("maps_needle", 1280, 900, |ctx, theme, state| {
        state.tools.maps.view = MapView::System;
        state.tools.maps.camera.anchor = MapAnchor::Body("mars".into());
        state.tools.maps.camera.set_distance(1.0e8);
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
    crate::gui::pages::maps::set_clock_for_snapshot(None);
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_needle_stars() {
    crate::gui::ui_snapshots::render_page_png("maps_needle_stars", 1280, 900, |ctx, theme, state| {
        state.tools.maps.view = MapView::Galactic;
        state.tools.maps.pan = Vec2::new(-3000.0, 400.0);
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
}
