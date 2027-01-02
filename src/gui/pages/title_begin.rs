//! THE FIRST WINDOW, and the one after it (2027-01-01, docs/design/first-hour-2027-01.md, rows 33 to 35).
//!
//! WHY. Six windows stood between a newcomer and the first page (language, welcome, server, identity,
//! passphrase, "You're Ready!"), and a downloaded copy asked where to keep its files before them. The
//! website has had one window since that day. Now the app has the same one: the language, the name and
//! one button. Everything most people never need is a line under it: bringing an account back, another
//! server, looking round without an account, what is protected, and files kept beside the app.
//!
//! Join makes the account (kept by this computer: widgets/passphrase_modal.rs `keep_new`) and the second
//! window asks where to go first, in three pictures. The 24 words are offered there, and the tour
//! (gui/first_minutes.rs) asks for them again until they are written down.

use egui::{Color32, Painter, Rect, RichText, Vec2};

use super::{first_run, indented_note, language, stay, FIRST_RUN_DONE, PROTECTED_SLUG};
use crate::gui::theme::Theme;
use crate::gui::widgets::lively::{self, Picture};
use crate::gui::widgets::picture_cards::{self, Card};
use crate::gui::widgets::{self, touch, Hint, TouchField};
use crate::gui::GuiState;
use humanity_core::i18n::{t, tf};
use humanity_core::platform::device::{has, Capability};
use humanity_core::storage::{choose_installed, choose_portable, mode, StorageMode};

/// The steps the lines under the button open, and the second window (`GuiState.shell.onboarding_step`).
pub(super) const SERVER: u8 = 1;
pub(super) const RESTORE: u8 = 2;
pub(crate) const WHERE: u8 = 3;

/// The name box, as wide as it may be.
const NAME_WIDTH: f32 = 320.0;

/// Where a newcomer goes first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum First {
    /// The chat.
    Talk,
    /// Their own home aboard the ship.
    Walk,
    /// The title screen, with every page on it.
    Look,
}

/// Draw the first window.
pub(super) fn draw(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        ui.add_space(theme.spacing_md);
        let title = t("front_door.welcome_title");
        ui.label(RichText::new(title).size(one_line_size(ui, theme, title, theme.font_size_title)).color(theme.accent()));
        ui.add_space(theme.spacing_sm);
        // Above every word that has to be read: whoever cannot read these finds their language by its own name.
        language::draw(ui, theme, state);
        ui.add_space(theme.spacing_md);
        ui.add(egui::Label::new(RichText::new(t("front_door.welcome_intro")).size(theme.font_size_body).color(theme.text_primary())).wrap());
        ui.add_space(theme.spacing_md);
    });
    if name_and_join(ui, theme, state) {
        press_join(ui.ctx(), state);
    }
    ui.vertical_centered(|ui| {
        ui.add_space(theme.spacing_sm);
        // How old one must be; joining under it is the yes (gui/age.rs).
        ui.add(egui::Label::new(RichText::new(crate::gui::age::line()).size(theme.font_size_small).color(theme.text_primary())).wrap());
        ui.add_space(theme.spacing_xs);
        // Who keeps the account, what brings it back, and how to lock it where others sit too. Files beside
        // the app can travel to another computer, so a passphrase keeps it there.
        let note = if files_beside_app(ui.ctx()) { t("onboarding.begin.kept_note_beside") } else { t("onboarding.begin.kept_note") };
        ui.add(egui::Label::new(RichText::new(note).size(theme.font_size_small).color(theme.text_muted())).wrap());
        ui.add_space(theme.spacing_md);
    });
    other_ways(ui, theme, state);
}

/// The size at which `words` stand on one line here, down to three quarters of `size`; longer ones wrap at `size`. On a
/// phone the title took two lines for want of a few points, and the links at the bottom had no room (2027-01-02).
fn one_line_size(ui: &egui::Ui, theme: &Theme, words: &str, size: f32) -> f32 {
    let wide = ui.painter().layout_no_wrap(words.to_string(), egui::FontId::proportional(size), theme.accent()).size().x;
    let fits = (size * ui.available_width() / wide.max(1.0)).floor();
    if fits >= size { size } else if fits >= size * 0.75 { fits } else { size }
}

