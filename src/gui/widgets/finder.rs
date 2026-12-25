//! "Find a setting": what a page's search box and its results share (2026-12-25). Settings had it first
//! (pages/settings/find.rs, 2026-12-24); Server Settings has it too (pages/server_settings/contents.rs).
//!
//! - [`rank`]: how well a name, or the other words people use for it, is meant by what was typed.
//! - [`result`]: one row of what was found: its name, and under it the place it is in.
//! - [`ring`]: the ring round the thing gone to, for the few seconds it stays marked.
//! - [`look_for`] and [`found_at`]: where a control of a given name is drawn. The widgets that show a name
//!   say it while somebody looks (a button, a form row, a small heading, a settings row).

use egui::{Color32, Context, CornerRadius, Id, Rect, Response, Sense, Stroke, StrokeKind, Ui, Vec2};

use super::Hint as _;
use crate::gui::theme::{translucent, Theme};

/// How long a thing gone to stays marked, in seconds.
pub const MARKED_FOR: f64 = 5.0;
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
    let rect = rect.expand(theme.spacing_xs);
    let corners = CornerRadius::same(theme.border_radius as u8);
    ui.painter().rect_filled(rect, corners, translucent(accent, FILL));
    ui.painter().rect_stroke(rect, corners, Stroke::new(theme.nav_active_border_width, accent), StrokeKind::Outside);
    ui.ctx().request_repaint_after(std::time::Duration::from_secs_f64(left.max(0.0)));
}

/// The name looked for, and where it was drawn first.
type Looked = Option<(String, Option<Rect>)>;

fn id() -> Id {
    Id::unique("hos_finder_looks_for")
}

/// From here on, watch for a control called `name`.
pub fn look_for(ctx: &Context, name: &str) {
    ctx.data_mut(|d| d.insert_temp::<Looked>(id(), Some((name.to_string(), None))));
}

/// Where it was drawn since [`look_for`], and stop looking.
pub fn found_at(ctx: &Context) -> Option<Rect> {
    ctx.data_mut(|d| std::mem::take(d.get_temp_mut_or_default::<Looked>(id()))).and_then(|(_, at)| at)
}

/// A control called `name` was drawn at `rect` (the widgets that show a name call it).
pub(crate) fn note(ui: &Ui, name: &str, rect: Rect) {
    ui.data_mut(|d| {
        if let Some((wanted, at @ None)) = d.get_temp_mut_or_default::<Looked>(id()) {
            if wanted.as_str() == name {
                *at = Some(rect);
            }
        }
    });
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

    /// A CONTROL LOOKED FOR IS FOUND WHERE IT STANDS, the first of that name, and looking ends there.
    #[test]
    fn a_control_looked_for_is_found_where_it_stands() {
        let ctx = crate::gui::headless::context();
        let theme = crate::gui::theme::load_theme();
        let (mut drawn, mut at) = (Rect::NOTHING, None);
        for _ in 0..2 {
            let _ = ctx.run_pass(egui::RawInput::default(), |ctx| {
                ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                    look_for(ui.ctx(), "Mute");
                    super::super::Button::secondary("Kick").show(ui, &theme); // hint-exempt: a test's own button
                    drawn = ui.scope(|ui| super::super::Button::secondary("Mute").show(ui, &theme)).response.rect; // hint-exempt: a test's own button
                    super::super::Button::secondary("Mute").show(ui, &theme); // hint-exempt: a test's own button
                    at = found_at(ui.ctx());
                }));
            });
        }
        let at = at.expect("the button is found");
        assert!(drawn.expand(1.0).contains_rect(at), "where it stands: {at:?} in {drawn:?}");
        assert_eq!(found_at(&ctx), None, "and nobody looks any more");
    }
}
