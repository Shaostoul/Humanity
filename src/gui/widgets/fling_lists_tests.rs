// Child of widgets/fling.rs (#[path]): the long lists of the app's pages flicked with a finger on a
// phone, headless, as pages/menu/menu_tests.rs flicks the Menu.

use crate::gui::{GuiPage, GuiState, How};
use crate::gui::theme::Theme;

struct Preview;
impl Drop for Preview {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
    }
}

const PHONE: egui::Vec2 = egui::vec2(412.0, 915.0);

/// Every text drawn this frame and the top of where it is.
fn texts(out: &egui::FullOutput) -> Vec<(String, f32)> {
    fn walk(shape: &egui::Shape, found: &mut Vec<(String, f32)>) {
        match shape {
            egui::Shape::Text(t) => {
                let words = t.galley.text().trim().to_string();
                if !words.is_empty() {
                    found.push((words, t.pos.y + t.galley.rect.min.y));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, &mut found);
    }
    found
}

/// A finger flicking `page`'s list up on a phone at 20 frames a second, as egui-winit hands one over
/// (the Menu's test): press at 700, drag up 60 points a frame to 460, lift at 400. Returns how far a
/// text low on the page moved while the finger held it, and its height each frame from the lift on.
fn flick(page: GuiPage, reduce: bool) -> (f32, Vec<f32>) {
    humanity_core::platform::device::set_phone_preview_here(Some(true));
    let _p = Preview;
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let mut theme: Theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.0;
        s.interaction.tooltip_delay = 1.0e6;
    });
    let mut state = GuiState::default();
    state.prefs.settings.reduce_motion = reduce;
    state.go(page, How::Replace);
    // Settings opens on its nine pictures, which fit a phone: a long part of it is what is flicked.
    if page == GuiPage::Settings {
        state.go_to(crate::gui::history::Place::settings(crate::gui::SettingsCategory::Graphics), How::Replace);
    }
    let mut t = 0.0;
    let mut tick = |events: Vec<egui::Event>| -> egui::FullOutput {
        t += 0.05;
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, PHONE)), time: Some(t), events, ..Default::default() };
        ctx.run_pass(input, |ctx| {
            crate::gui::dispatch::draw_tool_page(ctx, page, &mut theme, &mut state);
        })
    };
    let at = |y: f32| egui::pos2(200.0, y);
    let touch = |y: f32, phase: egui::TouchPhase| egui::Event::Touch { device_id: egui::TouchDeviceId(0), id: egui::TouchId(0), phase, pos: at(y), force: None };
    let button = |y: f32, pressed: bool| egui::Event::PointerButton { pos: at(y), button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
    let moved = |y: f32| vec![touch(y, egui::TouchPhase::Move), egui::Event::PointerMoved(at(y))];
    let mut out = tick(vec![]);
    for _ in 0..4 {
        out = tick(vec![]);
    }
    // The text drawn once nearest a place low on the screen, followed by its words.
    let start = texts(&out);
    let (words, top) = start
        .iter()
        .filter(|(w, y)| (640.0..1000.0).contains(y) && start.iter().filter(|(o, _)| o == w).count() == 1)
        .min_by(|a, b| (a.1 - 820.0).abs().total_cmp(&(b.1 - 820.0).abs()))
        .map(|(w, y)| (w.clone(), *y))
        .unwrap_or_else(|| panic!("a text low on {page:?}'s screen to follow: {start:?}"));
    let y_of = |out: &egui::FullOutput| texts(out).into_iter().find(|(w, _)| *w == words).map(|(_, y)| y).unwrap_or(f32::NAN);
    tick(vec![touch(700.0, egui::TouchPhase::Start), egui::Event::PointerMoved(at(700.0)), button(700.0, true)]);
    let mut held = top;
    for y in [640.0, 580.0, 520.0, 460.0] {
        held = y_of(&tick(moved(y)));
    }
    let mut lift = moved(400.0);
    lift.extend([touch(400.0, egui::TouchPhase::End), button(400.0, false), egui::Event::PointerGone]);
    let mut ys = vec![y_of(&tick(lift))];
    for _ in 0..12 {
        ys.push(y_of(&tick(vec![])));
    }
    (top - held, ys)
}

