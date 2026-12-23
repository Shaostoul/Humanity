// Child of gui/attack_alert.rs: the attack alert's tests (BUG-569, 2026-12-20). Settings' test
// button raises it for its 3 seconds whatever clock the world is on, it paints the screen's edges
// and takes every line of the UI in its colour, gives egui's strokes back when it ends, and follows
// the person's style (None shows nothing, Solid and the master switch's Off hold still in danger).
// No window: a headless egui context. Each test was seen failing once on purpose; what it saw red
// is at the test.

use super::*;
use crate::gui::theme::attack as atk;
use crate::gui::GuiState;

fn headless() -> (Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

const SCREEN: egui::Vec2 = egui::vec2(1400.0, 1800.0);

/// One frame of Settings > Animations, tall enough that the whole section is on screen.
fn frame(ctx: &Context, theme: &mut Theme, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
    let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, SCREEN)), events, ..Default::default() };
    ctx.run_pass(input, |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| crate::gui::pages::settings::draw_animations_content(ui, theme, state)));
    })
}

/// Where `words` are drawn on the frame `out`.
fn at(out: &egui::FullOutput, words: &str) -> Rect {
    crate::gui::screen_surface::find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("{words:?} is drawn")).rect
}

/// A person's click on `words`: the pointer moved there, pressed and let go.
fn click(ctx: &Context, theme: &mut Theme, state: &mut GuiState, words: &str) {
    frame(ctx, theme, state, Vec::new());
    let out = frame(ctx, theme, state, Vec::new());
    let pos = at(&out, words).center();
    let m = egui::Modifiers::default();
    frame(ctx, theme, state, vec![egui::Event::PointerMoved(pos)]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
    frame(ctx, theme, state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
}

/// The test button raises the alert, and it stays up for its 3 seconds and ends after them, read
/// by the frame's own `settle` (engine/frame_settles.rs calls it once a frame). The app has been
/// open a day here, so a clock other than the alert's own (egui's, the world's) is nowhere near
/// it. Seen red on 2026-12-20 with the button stamping egui's clock as it did before BUG-569
/// (`ui.ctx().input(|i| i.time)`): "the test alert ended on the frame after the press".
#[test]
fn the_test_button_raises_the_alert_for_its_three_seconds() {
    let (ctx, mut theme) = headless();
    let mut state = GuiState::default();
    shift_clock(86_400.0);
    click(&ctx, &mut theme, &mut state, &humanity_core::i18n::t("settings.animations.test_attack"));
    assert!(state.acting.attack_pulse_active, "the press raised the alert");
    settle(&mut state.acting);
    assert!(state.acting.attack_pulse_active, "the test alert ended on the frame after the press");
    assert!(now(&theme, &state.acting, true).is_some(), "on a page, the alert shows (Pulse red, the default)");
    shift_clock(SECONDS - 0.5);
    frame(&ctx, &mut theme, &mut state, Vec::new());
    settle(&mut state.acting);
    assert!(state.acting.attack_pulse_active, "still up {} s after the press", SECONDS - 0.5);
    shift_clock(1.0);
    settle(&mut state.acting);
    assert!(!state.acting.attack_pulse_active, "ended {} s after the press", SECONDS + 0.5);
    assert!(now(&theme, &state.acting, true).is_none(), "and shows nothing once ended");
}

/// A hit raises the alert on a page and never over the world (its HUD has its own signs), and a
/// second hit keeps it up 3 seconds from the second. Seen red with `now` ignoring the page:
/// "the alert shows over the world".
#[test]
fn a_hit_shows_on_a_page_and_not_over_the_world() {
    let theme = crate::gui::theme::load_theme();
    let mut state = GuiState::default();
    hit(&mut state.acting);
    assert!(now(&theme, &state.acting, true).is_some(), "a hit shows on a page");
    assert!(now(&theme, &state.acting, false).is_none(), "the alert shows over the world");
    shift_clock(2.5);
    hit(&mut state.acting);
    shift_clock(2.5);
    settle(&mut state.acting);
    assert!(state.acting.attack_pulse_active, "a second hit keeps it up 3 s from the second");
}

/// While up, every line takes the alert's colour: the theme's `border` (which our widgets outline
/// with) and egui's own strokes; when it ends they are given back exactly, and a theme applied
/// while it was up is the one given back. Seen red with `begin` not giving the strokes back:
/// "egui's separators stay in the alert's colour after it ends".
#[test]
fn the_lines_take_the_alert_and_are_given_back() {
    let (ctx, mut theme) = headless();
    let before = Strokes::read(&ctx.global_style().visuals);
    let token = theme.border();
    let l = Look { colour: theme.danger(), strength: 1.0 };
    theme.alert_edges = Some(l.line());
    begin(&ctx, Some(l));
    assert_eq!(theme.border(), theme.danger(), "the theme's border answers the alert's colour");
    let during = Strokes::read(&ctx.global_style().visuals);
    assert_eq!(during, before.in_colour(theme.danger()), "egui's strokes take the alert's colour");
    assert!(during.window.width >= 1.0 && during.noninteractive.width >= 1.0, "each at least a point wide");
    theme.alert_edges = None;
    begin(&ctx, None);
    assert_eq!(Strokes::read(&ctx.global_style().visuals), before, "egui's separators stay in the alert's colour after it ends");
    assert_eq!(theme.border(), token, "the border token is back");

    // A theme applied while the alert is up (Settings' editor) is what comes back.
    begin(&ctx, Some(l));
    let mut edited = theme.clone();
    edited.border = (0.2, 0.4, 0.6, 1.0);
    edited.apply_to_egui(&ctx);
    let applied = Strokes::read(&ctx.global_style().visuals);
    begin(&ctx, Some(l));
    assert_eq!(Strokes::read(&ctx.global_style().visuals), applied.in_colour(theme.danger()));
    begin(&ctx, None);
    assert_eq!(Strokes::read(&ctx.global_style().visuals), applied, "the theme applied meanwhile is given back, not the one before");
}

/// The glow lies along all four edges in the alert's colour, fading to nothing inside, on the
/// urgent layer over the page; None (sound only) and a zero strength paint nothing. Seen red with
/// the glow's inner points left in the colour: "an inner point is not clear".
#[test]
fn the_glow_lies_on_the_edges_over_the_page() {
    let (ctx, mut theme) = headless();
    let mut state = GuiState::default();
    let screen = Rect::from_min_size(egui::Pos2::ZERO, SCREEN);
    let l = Look { colour: theme.danger(), strength: 1.0 };
    let glow_of = |out: &egui::FullOutput| -> Option<(usize, std::sync::Arc<egui::Mesh>)> {
        out.shapes.iter().enumerate().find_map(|(i, s)| match &s.shape {
            egui::Shape::Mesh(m) if m.vertices.len() == 8 && m.vertices.iter().any(|v| v.color != Color32::TRANSPARENT) => Some((i, m.clone())),
            _ => None,
        })
    };
    let input = || egui::RawInput { screen_rect: Some(screen), ..Default::default() };
    let out = ctx.run_pass(input(), |ctx| {
        ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| crate::gui::pages::settings::draw_animations_content(ui, &mut theme, &mut state)));
        draw(ctx, &theme, Some(l));
    });
    let (i, mesh) = glow_of(&out).expect("the alert paints its glow");
    let edge = theme.danger().gamma_multiply(theme.attack_glow_alpha);
    // The glow fades to nothing this far in: the inner rectangle's corners.
    let inner = screen.shrink(screen.width().min(screen.height()) * theme.attack_glow_depth);
    let inner_corners = [inner.left_top(), inner.right_top(), inner.right_bottom(), inner.left_bottom()];
    for v in &mesh.vertices {
        let on_edge = v.pos.x <= screen.left() || v.pos.x >= screen.right() || v.pos.y <= screen.top() || v.pos.y >= screen.bottom();
        if on_edge {
            assert_eq!(v.color, edge, "a point on the screen's edge at {:?} is the alert's colour", v.pos);
        } else {
            assert_eq!(v.color, Color32::TRANSPARENT, "an inner point is not clear: {:?}", v.pos);
            assert!(inner_corners.iter().any(|c| c.distance(v.pos) < 0.01), "inner point {:?} is a corner of {inner:?}", v.pos);
        }
    }
    assert_eq!(mesh.vertices.iter().filter(|v| v.color == edge).count(), 4, "all four corners of the screen glow");
    let last_text = out.shapes.iter().rposition(|s| matches!(s.shape, egui::Shape::Text(_))).expect("the page drew words");
    assert!(i > last_text, "the glow is painted over the page's words");

    // None (sound only): no look, no glow.
    theme.attack_indicator_style = atk::NONE;
    assert_eq!(look(&theme, 1.0), None, "None (sound only) has no look");
    let out = ctx.run_pass(input(), |ctx| draw(ctx, &theme, look(&theme, 1.0)));
    assert!(glow_of(&out).is_none(), "None (sound only) paints nothing");
    assert!(glow_mesh(screen, theme.danger(), 0.0, 100.0).is_empty(), "no strength, no glow");
}

