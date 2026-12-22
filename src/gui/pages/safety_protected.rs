//! Settings > Safety > Protected setup (step G of docs/design/blocking-and-safe-mode.md, section
//! 10h, 2026-10-10), and the small PIN prompt every locked action opens.
//!
//! OFF: the button "Turn on the protected setup" and, under it, the finding's sentence 1. Turning
//! it on is three steps drawn in place: Read (the preset's sentences, then Continue), Choose a PIN
//! (twice), Review (everyone who can already reach this device, each with Remove; "Keep the rest"
//! applies it). ON: the routes line, public rooms (Show needs the PIN, Hide never does), pictures
//! from people who are not friends (Shown after a click needs the PIN, Not shown never does),
//! Change the PIN, Turn off, and "Forgot the PIN?". The always-visible line heads the page
//! (`draw_status_line`) and the chat's rail (chat/protected.rs).
//!
//! THE PIN PROMPT asks, in turn, for the PIN, for this identity's recovery phrase after "Forgot
//! the PIN?", and for a new PIN twice; after a forgotten PIN it asks for the new one before the
//! waiting action runs (as the web chat does).
//!
//! Every word comes from the preset (data/gui/safety_presets.json: its lines, sentences and
//! `labels`), through engine/protected.rs `ensure_preset`; this file types none of its own. The
//! words test (net/protected_tests.rs) also reads this file's string literals and holds them to
//! the preset's `avoid_words`.
//!
//! Persistence: the setup's state is `GuiState.chat.protected.setup`, saved through `settings_dirty`
//! with the other settings but into its own file (net/protected_store.rs); the PINs and
//! phrases typed here are cleared as soon as they are checked or made into a verifier.

use egui::RichText;

use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::GuiState;
use crate::net::protected::{Preset, PromptMode, ProtectedAction, ReviewItem, SetupStep};
use crate::gui::widgets::window_fit::Fitted as _; // every window fits a phone (2026-11-23)

/// THE ALWAYS-VISIBLE LINE at the top of Settings > Safety while the setup is on (10h): the
/// preset's `status_line`, the same words the chat's rail shows. Nothing while it is off.
pub(crate) fn draw_status_line(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if !crate::engine::protected::is_on(state) || !crate::engine::protected::ensure_preset(state) {
        return;
    }
    let Some(line) = state.chat.protected.preset.as_ref().map(|p| p.status_line.clone()) else { return };
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        ui.label(RichText::new(line).size(theme.font_size_body).color(theme.text_primary()).strong());
    });
}

/// The Requests list's Accept: plain "Accept" (the list's own word, safety.rs), or the preset's
/// "Accept (needs the PIN)" while the setup is on (10h).
pub(crate) fn accept_label(state: &mut GuiState) -> String {
    if crate::engine::protected::is_on(state) && crate::engine::protected::ensure_preset(state) {
        if let Some(p) = state.chat.protected.preset.as_ref() {
            return p.accept_needs_pin.clone();
        }
    }
    humanity_core::i18n::t("safety.requests_accept").to_string()
}

/// The words of the locked recovery-phrase controls in Settings: the preset's `show_phrase`
/// button and the first sentence of its `phrase_needs_pin` line (`first_sentence`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct PhraseLock {
    pub button: String,
    pub line: String,
}

/// Are the recovery phrase and the device-link QR (which carries the seed the phrase comes from)
/// locked in Settings right now? While the setup is on and the PIN has not been entered for them
/// in this run, yes, with the preset's words for the button and the line (10h, as built: whoever
/// has the phrase can set a new PIN). Locked even when the preset could not be read (fail
/// closed): then the words are empty and Settings shows no button, never the phrase.
pub(crate) fn phrase_lock(state: &mut GuiState) -> Option<PhraseLock> {
    if !crate::engine::protected::is_on(state) || state.chat.protected.phrase_shown {
        return None;
    }
    crate::engine::protected::ensure_preset(state);
    let words = state.chat.protected.preset.as_ref().map(|p| (p.labels.show_phrase.clone(), first_sentence(&p.labels.phrase_needs_pin)));
    let (button, line) = words.unwrap_or_default();
    Some(PhraseLock { button, line })
}

