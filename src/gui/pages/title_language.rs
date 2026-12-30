//! The first run's language step, first of all its steps (2026-12-08, gap C10 (b) of
//! docs/design/mobile-pilot.md; the website's twin is the first step of web/chat/chat-onboarding.js).
//!
//! WHY. A village where English is a second language, or not known at all, meets the app's first
//! words in English. Settings already chose the language (`pages::settings::language_picker`), but a
//! person who cannot read the setup cannot find Settings. So the first run asks first, before the
//! storage chooser and the welcome: every language the app has, each by its own name ("Español",
//! "日本語"), from the language files themselves (`humanity_core::i18n::languages`, so a new
//! `data/i18n/<code>.json` appears here with no code change), and one plain line saying a word not
//! translated yet shows in English. Settings keeps the choice for later.
//!
//! PRESELECTED from the device's language when the system names one this app has
//! (`humanity_core::i18n::device_choice`: Windows' display languages, the phone's language, a Linux
//! locale), unless a language other than English was chosen already. A tap applies the language at
//! once, so the step's own words change with it and the person sees what they chose; Continue keeps
//! it (saved with the settings, `settings_dirty`) and goes on to the welcome.
//!
//! AS MANY TO A ROW AS FIT (2026-12-28). One under another, twelve languages were taller than a
//! 1280 x 720 window, and each new translation makes the list longer. So the languages stand in
//! rows ([`language_list`]): four to a row in a window on a desktop, two on a phone. Where even that
//! is taller than the window, the card scrolls (title.rs `draw_onboarding`).
//!
//! ON A PHONE every control is a finger's size (the theme's touch target, 44 points: the buttons
//! are `widgets::Button`, which takes it there), and the step holds no text box, so it needs no
//! keyboard (gui/phone_path_tests.rs holds it at no fault).
//!
//! The step is numbered [`STEP`] (5) though it comes first, so everything that names the welcome
//! step 0, the server step 1 and so on is unchanged; a new `GuiState` starts on it.

use egui::RichText;

use humanity_core::i18n::t;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;

/// This step's number in `GuiState.shell.onboarding_step`: where a new `GuiState` starts.
pub(crate) const STEP: u8 = 5;
/// The welcome step's, which Continue goes on to.
const WELCOME: u8 = 0;

#[cfg(test)]
thread_local! {
    /// Test-only stand-in for the device's language: a test build never reads the machine's own
    /// (the snapshot would change with the computer it ran on). `None` unless a test sets one.
    static DEVICE_HERE: std::cell::Cell<Option<&'static str>> = const { std::cell::Cell::new(None) };
}

/// Test-only: the device language the step preselects from on the calling thread.
#[cfg(test)]
pub(crate) fn set_device_language_for_test(code: Option<&'static str>) {
    DEVICE_HERE.with(|d| d.set(code));
}

/// The language file that fits this device's language, if any (in a test build, the stand-in).
fn device_choice() -> Option<&'static str> {
    #[cfg(test)]
    return DEVICE_HERE.with(|d| d.get());
    #[cfg(not(test))]
    humanity_core::i18n::device_choice()
}

/// Use `code` for every word from now on: the language, the setting that keeps it (`value`, the
/// settings' `language`), and the fonts, since Chinese, Japanese and Korean characters follow the
/// interface language's design (gui/fonts/system.rs). False, and nothing changed, for a code no
/// language file provides. Settings' language picker chooses through it too.
pub(crate) fn apply(ctx: &egui::Context, value: &mut String, code: &str) -> bool {
    if !humanity_core::i18n::set_language(code) {
        return false;
    }
    *value = code.to_string();
    crate::gui::fonts::language_changed(ctx);
    true
}

/// The preselection, once per run (the first time the step is drawn): the device's language when
/// it has a file here, unless a language other than English was chosen already (a choice saved by
/// an earlier, unfinished first run stands). Later taps are the person's own.
pub(crate) fn preselect(ctx: &egui::Context, state: &mut GuiState, device: Option<&str>) {
    if state.shell.language_step_preselected {
        return;
    }
    state.shell.language_step_preselected = true;
    if state.prefs.settings.language != "en" {
        return;
    }
    if let Some(code) = device {
        apply(ctx, &mut state.prefs.settings.language, code);
    }
}

/// Continue: the language stays as chosen, it is saved with the settings, and the welcome follows.
pub(crate) fn continue_to_welcome(state: &mut GuiState) {
    state.prefs.settings_dirty = true;
    state.shell.onboarding_step = WELCOME;
}

/// The widest the setup's card grows on this step, in points: wider than on the others (500), for
/// four languages to a row. At 200% on a 1920 x 1080 screen (960 x 540 points) the whole step then
/// shows with no scrolling, in the language with the longest words too.
pub(crate) const CARD_WIDTH: f32 = 660.0;

/// The languages, each by its own name, the chosen one lit: as many to a row as the longest name
/// lets fit, so a longer list grows by a row for every few languages. Returns the one tapped.
fn language_list<'a>(ui: &mut egui::Ui, theme: &Theme, languages: &[(&'a str, &'a str)], chosen: &str) -> Option<&'a str> {
    // Measured, not a number written down: a language with a longer name, or another font, only
    // makes the columns wider, and no name is ever broken over two lines.
    let font = egui::FontId::proportional(theme.font_size_body);
    let longest = languages
        .iter()
        .map(|(_, name)| ui.painter().layout_no_wrap(name.to_string(), font.clone(), theme.text_primary()).size().x)
        .fold(0.0_f32, f32::max);
    let least = longest + 2.0 * ui.spacing().button_padding.x + theme.spacing_sm;
    let mut tapped = None;
    widgets::cards::Grid::new("first_run_languages").plain().min_width(least).gap(theme.spacing_sm).keep_column_width().show(ui, theme, languages.len(), |ui, i| {
        let (code, name) = languages[i];
        ui.vertical_centered(|ui| {
            let pressed = widgets::Button::secondary(name).active(code == chosen).full_width().hint("onboarding.language_option_hint").show(ui, theme);
            if pressed && code != chosen {
                tapped = Some(code);
            }
        });
    });
    tapped
}

/// Draw the step.
pub(crate) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let ctx = ui.ctx().clone();
    preselect(&ctx, state, device_choice());
    ui.vertical_centered(|ui| {
        ui.add_space(theme.spacing_lg);
        ui.label(RichText::new(t("onboarding.language_title")).size(theme.font_size_title).color(theme.accent()));
        ui.add_space(theme.spacing_md);
        ui.add(egui::Label::new(RichText::new(t("onboarding.language_untranslated")).size(theme.font_size_body).color(theme.text_secondary())).wrap());
        ui.add_space(theme.spacing_md);
        // The chosen language's words are AI's: said before anyone relies on them, with the way to
        // correct one (2026-12-21; the language file's own `meta.made_by`).
        if humanity_core::i18n::made_by() == Some("ai") {
            ui.add(egui::Label::new(RichText::new(t("settings.language_by_ai")).size(theme.font_size_body).color(theme.text_secondary())).wrap());
            ui.add_space(theme.spacing_md);
        }
        if let Some(code) = language_list(ui, theme, &humanity_core::i18n::languages(), &state.prefs.settings.language) {
            apply(&ctx, &mut state.prefs.settings.language, code);
        }
        ui.add_space(theme.spacing_md);
        if widgets::Button::primary(t("onboarding.language_continue")).hint("onboarding.language_continue_hint").show(ui, theme) {
            continue_to_welcome(state);
        }
        ui.add_space(theme.spacing_md);
    });
}

#[cfg(test)]
#[path = "title_language_tests.rs"]
mod tests;
