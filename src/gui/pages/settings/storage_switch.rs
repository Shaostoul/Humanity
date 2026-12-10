//! Settings > Data > Storage: the switch to portable or per-user storage, and its copying (BUG-489,
//! 2026-12-09). Child of settings.rs.
//!
//! The switch copies every file of the person's to the other place (the identity, saves, game data,
//! logs, the AI models they chose, the desktop relay's database: humanity_core::storage's
//! `migrate_to_portable` and `migrate_to_per_user`, copy first, commit last, delete never). The
//! models alone can be gigabytes, and until 2026-12-09 that copy ran inside the click, on the
//! drawing thread, so the whole app stood still until it finished. Now a worker thread copies
//! ([`start`]) while the page draws a progress line, and the restart prompt waits for the copy to
//! finish (the long-work rule: never one burst on the drawing thread). The switch's state lives in
//! egui's memory for this window ([`SWITCH_ID`]), so one test's switch never shows in another's.
//!
//! The app's own node, while it runs, writes to its database the whole time: the switch waits until
//! it is stopped ([`draw_phase`], BUG-488), or what it wrote after the copy would stay behind in the
//! old folder. The database is copied by SQLite's own online backup either way, so a writer the app
//! cannot see still leaves a whole copy (storage.rs `copy_database`).

use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::{mpsc, Arc, Mutex};
use std::time::Duration;

use egui::{Color32, RichText};
use humanity_core::i18n::{t, tf, tn};
use humanity_core::storage::{self, StorageMode, SwitchProgress};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Button};
use crate::gui::{GuiState, HintDisplay};

/// What a switch's copy ends with: how many files it copied, or why nothing was changed.
type Outcome = Result<u32, String>;

/// Where this window's switch is.
#[derive(Debug, Default)]
enum Phase {
    /// Not started this session, or the person may start one.
    #[default]
    Idle,
    /// The worker is copying; `progress` is how far it has got, `done` brings its outcome.
    Copying { progress: Arc<SwitchProgress>, done: mpsc::Receiver<Outcome> },
    /// The copy ended: the files moved (a restart finishes the switch; no second switch this
    /// session), or nothing was changed and why (the person may try again).
    Finished(Outcome),
}

/// Where egui keeps this window's switch.
const SWITCH_ID: &str = "storage_switch";

/// Where egui keeps "the person pressed the switch once; ask before copying".
const CONFIRM_ID: &str = "storage_switch_confirm";

/// Start copying on a worker thread. `job` is the switch itself (the app's: [`switch_job`]), handed
/// the progress it reports to. Returns at once: the drawing thread never waits on a file.
fn start(phase: &mut Phase, job: impl FnOnce(&SwitchProgress) -> Outcome + Send + 'static) {
    if matches!(phase, Phase::Copying { .. }) {
        return;
    }
    let progress = Arc::new(SwitchProgress::default());
    let (tx, done) = mpsc::channel();
    let report_to = progress.clone();
    let spawned = std::thread::Builder::new().name("storage-switch".into()).spawn(move || {
        let _ = tx.send(job(&report_to));
    });
    *phase = match spawned {
        Ok(_) => Phase::Copying { progress, done },
        Err(e) => Phase::Finished(Err(e.to_string())),
    };
}

/// Take the worker's outcome once it is in (each frame). True on the frame the files moved.
fn poll(phase: &mut Phase) -> bool {
    let Phase::Copying { done, .. } = phase else { return false };
    let outcome = match done.try_recv() {
        Ok(outcome) => outcome,
        Err(mpsc::TryRecvError::Empty) => return false,
        // The worker ended without an outcome (it panicked). Nothing was committed: the switch
        // changes the mode only after its last copy.
        Err(mpsc::TryRecvError::Disconnected) => Err(t("storage_switch.worker_stopped").to_string()),
    };
    let moved = outcome.is_ok();
    *phase = Phase::Finished(outcome);
    moved
}

/// The switch the page's button asks for, from where the files are now. The folders are read here,
/// on the drawing thread at the click; the copying is the worker's.
fn switch_job() -> impl FnOnce(&SwitchProgress) -> Outcome + Send + 'static {
    let dir_of = |p: PathBuf| p.parent().map(|d| d.to_path_buf()).unwrap_or_default();
    let to_per_user = storage::mode() == StorageMode::Portable;
    // Every file of the person's beside config.json goes with it (identity.json, the key file, the
    // stores: BUG-480), from where config.json is now to where it will be.
    let config_dir = if to_per_user {
        dir_of(crate::config::AppConfig::per_user_config_path())
    } else {
        dir_of(crate::config::AppConfig::config_path())
    };
    move |progress| {
        if to_per_user {
            storage::migrate_to_per_user(&config_dir, progress)
        } else {
            storage::migrate_to_portable(&config_dir, progress)
        }
    }
}

