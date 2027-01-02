//! The game's world on its way, as people read it (2027-01-01, src/updater/world_files.rs): the quiet row on
//! the line at the bottom, the same in Settings > Updates, and the line Play shows while it waits for it
//! (engine/world_prep.rs). How much is left and about how long, Pause and Go on; a question on a connection
//! that is paid by the amount.

use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use crate::updater::world_files::{Left, Step, World};
use egui::RichText;

/// Whether somebody needs the line and the disk for something else: a call, a voice channel, or the game.
/// The world's files then take only a share of both (data/updater/large_download.json).
pub fn line_is_needed(state: &GuiState, world_loaded: bool) -> bool {
    state.calls.call_active.is_some() || state.calls.voice_active_room.is_some() || state.in_a_world(world_loaded)
}

fn size(bytes: u64) -> String {
    widgets::file_browser::human_size(bytes)
}

/// How it stands, in one or two sentences; None when nothing is missing and nothing just came.
pub fn words(world: &World) -> Option<String> {
    let Some(left) = world.left() else {
        return world.just_came.then(|| t("world_files.here").to_string());
    };
    let size_left = size(left.bytes);
    Some(match world.step() {
        Step::Arriving => match left.seconds {
            Some(s) => tf("world_files.arriving", &[("size", &size_left), ("time", &time(s))]),
            None => tf("world_files.arriving_start", &[("size", &size_left)]),
        },
        Step::Paused => tf("world_files.paused", &[("size", &size_left)]),
        Step::Asks => tf("world_files.asks", &[("size", &size_left)]),
        Step::NoRoom(short) => tf("world_files.no_room", &[("size", &size(short))]),
        Step::NoWrite(folder) => tf("world_files.no_write", &[("folder", &folder)]),
        Step::Failed(_) => tf("world_files.failed", &[("size", &size_left)]),
    })
}

fn time(seconds: u64) -> String {
    humanity_systems::mining::duration_words(seconds as f64)
}

/// The line while Play waits for the world's files, and how far along they are, 0 to 1. Every other step
/// than being on its way (paused, a full disk) says itself as the row does.
pub fn play_line(world: &World) -> Option<(String, f32)> {
    let left = world.left()?;
    let line = if world.step() == Step::Arriving { play_words(left) } else { words(world)? };
    Some((line, done(world)))
}

fn play_words(left: Left) -> String {
    match left.seconds {
        Some(s) => tf("world_files.play", &[("size", &size(left.bytes)), ("time", &time(s))]),
        None => tf("world_files.play_start", &[("size", &size(left.bytes))]),
    }
}

/// The widest lines [`play_line`] comes to show while the world is on its way, for the band's room
/// (gui/pages/menu/prep_band.rs: its button stands still).
pub fn widest_play_lines() -> Vec<String> {
    let bytes = 888 * 1024 * 1024 + 800 * 1024;
    vec![play_words(Left { bytes, seconds: Some(88 * 60) }), play_words(Left { bytes, seconds: None })]
}

fn done(world: &World) -> f32 {
    let (Some(left), Some(note)) = (world.left(), world.note.as_ref()) else { return 1.0 };
    1.0 - (left.bytes as f32 / note.bytes.max(left.bytes).max(1) as f32).clamp(0.0, 1.0)
}

/// The row: how it stands, and its buttons. `closes`: with Close, on the line at the bottom; Settings always
/// shows it, with a bar while it comes.
pub fn row(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, closes: bool) {
    let world = &mut state.updates.updater.world;
    let Some(said) = words(world) else { return };
    let (waiting, step, before) = (world.waiting(), world.step(), world.choice);
    ui.horizontal_wrapped(|ui| {
        let warns = waiting && matches!(step, Step::NoRoom(_) | Step::NoWrite(_) | Step::Failed(_));
        widgets::glossary_words(ui, theme, &said, theme.font_size_body, if warns { theme.warning() } else { theme.text_primary() });
        if waiting {
            match &step {
                Step::Arriving => {
                    if widgets::Button::ghost(t("world_files.pause")).hint("world_files.pause_hint").show(ui, theme) {
                        world.pause();
                    }
                }
                Step::Paused => {
                    if widgets::Button::primary(t("world_files.go_on")).hint("world_files.go_on_hint").show(ui, theme) {
                        world.go_on(false);
                    }
                }
                Step::Asks => {
                    if widgets::Button::primary(t("world_files.bring")).hint("world_files.bring_hint").show(ui, theme) {
                        world.go_on(true);
                    }
                }
                Step::NoRoom(_) | Step::NoWrite(_) | Step::Failed(_) => {
                    if widgets::Button::primary(t("app_update.try_again")).hint("world_files.try_again_hint").show(ui, theme) {
                        world.go_on(false);
                    }
                }
            }
        }
        if closes && widgets::Button::ghost(t("common.close")).hint("world_files.close_hint").show(ui, theme) {
            world.closed = true;
        }
    });
    if let Step::Failed(why) = &step {
        if waiting {
            ui.label(RichText::new(why).size(theme.font_size_small).color(theme.text_muted()));
        }
    }
    // The line at the bottom stays one quiet row on every page; its words say how much is left.
    if waiting && !closes && step == Step::Arriving {
        widgets::progress_bar(ui, theme, done(world), None);
    }
    if world.choice != before {
        state.prefs.settings_dirty = true;
    }
}
