//! Settings > Data > Map packs (2026-12-09, docs/design/platforms.md S8; docs/design/mobile-pilot.md gap
//! C2 (b)): the map packs' size and whether this device holds them, Download and Remove ahead of time,
//! and on the phone "Download them by themselves on Wi-Fi". The Planet view's offer (maps/planet_view/
//! pack_offer.rs) draws the same download line and buttons ([`controls`]), so the two never say
//! different things. The work behind the buttons runs in crate::map_packs::ui::tick (the engine calls it
//! each frame); the module docs there say what vouches for a pack.

use egui::{Color32, RichText};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::file_browser::{file_picker_modal, FilePickerResult, FilePickerState};
use crate::gui::widgets::{self, Button};
use crate::gui::{GuiState, HintDisplay};
use crate::map_packs::catalog::OnDisk;
use crate::map_packs::fetch::Refusal;
use crate::map_packs::ui::{MapPacksUi, Progress, Stage};

/// A size in the app's words ("78.8 MB"), the file pages' way.
pub(crate) fn size(bytes: u64) -> String {
    widgets::file_browser::human_size(bytes)
}

fn small(ui: &mut egui::Ui, theme: &Theme, color: Color32, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).color(color).size(theme.font_size_small)).wrap());
}

/// The subsection, drawn inside Settings > Data's card. A phone is asked of the device (the Android
/// build, or this thread's phone preview: the seam review, 2026-12-09, found the phone sweep drew the
/// desktop's subsection, its Wi-Fi setting never measured, because this asked `cfg!` alone).
pub(super) fn draw_map_packs(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    let mut on_wifi = state.prefs.settings.map_packs_on_wifi;
    let phone = humanity_core::platform::device::phone();
    #[cfg(test)]
    let drawn_here = PACKS_HERE.with(|here| match here.borrow_mut().as_mut() {
        Some(packs) => {
            draw_section(ui, theme, hint, packs, &mut on_wifi, phone);
            true
        }
        None => false,
    });
    #[cfg(not(test))]
    let drawn_here = false;
    if !drawn_here {
        draw_section(ui, theme, hint, &mut crate::map_packs::ui::shared(), &mut on_wifi, phone);
    }
    if !phone {
        draw_more(ui, theme, state, hint);
    }
    if on_wifi != state.prefs.settings.map_packs_on_wifi {
        state.prefs.settings.map_packs_on_wifi = on_wifi;
        state.prefs.settings_dirty = true;
    }
}

const PICKER_SLOT: &str = "map_packs_folder_picker";

/// The folder with more map packs than came with the app (a computer's: the 3D world draws them).
fn draw_more(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    let chosen = state.prefs.settings.map_packs_folder.trim().to_string();
    let folder = std::path::PathBuf::from(&chosen);
    ui.add_space(theme.spacing_sm);
    let line = if chosen.is_empty() {
        t("map_packs.more_none").to_string()
    } else {
        // Counted once a second: the folder may be on a slow drive.
        let id = egui::Id::unique(("map_packs_more", &chosen));
        let now = ui.input(|i| i.time);
        let count = match ui.data(|d| d.get_temp::<(f64, usize)>(id)) {
            Some((at, n)) if now - at < 1.0 => n,
            _ => {
                let n = humanity_terrain::map_ground::pack_files(&folder).len();
                ui.data_mut(|d| d.insert_temp(id, (now, n)));
                n
            }
        };
        tf("map_packs.more_here", &[("path", &chosen), ("count", &count)])
    };
    small(ui, theme, theme.text_secondary(), line);
    ui.horizontal_wrapped(|ui| {
        if Button::secondary(t("map_packs.more_choose")).hint("map_packs.more_choose_hint").show(ui, theme) {
            let start = folder.ancestors().find(|p| p.is_dir()).map(std::path::Path::to_path_buf);
            let picker = FilePickerState::new_dir_picker(start).with_pick_verb(t("map_packs.more_pick_verb"));
            ui.ctx().data_mut(|d| d.insert_temp(egui::Id::unique(PICKER_SLOT), picker));
        }
        if !chosen.is_empty() && Button::secondary(t("map_packs.more_stop")).hint("map_packs.more_stop_hint").show(ui, theme) {
            state.prefs.settings.map_packs_folder.clear();
            state.prefs.settings_dirty = true;
        }
    });
    widgets::setting_hint(ui, theme, hint, t("map_packs.more_about"));
    let ctx = ui.ctx().clone();
    let slot = egui::Id::unique(PICKER_SLOT);
    let Some(mut picker) = ctx.data_mut(|d| d.get_temp::<FilePickerState>(slot)) else { return };
    match file_picker_modal(&ctx, theme, &mut picker, t("map_packs.more_picker_title")) {
        FilePickerResult::Open => ctx.data_mut(|d| {
            d.insert_temp(slot, picker);
        }),
        FilePickerResult::Cancelled => ctx.data_mut(|d| d.remove::<FilePickerState>(slot)),
        FilePickerResult::Picked(paths) => {
            ctx.data_mut(|d| d.remove::<FilePickerState>(slot));
            if let Some(folder) = paths.first() {
                state.prefs.settings.map_packs_folder = folder.display().to_string();
                state.prefs.settings_dirty = true;
            }
        }
    }
}