/// The switch's lines in Settings > Data's Storage card.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: HintDisplay) {
    let node_busy = crate::gui::pages::host_node::node_holds_its_database();
    let switch = ui.ctx().data_mut(|d| d.get_temp_mut_or_default::<Arc<Mutex<Phase>>>(egui::Id::unique(SWITCH_ID)).clone());
    let mut phase = switch.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if poll(&mut phase) {
        // Settings changed while the worker copied were saved into the old folder, perhaps after
        // config.json was copied: save them again, into the new one (the mode has switched).
        crate::config::AppConfig::from_gui_state(state).save();
    }
    if draw_phase(ui, theme, hint, &phase, node_busy, storage::mode()) {
        start(&mut phase, switch_job());
    }
}

/// The switch's lines from `phase`: the button (pressed once, then "Yes, move my files"), the
/// progress line while the worker copies, then what it copied and the restart prompt. `node_busy`:
/// the app's own node has its database open, so the switch waits. `mode`: where the files are kept
/// now. True when the person confirmed the switch (the caller [`start`]s it, after drawing).
fn draw_phase(ui: &mut egui::Ui, theme: &Theme, hint: HintDisplay, phase: &Phase, node_busy: bool, mode: StorageMode) -> bool {
    let (label, about, about_key) = match mode {
        StorageMode::Portable => (t("storage_switch.to_per_user"), t("storage_switch.to_per_user_hint"), "storage_switch.to_per_user_hint"),
        StorageMode::Undecided => return false,
        _ => (t("storage_switch.to_portable"), t("storage_switch.to_portable_hint"), "storage_switch.to_portable_hint"),
    };
    let mut confirmed = false;
    ui.add_space(theme.spacing_sm);
    match phase {
        Phase::Copying { progress, .. } => {
            let done = progress.copied_bytes.load(Ordering::Relaxed);
            let total = progress.total_bytes.load(Ordering::Relaxed).max(done);
            let size = widgets::file_browser::human_size;
            let words = tf("storage_switch.copying", &[("done", &size(done)), ("total", &size(total))]);
            ui.horizontal(|ui| {
                ui.spinner();
                widgets::progress_bar(ui, theme, if total == 0 { 0.0 } else { done as f32 / total as f32 }, Some(&words));
            });
            widgets::setting_hint(ui, theme, hint, t("storage_switch.copying_hint"));
            ui.ctx().request_repaint_after(Duration::from_millis(250));
        }
        Phase::Finished(Ok(copied)) => {
            small(ui, theme, theme.success(), tn("storage_switch.copied", i64::from(*copied), &[]));
            small(ui, theme, theme.accent(), t("storage_switch.restart"));
        }
        Phase::Idle | Phase::Finished(Err(_)) => {
            let confirm_id = egui::Id::unique(CONFIRM_ID);
            let confirming = ui.data_mut(|d| d.get_temp::<bool>(confirm_id).unwrap_or(false));
            if confirming {
                small(ui, theme, theme.text_muted(), about);
                if node_busy {
                    small(ui, theme, theme.warning(), t("storage_switch.node_running"));
                }
                ui.horizontal_wrapped(|ui| {
                    if !node_busy && Button::primary(t("storage_switch.confirm")).hint("storage_switch.confirm_hint").show(ui, theme) {
                        ui.data_mut(|d| d.insert_temp(confirm_id, false));
                        confirmed = true;
                    }
                    if Button::secondary(t("common.cancel")).hint("storage_switch.cancel_hint").show(ui, theme) {
                        ui.data_mut(|d| d.insert_temp(confirm_id, false));
                    }
                });
            } else if Button::secondary(label).hint(about_key).show(ui, theme) {
                ui.data_mut(|d| d.insert_temp(confirm_id, true));
            }
            if let Phase::Finished(Err(why)) = phase {
                small(ui, theme, theme.danger(), tf("storage_switch.failed", &[("why", why)]));
            }
        }
    }
    confirmed
}

fn small(ui: &mut egui::Ui, theme: &Theme, color: Color32, text: impl Into<String>) {
    ui.add(egui::Label::new(RichText::new(text.into()).color(color).size(theme.font_size_small)).wrap());
}

#[cfg(test)]
#[path = "storage_switch_tests.rs"]
mod tests;
