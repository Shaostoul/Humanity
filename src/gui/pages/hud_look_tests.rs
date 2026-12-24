//! The game's screen as its look has it, as a frame hands it to the painter.

use super::*;
use egui::{pos2, vec2, FullOutput, Shape};

fn context(theme: &Theme) -> egui::Context {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    ctx
}

fn drawn(ctx: &egui::Context, draw: &dyn Fn(&Painter)) -> Vec<Shape> {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(800.0, 600.0))), ..Default::default() };
    let out: FullOutput = ctx.run_pass(input, |ctx| draw(&ctx.layer_painter(egui::LayerId::background())));
    out.shapes.into_iter().map(|s| s.shape).collect()
}

const CENTER: Pos2 = pos2(400.0, 300.0);

/// EVERY SHAPE OF THE CROSSHAIR IS AS LARGE AS ASKED, in its colour, and in the colour of what it is on; its
/// edge lies round it and under it. The plain one is the white dot the game always had.
#[test]
fn the_crosshair_is_as_large_as_asked_and_says_what_it_is_on() {
    let ctx = context(Theme::as_shipped());
    let plain = drawn(&ctx, &|p| crosshair(p, &GameLook::default(), CENTER, None));
    assert!(matches!(plain.as_slice(), [Shape::Circle(c)] if c.radius == 3.0 && c.fill == Theme::c32(&GameLook::default().color)), "{plain:?}");
    let colors = |s: &Shape| match s {
        Shape::Circle(c) if c.fill == Color32::TRANSPARENT => c.stroke.color,
        Shape::Circle(c) => c.fill,
        Shape::Rect(r) => r.fill,
        other => panic!("{other:?}"),
    };
    for shape in [Crosshair::Dot, Crosshair::Ring, Crosshair::Cross, Crosshair::CrossDot] {
        let look = GameLook { crosshair: shape, size: 24.0, thick: 2.0, color: (0.0, 1.0, 0.0, 1.0), ..Default::default() };
        let all = drawn(&ctx, &|p| crosshair(p, &look, CENTER, None));
        assert!(all.iter().all(|s| colors(s) == Color32::GREEN), "{shape:?} in its colour");
        let around = all.iter().fold(Rect::NOTHING, |r, s| r.union(s.visual_bounding_rect()));
        assert!((around.width() - 24.0).abs() <= 1.0 && (around.height() - 24.0).abs() <= 1.0 && around.center().distance(CENTER) < 0.6, "{shape:?}: {around:?}");
        let on = drawn(&ctx, &|p| crosshair(p, &look, CENTER, Some(Color32::RED)));
        assert!(on.iter().all(|s| colors(s) == Color32::RED), "{shape:?} says it is on something");
        let edged = GameLook { edge: 2.0, edge_color: (0.0, 0.0, 1.0, 1.0), ..look };
        let both = drawn(&ctx, &|p| crosshair(p, &edged, CENTER, None));
        assert_eq!(both.len(), all.len() * 2, "{shape:?} with an edge");
        let (under, over) = both.split_at(all.len());
        assert!(under.iter().all(|s| colors(s) == Color32::BLUE) && over.iter().all(|s| colors(s) == Color32::GREEN), "{shape:?}: the edge lies under it");
        assert!((under[0].visual_bounding_rect().height() - over[0].visual_bounding_rect().height() - 4.0).abs() < 0.6, "{shape:?}: as wide as asked, on both sides");
    }
}

/// THE BARS TAKE THEIR SIZE AND SAY THEIR STATE IN THE THEME'S OWN COLOURS, the needs' follow the health's,
/// and a small window keeps its middle for the compass.
#[test]
fn the_bars_follow_the_look() {
    let mut theme = Theme::as_shipped().clone();
    (theme.game.bar_length, theme.game.bar_height) = (300.0, 24.0);
    let ctx = context(&theme);
    let bars = |now: f32, window: f32| -> Vec<(Rect, Color32)> {
        let all = drawn(&ctx, &|p| assert_eq!(health(p, &theme, pos2(10.0, 10.0), now, 100.0, window), 34.0, "it ends where it says"));
        all.iter().filter_map(|s| if let Shape::Rect(r) = s { Some((r.rect, r.fill)) } else { None }).collect()
    };
    for (now, color) in [(80.0, theme.success()), (40.0, theme.warning()), (10.0, theme.danger())] {
        let two = bars(now, 2000.0);
        assert_eq!(two.iter().map(|b| b.0.width()).collect::<Vec<_>>(), [300.0, 3.0 * now], "{now}: the ground, then as much as there is");
        assert_eq!(two[1].1, color, "{now}");
    }
    assert_eq!(bars(100.0, 500.0)[0].0.width(), 200.0, "two fifths of a small window at most");
    let need = need(&theme.game);
    assert_eq!((need.bar_length, need.bar_height), (180.0, 12.0));
}

/// A CARD OPENED IS MORE SOLID, WITH THE ACCENT ROUND IT; WORDS ON THE WORLD HAVE THEIR EDGE ON ALL SIDES, or
/// none when it is taken off.
#[test]
fn cards_and_words_follow_the_look() {
    let mut theme = Theme::as_shipped().clone();
    let place = Rect::from_min_size(pos2(50.0, 50.0), vec2(200.0, 80.0));
    let of = |theme: &Theme, pinned: bool| -> (u8, Color32) {
        let all = drawn(&context(theme), &|p| card(p, theme, place, pinned));
        let [Shape::Rect(ground), Shape::Rect(edge)] = all.as_slice() else { panic!("{all:?}") };
        (ground.fill.a(), edge.stroke.color)
    };
    let (closed, opened) = (of(&theme, false), of(&theme, true));
    assert!(opened.0 > closed.0 && closed.0 > 150, "{closed:?} {opened:?}");
    assert_eq!((closed.1, opened.1), (Theme::c32(&theme.game.card_edge), theme.accent()));

    let stamps = |theme: &Theme| -> Vec<Pos2> {
        let all = drawn(&context(theme), &|p| words(p, CENTER, Align2::LEFT_TOP, "Water", 12.0, Color32::WHITE));
        all.iter().filter_map(|s| if let Shape::Text(t) = s { Some(t.pos) } else { None }).collect()
    };
    let nine = stamps(&theme);
    let last = *nine.last().expect("the words");
    assert_eq!(nine.len(), 9, "eight for the edge, then the words");
    assert!(nine[..8].iter().all(|p| (p.x - last.x).abs().max((p.y - last.y).abs()) <= theme.game.words_edge + 0.01), "as far out as the look says");
    theme.game.words_edge = 0.0;
    assert_eq!(stamps(&theme).len(), 1, "no edge");
}
