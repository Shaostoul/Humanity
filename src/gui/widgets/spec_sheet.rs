//! A THING'S SPEC SHEET (docs/design/spec-sheets.md, 2026-12-24). The operator, of a sheet of the mothership:
//! "Let's make this a thing in HOS. [...] The little window could even show a live preview. Pretty much for the
//! player character too and all gear, vehicles, planets, etc."
//!
//! ONE WIDGET FOR EVERY KIND OF THING, never a page a kind: a model of it you can turn, and its numbers beside it. The
//! rows are a data file a kind (`data/sheets/<kind>.ron`, `humanity_core::spec_sheet`), read again when saved, and no
//! number is typed in either: each comes from the thing's own data and the game's own sums. What code knows of a kind
//! is only [`Thing`]: which file lists its rows, and how its figures and its model are made.
//!
//! RUNG 1: the ship the world is built from, read only, opened from the Colony page. Its figures come from
//! `humanity_systems::ship_sheet` and its model from `humanity_ship::ship_model`, both from the plan the world itself
//! is generated from.
//!
//! WHERE IT IS DRAWN: over any page, like the chat's 3D window (engine/frame_ui_run.rs), and on a wall screen of its
//! own (gui/screen_surface.rs); the open sheet is `state.shell.spec_sheet`.
//!
//! COST: the figures and the model are made on a worker, once, when the sheet opens. After that the picture is drawn
//! again only when it is turned (gui/model_view/gpu.rs), and nothing moves by itself.

use std::sync::mpsc::{channel, Receiver, Sender, TryRecvError};

use egui::{vec2, Context, FontId, Pos2, RichText, ScrollArea, Sense, Stroke, Ui, Vec2};
use humanity_core::i18n::{t, t_dyn, tf};
use humanity_core::spec_sheet::{words, Answer, Row, Sheet};
use serde_json::Value;

use super::hint::Hint;
use super::tint_section::{self, Tint};
use crate::gui::kept_json::KeptRon;
use crate::gui::model_view::Viewer;
use crate::gui::theme::Theme;

/// What a sheet can be opened for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Thing {
    /// The ship people live on (data/ship/drums.ron's `world_ship`).
    WorldShip,
}

impl Thing {
    /// The file of its rows, under data/.
    pub fn rows_file(self) -> &'static str {
        match self {
            Thing::WorldShip => "sheets/ship.ron",
        }
    }

    /// Its figures, told to `facts` as soon as they are worked out, then its model, a `.glb` file's bytes. On a worker.
    fn make(self, facts: &Sender<Result<Value, String>>) -> Result<Vec<u8>, String> {
        let dir = humanity_core::storage::data_dir();
        let told = |e: String| {
            let _ = facts.send(Err(e.clone()));
            e
        };
        match self {
            Thing::WorldShip => {
                let sheet = humanity_systems::ship_sheet::world_ship_sheet(&dir).map_err(told)?;
                let _ = facts.send(Ok(sheet.facts));
                humanity_ship::ship_model::load_glb(&dir, &sheet.plan, &sheet.order.hull_material)
            }
        }
    }
}

enum Facts {
    Making(Receiver<Result<Value, String>>),
    Made(Value),
    Failed(String),
}

/// One open sheet.
pub struct SpecSheet {
    thing: Thing,
    /// The key of the thing's name.
    name: String,
    facts: Facts,
    picture: Viewer,
    /// "More numbers" is pressed.
    all: bool,
}

// reuse: site: the rows of the sheet shown, read again when its file's modified time changes; with the "turn off all
// reuse" switch off, read every frame (gui/kept_json.rs).
static ROWS: KeptRon<Sheet> = KeptRon::new();

/// The sheet's most, in points, and the least width that puts the picture beside the rows rather than over them.
const MOST: Vec2 = vec2(1240.0, 820.0);
const SIDE_BY_SIDE: f32 = 820.0;
/// The picture's share of the width beside the rows, and of the height over them.
const PICTURE_WIDE: f32 = 0.56;
const PICTURE_TALL: f32 = 0.42;

impl SpecSheet {
    /// Open the sheet of `thing`, whose name is the key `name`: its figures and its model are made on a worker.
    pub fn open(thing: Thing, name: &str) -> SpecSheet {
        let (tell, facts) = channel();
        // The size is not known before it is made; the viewer's own limit is far above any of these.
        let picture = Viewer::open("sheet.glb", 0, move || thing.make(&tell));
        SpecSheet { thing, name: name.to_string(), facts: Facts::Making(facts), picture, all: false }
    }

    /// A sheet already holding its figures and its model (the snapshot tests draw only a few frames).
    #[cfg(test)]
    pub fn with(thing: Thing, name: &str, facts: Value, picture: Viewer, all: bool) -> SpecSheet {
        SpecSheet { thing, name: name.to_string(), facts: Facts::Made(facts), picture, all }
    }

    fn poll(&mut self) {
        if let Facts::Making(rx) = &self.facts {
            self.facts = match rx.try_recv() {
                Ok(Ok(v)) => Facts::Made(v),
                Ok(Err(e)) => Facts::Failed(e),
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => Facts::Failed(t("model_view.not_read").to_string()),
            };
        }
    }

    /// The model and the line under it, `size` points in all.
    fn picture(&mut self, ui: &mut Ui, theme: &Theme, size: Vec2) {
        ui.vertical(|ui| {
            ui.set_width(size.x);
            let line = ui.painter().layout(t("spec_sheet.turn_hint").to_string(), FontId::proportional(theme.font_size_small), theme.text_muted(), size.x);
            let tall = (size.y - line.size().y - ui.spacing().item_spacing.y).max(1.0);
            self.picture.picture(ui, theme, vec2(size.x, tall), t("spec_sheet.making"));
            ui.add(egui::Label::new(line));
        });
    }