/// SETTINGS, ITS LONGEST PART, KEEPS SCROLLING AFTER A FLICK (2026-12-01; the operator, after the
/// Menu's fling on his phone: standard on every long list, Settings first). The list follows the
/// finger 1:1 and goes on after the lift, slowing, unless Reduce motion is on, when it stops where
/// the finger let go. Seen red 2026-12-01 against Settings' own egui ScrollArea: "the list follows
/// the finger 1:1: 0 points for 240 (reduce motion false)".
#[test]
fn a_flick_keeps_settings_scrolling() {
    for reduce in [false, true] {
        let (dragged, ys) = flick(GuiPage::Settings, reduce);
        assert!((dragged - 240.0).abs() < 2.0, "the list follows the finger 1:1: {dragged} points for 240 (reduce motion {reduce})");
        let lifted = ys[0];
        if reduce {
            assert!(ys.iter().all(|y| (y - lifted).abs() < 0.5), "with Reduce motion the list stops where the finger let go: {ys:?}");
            continue;
        }
        let half_second = lifted - ys[10];
        assert!(half_second > 150.0, "the list keeps going after the finger lifts: {half_second} points in half a second ({ys:?})");
    }
}

/// A LIST INSIDE A PAGE THAT SCROLLS: the finger moves the one it is on, never both. On a list with nothing more to
/// show, it moves the page. (2026-12-24, the Workshop on a phone held sideways.)
#[test]
fn a_finger_on_a_list_inside_another_moves_that_one_alone() {
    let run = |rows: usize, from: f32| -> (f32, f32) {
        let ctx = crate::gui::headless::context();
        let mut t = 0.0;
        let mut tick = |events: Vec<egui::Event>| -> (f32, f32) {
            t += 0.05;
            let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(400.0, 400.0))), time: Some(t), events, ..Default::default() };
            let mut at = (0.0, 0.0);
            let _ = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|ui| {
                    let page = super::vertical(ui, "page", true, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                        ui.allocate_space(egui::vec2(400.0, 200.0));
                        let mut list_ui = ui.new_child(egui::UiBuilder::new().max_rect(egui::Rect::from_min_size(ui.cursor().min, egui::vec2(400.0, 400.0))));
                        let list = super::vertical(&mut list_ui, "list", true, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                            ui.allocate_space(egui::vec2(300.0, 20.0 * rows as f32));
                        });
                        ui.allocate_space(egui::vec2(400.0, 400.0));
                        list.state.clamped_offset().y
                    });
                    at = (page.state.clamped_offset().y, page.inner);
                });
            });
            at
        };
        let button = |y: f32, pressed: bool| egui::Event::PointerButton { pos: egui::pos2(100.0, y), button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
        for _ in 0..3 {
            tick(vec![]);
        }
        tick(vec![egui::Event::PointerMoved(egui::pos2(100.0, from)), button(from, true)]);
        for step in 1..=4 {
            tick(vec![egui::Event::PointerMoved(egui::pos2(100.0, from - 20.0 * step as f32))]);
        }
        tick(vec![button(from - 80.0, false)])
    };
    let near = |got: (f32, f32), want: (f32, f32)| (got.0 - want.0).abs() < 1.0 && (got.1 - want.1).abs() < 1.0;
    let (on_list, above_it, short_list) = (run(100, 300.0), run(100, 150.0), run(2, 300.0));
    assert!(near(on_list, (0.0, 80.0)), "a finger on the list moves the list alone: page and list {on_list:?}");
    assert!(near(above_it, (80.0, 0.0)), "a finger above it moves the page alone: {above_it:?}");
    assert!(near(short_list, (80.0, 0.0)), "a list with nothing more to show lets the page move: {short_list:?}");
}
