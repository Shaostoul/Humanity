//! The Apps page's right column: this computer (2026-12-24; the operator: "Could add a third column
//! for specs on the device, like my PC and its connected peripherals and what not."). What it is
//! made of, then what is plugged into it, read by `crate::this_computer`; and, when a program is
//! picked whose maker says what it needs, whether each part is enough, beside that part (the
//! hardware-notice rule).
//!
//! FOR THE PERSON SITTING AT IT: read only, drawn here and nowhere else, never sent, and the column
//! says so. It closes.

use std::sync::mpsc::{Receiver, TryRecvError};
use std::time::Duration;

use egui::{RichText, Ui, Vec2};
use humanity_core::i18n::{t, tf};

use super::{Act, Picked};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cover_tile, icons, shelf};
use crate::gui::GuiState;
use crate::software::catalog::Needs;
use crate::this_computer::{DeviceKind, ThisComputer};

/// Where the computer is read from.
#[derive(Debug, Clone, PartialEq)]
pub enum Where {
    ThisComputer,
    /// This one (a test's, or a picture's).
    These(Box<ThisComputer>),
}

impl Default for Where {
    fn default() -> Self {
        // A test build never reads the real computer.
        #[cfg(test)]
        {
            Where::These(Box::new(crate::this_computer::example()))
        }
        #[cfg(not(test))]
        {
            Where::ThisComputer
        }
    }
}

/// The column's state, kept in `AppsState::computer`.
#[derive(Default)]
pub struct ComputerPart {
    pub sources: Where,
    /// What was read; `None` until the first read finishes.
    pub found: Option<ThisComputer>,
    reading: Option<Receiver<ThisComputer>>,
    /// In a window with one column: this is the one shown.
    pub(super) alone: bool,
}

/// Start reading on a worker thread, unless a read is already under way.
pub(super) fn start_reading(state: &mut GuiState) {
    let part = &mut state.tools.apps.computer;
    if part.reading.is_some() {
        return;
    }
    let sources = part.sources.clone();
    let (tx, rx) = std::sync::mpsc::channel();
    let read = move || match sources {
        Where::ThisComputer => crate::this_computer::read(),
        Where::These(c) => *c,
    };
    if std::thread::Builder::new().name("apps-computer-read".into()).spawn(move || _ = tx.send(read())).is_ok() {
        part.reading = Some(rx);
    }
}

/// Take the worker's answer when it is in.
pub(super) fn poll(ctx: &egui::Context, state: &mut GuiState) {
    let part = &mut state.tools.apps.computer;
    let Some(rx) = &part.reading else { return };
    match rx.try_recv() {
        Ok(found) => (part.found, part.reading) = (Some(found), None),
        Err(TryRecvError::Empty) => ctx.request_repaint_after(Duration::from_millis(100)),
        Err(TryRecvError::Disconnected) => part.reading = None,
    }
}

/// Test builds: read it now, so a picture's frames show it.
#[cfg(test)]
pub(crate) fn read_now(state: &mut GuiState) {
    let part = &mut state.tools.apps.computer;
    if let Where::These(c) = &part.sources {
        part.found = Some((**c).clone());
    }
}

/// Megabytes as whole gigabytes, as a box of memory or a disk is sold.
fn gb(mb: u64) -> String {
    ((mb as f64 / 1024.0).round() as u64).to_string()
}

/// A need in the words its maker would use: "2 GB", "500 MB".
fn amount(mb: u64) -> String {
    if mb >= 1024 && mb % 512 == 0 {
        let gb = mb as f64 / 1024.0;
        tf("apps_computer.gb", &[("n", &if gb.fract() == 0.0 { format!("{gb:.0}") } else { format!("{gb:.1}") })])
    } else {
        tf("apps_computer.mb", &[("n", &mb)])
    }
}

/// What the picked program needs, with its name: only when its maker says so in numbers. One that is
/// here already has its room on the disk.
fn wanted(state: &GuiState) -> Option<(&str, Needs)> {
    let Some(Picked::Entry(i)) = &state.tools.apps.selected else { return None };
    let e = state.tools.external_catalog.get(*i)?;
    let mut needs = e.needs.clone()?;
    if state.tools.apps.programs.installed(*i).is_some() {
        needs.memory_mb = None;
    }
    Some((e.name.as_str(), needs))
}