/// Each style's colour: Pulse red pulses the danger token, Pulse yellow the warning token, Flash
/// white blinks between strong text and danger, and Solid (no motion), or any style with the
/// Animations master switch Off, holds still in danger. Seen red with Pulse red still painting
/// pure red (255, 0, 0) as before BUG-569: "Pulse red's colour is the theme's danger".
#[test]
fn each_style_takes_its_token_and_solid_holds_still() {
    let mut theme = crate::gui::theme::load_theme();
    theme.animations_enabled = true;
    theme.attack_indicator_speed = 1.0;
    let (a, b) = (0.1_f32, 0.5_f32);

    theme.attack_indicator_style = atk::PULSE_RED;
    let (la, lb) = (look(&theme, a).unwrap(), look(&theme, b).unwrap());
    assert_eq!(la.colour, theme.danger(), "Pulse red's colour is the theme's danger");
    assert_ne!(la.strength, lb.strength, "Pulse red moves");
    assert!((0.55..=1.0).contains(&la.strength) && (0.55..=1.0).contains(&lb.strength));

    theme.attack_indicator_style = atk::PULSE_YELLOW;
    assert_eq!(look(&theme, a).unwrap().colour, theme.warning(), "Pulse yellow's colour is the theme's warning");

    theme.attack_indicator_style = atk::FLASH_WHITE;
    let seen: Vec<Color32> = (0..40).map(|k| look(&theme, k as f32 * 0.02).unwrap().colour).collect();
    assert!(seen.contains(&theme.text_strong()) && seen.contains(&theme.danger()), "Flash white blinks between strong text and danger");

    theme.attack_indicator_style = atk::BORDER_ONLY;
    assert_eq!(look(&theme, a), Some(Look { colour: theme.danger(), strength: 1.0 }));
    assert_eq!(look(&theme, a), look(&theme, b), "Solid (no motion) holds still");

    theme.attack_indicator_style = atk::PULSE_RED;
    theme.animations_enabled = false;
    assert_eq!(look(&theme, a), Some(Look { colour: theme.danger(), strength: 1.0 }), "the master switch's Off holds danger");
    assert_eq!(look(&theme, a), look(&theme, b), "and holds still");

    // The menu's separator and lit word take the same line colour (escape_menu.rs).
    theme.animations_enabled = true;
    let l = look(&theme, a).unwrap();
    assert_eq!(crate::gui::pages::escape_menu::channeling_color(&theme, a, true, theme.accent()), l.line());
}