#[cfg(test)]
thread_local! {
    /// This thread's own map packs state for the subsection, in place of the process-wide one
    /// (`crate::map_packs::ui::shared`, which tests on other threads change): the phone sweep draws a
    /// fixed sample (`packs_sample`), so its count never follows what another test left there.
    static PACKS_HERE: std::cell::RefCell<Option<MapPacksUi>> = const { std::cell::RefCell::new(None) };
}

/// Draw the subsection over `packs` on this thread, or over the process-wide state again (`None`).
#[cfg(test)]
pub(crate) fn packs_here(packs: Option<MapPacksUi>) {
    PACKS_HERE.with(|here| *here.borrow_mut() = packs);
}

/// A fixed map packs state for a test: two packs, one held and one not, on Wi-Fi, no download, so the
/// subsection draws its size, what is held, Download with the size, Remove and (on a phone) the Wi-Fi
/// setting.
#[cfg(test)]
pub(crate) fn packs_sample() -> MapPacksUi {
    use crate::map_packs::catalog::{MapPack, MapPackCatalog};
    let pack = |file: &str, bytes: u64| MapPack { file: file.into(), bytes, sha256: "0".repeat(64) };
    let catalog = MapPackCatalog { sources: vec!["http://127.0.0.1:9/{tag}/{file}".into()], packs: vec![pack("f00-000001.hmpack", 42_422_485), pack("f00-000002.hmpack", 40_177_336)] };
    MapPacksUi {
        catalog: Some(catalog),
        held: vec![OnDisk::Present, OnDisk::Missing],
        metered_asked: Some((std::time::Instant::now(), false)),
        ..Default::default()
    }
}

/// The subsection over `packs`; `on_wifi` is the Wi-Fi setting, shown on a `phone` only (a computer is
/// never on mobile data, and its download carries the packs).
pub(crate) fn draw_section(ui: &mut egui::Ui, theme: &Theme, hint: HintDisplay, packs: &mut MapPacksUi, on_wifi: &mut bool, phone: bool) {
    packs.shown = true;
    ui.add_space(theme.spacing_lg);
    ui.label(RichText::new(t("map_packs.title")).color(theme.text_secondary()).strong());
    widgets::setting_hint(ui, theme, hint, t("map_packs.about"));
    if let Some(e) = &packs.load_error {
        small(ui, theme, theme.danger(), tf("map_packs.load_error", &[("detail", e)]));
    }
    let Some(catalog) = packs.catalog.clone() else { return };
    if catalog.packs.is_empty() {
        return;
    }
    let count = catalog.packs.len();
    small(ui, theme, theme.text_muted(), tf("map_packs.size", &[("count", &count), ("size", &size(catalog.total_bytes()))]));
    let (held, held_bytes) = packs.held_whole();
    let status = if held == count {
        tf("map_packs.held_all", &[("size", &size(held_bytes))])
    } else if held > 0 {
        tf("map_packs.held_some", &[("held", &held), ("count", &count), ("size", &size(held_bytes))])
    } else {
        t("map_packs.held_none").to_string()
    };
    small(ui, theme, theme.text_secondary(), status);
    controls(ui, theme, packs, phone);
    if packs.bytes_on_device() > 0 && !packs.downloading() {
        if Button::secondary(t("map_packs.remove")).hint("map_packs.remove_hint").show(ui, theme) {
            packs.request_remove = true;
        }
        if !phone {
            small(ui, theme, theme.text_muted(), t("map_packs.remove_desktop_note"));
        }
    }
    if let Some(e) = &packs.remove_error {
        small(ui, theme, theme.danger(), tf("map_packs.remove_failed", &[("detail", e)]));
    }
    if phone {
        ui.add_space(theme.spacing_sm);
        widgets::toggle(ui, theme, t("map_packs.on_wifi_setting"), on_wifi);
        widgets::setting_hint(ui, theme, hint, t("map_packs.on_wifi_setting_hint"));
    }
}