    /// The thing in a line or two, its rows by group, and the button for the rest of them.
    fn rows(&mut self, ui: &mut Ui, theme: &Theme) {
        let Some(sheet) = ROWS.get(self.thing.rows_file()) else {
            super::alert(ui, theme, super::AlertKind::Error, &tf("spec_sheet.unread", &[("why", &self.thing.rows_file())]));
            return;
        };
        ui.label(RichText::new(t_dyn(&sheet.about)).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        let facts = match &self.facts {
            Facts::Made(v) => v,
            Facts::Making(_) => {
                ui.label(RichText::new(t("spec_sheet.making")).size(theme.font_size_body).color(theme.text_muted()));
                return;
            }
            Facts::Failed(why) => {
                super::alert(ui, theme, super::AlertKind::Error, &tf("spec_sheet.unread", &[("why", why)]));
                return;
            }
        };
        for group in &sheet.groups {
            let said: Vec<(&Row, String)> = group.rows.iter().filter(|r| self.all || !r.more).filter_map(|r| Some((r, words(r.unit, &r.answer(facts))?))).collect();
            if said.is_empty() {
                continue;
            }
            tint_section::frame(ui, theme, Tint::Blue, |ui| {
                ui.set_min_width(ui.available_width());
                ui.label(RichText::new(t_dyn(&group.title)).size(theme.font_size_heading).strong().color(theme.text_primary()));
                for (n, (r, value)) in said.iter().enumerate() {
                    row(ui, theme, r, value, n > 0);
                }
            });
            ui.add_space(theme.spacing_sm);
        }
        if sheet.rows().any(|r| r.more) {
            let press = if self.all {
                super::Button::secondary(t("spec_sheet.fewer")).hint("spec_sheet.fewer_hint").show(ui, theme)
            } else {
                super::Button::secondary(t("spec_sheet.more")).hint("spec_sheet.more_hint").show(ui, theme)
            };
            self.all ^= press;
        }
        // A row that asks for something nobody knows is a mistake in the file: said here, where whoever edits it looks.
        let unknown: Vec<&str> = sheet.rows().filter(|r| r.answer(facts) == Answer::Unknown).map(|r| r.from.as_str()).collect();
        if !unknown.is_empty() {
            super::alert(ui, theme, super::AlertKind::Warning, &tf("spec_sheet.unknown", &[("rows", &unknown.join(t("common.long_list_separator")))]));
        }
    }
}

/// One line: what the number is on the left, the number on the right, and what it means when pointed at.
fn row(ui: &mut Ui, theme: &Theme, row: &Row, value: &str, line_above: bool) {
    let width = ui.available_width();
    let (font, gap, label) = (FontId::proportional(theme.font_size_body), theme.spacing_md, t_dyn(&row.label));
    let value_g = ui.painter().layout(value.to_string(), font.clone(), theme.text_primary(), width * 0.6);
    let label_g = ui.painter().layout(label.to_string(), font, theme.text_secondary(), (width - value_g.size().x - gap).max(1.0));
    let pad = theme.spacing_xs;
    let (rect, resp) = ui.allocate_exact_size(vec2(width, value_g.size().y.max(label_g.size().y) + 2.0 * pad), Sense::hover());
    if line_above {
        ui.painter().hline(rect.x_range(), rect.top(), Stroke::new(1.0, theme.border()));
    }
    ui.painter().galley(rect.min + vec2(0.0, pad), label_g, theme.text_secondary());
    ui.painter().galley(Pos2::new(rect.right() - value_g.size().x, rect.top() + pad), value_g, theme.text_primary());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Label, true, format!("{label}: {value}")));
    resp.hint_dyn(&row.hint);
}

/// The id of the sheet's window.
pub const WINDOW_ID: &str = "spec_sheet";

/// Draw the open sheet, if one is, and close it when the person asks (its X, a click beside it, Back or Escape).
pub fn draw_window(ctx: &Context, theme: &Theme, open_sheet: &mut Option<SpecSheet>) {
    let Some(sheet) = open_sheet.as_mut() else { return };
    sheet.poll();
    let mut open = true;
    let title = tf("spec_sheet.title", &[("thing", &t_dyn(&sheet.name))]);
    let size = super::dialog::body_room(ctx, theme).min(MOST);
    // On a phone the window's whole body scrolls by itself (widgets/window_fit.rs).
    let scrolls = super::window_fit::small(ctx);
    super::dialog(ctx, theme, WINDOW_ID, &title, &mut open, |ui| {
        if scrolls {
            sheet.picture(ui, theme, vec2(ui.available_width(), size.y * PICTURE_TALL));
            sheet.rows(ui, theme);
            return;
        }
        ui.set_width(size.x);
        if size.x >= SIDE_BY_SIDE {
            ui.horizontal_top(|ui| {
                sheet.picture(ui, theme, vec2(size.x * PICTURE_WIDE, size.y));
                ui.add_space(theme.spacing_sm);
                // A column of its own: a scroll area lays its body out the way what holds it does, here side by side.
                ui.vertical(|ui| ScrollArea::vertical().id_salt("spec_sheet_rows").auto_shrink([false, false]).max_height(size.y).show(ui, |ui| sheet.rows(ui, theme)));
            });
        } else {
            sheet.picture(ui, theme, vec2(size.x, size.y * PICTURE_TALL));
            ScrollArea::vertical().id_salt("spec_sheet_rows").auto_shrink([false, false]).max_height(size.y * (1.0 - PICTURE_TALL) - theme.spacing_md).show(ui, |ui| sheet.rows(ui, theme));
        }
    });
    if !open {
        *open_sheet = None;
    }
}

#[cfg(test)]
#[path = "spec_sheet_tests.rs"]
mod tests;