/// The name people will see, and Join: beside its box where there is room (a small window then shows both, in
/// every language, 2027-01-01), under it on a phone. Under both, what the name itself, or somebody on the server
/// who goes by it, has against it. Returns whether Join was pressed, by the button or by Enter.
fn name_and_join(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let label = ui.vertical_centered(|ui| ui.label(RichText::new(t("front_door.welcome_name_label")).size(theme.font_size_body).color(theme.text_primary())).id).inner;
    ui.add_space(theme.spacing_xs);
    let now = ui.input(|i| i.time);
    let width = ui.available_width().min(NAME_WIDTH);
    let mut both = |ui: &mut egui::Ui| {
        // A name may hold emoji: drawn as the pack's pictures (docs/design/emoji.md rung 5).
        let name = widgets::emoji::text_box::show_sized(
            egui::TextEdit::singleline(&mut state.profile.user_name).touch(ui).align(egui::Align2::LEFT_CENTER).layouter(&mut widgets::emoji::text_box::one_line),
            ui,
            Vec2::new(width, 30.0),
        )
        .response
        .response
        .labelled_by(label)
        .hint("front_door.welcome_name_hint");
        let entered = name.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
        crate::gui::visible_area::keep_in_view(ui, &name);
        let word = first_run::word(state, now);
        let ready = matches!(word, first_run::Word::Fine | first_run::Word::Note(_));
        if ui.layout().is_vertical() {
            ui.add_space(theme.spacing_sm);
        }
        let join = |ui: &mut egui::Ui| widgets::Button::primary(t("front_door.welcome_join")).hint("onboarding.begin.join_hint").show(ui, theme);
        let pressed = ui.add_enabled_ui(ready, join).inner;
        (word, pressed || (entered && ready))
    };
    let join_width = {
        let font = egui::FontId::proportional(theme.font_size_body);
        let words = ui.painter().layout_no_wrap(t("front_door.welcome_join").to_string(), font, theme.text_primary());
        words.size().x + 2.0 * ui.spacing().button_padding.x
    };
    let beside = width + ui.spacing().item_spacing.x + join_width;
    let (word, pressed) = if beside <= ui.available_width() {
        ui.horizontal(|ui| {
            ui.add_space((ui.available_width() - beside) / 2.0);
            both(ui)
        })
        .inner
    } else {
        ui.vertical_centered(|ui| both(ui)).inner
    };
    let nameless = state.profile.user_name.trim().is_empty();
    let asked_empty = nameless && ui.data(|d| d.get_temp::<bool>(pressed_empty())).unwrap_or(false);
    let said = match &word {
        _ if asked_empty => Some((t("onboarding.begin.name_first"), theme.warning())),
        first_run::Word::Fine => None,
        first_run::Word::Asking => Some((t("names.asking"), theme.text_muted())),
        first_run::Word::Note(why) => Some((why.as_str(), theme.text_secondary())),
        first_run::Word::No(why) => Some((why.as_str(), theme.danger())),
    };
    if let Some((why, colour)) = said {
        ui.add_space(theme.spacing_xs);
        ui.vertical_centered(|ui| ui.add(egui::Label::new(RichText::new(why).size(theme.font_size_small).color(colour)).wrap()));
    }
    if word == first_run::Word::Asking {
        ui.ctx().request_repaint_after(std::time::Duration::from_millis(100));
    }
    pressed
}

/// Whether Join was pressed with no name in the box.
fn pressed_empty() -> egui::Id {
    egui::Id::unique("begin_pressed_empty")
}

/// Join pressed: with no name yet, the line under the box says to type one.
fn press_join(ctx: &egui::Context, state: &mut GuiState) {
    let empty = state.profile.user_name.trim().is_empty();
    ctx.data_mut(|d| d.insert_temp(pressed_empty(), empty));
    if !empty {
        keep_files(ctx);
        join(state);
    }
}

/// The account made, its name with it, and on to the second window.
pub(crate) fn join(state: &mut GuiState) {
    join_in(&mut humanity_core::auto_unlock::ThisDevice, widgets::passphrase_modal::may_keep_here(), state);
}

