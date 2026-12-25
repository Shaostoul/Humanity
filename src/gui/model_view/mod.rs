//! The 3D model viewer (docs/design/model-viewer.md): a `.glb` or `.stl` file, fetched when the
//! person presses View in 3D, read on a worker, drawn with the app's own GPU, turned and zoomed
//! with the mouse. Used by the Files page's middle pane (files/viewer.rs) and the chat's 3D window
//! ([`draw_window`]); both fit it into their room with [`Viewer::show_fit`], the line under the view
//! and the Close button laid out first (BUG-251). The website mirrors it in web/shared/model-view.js.

pub mod camera;
pub mod gpu;
pub mod inspect;
pub mod inspect_view;
pub mod load;

use crate::gui::theme::Theme;
use camera::Orbit;
use egui::{RichText, Ui};
use humanity_core::i18n::{t, tf};
use inspect::Inspection;
use load::Model;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

/// The button beside a `.glb` or `.stl` file.
pub fn view_in_3d() -> &'static str {
    t("model_view.view_in_3d")
}
/// The button that closes the view.
pub fn close_label() -> &'static str {
    t("model_view.close")
}
/// Shown under the view where the app's graphics cannot draw it (and covered by the picture where
/// they can).
pub fn no_graphics() -> &'static str {
    t("model_view.no_graphics")
}

/// View in 3D's tooltip, with the file's size.
pub fn view_tip(size: &str) -> String {
    tf("model_view.view_tip", &[("size", &size)])
}

/// Fetch a model's bytes from `url`, with this session's upload token in `header` for a
/// members-only item (never in the address), at most [`load::MAX_MODEL_BYTES`]. A big model on a
/// slow line takes as long as it needs while bytes keep coming: only a connection that will not
/// open, or a minute of silence, ends it.
pub fn fetch(url: &str, header: Option<(&str, &str)>) -> Result<Vec<u8>, String> {
    let agent = crate::net::http::config()
        .timeout_connect(Some(std::time::Duration::from_secs(30)))
        .timeout_per_read(Some(std::time::Duration::from_secs(60)))
        .build()
        .new_agent();
    let mut req = agent.get(url);
    if let Some((name, value)) = header {
        req = req.header(name, value);
    } else if let Some(token) = crate::net::upload_auth::token_for(url) {
        // A members-only room's file answers its readers alone (BUG-282).
        req = req.header(crate::net::upload_auth::HEADER, &token);
    }
    let resp = req.call().map_err(|e| fetch_failed(e))?;
    let max = load::MAX_MODEL_BYTES;
    if let Some(declared) = crate::net::http::header(&resp, "Content-Length").and_then(|v| v.trim().parse::<usize>().ok()) {
        if declared > max {
            return Err(load::too_large_words(declared as i64));
        }
    }
    let mut bytes = Vec::new();
    std::io::Read::read_to_end(&mut std::io::Read::take(resp.into_body().into_reader(), max as u64 + 1), &mut bytes).map_err(|e| fetch_failed(e))?;
    if bytes.len() > max {
        return Err(load::too_large_words(bytes.len() as i64));
    }
    Ok(bytes)
}

/// The words for a fetch that did not work (both apps say the same).
pub fn fetch_failed(reason: impl std::fmt::Display) -> String {
    tf("model_view.not_fetched", &[("reason", &reason)])
}

/// Numbers for each open viewer and each model read, so the GPU side knows which is which.
static NEXT: AtomicU64 = AtomicU64::new(1);
fn next_id() -> u64 {
    NEXT.fetch_add(1, Ordering::Relaxed)
}

/// What the loading worker reports.
enum Progress {
    Reading,
    Done(Result<(Model, Inspection), String>),
}

enum Stage {
    Fetching(Receiver<Progress>),
    Reading(Receiver<Progress>),
    /// Somebody else makes the model and hands it over ([`Viewer::put`]).
    Waiting,
    Ready { model: Arc<Model>, key: u64, inspection: Arc<Inspection> },
    Failed(String),
}

/// One open viewer: the file it shows, how far loading is, and the camera.
pub struct Viewer {
    id: u64,
    /// The file's own name, as shown.
    pub name: String,
    size: i64,
    stage: Stage,
    orbit: Option<Orbit>,
    /// The inspector is open beside the view (docs/design/model-inspector.md), and what it shows.
    pub inspecting: bool,
    pub look: inspect_view::Look,
}

