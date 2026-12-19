// Test-only: a page drawn headlessly and clicked the way a person clicks it (memory
// feedback_ui_interactability: a control that is drawn is not yet a control that works). Written
// 2026-12-17 for the Humanity row's pages (Mission, Rules, Roadmap, Devlog and the Humanity page),
// whose tests share it rather than each copying the same four functions (cheats_click_tests.rs is
// the pattern). No window, no world, no data folder written.

use crate::gui::screen_surface::{find_text_in_shapes, FoundText};
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// A page's draw function, as dispatch.rs calls it.
pub(crate) type Draw = fn(&egui::Context, &Theme, &mut GuiState);

/// A headless context and the theme, with a window tall enough that a long page is all on screen.
pub(crate) struct Kit {
    pub ctx: egui::Context,
    pub theme: Theme,
    pub size: egui::Vec2,
    pub draw: Draw,
}

impl Kit {
    pub(crate) fn new(draw: Draw) -> Self {
        let (ctx, theme) = crate::gui::pages::apps::tests::ctx_and_theme();
        Kit { ctx, theme, size: egui::vec2(1400.0, 6000.0), draw }
    }

    /// One frame, half a second after the last, with these events.
    pub(crate) fn frame(&self, state: &mut GuiState, events: Vec<egui::Event>) -> egui::FullOutput {
        let time = Some(self.ctx.input(|i| i.time) + 0.5);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)), time, events, ..Default::default() };
        let draw = self.draw;
        let theme = &self.theme;
        self.ctx.run_pass(input, |ctx| draw(ctx, theme, state))
    }

    /// Two frames with nothing pressed (egui settles its layout on the second); the second's output.
    pub(crate) fn settled(&self, state: &mut GuiState) -> egui::FullOutput {
        self.frame(state, Vec::new());
        self.frame(state, Vec::new())
    }

    /// Whether `text` is drawn as words of its own.
    pub(crate) fn drawn(&self, state: &mut GuiState, text: &str) -> bool {
        find_text_in_shapes(&self.settled(state).shapes, text).is_some_and(|f| f.text == text)
    }

    /// Whether `text` is drawn anywhere, inside longer words too.
    pub(crate) fn shows(&self, state: &mut GuiState, text: &str) -> bool {
        find_text_in_shapes(&self.settled(state).shapes, text).is_some()
    }

    /// Move the pointer onto the first `text` drawn, press and release there, then move it away.
    pub(crate) fn click(&self, state: &mut GuiState, text: &str) {
        let out = self.settled(state);
        let found = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn"));
        let pos = press_point(&out.shapes, &found);
        let m = egui::Modifiers::default();
        self.frame(state, vec![egui::Event::PointerMoved(pos)]);
        self.frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        self.frame(state, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
        self.frame(state, vec![egui::Event::PointerMoved(egui::pos2(self.size.x - 10.0, self.size.y - 10.0))]);
    }

    /// The web addresses opened (egui's `open_url`) by the frames of a click on `text`.
    pub(crate) fn click_opens(&self, state: &mut GuiState, text: &str) -> Vec<String> {
        let out = self.settled(state);
        let found = find_text_in_shapes(&out.shapes, text).unwrap_or_else(|| panic!("{text:?} is drawn"));
        let pos = press_point(&out.shapes, &found);
        let m = egui::Modifiers::default();
        let mut opened = Vec::new();
        for events in [
            vec![egui::Event::PointerMoved(pos)],
            vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }],
            vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }],
            vec![egui::Event::PointerMoved(egui::pos2(self.size.x - 10.0, self.size.y - 10.0))],
        ] {
            let out = self.frame(state, events);
            opened.extend(out.platform_output.commands.iter().filter_map(|c| if let egui::OutputCommand::OpenUrl(o) = c { Some(o.url.clone()) } else { None }));
        }
        opened
    }
}

/// Where a person presses on `found`: the middle of its first row's words. A galley's rect starts at
/// its row's left edge, and a label that follows another in a wrapped row (`horizontal_wrapped`)
/// begins its words further right (egui's leading space), so the middle of the galley can be the
/// word before it: the Devlog's RSS link was pressed on "Follow:" until this (2026-12-17).
fn press_point(shapes: &[egui::epaint::ClippedShape], found: &FoundText) -> egui::Pos2 {
    fn walk(shape: &egui::Shape, clip: egui::Rect, found: &FoundText) -> Option<egui::Pos2> {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == found.text && t.galley.rect.translate(t.pos.to_vec2()).intersect(clip) == found.rect => {
                let row = t.galley.rows.first()?.rect_without_leading_space().translate(t.pos.to_vec2()).intersect(clip);
                row.is_positive().then(|| row.center())
            }
            egui::Shape::Vec(v) => v.iter().find_map(|s| walk(s, clip, found)),
            _ => None,
        }
    }
    shapes.iter().find_map(|cs| walk(&cs.shape, cs.clip_rect, found)).unwrap_or(found.rect.center())
}