/// [`join`] with the key store named, and whether it may keep the account (the tests stand one in).
pub(crate) fn join_in(store: &mut impl humanity_core::auto_unlock::SecretStore, may: bool, state: &mut GuiState) {
    // Step F's recovery-phrase guard on the display name (it is sent whenever the app connects): holding
    // the phrase, the setup stops here and the box goes back to the name last saved.
    let typed = state.profile.user_name.clone();
    if crate::engine::warnings::guard_stops(state, &[&typed]) {
        state.profile.user_name = crate::config::AppConfig::load().user_name;
        return;
    }
    if !state.identity.has_account() {
        make_account(store, may, state);
    }
    state.say_old_enough();
    state.prefs.settings_dirty = true;
    state.shell.onboarding_step = stay::after_identity(state);
}

/// A new account on this device, kept here: by the computer, or by a passphrase asked for now.
fn make_account(store: &mut impl humanity_core::auto_unlock::SecretStore, may: bool, state: &mut GuiState) {
    let seed = crate::net::identity::generate_new_seed();
    state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    state.apply_pq_identity(); // derive Dilithium+Kyber + connect
    state.identity.identity_recovered = true;
    widgets::passphrase_modal::keep_or_ask_in(store, may, state);
}

/// What most people never need, each a line of its own.
fn other_ways(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let line = |ui: &mut egui::Ui, key: &'static str, hint: &'static str| {
        let words = RichText::new(t(key)).size(theme.font_size_small).color(theme.accent()).underline();
        touch::link(ui, words).on_hover_cursor(egui::CursorIcon::PointingHand).hint(hint).clicked()
    };
    ui.vertical_centered(|ui| {
        if line(ui, "onboarding.begin.have_account", "onboarding.begin.have_account_hint") {
            keep_files(ui.ctx());
            state.shell.onboarding_step = RESTORE;
        }
        // The server everybody starts on, said by its name, and the way to another.
        let server = state.dial_address().map(|a| a.trim_start_matches("https://").to_string());
        let on = server.map_or_else(|| t("onboarding.begin.no_server").to_string(), |s| tf("onboarding.begin.server", &[("server", &s)]));
        ui.add(egui::Label::new(RichText::new(on).size(theme.font_size_small).color(theme.text_muted())).wrap());
        if line(ui, "onboarding.begin.another_server", "onboarding.begin.another_server_hint") {
            super::open_server_step(state);
        }
        if line(ui, "onboarding.begin.look_only", "onboarding.begin.look_only_hint") {
            keep_files(ui.ctx());
            look_only(state);
        }
        // What is protected, and what is not (2026-12-08, gap F3 of docs/design/mobile-pilot.md): the short
        // page in plain words, in a window over this one (bottom_strip.rs `open_library_doc`).
        if line(ui, "onboarding.protected_link", "onboarding.protected_link_hint") {
            let ctx = ui.ctx().clone();
            crate::gui::bottom_strip::open_library_doc(&ctx, state, PROTECTED_SLUG, "protected_page.body");
        }
        // On a fresh copy only (v0.707, operator design: the person chooses where their files are kept,
        // before anything is written; a window of its own until 2027-01-01). Settings moves them later.
        if mode() == StorageMode::Undecided {
            let mut beside = ui.data(|d| d.get_temp::<bool>(beside_app())).unwrap_or(false);
            if ui.checkbox(&mut beside, RichText::new(t("onboarding.begin.beside_app")).size(theme.font_size_small)).hint("onboarding.begin.beside_app_hint").changed() {
                ui.data_mut(|d| d.insert_temp(beside_app(), beside));
            }
        }
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(format!("v{}", super::shown_version())).size(11.0).color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
    });
}

/// On without an account: the second window asks where to, or, where looking round the pages is all there is
/// (a phone has no 3D world yet, and nobody talks without a name), straight to them.
fn look_only(state: &mut GuiState) {
    state.shell.onboarding_step = WHERE;
    if let [only] = places(state)[..] {
        super::finish_onboarding(state, only);
        state.save_settings();
    }
}