impl Viewer {
    /// Open a viewer for `name` (`size` bytes, as the page knows it), whose bytes `fetch` gets on a
    /// worker thread. Over the size limit, it opens with the words saying so and fetches nothing.
    pub fn open(name: &str, size: i64, fetch: impl FnOnce() -> Result<Vec<u8>, String> + Send + 'static) -> Viewer {
        let stage = if size > load::MAX_MODEL_BYTES as i64 {
            Stage::Failed(load::too_large_words(size))
        } else {
            let file = name.to_string();
            Self::spawn(move |tx| {
                fetch().and_then(|bytes| {
                    let _ = tx.send(Progress::Reading);
                    let model = load::load(&file, &bytes)?;
                    let inspection = inspect::inspect(&file, &bytes, &model, &inspect::Context::fetched());
                    Ok((model, inspection))
                })
            })
        };
        Self::new(name, size, stage)
    }

    /// Open a viewer for the model file at `path` on this computer (the Files page's HumanityOS
    /// folder): a `.gltf`'s outside files read from beside it, and the inspection given everything
    /// around the file (its physics.ron, the catalog rows that draw it).
    pub fn open_local(path: &std::path::Path) -> Viewer {
        let name = path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let size = std::fs::metadata(path).map(|m| m.len() as i64).unwrap_or(0);
        let path = path.to_path_buf();
        let file = name.clone();
        let stage = Self::spawn(move |tx| {
            let bytes = load::read_local(&path)?;
            let _ = tx.send(Progress::Reading);
            let model = if file.to_ascii_lowercase().ends_with(".stl") { load::load_stl(&bytes)? } else { load::load_gltf(&bytes, path.parent())? };
            let inspection = inspect::inspect(&file, &bytes, &model, &inspect::Context::local(&path));
            Ok((model, inspection))
        });
        Self::new(&name, size, stage)
    }

    /// Run `work` on the loading thread, its progress told through the stage.
    fn spawn(work: impl FnOnce(&std::sync::mpsc::Sender<Progress>) -> Result<(Model, Inspection), String> + Send + 'static) -> Stage {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::Builder::new()
            .name("model_view_load".into())
            .spawn(move || {
                let result = work(&tx);
                let _ = tx.send(Progress::Done(result));
            })
            .map(|_| Stage::Fetching(rx))
            .unwrap_or_else(|e| Stage::Failed(fetch_failed(e)))
    }

    fn new(name: &str, size: i64, stage: Stage) -> Viewer {
        Viewer { id: next_id(), name: name.to_string(), size, stage, orbit: None, inspecting: false, look: inspect_view::Look::default() }
    }

    /// A viewer for a model its page makes itself and hands over with [`Viewer::put`] (a spec sheet's worker).
    pub fn waiting(name: &str) -> Viewer {
        Self::new(name, 0, Stage::Waiting)
    }

    /// The model `made` for this view, or why there is none. One that follows another takes its place, seen the way the
    /// person had the last (`Orbit::seen_as`); words never take a model's place.
    pub fn put(&mut self, made: Result<Model, String>) {
        match made {
            Ok(model) => {
                let fit = Orbit::fit(&model.bounds);
                self.orbit = Some(self.orbit.map_or(fit, |was| fit.seen_as(&was)));
                self.stage = Stage::Ready { model: Arc::new(model), key: next_id(), inspection: Arc::default() };
            }
            Err(words) if !self.ready() => self.stage = Stage::Failed(words),
            Err(_) => {}
        }
    }

    /// A viewer already holding `model` (the snapshot tests draw only a few frames).
    #[cfg(test)]
    pub fn with_model(name: &str, model: Model) -> Viewer {
        Self::with_inspection(name, model, Inspection::default())
    }

    /// A viewer already holding `model` and its inspection (the Inspect mode's snapshot).
    #[cfg(test)]
    pub fn with_inspection(name: &str, model: Model, inspection: Inspection) -> Viewer {
        let orbit = Some(Orbit::fit(&model.bounds));
        let stage = Stage::Ready { model: Arc::new(model), key: next_id(), inspection: Arc::new(inspection) };
        Viewer { orbit, ..Self::new(name, 0, stage) }
    }

    /// Whether the model is in and ready to turn.
    pub fn ready(&self) -> bool {
        matches!(self.stage, Stage::Ready { .. })
    }

