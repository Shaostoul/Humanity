//! The game's own details on the Apps page (2026-12-24; the operator: "Let's add Project Universe as
//! the game into the HOS apps section. At the top of the list so it's always easy to find."): a large
//! picture of it, Play, what it is, buttons to the pages that belong to it, its version and its size on
//! the disk. What it says and shows is its entry in data/gui/humanityos_tools.json (own_tools.rs).
//!
//! PLAY goes into the world as Enter the world does on the Avatar page. Where the 3D world cannot run
//! (a phone, a computer without its graphics driver) Play is greyed and the page says what it needs and
//! what works instead.
//!
//! ITS SIZE is the program and its data folder added up, on a worker thread, when its details are
//! first shown after the page opened or was refreshed.

use std::path::Path;
use std::sync::mpsc::Receiver;

use egui::{RichText, Sense, Vec2};
use humanity_core::i18n::t;
use humanity_core::platform::device::{has, notice_key, Capability};

use super::{games, own_tools::OwnTool, Act, AppsState};
use crate::gui::pages::screen_settings::page_name;
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, cover_tile, shelf, thumbnails};
use crate::gui::GuiState;

/// The picture's shape: wide, so Play is in sight under it.
const PICTURE_ASPECT: f32 = 2.2;

/// How much of the disk HumanityOS takes.
#[derive(Default)]
pub struct OwnSize {
    bytes: Option<u64>,
    reading: Option<Receiver<Option<u64>>>,
    asked: bool,
}

/// The program and everything in its data folder.
fn measured(program: &Path, data: &Path) -> Option<u64> {
    Some(std::fs::metadata(program).ok()?.len() + crate::games::folder_size(data)?)
}

/// What this copy takes. A test's program is no HumanityOS: it says a number of its own.
fn measure_this_copy() -> Option<u64> {
    if cfg!(test) {
        return Some(1_610_612_736);
    }
    measured(&std::env::current_exe().ok()?, &humanity_core::storage::data_dir())
}

/// Ask for the size when the game's details are shown, and take the answer when it comes.
pub(super) fn poll(ctx: &egui::Context, state: &mut GuiState) {
    let apps = &mut state.tools.apps;
    let shown = matches!(&apps.selected, Some(super::Picked::Tool(i)) if apps.own_tools.get(*i).is_some_and(OwnTool::is_the_game));
    let size = &mut apps.own_size;
    if shown && !size.asked {
        size.asked = true;
        let (tx, rx) = std::sync::mpsc::channel();
        let ctx = ctx.clone();
        let work = move || {
            let _ = tx.send(measure_this_copy());
            ctx.request_repaint();
        };
        // Without a thread the row is left out.
        if std::thread::Builder::new().name("apps-own-size".into()).spawn(work).is_ok() {
            size.reading = Some(rx);
        }
    }
    if let Some(answer) = size.reading.as_ref().and_then(|rx| rx.try_recv().ok()) {
        size.bytes = answer;
        size.reading = None;
    }
}

/// The page opened, or Refresh was pressed: count again when the details are shown, the old number
/// standing until then.
pub(super) fn forget(state: &mut GuiState) {
    state.tools.apps.own_size.asked = false;
}

/// The Play button, greyed with why where there is no 3D world.
pub(super) fn play_button(ui: &mut egui::Ui, theme: &Theme, size: widgets::ButtonSize, acts: &mut Vec<Act>) {
    let world = has(Capability::World3d);
    let hint = if world { t("apps_shelf.game_play_hint") } else { t(notice_key(Capability::World3d)) };
    if widgets::Button::primary(t("apps_shelf.play")).size(size).disabled(!world).tooltip(hint).show(ui, theme) && world {
        acts.push(Act::EnterWorld);
    }
}

/// Its details.
pub(super) fn body(ui: &mut egui::Ui, theme: &Theme, page: &AppsState, game: &OwnTool, acts: &mut Vec<Act>) {
    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, (width / PICTURE_ASPECT).round().max(120.0)), Sense::hover());
    let picture = game.picture_path().and_then(|p| thumbnails::get(ui.ctx(), &p, width));
    cover_tile::paint_cover(ui.painter(), theme, rect, picture, None, "", &game.page, theme.font_size_title, theme.border_radius_lg);
    ui.add_space(theme.spacing_sm);
    ui.horizontal(|ui| {
        if let Some(mark) = game.mark() {
            let (at, _) = ui.allocate_exact_size(Vec2::splat(theme.font_size_title * 1.4), Sense::hover());
            mark.paint(ui.painter(), at, theme.accent());
        }
        ui.label(RichText::new(&game.name).size(theme.font_size_title).color(theme.text_strong()));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if widgets::Button::ghost(t("common.close")).size(widgets::ButtonSize::Small).tooltip(t("apps_shelf.close_hint")).show(ui, theme) {
                acts.push(Act::CloseDetails);
            }
        });
    });
    ui.add(egui::Label::new(RichText::new(&game.line).size(theme.font_size_body).color(theme.text_primary())).wrap());
    ui.add_space(theme.spacing_sm);
    if !has(Capability::World3d) {
        widgets::alert(ui, theme, widgets::AlertKind::Info, t(notice_key(Capability::World3d)));
        ui.add_space(theme.spacing_xs);
    }
    ui.horizontal_wrapped(|ui| {
        play_button(ui, theme, widgets::ButtonSize::Large, acts);
        for id in &game.pages {
            let Some(to) = crate::gui::dispatch::page_from_id(id) else { continue };
            let (words, hint) = (page_name(to), format!("nav.{id}_hint"));
            if widgets::Button::secondary(&words).size(widgets::ButtonSize::Large).hint_dyn(&hint).show(ui, theme) {
                acts.push(Act::OpenPage(to));
            }
        }
    });
    let mut rows = vec![(t("apps_shelf.version"), crate::gui::VERSION.to_string())];
    if let Some(bytes) = page.own_size.bytes {
        rows.push((t("apps_shelf.size_on_disk"), games::size_words(bytes)));
    }
    shelf::section_heading(ui, theme, t("apps_shelf.about"), None);
    shelf::facts(ui, theme, "apps_own_game_about", &rows);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ITS SIZE IS THE PROGRAM AND ITS DATA FOLDER, sub-folders and all; a folder that is not there
    /// gives no number, never a smaller one.
    #[test]
    fn its_size_is_the_program_and_its_data() {
        let dir = humanity_core::test_temp::dir("own_game_size");
        let (program, data) = (dir.join("HumanityOS.exe"), dir.join("data"));
        std::fs::create_dir_all(data.join("gui")).unwrap();
        std::fs::write(&program, [0u8; 700]).unwrap();
        std::fs::write(data.join("a.ron"), [0u8; 30]).unwrap();
        std::fs::write(data.join("gui").join("b.json"), [0u8; 5]).unwrap();
        assert_eq!(measured(&program, &data), Some(735));
        assert_eq!(measured(&program, &dir.join("nothing")), None);
        assert_eq!(measured(&dir.join("nothing.exe"), &data), None);
    }
}