/// The column: its heading and Close, what this computer is made of, what is plugged in, and that
/// nobody else sees it.
pub(super) fn column(ui: &mut Ui, theme: &Theme, state: &GuiState, acts: &mut Vec<Act>) {
    ui.horizontal(|ui| {
        ui.label(RichText::new(t("apps_computer.title")).size(theme.font_size_heading).strong().color(theme.text_primary()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if !state.tools.apps.computer.alone && widgets::Button::ghost(t("common.close")).size(widgets::ButtonSize::Small).tooltip(t("apps_computer.close_hint")).show(ui, theme) {
                let mut view = state.prefs.settings.apps_view.clone();
                view.computer_closed = true;
                acts.push(Act::View(view));
            }
        });
    });
    ui.add(egui::Label::new(RichText::new(t("apps_computer.private_line")).size(theme.font_size_small).color(theme.text_muted())).wrap());
    let Some(c) = &state.tools.apps.computer.found else {
        ui.label(RichText::new(t("apps_computer.reading")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    };
    widgets::fling::vertical(ui, "apps_computer", state.prefs.settings.reduce_motion, egui::ScrollArea::vertical().auto_shrink([false, false]), |ui| {
        let clear = theme.spacing_lg.round().clamp(0.0, 127.0) as i8;
        egui::Frame::NONE.inner_margin(egui::Margin { right: clear, ..Default::default() }).show(ui, |ui| {
            made_of(ui, theme, c, wanted(state));
            plugged_in(ui, theme, c);
        });
    });
}

/// One part: its name, small; what it is; a smaller line about it; and whether it is enough for the
/// picked program.
fn part(ui: &mut Ui, theme: &Theme, name: &str, what: &str, line: Option<String>, enough: Option<(bool, String)>) {
    ui.add_space(theme.spacing_sm);
    ui.label(RichText::new(name).size(theme.font_size_small).color(theme.text_muted()));
    ui.add(egui::Label::new(RichText::new(what).size(theme.font_size_body).color(theme.text_primary())).wrap());
    if let Some(line) = line {
        ui.add(egui::Label::new(RichText::new(line).size(theme.font_size_small).color(theme.text_secondary())).wrap());
    }
    if let Some((ok, words)) = enough {
        ui.horizontal(|ui| {
            let (mark, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_body), egui::Sense::hover());
            let colour = if ok { theme.success() } else { theme.warning() };
            match (ok, icons::named("warning")) {
                (false, Some(icon)) => icon.paint(ui.painter(), mark, colour),
                _ => icons::paint_check(ui.painter(), mark, colour),
            }
            ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(colour)).wrap());
        });
    }
}

/// Whether `have` covers `need`, in words, when the maker gave that number and we know ours.
fn enough(name: &str, need: Option<u64>, have: Option<u64>, words: impl Fn(u64) -> String) -> Option<(bool, String)> {
    let (need, have) = (need?, have?);
    // A graphics card keeps a little of its own memory back, so 8 GB reads as 7.9.
    let ok = have as f64 >= need as f64 * 0.97;
    let key = if ok { "apps_computer.enough" } else { "apps_computer.short" };
    Some((ok, tf(key, &[("name", &name), ("need", &words(need))])))
}