    /// Read what the worker reported.
    fn poll(&mut self) {
        loop {
            let rx = match &self.stage {
                Stage::Fetching(rx) | Stage::Reading(rx) => rx,
                _ => return,
            };
            match rx.try_recv() {
                Ok(Progress::Reading) => {
                    if let Stage::Fetching(rx) = std::mem::replace(&mut self.stage, Stage::Failed(String::new())) {
                        self.stage = Stage::Reading(rx);
                    }
                }
                Ok(Progress::Done(Ok((model, inspection)))) => {
                    self.orbit = Some(Orbit::fit(&model.bounds));
                    self.stage = Stage::Ready { model: Arc::new(model), key: next_id(), inspection: Arc::new(inspection) };
                    return;
                }
                Ok(Progress::Done(Err(words))) => {
                    self.stage = Stage::Failed(words);
                    return;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => {
                    self.stage = Stage::Failed(t("model_view.not_read").to_string());
                    return;
                }
            }
        }
    }

    /// Draw the viewer `width` points wide, its view at [`preferred_canvas`] and the line under it
    /// (the words while it loads or if it cannot), with nothing after it.
    pub fn show(&mut self, ui: &mut Ui, theme: &Theme, width: f32) {
        self.show_fit(ui, theme, egui::vec2(width, f32::INFINITY), preferred_canvas(width), &mut |_| {});
    }

    /// The viewer and `foot` (its Close the 3D view) in `room`: `room.x` points wide, and together
    /// at most `room.y` tall. The line under the view and the foot are laid out FIRST and the view
    /// takes the height left, never more than `canvas_most` (BUG-251, operator 2026-11-04: "The
    /// close 3D view button at the bottom left of the file upload is pushed offscreen a bit." The
    /// view was sized from the width alone, the line and the button after it, so a short window, a
    /// long name or a large Font Size pushed the button past its panel's edge). While the model
    /// loads, or when it cannot be shown, the words, then the foot.
    pub fn show_fit(&mut self, ui: &mut Ui, theme: &Theme, room: egui::Vec2, canvas_most: f32, foot: &mut dyn FnMut(&mut Ui)) {
        self.poll();
        let size_words = crate::gui::pages::files::api::size_words(self.size);
        let (model, key, inspection) = match &self.stage {
            Stage::Fetching(_) => {
                ui.label(RichText::new(tf("model_view.fetching", &[("name", &self.name), ("size", &size_words)])).size(theme.font_size_body).color(theme.text_muted()));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                foot(ui);
                return;
            }
            Stage::Reading(_) | Stage::Waiting => {
                ui.label(RichText::new(t("model_view.reading")).size(theme.font_size_body).color(theme.text_muted()));
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                foot(ui);
                return;
            }
            Stage::Failed(words) => {
                ui.label(RichText::new(words.as_str()).size(theme.font_size_body).color(theme.warning()));
                foot(ui);
                return;
            }
            Stage::Ready { model, key, inspection } => (model.clone(), *key, inspection.clone()),
        };
        let width = room.x.max(1.0);
        // The foot: Inspect (or Hide the inspector, docs/design/model-inspector.md) beside the
        // caller's own (its Close the 3D view).
        let mut toggle = false;
        let inspecting = self.inspecting;
        let mut row = |ui: &mut Ui| {
            ui.horizontal_wrapped(|ui| {
                let pressed = if inspecting {
                    crate::gui::widgets::Button::secondary(t("model_inspect.hide")).tooltip(t("model_inspect.hide_hint")).show(ui, theme)
                } else {
                    crate::gui::widgets::Button::secondary(t("model_inspect.inspect")).tooltip(t("model_inspect.inspect_hint")).show(ui, theme)
                };
                toggle |= pressed;
                foot(ui);
            });
        };
        // The line under the view, laid out at the view's width, and the foot, measured where
        // nobody sees it: the view is given what they leave.
        let help = tf("model_view.help", &[("name", &self.name), ("triangles", &load::thousands(model.triangles))]);
        let help = ui.painter().layout(help, egui::FontId::proportional(theme.font_size_small), theme.text_muted(), width);
        let foot_height = measured_height(ui, width, &mut row);
        let gap = ui.spacing().item_spacing.y;
        let with_help = room.y - help.size().y - foot_height - 2.0 * gap;
        // A room too short for a view worth turning AND the line (a stacked pane on a short window)
        // keeps the view and Close: the line is how-to words, the view is the thing.
        let keep_help = with_help >= MIN_VIEW.min(canvas_most);
        let height = if keep_help { with_help } else { room.y - foot_height - gap }.min(canvas_most);
        if height >= 1.0 {
            if self.inspecting {
                // The inspector beside the view on a wide pane, under it on a narrow one; either
                // way inside the height the view was given, so Close stays where it was.
                if width >= INSPECT_SIDE_BY_SIDE {
                    let panel_w = (width * 0.38).clamp(240.0, 460.0);
                    let view_w = (width - panel_w - ui.spacing().item_spacing.x).max(1.0);
                    ui.horizontal_top(|ui| {
                        self.canvas(ui, theme, &model, key, Some(&inspection), egui::vec2(view_w, height));
                        ui.vertical(|ui| {
                            ui.set_width(panel_w);
                            inspect_view::panel(ui, theme, &inspection, &mut self.look, height);
                        });
                    });
                } else {
                    let view_h = (height * 0.55).max(1.0);
                    self.canvas(ui, theme, &model, key, Some(&inspection), egui::vec2(width, view_h));
                    inspect_view::panel(ui, theme, &inspection, &mut self.look, (height - view_h - gap).max(0.0));
                }
            } else {
                self.canvas(ui, theme, &model, key, None, egui::vec2(width, height));
            }
        }
        if keep_help {
            // The galley as measured, so the line takes exactly the room it was given.
            ui.add(egui::Label::new(help));
        }
        row(ui);
        if toggle {
            self.inspecting = !self.inspecting;
        }
    }

    /// The view alone, `size` points, for a page that puts the model beside words of its own (a spec sheet): no line under
    /// it and no Inspect. While it is being made `waiting` stands in its place, or why it cannot be shown.
    pub fn picture(&mut self, ui: &mut Ui, theme: &Theme, size: egui::Vec2, waiting: &str) {
        self.poll();
        let (words, colour) = match &self.stage {
            Stage::Ready { model, key, .. } => {
                let (model, key) = (model.clone(), *key);
                self.canvas(ui, theme, &model, key, None, size);
                return;
            }
            Stage::Failed(words) => (words.as_str(), theme.warning()),
            Stage::Fetching(_) | Stage::Reading(_) | Stage::Waiting => {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
                (waiting, theme.text_muted())
            }
        };
        let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
        let words = ui.painter().layout(words.to_string(), egui::FontId::proportional(theme.font_size_body), colour, rect.width() * 0.8);
        ui.painter().galley(rect.center() - words.size() / 2.0, words, colour);
    }

    /// The inspection of the model shown, once it is read.
    pub fn inspection(&self) -> Option<&Inspection> {
        match &self.stage {
            Stage::Ready { inspection, .. } => Some(inspection),
            _ => None,
        }
    }

    /// The view itself, `size` points: the person's hands on it (drag or the arrow keys turn, right-drag
    /// or Shift-drag moves, scroll zooms, double-click starts over), and the GPU's picture of it.
    fn canvas(&mut self, ui: &mut Ui, theme: &Theme, model: &Arc<Model>, key: u64, inspection: Option<&Inspection>, size: egui::Vec2) {
        let viewer = self.id;
        let Some(orbit) = self.orbit.as_mut() else { return };
        let height = size.y;
        let (rect, resp) = ui.allocate_exact_size(size, egui::Sense::click_and_drag());

        // The person's hands on it.
        let shift = ui.input(|i| i.modifiers.shift);
        let delta = resp.drag_delta();
        if resp.dragged_by(egui::PointerButton::Secondary) || (resp.dragged_by(egui::PointerButton::Primary) && shift) {
            orbit.pan(delta.x, delta.y, height);
        } else if resp.dragged_by(egui::PointerButton::Primary) {
            orbit.turn(delta.x, delta.y);
        }
        if resp.hovered() {
            // Taken from the page, so the scroll zooms the model rather than scrolling the window.
            let scroll = ui.input_mut(|i| std::mem::take(&mut i.smooth_scroll_delta).y);
            if scroll != 0.0 {
                orbit.zoom(scroll);
            }
        }
        if resp.double_clicked() {
            orbit.reset();
        }
        // The arrow keys turn it as well: under the pointer while nothing else has the keyboard, or once reached with Tab.
        let focused = resp.has_focus();
        if focused {
            let arrows = egui::EventFilter { horizontal_arrows: true, vertical_arrows: true, ..Default::default() };
            ui.memory_mut(|m| m.set_focus_lock_filter(resp.id, arrows));
        }
        if focused || (resp.hovered() && ui.memory(|m| m.focused().is_none())) {
            let (dx, dy) = ui.input(|i| {
                let way = |less, more| (i.key_down(more) as i32 - i.key_down(less) as i32) as f32 * i.stable_dt.min(0.1) * KEY_TURN;
                (way(egui::Key::ArrowLeft, egui::Key::ArrowRight), way(egui::Key::ArrowUp, egui::Key::ArrowDown))
            });
            if dx != 0.0 || dy != 0.0 {
                orbit.turn(dx, dy);
                ui.ctx().request_repaint();
            }
        }

        // The words show only where nothing draws over them.
        let painter = ui.painter_at(rect);
        painter.rect_filled(rect, egui::CornerRadius::same(theme.border_radius as u8), theme.bg_card());
        painter.text(rect.center(), egui::Align2::CENTER_CENTER, no_graphics(), egui::FontId::proportional(theme.font_size_small), theme.text_muted());
        let ppp = ui.ctx().pixels_per_point();
        let px = [(rect.width() * ppp).round().max(1.0) as u32, (rect.height() * ppp).round().max(1.0) as u32];
        let view = orbit.view();
        let view_proj = orbit.projection(rect.width() / rect.height()) * view;
        let paint = gpu::Paint {
            viewer,
            model: model.clone(),
            model_key: key,
            view,
            view_proj,
            eye: orbit.eye(),
            size: px,
            background: egui::Rgba::from(theme.bg_card()).to_array(),
        };
        ui.painter().add(egui_wgpu::Callback::new_paint_callback(rect, paint));
        // The inspector's lines over the picture (inspect_view.rs), seen through the same camera.
        if let Some(insp) = inspection {
            inspect_view::overlay(&ui.painter_at(rect), theme, rect, view_proj, insp, &self.look);
        }
    }
}

/// How fast a held arrow key turns the model, in points of drag a second: a quarter turn a second.
const KEY_TURN: f32 = std::f32::consts::FRAC_PI_2 / camera::TURN_PER_POINT;

/// The shortest view worth turning, in points: below it [`Viewer::show_fit`] leaves out the line
/// under the view rather than squeeze the view to nothing.
pub const MIN_VIEW: f32 = 64.0;

/// The narrowest viewer, in points, that puts the inspector beside the view rather than under it.
pub const INSPECT_SIDE_BY_SIDE: f32 = 560.0;

/// The view's height where nothing limits it, for a viewer `width` points wide.
pub fn preferred_canvas(width: f32) -> f32 {
    (width * 0.62).clamp(160.0, 480.0)
}

/// How tall `add` lays out `width` points wide, laid out once in a part of `ui` nobody sees (it is
/// not drawn and answers nothing), so what comes before it can be given the rest.
fn measured_height(ui: &mut Ui, width: f32, add: &mut dyn FnMut(&mut Ui)) -> f32 {
    let at = egui::Rect::from_min_size(ui.cursor().min, egui::vec2(width, 100_000.0));
    let mut probe = ui.new_child(egui::UiBuilder::new().max_rect(at).layout(*ui.layout()).invisible());
    add(&mut probe);
    probe.min_rect().height()
}

/// The id of the chat's 3D window.
pub const CHAT_WINDOW_ID: &str = "chat_model_view";

/// The window a model posted in chat opens in (View in 3D on its card), with Close the 3D view:
/// its body held to the room a dialog has on this screen (`widgets::dialog::body_room`) and the
/// viewer fitted into it, so the button always sits inside the window at every window size and
/// Font Size (BUG-251).
pub fn draw_window(ctx: &egui::Context, theme: &Theme, model_view: &mut Option<Viewer>) {
    let Some(viewer) = model_view.as_mut() else { return };
    let mut open = true;
    let mut close = false;
    let title = viewer.name.clone();
    let room = crate::gui::widgets::dialog::body_room(ctx, theme);
    crate::gui::widgets::dialog(ctx, theme, CHAT_WINDOW_ID, &title, &mut open, |ui| {
        let width = ui.available_width().clamp(320.0, 720.0).min(room.x);
        viewer.show_fit(ui, theme, egui::vec2(width, room.y), preferred_canvas(width), &mut |ui| {
            close |= crate::gui::widgets::Button::secondary(close_label()).tooltip(t("model_view.close_hint")).show(ui, theme);
        });
    });
    if !open || close {
        *model_view = None;
    }
}

#[cfg(test)]
#[path = "tests.rs"]
pub(crate) mod tests;