/// Where somebody can go first: the chat with an account to talk as, the ship where this device draws it.
fn places(state: &GuiState) -> Vec<First> {
    let open = |p: &First| match p {
        First::Talk => state.identity.has_account(),
        First::Walk => has(Capability::World3d),
        First::Look => true,
    };
    [First::Talk, First::Walk, First::Look].into_iter().filter(open).collect()
}

/// Whether the files are to be kept beside the app: the box's tick.
fn beside_app() -> egui::Id {
    egui::Id::unique("begin_files_beside_app")
}

/// Whether the files stand beside the app, or will once Join is pressed.
fn files_beside_app(ctx: &egui::Context) -> bool {
    match mode() {
        StorageMode::Portable => true,
        StorageMode::Undecided => ctx.data(|d| d.get_temp::<bool>(beside_app())).unwrap_or(false),
        _ => false,
    }
}

/// On a fresh copy, decide where the files are kept, before the first of them is written.
fn keep_files(ctx: &egui::Context) {
    if mode() != StorageMode::Undecided {
        return;
    }
    if ctx.data(|d| d.get_temp::<bool>(beside_app())).unwrap_or(false) {
        choose_portable();
    } else {
        choose_installed();
    }
}

/// Draw the second window: where to go first, and the 24 words of an account just made.
pub(super) fn draw_where(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.vertical_centered(|ui| {
        ui.add_space(theme.spacing_md);
        let name = state.profile.user_name.trim().to_string();
        let welcome = match (state.identity.has_account(), name.is_empty()) {
            (false, _) => t("front_door.welcome_title").to_string(),
            (true, true) => t("onboarding.begin.welcome_back").to_string(),
            (true, false) => tf("onboarding.ready.welcome", &[("name", &name)]),
        };
        widgets::emoji::label(ui, RichText::new(welcome).size(theme.font_size_title).color(theme.accent()));
        ui.add_space(theme.spacing_xs);
        if !words_open(state) {
            ui.label(RichText::new(t("onboarding.begin.where")).size(theme.font_size_body).color(theme.text_primary()));
        }
        ui.add_space(theme.spacing_md);
    });
    // One thing at a time: with the 24 words open there are only they, whole on a phone too.
    if words_open(state) {
        words_card(ui, theme, state);
        ui.add_space(theme.spacing_md);
        return;
    }
    let places = places(state);
    let corners = |p: &Painter, r: Rect| four_corners(p, r, theme);
    let cards: Vec<Card> = places
        .iter()
        .map(|p| {
            let (picture, name, note) = match p {
                First::Talk => (lively::shipped(&mut state.chat.image_cache, "gui/pictures/settings/places/square.webp"), "onboarding.begin.talk", "onboarding.begin.talk_note"),
                First::Walk => (lively::shipped(&mut state.chat.image_cache, "gui/pictures/world_own.jpg"), "onboarding.begin.walk", "onboarding.begin.walk_note"),
                First::Look => (Picture::Painted(&corners), "onboarding.begin.look", "onboarding.begin.look_note"),
            };
            Card { picture, name: humanity_core::i18n::t_dyn(name), note: humanity_core::i18n::t_dyn(note), tag: "", cost: "" }
        })
        .collect();
    let mut pressed = usize::MAX;
    if picture_cards::show(ui, theme, "first_place", 180.0, 320.0, &cards, &mut pressed) {
        if let Some(place) = places.get(pressed) {
            super::finish_onboarding(state, *place);
            state.save_settings();
        }
    }
    ui.add_space(theme.spacing_md);
    words_card(ui, theme, state);
    if !state.identity.has_account() {
        // Nothing was made, so there is a way back to the name.
        ui.vertical_centered(|ui| {
            if touch::small_button(ui, t("onboarding.back")).hint("onboarding.begin.back_hint").clicked() {
                state.shell.onboarding_step = language::STEP;
            }
        });
    }
    ui.add_space(theme.spacing_md);
}

