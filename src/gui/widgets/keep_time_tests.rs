//! How long a room keeps its messages, in words and as a picker (keep_time.rs).

use super::*;
use crate::gui::screen_surface::find_text_in_shapes;

/// The answers the website gives too (web/shared/keep-time.js, scripts/tests/keep-time-web.test.js).
const FIXTURE: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/scripts/tests/fixtures/keep-time-v1.json"));

/// A TIME READS THE SAME IN BOTH APPS, and both know the same changes to delete messages at once.
///
/// Seen red 2026-12-24 with the way from forever to a time not counted as one that deletes:
/// "{is: true, now: 0, then: 5256000}".
#[test]
fn a_time_reads_as_on_the_website() {
    let fx: serde_json::Value = serde_json::from_str(FIXTURE).unwrap();
    for c in fx["said"].as_array().unwrap() {
        assert_eq!(words(c["minutes"].as_i64().unwrap()), c["words"].as_str().unwrap(), "{c}");
    }
    for c in fx["shortens"].as_array().unwrap() {
        assert_eq!(shortens(c["now"].as_i64().unwrap(), c["then"].as_i64().unwrap()), c["is"].as_bool().unwrap(), "{c}");
    }
    assert_eq!(room_line(30), "Messages here are kept for 30 minutes. Pinned ones stay.");
    assert_eq!(room_line(0), "Messages here stay until someone deletes them.");
}

struct Shown {
    ctx: egui::Context,
    minutes: Option<i64>,
    server: Option<i64>,
}

impl Shown {
    fn new(minutes: Option<i64>, server: Option<i64>) -> Shown {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        crate::gui::theme::load_theme().apply_to_egui(&ctx);
        Shown { ctx, minutes, server }
    }

    fn frame(&mut self, events: Vec<egui::Event>) -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(900.0, 600.0))), events, ..Default::default() };
        let (minutes, server) = (&mut self.minutes, self.server);
        self.ctx.run_pass(input, |ctx| {
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| picker(ui, "here", "keep_time.room_hint", minutes, server)));
        })
    }

    /// Press the words `text`, as they are drawn now.
    fn press(&mut self, text: &str) {
        self.frame(Vec::new());
        let out = self.frame(Vec::new());
        let pos = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn")).rect.center();
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::NONE };
        self.frame(vec![egui::Event::PointerMoved(pos)]);
        self.frame(vec![button(true)]);
        self.frame(vec![button(false)]);
        self.frame(Vec::new());
    }

    fn shows(&mut self, text: &str) -> bool {
        self.frame(Vec::new());
        let out = self.frame(Vec::new());
        find_text_in_shapes(&out.shapes, text).is_some()
    }
}

/// THE PICKER SETS A ROOM'S TIME: as the server (which it names) until a unit is chosen, then a
/// number of that unit, forever, and as the server again.
///
/// Seen red 2026-12-24 with "as the server" kept as forever: left: Some(0), right: None.
#[test]
fn the_picker_sets_a_rooms_time() {
    let mut p = Shown::new(None, Some(keep_time::YEAR));
    assert!(p.shows("as the server: one year"), "what the room goes by now");
    p.press("as the server: one year");
    p.press("minutes");
    assert_eq!(p.minutes, Some(30), "a number to change from");
    assert!(p.shows("30") && p.shows("minutes"));
    p.press("minutes");
    p.press("days");
    assert_eq!(p.minutes, Some(30 * keep_time::DAY), "the same number of days");
    p.press("days");
    p.press("forever");
    assert_eq!(p.minutes, Some(0));
    p.press("forever");
    p.press("as the server: one year");
    assert_eq!(p.minutes, None);
}

/// A NUMBER STAYS IN THE UNIT CHOSEN FOR IT: 60 minutes, on the way to 600, does not become one hour
/// under the person's hands; a room whose time is set elsewhere shows its largest whole unit.
///
/// Seen red 2026-12-24 with the chosen unit forgotten: "60 minutes, as typed".
#[test]
fn a_number_stays_in_the_unit_chosen_for_it() {
    let mut p = Shown::new(Some(6), Some(keep_time::YEAR));
    p.press("minutes");
    p.press("hours");
    p.press("hours");
    p.press("minutes");
    assert_eq!(p.minutes, Some(6), "the number kept through both");
    p.minutes = Some(60);
    assert!(p.shows("60") && p.shows("minutes"), "60 minutes, as typed");
    assert!(Shown::new(Some(60), None).shows("hours"), "one hour where no unit was chosen");
    // The server's own time has no server to go by.
    let mut server = Shown::new(Some(0), None);
    server.press("forever");
    assert!(server.shows("minutes") && !server.shows("as the server: forever"));
}