/// The desktop's line beside the locked button: only the first sentence of the preset's
/// `phrase_needs_pin`, which says why the PIN is needed. The preset is shared with the web chat,
/// and its next sentence gives the web's directions ("In the chat, open Safety and choose Show
/// the recovery phrase."), which would send a desktop user to another app; here the button
/// beside the line asks for the PIN itself. Only the preset's own words, cut, never new ones.
fn first_sentence(line: &str) -> String {
    match line.find(". ") {
        Some(end) => line[..=end].to_string(),
        None => line.to_string(),
    }
}

/// The locked controls drawn: the preset's line, and its button, which asks for the PIN
/// (`ShowRecoveryPhrase`; the right PIN shows the phrase and the QR until the app closes).
pub(crate) fn draw_phrase_lock(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, lock: &PhraseLock) {
    if !lock.line.is_empty() {
        ui.label(RichText::new(&lock.line).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_xs);
    }
    if !lock.button.is_empty() && widgets::secondary_button(ui, theme, &lock.button) {
        crate::engine::protected::perform(state, ProtectedAction::ShowRecoveryPhrase);
    }
}

/// Two masked PIN fields, hinted with the preset's "PIN" and "The same PIN again".
/// Each with the Show / Hide eye beside it (widgets/secret_field.rs, 2026-11-22).
fn pin_fields(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, preset: &Preset) {
    widgets::secret_field::SecretField::new("protected.pin_first", &mut state.chat.protected.pin_first).hint_text(preset.labels.pin.as_str()).desired_width(240.0).show(ui, theme);
    widgets::secret_field::SecretField::new("protected.pin_second", &mut state.chat.protected.pin_second).hint_text(preset.labels.pin_again.as_str()).desired_width(240.0).show(ui, theme);
}

/// The section, drawn last on Settings > Safety.
pub(crate) fn draw_protected_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, accent: egui::Color32) {
    if !crate::engine::protected::ensure_preset(state) {
        // Without the preset there are no words to show it with. The reason is in the log only:
        // a parser's message on screen would be words the preset did not choose (10h, "Words").
        return;
    }
    let Some(preset) = state.chat.protected.preset.clone() else { return };
    widgets::subsection_header(ui, theme, accent, &preset.name, "");
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(ui.available_width());
        if state.chat.protected.setup.on {
            draw_on(ui, theme, state, &preset);
        } else {
            match state.chat.protected.step {
                None => {
                    if widgets::Button::primary(&preset.button).show(ui, theme) {
                        crate::engine::protected::begin(state);
                    }
                    ui.add_space(theme.spacing_xs);
                    widgets::body_hint(ui, theme, &preset.summary);
                }
                Some(SetupStep::Read) => draw_read(ui, theme, state, &preset),
                Some(SetupStep::ChoosePin) => draw_choose_pin(ui, theme, state, &preset),
                Some(SetupStep::Review) => draw_review(ui, theme, state, &preset),
            }
        }
        if !state.chat.protected.line.is_empty() {
            ui.add_space(theme.spacing_xs);
            ui.label(RichText::new(&state.chat.protected.line).size(theme.font_size_small).color(theme.warning()));
        }
    });
}

/// Step 1, Read: the preset's sentences in order, then Continue (10h).
fn draw_read(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, preset: &Preset) {
    for sentence in &preset.sentences {
        ui.label(RichText::new(sentence).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_xs);
    }
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(&preset.labels.continue_).show(ui, theme) {
            crate::engine::protected::read_done(state);
        }
        if widgets::Button::secondary(&preset.labels.cancel).show(ui, theme) {
            crate::engine::protected::cancel(state);
        }
    });
}

/// Step 2, Choose a PIN: the preset's rule, and the PIN twice.
fn draw_choose_pin(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, preset: &Preset) {
    ui.label(RichText::new(preset.pin_rule()).size(theme.font_size_body).color(theme.text_primary()));
    pin_fields(ui, theme, state, preset);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(&preset.labels.continue_).show(ui, theme) {
            crate::engine::protected::pin_chosen(state);
        }
        if widgets::Button::secondary(&preset.labels.cancel).show(ui, theme) {
            crate::engine::protected::cancel(state);
        }
    });
}