/// The bytes of the packs this device lacks that a stopped download already holds.
fn partial_bytes(packs: &MapPacksUi) -> u64 {
    packs.held.iter().map(|h| if let OnDisk::Partial(n) = h { *n } else { 0 }).sum()
}

/// What a failed download says.
fn failure_words(file: &str, why: &Refusal) -> String {
    match why {
        Refusal::Network(d) => tf("map_packs.failed_network", &[("detail", d)]),
        Refusal::NotTheListedPack(_) => tf("map_packs.failed_not_listed", &[("file", &file)]),
        Refusal::Disk(d) => tf("map_packs.failed_disk", &[("detail", d)]),
        Refusal::Stopped => String::new(),
    }
}

/// The download's lines and buttons, shared by the Planet view's offer and this subsection: on a phone
/// whether this is mobile data and what the download costs of the plan; then the progress and Stop, the
/// pause for mobile data and "Continue on mobile data", the failure and Try again, or Download with the
/// size. Nothing when the device holds every pack and no download is under way.
pub(crate) fn controls(ui: &mut egui::Ui, theme: &Theme, packs: &mut MapPacksUi, phone: bool) {
    let partial = partial_bytes(packs);
    let left = packs.needed_bytes().saturating_sub(partial);
    let progress = packs.download.as_ref().map(|d| (d.now(), d.paused_for_data));
    let moving = matches!(&progress, Some((p, _)) if p.stage == Stage::Downloading);
    if left == 0 && !moving {
        return;
    }
    if phone {
        match packs.metered_asked {
            Some((_, true)) => small(ui, theme, theme.warning(), tf("map_packs.on_mobile_data", &[("size", &size(left))])),
            Some((_, false)) => small(ui, theme, theme.text_muted(), t("map_packs.on_wifi")),
            None => {}
        }
    }
    match progress {
        Some((p, _)) if p.stage == Stage::Downloading => {
            let frac = if p.total > 0 { p.done as f32 / p.total as f32 } else { 0.0 };
            let words = tf("map_packs.progress", &[("done", &size(p.done)), ("total", &size(p.total))]);
            widgets::progress_bar(ui, theme, frac, Some(&words));
            if Button::secondary(t("map_packs.stop")).hint("map_packs.stop_hint").show(ui, theme) {
                packs.request_stop = true;
            }
        }
        Some((p, true)) if p.stage == Stage::Stopped => {
            small(ui, theme, theme.text_secondary(), t("map_packs.paused_for_data"));
            if Button::primary(t("map_packs.continue_on_data")).hint("map_packs.continue_on_data_hint").show(ui, theme) {
                packs.request_download = true;
            }
        }
        Some((Progress { stage: Stage::Failed(file, why), .. }, _)) => {
            small(ui, theme, theme.danger(), failure_words(&file, &why));
            if Button::primary(t("map_packs.retry")).hint("map_packs.retry_hint").show(ui, theme) {
                packs.request_download = true;
            }
        }
        _ => {
            let label = tf("map_packs.download", &[("size", &size(left))]);
            if Button::primary(&label).hint("map_packs.download_hint").show(ui, theme) {
                packs.request_download = true;
            }
        }
    }
    if partial > 0 && !moving {
        small(ui, theme, theme.text_muted(), tf("map_packs.partial", &[("size", &size(partial))]));
    }
}