/// BUG-686: no style flashes more than three times in any one second, at any speed a person can set or
/// type into theme.ron, because faster flashing can cause seizures. Counted the way the standard does:
/// each time the lines go from dim to bright is one flash.
#[test]
fn no_style_flashes_more_than_three_times_in_any_second() {
    const FPS: usize = 240;
    let mut theme = crate::gui::theme::load_theme();
    theme.animations_enabled = true;
    for style in [atk::PULSE_RED, atk::PULSE_YELLOW, atk::FLASH_WHITE] {
        theme.attack_indicator_style = style;
        for speed in [0.5, 1.0, 3.0, 5.0, 50.0, f32::INFINITY] {
            theme.attack_indicator_speed = speed;
            let light: Vec<i32> = (0..FPS * 6)
                .map(|k| {
                    let c = look(&theme, k as f32 / FPS as f32).unwrap().line();
                    c.r() as i32 + c.g() as i32 + c.b() as i32
                })
                .collect();
            let middle = (light.iter().min().unwrap() + light.iter().max().unwrap()) / 2;
            let flashes: Vec<usize> = (1..light.len()).filter(|&k| light[k - 1] <= middle && light[k] > middle).collect();
            let most = flashes.iter().map(|&a| flashes.iter().filter(|&&b| b >= a && b < a + FPS).count()).max().unwrap_or(0);
            assert!(most <= 3, "style {style} at speed {speed}: {most} flashes in one second");
            assert!(!flashes.is_empty(), "style {style} at speed {speed} still moves");
        }
    }
}