/// Step 3, Review: the preset's intro, then friends, groups and voice rooms, each with Remove
/// (Unfollow or Leave, never a PIN), and "Keep the rest", which applies the setup (step 4).
fn draw_review(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, preset: &Preset) {
    crate::gui::pages::chat::drain_p2p_loaders(state); // the group list asked for in step 2
    widgets::body_hint(ui, theme, &preset.review_intro);
    let items = crate::engine::protected::review_items(state);
    let mut remove: Option<ReviewItem> = None;
    let kinds: [(&str, fn(&ReviewItem) -> bool); 3] = [
        (&preset.labels.friends, |i| matches!(i, ReviewItem::Friend { .. })),
        (&preset.labels.groups, |i| matches!(i, ReviewItem::Group { .. })),
        (&preset.labels.rooms, |i| matches!(i, ReviewItem::Room { .. })),
    ];
    for (title, is_kind) in kinds {
        ui.add_space(theme.spacing_sm);
        widgets::subsection_label(ui, theme, title);
        let rows: Vec<&ReviewItem> = items.iter().filter(|i| is_kind(i)).collect();
        if rows.is_empty() {
            widgets::body_hint(ui, theme, &preset.labels.none);
        }
        for item in rows {
            ui.horizontal(|ui| {
                ui.label(RichText::new(item.name()).size(theme.font_size_body).color(theme.text_primary()));
                if widgets::Button::secondary(&preset.labels.remove).show(ui, theme) {
                    remove = Some(item.clone());
                }
            });
        }
    }
    if let Some(item) = remove {
        crate::engine::protected::review_remove(state, &item);
    }
    ui.add_space(theme.spacing_sm);
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::primary(&preset.review_keep).show(ui, theme) {
            crate::engine::protected::apply(state);
        }
        if widgets::Button::secondary(&preset.labels.cancel).show(ui, theme) {
            crate::engine::protected::cancel(state);
        }
    });
}

/// While it is on: the routes line; public rooms and pictures, where the way up needs the PIN
/// and the way back never does; Change the PIN, Turn off (both need the PIN) and "Forgot the PIN?"
/// (which asks for the recovery phrase in the prompt).
fn draw_on(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, preset: &Preset) {
    ui.label(RichText::new(&preset.routes_line).size(theme.font_size_body).color(theme.text_primary()));
    ui.add_space(theme.spacing_sm);

    let rooms_hidden = state.chat.protected.setup.public_rooms_hidden;
    if rooms_hidden {
        widgets::body_hint(ui, theme, &preset.public_rooms_hidden_line);
    }
    widgets::body_hint(ui, theme, &preset.public_rooms_explain);
    let rooms_button = if rooms_hidden { &preset.labels.show_rooms } else { &preset.labels.hide_rooms };
    if widgets::Button::secondary(rooms_button).show(ui, theme) {
        if rooms_hidden {
            crate::engine::protected::perform(state, ProtectedAction::ShowPublicRooms);
        } else {
            state.chat.protected.setup.public_rooms_hidden = true;
            state.prefs.settings_dirty = true;
        }
    }
    ui.add_space(theme.spacing_sm);

    widgets::subsection_label(ui, theme, &preset.labels.pictures);
    let pictures_hidden = state.chat.protected.setup.pictures_hidden;
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(&preset.labels.pictures_never).active(pictures_hidden).show(ui, theme) && !pictures_hidden {
            state.chat.protected.setup.pictures_hidden = true;
            state.prefs.settings_dirty = true;
        }
        if widgets::Button::secondary(&preset.labels.pictures_click).active(!pictures_hidden).show(ui, theme) && pictures_hidden {
            crate::engine::protected::perform(state, ProtectedAction::ShowPictures);
        }
    });
    if pictures_hidden {
        widgets::body_hint(ui, theme, &preset.picture_hidden_line);
    }
    ui.add_space(theme.spacing_sm);

    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(&preset.labels.change_pin).show(ui, theme) {
            crate::engine::protected::perform(state, ProtectedAction::ChangePin);
        }
        if widgets::Button::danger(&preset.labels.turn_off).show(ui, theme) {
            crate::engine::protected::perform(state, ProtectedAction::TurnOff);
        }
        if widgets::Button::ghost(&preset.labels.forgot).show(ui, theme) {
            crate::engine::protected::open_forgot(state);
        }
    });
    widgets::body_hint(ui, theme, &preset.forgot_pin_explain);
}