fn made_of(ui: &mut Ui, theme: &Theme, c: &ThisComputer, wanted: Option<(&str, Needs)>) {
    let h = &c.hardware;
    let (name, needs) = wanted.unwrap_or_default();
    shelf::section_heading(ui, theme, t("apps_computer.made_of"), None);
    let cores = h.cores.unwrap_or(h.threads);
    let cores_words = |n: u64| tf("apps_computer.cores", &[("n", &n)]);
    part(ui, theme, t("apps_computer.processor"), c.processor.as_deref().unwrap_or(&cores_words(cores.into())), c.processor.as_ref().map(|_| tf("apps_computer.cores_threads", &[("cores", &cores), ("threads", &h.threads)])), enough(name, needs.cores.map(u64::from), Some(cores.into()), cores_words));
    // What it was sold with is what a maker's number means.
    if let Some(total) = c.memory_sold_mb.or(h.memory_total_mb) {
        let free = h.memory_free_mb.map(|f| tf("apps_computer.free_now", &[("free", &gb(f))]));
        part(ui, theme, t("apps_computer.memory"), &tf("apps_computer.gb", &[("n", &gb(total))]), free, enough(name, needs.memory_mb, Some(total), amount));
    }
    if let Some(gpu) = &h.gpu {
        let line = if gpu.integrated { Some(t("apps_computer.shares_memory").to_string()) } else { gpu.vram_mb.map(|m| tf("apps_computer.own_memory", &[("n", &gb(m))])) };
        part(ui, theme, t("apps_computer.graphics"), &gpu.name, line, enough(name, needs.video_memory_mb, gpu.vram_mb, amount));
    }
    if !c.drives.is_empty() {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("apps_computer.disks")).size(theme.font_size_small).color(theme.text_muted()));
        for d in &c.drives {
            let title = d.name.as_ref().map_or_else(|| d.place.clone(), |n| format!("{} {n}", d.place));
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).size(theme.font_size_body).color(theme.text_primary()));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    ui.add(egui::Label::new(RichText::new(tf("apps_computer.free_of", &[("free", &gb(d.free_mb)), ("total", &gb(d.total_mb))])).size(theme.font_size_small).color(theme.text_secondary())).truncate());
                });
            });
            cover_tile::thin_bar(ui, theme, 1.0 - d.free_mb as f32 / d.total_mb.max(1) as f32, ui.available_width());
            // Only of the one it is installed on: room on a stick is no help to it.
            if let Some((ok, words)) = enough(name, needs.disk_mb.filter(|_| d.system), Some(d.free_mb), amount) {
                ui.add(egui::Label::new(RichText::new(words).size(theme.font_size_small).color(if ok { theme.success() } else { theme.warning() })).wrap());
            }
        }
    }
    for (i, s) in c.screens.iter().enumerate() {
        let size = match s.hz {
            Some(hz) => tf("apps_computer.screen_hz", &[("width", &s.width), ("height", &s.height), ("hz", &hz)]),
            None => tf("apps_computer.screen_size", &[("width", &s.width), ("height", &s.height)]),
        };
        let title = if c.screens.len() > 1 { tf("apps_computer.screen_n", &[("n", &(i + 1))]) } else { t("apps_computer.screen").to_string() };
        match &s.name {
            Some(n) => part(ui, theme, &title, n, Some(size), None),
            None => part(ui, theme, &title, &size, None, None),
        }
    }
    if let Some(system) = &c.system {
        part(ui, theme, t("apps_computer.system"), system, None, None);
    }
    if let (Some(from), false) = (needs.from.as_deref(), name.is_empty()) {
        ui.add_space(theme.spacing_sm);
        ui.add(egui::Label::new(RichText::new(tf("apps_computer.needs_from", &[("name", &name), ("from", &from)])).size(theme.font_size_small).color(theme.text_muted())).wrap());
    }
}

/// The words for one kind of thing plugged in.
fn kind_words(kind: DeviceKind) -> &'static str {
    match kind {
        DeviceKind::Keyboard => t("apps_computer.keyboard"),
        DeviceKind::Mouse => t("apps_computer.mouse"),
        DeviceKind::Controller => t("apps_computer.controller"),
        DeviceKind::Microphone => t("apps_computer.microphone"),
        DeviceKind::Speaker => t("apps_computer.speakers"),
        DeviceKind::Camera => t("apps_computer.camera"),
        DeviceKind::Printer => t("apps_computer.printer"),
    }
}

fn plugged_in(ui: &mut Ui, theme: &Theme, c: &ThisComputer) {
    if c.devices.is_empty() {
        return;
    }
    shelf::section_heading(ui, theme, t("apps_computer.plugged_in"), None);
    let rows: Vec<(&str, String)> = DeviceKind::ALL.iter().flat_map(|k| c.of(*k).enumerate().map(move |(i, n)| (if i == 0 { kind_words(*k) } else { "" }, n.to_string()))).collect();
    shelf::facts(ui, theme, "apps_computer_devices", &rows);
}