/// The app's menu as a picture: its four corners, each in its own colour (data/gui/theme.ron).
fn four_corners(p: &Painter, r: Rect, theme: &Theme) {
    p.rect_filled(r, 0.0, theme.bg_primary());
    use crate::gui::navigation::Corner::*;
    let inks: [Color32; 4] = [TopLeft, TopRight, BottomLeft, BottomRight].map(|at| crate::gui::pages::menu::corners::shades_at(theme, at).middle);
    let tile = (r.height() / 7.0).max(4.0);
    let gap = tile * 0.35;
    for (corner, ink) in inks.into_iter().enumerate() {
        let (right, low) = (corner % 2 == 1, corner >= 2);
        for i in 0..5 {
            let (across, down) = (i % 3, i / 3);
            let x = gap * 1.5 + across as f32 * (tile + gap);
            let y = gap * 1.5 + down as f32 * (tile + gap);
            let min = egui::pos2(if right { r.right() - x - tile } else { r.left() + x }, if low { r.bottom() - y - tile } else { r.top() + y });
            p.rect_filled(Rect::from_min_size(min, Vec2::splat(tile)), tile * 0.25, ink.gamma_multiply(1.0 - 0.14 * i as f32));
        }
    }
}

/// Whether the 24 words are open in the second window.
fn words_open(state: &GuiState) -> bool {
    state.prefs.settings.seed_phrase_visible && state.identity.identity_keys.is_some() && !state.shell.first_minutes.phrase_written
}

/// The 24 words of an account just made here: a line and a button, and then the words themselves, covered
/// until the person shows them (widgets/phrase_cover.rs). Gone once they are written down; the tour asks
/// again until then.
fn words_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let Some(words) = state.identity.identity_keys.as_ref().filter(|_| !state.shell.first_minutes.phrase_written).map(|k| k.recovery_phrase()) else { return };
    if !state.prefs.settings.seed_phrase_visible {
        ui.vertical_centered(|ui| {
            ui.add(egui::Label::new(RichText::new(t("onboarding.begin.words_why")).size(theme.font_size_small).color(theme.text_secondary())).wrap());
            ui.add_space(theme.spacing_xs);
            if widgets::Button::secondary(t("onboarding.begin.words_show")).hint("onboarding.begin.words_show_hint").show(ui, theme) {
                state.prefs.settings.seed_phrase_visible = true;
            }
        });
        return;
    }
    indented_note(ui, RichText::new(t("onboarding.identity.write_words")).size(theme.font_size_body).strong().color(theme.warning()));
    indented_note(ui, RichText::new(t("onboarding.identity.write_words_why")).size(theme.font_size_small).color(theme.text_secondary()));
    // What a lost or wiped device keeps and loses (gap C11 (a) of docs/design/mobile-pilot.md): the server
    // holds direct messages for `dm_mailbox_ttl_days` (src/relay/storage/dms.rs, 30 by default), older ones
    // live only here, and deleting the app's data takes the key with it.
    indented_note(ui, RichText::new(t("onboarding.lost_device")).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    let pad = super::side_pad(ui);
    // Covered until the person shows them: a streamer showing people what first run looks like must not put
    // their words on screen by accident.
    let shown = ui
        .horizontal(|ui| {
            ui.add_space(pad);
            ui.vertical(|ui| widgets::phrase_cover::words(ui, theme, "first_run_phrase", &words)).inner
        })
        .inner;
    // Said only by somebody who has seen them (until 2027-01-01 it worked with the words covered).
    let seen_id = egui::Id::unique("first_run_phrase_seen");
    if shown {
        ui.data_mut(|d| d.insert_temp(seen_id, true));
    }
    let seen = ui.data(|d| d.get_temp::<bool>(seen_id)).unwrap_or(false);
    ui.add_space(theme.spacing_sm);
    ui.horizontal(|ui| {
        ui.add_space(pad);
        let done = ui.add_enabled_ui(seen, |ui| widgets::Button::secondary(t(FIRST_RUN_DONE)).hint("onboarding.begin.words_done_hint").show(ui, theme)).inner;
        if done {
            state.prefs.settings.seed_phrase_visible = false;
            // The tour's first step (gui/first_minutes.rs) is already done.
            state.shell.first_minutes.phrase_written = true;
        }
        if widgets::Button::secondary(t("passphrase.not_now")).hint("onboarding.begin.words_done_hint").show(ui, theme) {
            state.prefs.settings.seed_phrase_visible = false;
        }
    });
}

#[cfg(test)]
#[path = "title_begin_tests.rs"]
mod tests;
