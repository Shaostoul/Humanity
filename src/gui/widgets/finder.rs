//! "Find a setting": what a page's search box and its results share (2026-12-25). Settings had it first
//! (pages/settings/find.rs, 2026-12-24); Server Settings has it too (pages/server_settings/contents.rs).
//!
//! - [`rank`]: how well a name, or the other words people use for it, is meant by what was typed.
//! - [`result`]: one row of what was found: its name, and under it the place it is in.
//! - [`ring`]: the ring round the thing gone to, for the few seconds it stays marked.
//! - [`marked`]: draw something, and bring the control of a given name in it into sight and ring it, in
//!   whichever scrolling part of the page it stands. The widgets that show a name say it while somebody looks
//!   (a button, a form row, a small heading, a settings row).

use egui::{Color32, CornerRadius, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::Hint as _;
use crate::gui::theme::{translucent, Theme};

/// How long a thing gone to stays marked, in seconds.
pub const MARKED_FOR: f64 = 5.0;
/// How far under the top of what it scrolls in a thing gone to stands.
const ROOM_OVER: f32 = 24.0;
/// How strongly the ring's ground and a row under the pointer are filled.
const FILL: u8 = 34;

/// How well `name` is meant by `typed`, or none when it is not. 0: it starts with those words, or people
/// call it exactly that (`other`, words with commas between). 1: it has every word. 2: its name and
/// `other` together have them; `section`, the place it is in, may give some of them ("graphics
/// shadows"), never all. A place itself has no `section`, and is not called by a word of its own there.
pub fn rank(typed: &str, name: &str, other: &str, section: &str) -> Option<u8> {
    let typed = typed.trim().to_lowercase();
    let words: Vec<&str> = typed.split_whitespace().collect();
    if words.is_empty() {
        return None;
    }
    let (name, other, section) = (name.to_lowercase(), other.to_lowercase(), section.to_lowercase());
    let here = |w: &str| name.contains(w) || other.contains(w);
    let called = !section.is_empty() && other.split(',').any(|w| w.trim() == typed);
    if called || name.starts_with(&typed) {
        Some(0)
    } else if words.iter().all(|w| name.contains(*w)) {
        Some(1)
    } else if words.iter().any(|w| here(w)) && words.iter().all(|w| here(w) || section.contains(*w)) {
        Some(2)
    } else {
        None
    }
}

/// One result: `name`, and under it the place it is `under` in the place's colour (none: the thing found
/// is a place itself, and wears the colour).
pub fn result(ui: &mut Ui, theme: &Theme, name: &str, under: &str, accent: Color32, hint: &'static str) -> Response {
    let pad = Vec2::new(theme.spacing_sm, theme.spacing_xs);
    let width = ui.available_width();
    let room = width - pad.x * 2.0;
    let lay = |words: &str, size: f32, color| ui.painter().layout(words.to_string(), egui::FontId::proportional(size), color, room);
    let ink = if under.is_empty() { accent } else { theme.text_primary() };
    let name_words = lay(name, theme.font_size_body, ink);
    let under_words = (!under.is_empty()).then(|| lay(under, theme.font_size_small, accent));
    let tall = name_words.size().y + under_words.as_ref().map_or(0.0, |w| w.size().y) + pad.y * 2.0;
    let size = Vec2::new(width, tall.max(ui.spacing().interact_size.y)).max(super::touch::min(ui));
    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, if under.is_empty() { name.to_string() } else { format!("{name}, {under}") }));
    if ui.is_rect_visible(rect) {
        if resp.hovered() || resp.is_pointer_button_down_on() {
            ui.painter().rect_filled(rect, CornerRadius::same(theme.border_radius as u8), translucent(accent, FILL));
        }
        let mut at = egui::pos2(rect.left() + pad.x, rect.center().y - (tall - pad.y * 2.0) / 2.0);
        let step = name_words.size().y;
        ui.painter().galley(at, name_words, ink);
        if let Some(w) = under_words {
            at.y += step;
            ui.painter().galley(at, w, accent);
        }
        super::focus_ring(ui, theme, &resp);
    }
    resp.hint(hint)
}

/// The ring round `rect`, the thing gone to. The caller draws it until the time is up, `left` seconds on.
pub fn ring(ui: &Ui, theme: &Theme, rect: Rect, accent: Color32, left: f64) {
    Mark::new(theme, accent, Some(left)).show(ui, rect);
}

/// How the thing gone to is marked.
#[derive(Debug, Clone, Copy)]
struct Mark {
    accent: Color32,
    /// Seconds until it goes. None: the first frame, which brings the thing into sight as well.
    left: Option<f64>,
    room: f32,
    corners: CornerRadius,
    line: f32,
}

