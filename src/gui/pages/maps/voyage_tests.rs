//! The fleet's way on the Galaxy view (voyage.rs): the file as it ships, the stops it gives, its words, and the press that shows it.

use super::*;

const ALPHA: DVec3 = DVec3::new(3.09, -3.02, -0.05);

fn voyage(jumps_made: usize) -> Voyage {
    let star = |star: &str, also: &str| Star { star: star.into(), also: also.into() };
    Voyage { way: vec![star("Sol", ""), star("Alpha", "the near one"), star("Beyond", "")], jump_ly: 1.0, stop_days: 7.0, jumps_made }
}

fn route(jumps_made: usize) -> Route {
    Route::of(&voyage(jumps_made), |n| match n {
        "Alpha" => Some(ALPHA),
        "Beyond" => Some(ALPHA + 2.5 * DVec3::Z),
        _ => None,
    })
    .expect("a route")
}

/// The file reads, and the first star is the operator's five jumps and four stops of a week (mothership-master-plan.md 1.23).
#[test]
fn the_file_as_it_ships_reads() {
    let file = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/fleet/voyage.json")).expect("data/fleet/voyage.json");
    let voyage: Voyage = serde_json::from_str(&file).expect("it reads");
    assert_eq!((voyage.jump_ly, voyage.stop_days, voyage.jumps_made), (1.0, 7.0, 0));
    let bytes = std::fs::read(concat!(env!("HUMANITY_REPO_ROOT"), "/data/stars-map.bin")).expect("the star catalog");
    let stars = super::super::galaxy_view::parse_stars_map(&bytes).expect("it reads");
    let find = |n: &str| stars.iter().find(|s| s.name.as_deref() == Some(n)).map(|s| DVec3::new(s.x as f64, s.y as f64, s.z as f64));
    let route = Route::of(&voyage, find).expect("every star of the way is in the catalog");
    assert_eq!(route.places.iter().take_while(|p| p.at == DVec3::ZERO || p.star.is_none()).count(), 5, "home and four stops");
}

#[test]
fn a_jump_is_never_longer_than_the_drive_reaches() {
    let r = route(0);
    assert_eq!(r.places.len(), 1 + 4 + 1 + 2 + 1, "4.3 light years are five jumps, 2.5 are three");
    for (i, leg) in r.places.windows(2).enumerate() {
        assert!((leg[1].at - leg[0].at).length() <= 1.0 + 1.0e-9, "jump {i}");
    }
    assert_eq!((r.stop_number(1), r.stop_number(4), r.stop_number(6)), (1, 4, 1), "counted from the last star");
    assert!(Route::of(&voyage(0), |_| None).is_none(), "a star nobody knows: no line");
}

#[test]
fn it_says_where_the_fleet_is_and_what_is_left() {
    let next = |star: &str, ly: &str, jumps: usize, days: &str| tf("maps.voyage.next", &[("star", &star), ("ly", &ly), ("jumps", &jumps), ("days", &days)]);
    let alpha = aside("Alpha", "the near one");
    assert_eq!(route(0).words(), format!("{}\n{}", t("maps.voyage.at_earth"), next(&alpha, "4.3", 5, "28")));
    // At a stop the drive charges before it goes on.
    assert_eq!(route(2).words(), format!("{}\n{}", tf("maps.voyage.at_stop", &[("n", &2), ("ly", &"2.0")]), next(&alpha, "2.3", 3, "21")));
    assert_eq!(route(5).words(), format!("{}\n{}", tf("maps.voyage.at_star", &[("star", &alpha), ("ly", &"4.3")]), next("Beyond", "2.5", 3, "14")));
    assert_eq!(route(99).words(), tf("maps.voyage.at_star", &[("star", &"Beyond"), ("ly", &"5.0")]), "the last star: nothing is next");
}

/// A press on the corner's words brings the whole way into the picture, and large.
#[test]
fn a_press_shows_the_whole_way() {
    let size = Vec2::new(1280.0, 900.0);
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    let mut state = crate::gui::GuiState::default();
    state.tools.maps.view = crate::gui::pages::maps::MapView::Galactic;
    let mut frame = |events: Vec<egui::Event>| {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)), events, ..Default::default() };
        let out = ctx.run_pass(input, |ctx| crate::gui::pages::maps::draw(ctx, &theme, &mut state));
        let found = out.shapes.iter().find_map(|s| match &s.shape {
            Shape::Text(t) if t.galley.text().ends_with(humanity_core::i18n::t("maps.voyage.show")) => Some(t.galley.rect.translate(t.pos.to_vec2())),
            _ => None,
        });
        (found, state.tools.maps.zoom, state.tools.maps.pan)
    };
    frame(Vec::new());
    let (words, zoom, _) = frame(Vec::new());
    let at = words.expect("the words stand in the corner").center();
    assert_eq!(zoom, 1.0);
    let button = |pressed| egui::Event::PointerButton { pos: at, button: egui::PointerButton::Primary, pressed, modifiers: Default::default() };
    frame(vec![egui::Event::PointerMoved(at)]);
    frame(vec![button(true)]);
    frame(vec![button(false)]);
    let (_, zoom, pan) = frame(Vec::new());
    assert!(zoom > 10.0 && pan != Vec2::ZERO, "zoom {zoom}, pan {pan:?}");
}

#[test]
fn the_whole_way_fits_in_view() {
    let (r, half) = (route(0), 400.0);
    let (zoom, pan) = r.in_view(half);
    let scale = half / 50.0 * zoom as f64;
    let far = r.places.iter().map(|p| (p.at.x * scale + pan.x as f64).abs().max((-p.at.y * scale + pan.y as f64).abs())).fold(0.0, f64::max);
    assert!((0.55 * half..0.65 * half).contains(&far), "{far}");
}

#[test]
#[ignore = "GPU snapshot; run via `just snapshots` (single-threaded)"]
fn snapshot_maps_voyage() {
    crate::gui::ui_snapshots::render_page_png("maps_voyage", 1280, 900, |ctx, theme, state| {
        state.tools.maps.view = crate::gui::pages::maps::MapView::Galactic;
        let r = Route::read(|n| (n == "Rigil Kentaurus").then_some(ALPHA)).expect("the fleet's way");
        (state.tools.maps.zoom, state.tools.maps.pan) = r.in_view(330.0);
        crate::gui::pages::maps::draw(ctx, theme, state);
    });
}
