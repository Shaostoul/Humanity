//! Settings > Account > "When I sign in to this computer" (2026-12-09 as one switch; three choices
//! since base service piece 1e, step 3, 2026-12-15), right under Boot page: Nothing, HumanityOS in
//! the background (the base service alone, beside the clock: `--background`), or HumanityOS open on
//! the Boot page (a plain launch: the base service and the game). The last is the operator's ask for
//! a laptop that opens straight to HumanityOS on the chosen page once it is switched on
//! (docs/ai/linux-dev-box.md); the middle one keeps the person connected without a window
//! (docs/design/base-service.md, section 4).
//!
//! The entry is the computer's own (`humanity_core::platform::autostart`: the XDG autostart file,
//! the Windows Run value, the macOS launch agent), and its words say which choice it holds. This row
//! reads it each frame it is drawn and keeps no copy, so an entry removed or disabled with the
//! computer's own tools reads as Nothing at once. A change that fails says why under the choices
//! until the next change succeeds; the words wait in egui's temporary memory, not in a setting. No
//! web twin: a web page cannot add itself to a computer's start-up list (the dual-UI note in
//! docs/ai/linux-dev-box.md).

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::GuiState;
use egui::RichText;
use humanity_core::i18n::{t, tf};
use humanity_core::platform::autostart::{self, Entry};
use std::path::Path;

/// The word that starts the base service alone (src/program.rs).
const BACKGROUND: &str = "--background";

/// What the person chose to start when they sign in.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Choice {
    Nothing,
    Background,
    Open,
}

impl Choice {
    /// The choice an entry holds (none: Nothing). Pure.
    fn of(entry: Option<&Entry>) -> Choice {
        match entry {
            None => Choice::Nothing,
            Some(e) if e.args.iter().any(|a| a == BACKGROUND) => Choice::Background,
            Some(_) => Choice::Open,
        }
    }

    /// The words the entry starts the program with.
    fn args(self) -> &'static [&'static str] {
        match self {
            Choice::Background => &[BACKGROUND],
            Choice::Nothing | Choice::Open => &[],
        }
    }
}

/// Where the last failure's words wait between frames.
fn error_id() -> egui::Id {
    egui::Id::unique("settings_start_at_sign_in_error")
}

/// Do two paths name the same program file? Compared after resolving links and `..`, and without
/// letter case on Windows, whose file names ignore it.
fn same_program(a: &Path, b: &Path) -> bool {
    let resolve = |p: &Path| std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let (a, b) = (resolve(a), resolve(b));
    if cfg!(windows) {
        a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
    } else {
        a == b
    }
}

pub(super) fn row(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    let hint = state.prefs.settings.hint_display;
    let small = |ui: &mut egui::Ui, text: &str, colour: egui::Color32| {
        ui.label(RichText::new(text).color(colour).size(theme.font_size_small));
    };
    let name = t("settings.start_at_sign_in");
    if !autostart::supported() {
        widgets::settings_row(ui, theme, name, |ui| {
            ui.label(RichText::new(t("settings.start_at_sign_in_nothing")).color(theme.text_muted()));
        });
        widgets::setting_hint(ui, theme, hint, t("settings.start_at_sign_in_unsupported"));
        return;
    }

    let launches = autostart::launches();
    let now = Choice::of(launches.as_ref());
    let this_copy = std::env::current_exe().ok();
    let mut result: Option<Result<(), String>> = None;

    let ways = [
        (Choice::Nothing, t("settings.start_at_sign_in_nothing"), "settings.start_at_sign_in_nothing_hint"),
        (Choice::Background, t("settings.start_at_sign_in_background"), "settings.start_at_sign_in_background_hint"),
        (Choice::Open, t("settings.start_at_sign_in_open"), "settings.start_at_sign_in_open_hint"),
    ];
    if let Some(chosen) = super::levels::one_of(ui, theme, hint, "start_at_sign_in", name, &ways, now, &[t("settings.start_at_sign_in_desc")]) {
        result = Some(match (chosen, &this_copy) {
            (Choice::Nothing, _) => autostart::turn_off(),
            (c, Some(exe)) => autostart::turn_on(exe, c.args()),
            (_, None) => Err(t("settings.start_at_sign_in_no_exe").into()),
        });
    }
    // In the background with no icon beside the clock, nothing would show it runs.
    if now == Choice::Background && !state.prefs.settings.notifications.tray {
        small(ui, t("settings.start_at_sign_in_background_needs_tray"), theme.warning());
    }

    // Set, but for another copy (an older archive, a moved folder): say which, and offer this one,
    // keeping the choice.
    if let (Some(entry), Some(exe)) = (&launches, &this_copy) {
        if !same_program(&entry.program, exe) {
            small(ui, &tf("settings.start_at_sign_in_other_copy", &[("path", &entry.program.display())]), theme.text_muted());
            if widgets::Button::secondary(t("settings.start_at_sign_in_use_this")).hint("settings.start_at_sign_in_use_this_hint").show(ui, theme) {
                result = Some(autostart::turn_on(exe, now.args()));
            }
        }
    }
    // Where the entry lives, so the person can find it with their computer's own tools.
    if launches.is_some() {
        if let Some(place) = autostart::location() {
            small(ui, &tf("settings.start_at_sign_in_where", &[("where", &place)]), theme.text_muted());
        }
    }

    match result {
        Some(Ok(())) => ui.ctx().data_mut(|d| d.remove::<String>(error_id())),
        Some(Err(reason)) => {
            log::warn!("start at sign-in: {reason}");
            ui.ctx().data_mut(|d| d.insert_temp(error_id(), reason));
        }
        None => {}
    }
    if let Some(reason) = ui.ctx().data(|d| d.get_temp::<String>(error_id())) {
        small(ui, &tf("settings.start_at_sign_in_failed", &[("reason", &reason)]), theme.warning());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The choice is read from the entry's words, and each choice writes the words that read back as
    /// itself, so the row shows what the computer will really start. Seen red 2026-12-15 with `of`
    /// ignoring the words (every entry read as Open): "an entry with --background reads as in the
    /// background", left `Open`, right `Background`.
    #[test]
    fn each_choice_reads_back_from_the_words_it_writes() {
        let entry = |args: &[&str]| Entry { program: "/x/HumanityOS".into(), args: args.iter().map(|a| a.to_string()).collect() };
        assert_eq!(Choice::of(None), Choice::Nothing, "no entry is Nothing");
        assert_eq!(Choice::of(Some(&entry(&[]))), Choice::Open, "a plain entry opens HumanityOS");
        assert_eq!(Choice::of(Some(&entry(&["--background"]))), Choice::Background, "an entry with --background reads as in the background");
        for c in [Choice::Background, Choice::Open] {
            assert_eq!(Choice::of(Some(&entry(c.args()))), c, "{c:?} reads back as itself");
        }
    }
}
