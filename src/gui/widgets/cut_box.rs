//! A box with two corners cut off, the look of the pages drawn over a picture (2026-12-25; the Roadmap,
//! docs/design/roadmap-flight.md): the name of a thing in the picture, a card about it, and a button.
//! The website's twin is `.cut-box` in web/shared/space.css.

use egui::{vec2, Color32, CursorIcon, FontId, Pos2, Rect, Sense, Shape, Stroke, Ui, Vec2};

use super::space::{self, Far};
use super::{icons, touch, Hint};
use crate::gui::theme::Theme;

/// `rect` without its top left and its bottom right corner, each `cut` points long.
pub fn shape(rect: Rect, cut: f32, fill: Color32, line: Stroke) -> Shape {
    let c = cut.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let (a, b) = (rect.left_top(), rect.right_bottom());
    let points = vec![a + vec2(c, 0.0), rect.right_top(), b - vec2(0.0, c), b - vec2(c, 0.0), rect.left_bottom(), a + vec2(0.0, c)];
    Shape::convex_polygon(points, fill, line)
}

/// What stands behind words over a picture: the maps' space, dark enough to read on.
pub fn ground(theme: &Theme) -> Color32 {
    theme.map_space().gamma_multiply(0.88)
}

/// The small picture before some words.
#[derive(Clone, Copy)]
pub enum Mark<'a> {
    /// An icon of data/gui/icons, in the ink given.
    Icon(&'a str),
    /// A world, as far as it has come.
    World(Far),
}

/// A small picture before its words, the two centred on one line.
pub struct Words<'a> {
    pub words: &'a str,
    pub mark: Option<Mark<'a>>,
    pub size: f32,
}

impl Words<'_> {
    /// Laid out no wider than `most`, on as many lines as that takes.
    pub fn lay(&self, ui: &Ui, ink: Color32, most: f32) -> (std::sync::Arc<egui::Galley>, Vec2) {
        let aside = self.aside();
        let galley = ui.painter().layout(self.words.to_string(), FontId::proportional(self.size), ink, (most - aside).max(self.size * 2.0));
        let size = vec2(galley.size().x + aside, galley.size().y);
        (galley, size)
    }

    /// The room the picture takes.
    fn aside(&self) -> f32 {
        if self.mark.is_some() { self.size * 1.4 } else { 0.0 }
    }

    pub fn paint(&self, ui: &Ui, at: Pos2, galley: std::sync::Arc<egui::Galley>, ink: Color32, mark: Color32) {
        let middle = at + vec2(self.size * 0.5, galley.size().y / 2.0);
        match self.mark {
            Some(Mark::Icon(name)) => {
                if let Some(i) = icons::named(name) {
                    i.paint(ui.painter(), Rect::from_center_size(middle, Vec2::splat(self.size)), mark);
                }
            }
            Some(Mark::World(far)) => space::world(ui, 0, far, middle, self.size * 0.52, f32::from(mark.a()) / 255.0),
            None => {}
        }
        ui.painter().galley(at + vec2(self.aside(), 0.0), galley, ink);
    }
}

/// A button in this shape: `tone` fills it, or only lines it.
pub struct CutButton<'a> {
    pub words: &'a str,
    pub mark: Option<Mark<'a>>,
    pub tone: Color32,
    pub filled: bool,
    /// The words' size, in points.
    pub size: f32,
    /// It is at least this wide, for one whose words change under the pointer.
    pub least: f32,
    /// Its hint, by key; and its name, where it shows only an icon.
    pub hint: &'static str,
    pub name: Option<&'a str>,
}

impl CutButton<'_> {
    /// Its words laid out in `ink` on one line, their size and the button's.
    fn lay(&self, ui: &Ui, ink: Color32) -> (std::sync::Arc<egui::Galley>, Vec2, Vec2) {
        let (galley, mut inner) = Words { words: self.words, mark: self.mark, size: self.size }.lay(ui, ink, f32::INFINITY);
        if self.words.is_empty() {
            inner.x = self.alone();
        }
        let size = (inner + self.size * vec2(1.3, 0.75)).max(touch::min(ui)).max(vec2(self.least, 0.0));
        (galley, inner, size)
    }

    /// How large its picture is where it stands alone.
    fn alone(&self) -> f32 {
        self.size * 1.3
    }

    /// How large it is.
    pub fn size(&self, ui: &Ui) -> Vec2 {
        self.lay(ui, self.tone).2
    }

    /// True when it was pressed.
    pub fn show(self, ui: &mut Ui, theme: &Theme) -> bool {
        let ink = if self.filled { Theme::ink_on(self.tone) } else { theme.map_label() };
        let words = Words { words: self.words, mark: self.mark, size: if self.words.is_empty() { self.alone() } else { self.size } };
        let (galley, inner, size) = self.lay(ui, ink);
        let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
        let name = self.name.unwrap_or(self.words);
        resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        if ui.is_rect_visible(rect) {
            let fill = if self.filled { self.tone } else { ground(theme) };
            let (fill, line) = if resp.hovered() { (theme.hover_over(fill), 2.0) } else { (fill, 1.0) };
            ui.painter().add(shape(rect.shrink(1.0), self.size * 0.5, fill, Stroke::new(line, self.tone)));
            words.paint(ui, rect.center() - inner / 2.0, galley, ink, if self.filled { ink } else { self.tone });
            if resp.has_focus() {
                ui.painter().add(shape(rect.expand(2.0), self.size * 0.5, Color32::TRANSPARENT, Stroke::new(2.0, theme.border_focus())));
            }
        }
        let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
        let resp = if self.words.is_empty() { resp.called(name) } else { resp };
        resp.hint(self.hint).clicked()
    }
}