impl Mark {
    fn new(theme: &Theme, accent: Color32, left: Option<f64>) -> Self {
        Self { accent, left, room: theme.spacing_xs, corners: CornerRadius::same(theme.border_radius as u8), line: theme.nav_active_border_width }
    }

    /// Ring `rect`, drawn in `ui`: what scrolls it is what `ui` stands in, and its edges cut the ring too.
    fn show(self, ui: &Ui, rect: Rect) {
        if self.left.is_none() {
            let mut from = rect;
            from.min.y -= ROOM_OVER;
            ui.scroll_to_rect(from, Some(egui::Align::Min));
        }
        let rect = rect.expand(self.room);
        ui.painter().rect_filled(rect, self.corners, translucent(self.accent, FILL));
        ui.painter().rect_stroke(rect, self.corners, Stroke::new(self.line, self.accent), StrokeKind::Outside);
        ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(self.left.unwrap_or(0.0).max(0.0)));
    }
}

/// The name looked for, and how it is marked where it is drawn first. None: nothing, or it was found.
type Looked = Option<(String, Mark)>;

fn id() -> Id {
    Id::unique("hos_finder_looks_for")
}

/// Draw `draw`, which says where it drew, and mark the control called `name` in it: in `accent`, for `left`
/// seconds more, or, with None, for the first time, bringing it into sight. When nothing in it has that name,
/// all of it is marked.
pub fn marked(ui: &mut Ui, theme: &Theme, name: &str, accent: Color32, left: Option<f64>, draw: impl FnOnce(&mut Ui) -> Rect) {
    let mark = Mark::new(theme, accent, left);
    ui.data_mut(|d| d.insert_temp::<Looked>(id(), Some((name.to_string(), mark))));
    let whole = draw(ui);
    if ui.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Looked>(id()))).is_some() {
        mark.show(ui, whole);
    }
}

/// A control called `name` was drawn at `rect` (the widgets that show a name call it).
pub(crate) fn note(ui: &Ui, name: &str, rect: Rect) {
    let found = ui.data_mut(|d| d.get_temp_mut_or_default::<Looked>(id()).take_if(|(wanted, _)| wanted.as_str() == name));
    if let Some((_, mark)) = found {
        mark.show(ui, rect);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// WHAT WAS TYPED MEANS THE RIGHT THINGS, THE BEST FIRST.
    #[test]
    fn what_was_typed_means_the_right_things() {
        let other = "scale, GUI scale, zoom";
        assert_eq!(rank("size", "Size of everything", other, "Basics"), Some(0), "its name starts with it");
        assert_eq!(rank("gui scale", "Size of everything", other, "Basics"), Some(0), "people call it exactly that");
        assert_eq!(rank("scale", "Render scale", "", "Graphics"), Some(1), "its name has the word");
        assert_eq!(rank("graphics scale", "Render scale", "", "Graphics"), Some(2), "the section helps");
        assert_eq!(rank("graphics", "Render scale", "", "Graphics"), None, "the section alone does not name what is in it");
        assert_eq!(rank("  ", "Render scale", "", ""), None, "nothing typed means nothing");
        assert_eq!(rank("house", "Homes", "house, plot", ""), Some(2), "a place is found by its other words, after what is called that");
    }

    /// A CONTROL LOOKED FOR IS BROUGHT INTO SIGHT WHERE IT STANDS, in a list that scrolls by itself inside the page:
    /// the first of that name, and looking ends there.
    #[test]
    fn a_control_looked_for_is_brought_into_sight_where_it_stands() {
        use super::super::Button;
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        ctx.all_styles_mut(|s| s.scroll_animation = egui::style::ScrollAnimation::none());
        let (mut first, mut view) = (Rect::NOTHING, Rect::NOTHING);
        for frame in 0..4 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, Vec2::new(400.0, 300.0))), ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                    let left = if frame == 0 { None } else { Some(MARKED_FOR) };
                    marked(ui, &theme, "Mute", theme.accent(), left, |ui| {
                        let area = egui::ScrollArea::vertical().max_height(200.0).show(ui, |ui| {
                            ui.add_space(900.0);
                            first = ui.scope(|ui| Button::secondary("Mute").show(ui, &theme)).response.rect; // hint-exempt: a test's own button
                            ui.add_space(900.0);
                            Button::secondary("Mute").show(ui, &theme); // hint-exempt: a test's own button
                        });
                        view = area.inner_rect;
                        view
                    });
                }));
            });
        }
        assert!(view.contains_rect(first), "in sight in its own list: {first:?} in {view:?}");
        assert!(first.top() - view.top() < 2.0 * ROOM_OVER, "near its top: {first:?} in {view:?}");
        assert!(ctx.data_mut(|d| d.get_temp_mut_or_default::<Looked>(id()).is_none()), "and nobody looks any more");
    }
}