/// THE PIN PROMPT, drawn over every page while it is open (lib.rs, beside the passphrase prompt):
/// in turn the PIN for the action waiting (with "Forgot the PIN?"), this identity's recovery
/// phrase, and a new PIN twice. The preset's name heads it; its labels are its words.
pub(crate) fn draw_pin_prompt(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // What a locked action made after its PIN for the clipboard (a group's invite ticket): the
    // PIN's answer had no context to copy with, and this runs every frame with one.
    if let Some(text) = state.chat.protected.copy_out.take() {
        ctx.copy_text(text);
    }
    let Some(mode) = state.chat.protected.prompt.as_ref().map(|p| p.mode) else { return };
    if !crate::engine::protected::ensure_preset(state) {
        crate::engine::protected::cancel_prompt(state);
        return;
    }
    let Some(preset) = state.chat.protected.preset.clone() else { return };
    let (mut go, mut cancel, mut forgot) = (false, false, false);
    // A full-screen popup (gui/layers.rs): Back and Escape are its Cancel; a stray click beside it
    // is not (the locked action waits for the PIN).
    let shade = crate::gui::layers::shade(ctx, egui::Id::unique("protected_pin_prompt"), crate::gui::layers::Close::Keys, Theme::c32(&theme.bg_modal));
    if shade.wants_close() {
        crate::engine::protected::cancel_prompt(state);
        return;
    }
    let window = crate::gui::layers::window(ctx, egui::Id::unique("protected_pin_prompt"), &preset.name, crate::gui::layers::Layer::PopupWindow)
        .collapsible(false)
        .resizable(false)
        .anchor(egui::Align2::CENTER_CENTER, egui::Vec2::ZERO)
        .show_fitted(ctx, |ui| {
            match mode {
                PromptMode::Pin => {
                    let field = widgets::secret_field::SecretField::new("protected.prompt_input", &mut state.chat.protected.prompt_input).hint_text(preset.labels.pin.as_str()).desired_width(260.0).show(ui, theme);
                    if !field.has_focus() && state.chat.protected.prompt_line.is_empty() {
                        field.request_focus();
                    }
                    go = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                }
                PromptMode::Forgot => {
                    widgets::body_hint(ui, theme, &preset.forgot_pin_explain);
                    widgets::secret_field::SecretField::new("protected.forgot_phrase", &mut state.chat.protected.forgot_phrase)
                        .multiline(2)
                        .hint_text(preset.labels.phrase.as_str())
                        .desired_width(400.0)
                        .show(ui, theme);
                }
                PromptMode::NewPin => {
                    ui.label(RichText::new(preset.pin_rule()).size(theme.font_size_body).color(theme.text_primary()));
                    pin_fields(ui, theme, state, &preset);
                }
            }
            if !state.chat.protected.prompt_line.is_empty() {
                ui.label(RichText::new(&state.chat.protected.prompt_line).size(theme.font_size_small).color(theme.warning()));
            }
            ui.add_space(theme.spacing_xs);
            ui.horizontal_wrapped(|ui| {
                go |= widgets::Button::primary(&preset.labels.continue_).show(ui, theme);
                cancel = widgets::Button::secondary(&preset.labels.cancel).show(ui, theme);
                if mode == PromptMode::Pin {
                    forgot = widgets::Button::ghost(&preset.labels.forgot).show(ui, theme);
                }
            });
        });
    if let Some(w) = window {
        crate::gui::layers::seat(ctx, &shade, w.response.layer_id);
    }
    if cancel {
        crate::engine::protected::cancel_prompt(state);
    } else if forgot {
        crate::engine::protected::open_forgot(state);
    } else if go {
        match mode {
            PromptMode::Pin => crate::engine::protected::submit_prompt(state, crate::engine::protected::now_secs()),
            PromptMode::Forgot => {
                crate::engine::protected::submit_phrase(state);
            }
            PromptMode::NewPin => {
                crate::engine::protected::submit_new_pin(state);
            }
        }
    }
}
