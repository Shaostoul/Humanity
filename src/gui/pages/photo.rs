//! PHOTO MODE's panel (2026-12-23, docs/design/camera-blur.md section 4): the lens, the focus, the brightness and the
//! button, beside the picture. The camera itself, its keys and the saved file are engine/photo_mode.rs; this only
//! turns the knobs kept in `GuiState.world.photo`. The panel is drawn after the picture is taken, so it is never in it.

use egui::{Context, RichText};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::window_fit::Fitted as _;
use crate::gui::widgets::{self, with_hint};
use crate::gui::GuiState;
use crate::renderer::camera_blur;

/// Photo mode's knobs, while it is open and until the app closes.
#[derive(Debug, Clone, PartialEq)]
pub struct PhotoState {
    pub open: bool,
    /// A button asked for it to be opened or closed (engine/photo_mode.rs does it).
    pub asked: bool,
    /// The lens, millimetres on a full-frame camera, and its range (data/gui/photo_mode.ron).
    pub lens_mm: f32,
    pub lens_range: (f32, f32),
    pub f_number: f32,
    /// Focus on what is at `focus_at` (0..1 from the picture's top left), or at `focus_m` metres.
    pub focus_by_hand: bool,
    pub focus_at: [f32; 2],
    pub focus_m: f32,
    /// The distance in focus now.
    pub in_focus_m: Option<f32>,
    /// Stops brighter or darker than the eye would have it.
    pub brightness: f32,
    pub tilt_deg: f32,
    pub most_tilt_deg: f32,
    pub hide_me: bool,
    /// Nothing moves while the picture is made; only in a world of your own.
    pub hold_still: bool,
    pub alone: bool,
    /// Take the picture of the next frame.
    pub take: bool,
    /// Where the last one went, or why it did not.
    pub said: Option<Result<std::path::PathBuf, String>>,
}

impl Default for PhotoState {
    fn default() -> Self {
        Self {
            open: false,
            asked: false,
            lens_mm: 35.0,
            lens_range: (14.0, 200.0),
            f_number: 2.0,
            focus_by_hand: false,
            focus_at: [0.5, 0.5],
            focus_m: 3.0,
            in_focus_m: None,
            brightness: 0.0,
            tilt_deg: 0.0,
            most_tilt_deg: 45.0,
            hide_me: false,
            hold_still: true,
            alone: true,
            take: false,
            said: None,
        }
    }
}

/// The keys an action has now, for the panel's words.
fn keys(state: &GuiState, action: humanity_core::input::bindings::GameAction) -> String {
    state.prefs.keybinds.key_words(action)
}

pub fn draw(ctx: &Context, theme: &Theme, state: &mut GuiState) {
    use humanity_core::input::bindings::GameAction as A;
    if !state.world.photo.open {
        return;
    }
    let (go, leave, shoot) = (
        [A::MoveForward, A::MoveLeft, A::MoveBack, A::MoveRight].map(|a| keys(state, a)).join(" "),
        keys(state, A::MenuBack),
        keys(state, A::Interact),
    );
    let (up, down) = (keys(state, A::Jump), keys(state, A::Crouch));
    let mut open = true;
    let right = ctx.content_rect().right();
    crate::gui::layers::window(ctx, egui::Id::unique("photo_mode"), t("photo.title"), crate::gui::layers::Layer::PageFloat)
        .open(&mut open)
        .default_pos([(right - 360.0).max(8.0), 60.0])
        .default_width(330.0)
        .resizable(true)
        .show_fitted(ctx, |ui| {
            let small = |ui: &mut egui::Ui, words: String| ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_secondary()));
            small(ui, tf("photo.about", &[("move", &go), ("up", &up), ("down", &down), ("leave", &leave)]));
            ui.add_space(theme.spacing_sm);

            ui.label(RichText::new(t("graphics.picture_look")).size(theme.font_size_small).color(theme.text_secondary()));
            crate::gui::pages::settings::graphics::draw_picture_look(ui, theme, state, None);
            ui.add_space(theme.spacing_sm);

            let blurs = state.prefs.settings.depth_of_field != camera_blur::DEFAULT_CHOICE;
            let p = &mut state.world.photo;
            let stops = crate::renderer::exposure::MAX_STOPS;
            with_hint(ui, "photo.lens_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.lens"), &mut p.lens_mm, p.lens_range.0..=p.lens_range.1));
            with_hint(ui, "photo.brightness_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.brightness"), &mut p.brightness, -stops..=stops));
            with_hint(ui, "photo.tilt_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.tilt"), &mut p.tilt_deg, -p.most_tilt_deg..=p.most_tilt_deg));
            ui.add_space(theme.spacing_sm);

            // The one setting is Settings > Graphics > Depth of field: this switch is that choice.
            let mut blur = blurs;
            if with_hint(ui, "photo.blur_hint", |ui| widgets::toggle(ui, theme, t("photo.blur"), &mut blur)) {
                let now = if blur { "photo" } else { camera_blur::DEFAULT_CHOICE };
                state.prefs.settings.depth_of_field = now.to_string();
                state.prefs.settings_dirty = true;
            }
            if blur {
                let (least, most) = (*camera_blur::F_NUMBERS.start(), *camera_blur::F_NUMBERS.end());
                with_hint(ui, "photo.f_number_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.f_number"), &mut p.f_number, least..=most));
                with_hint(ui, "photo.focus_by_hand_hint", |ui| widgets::toggle(ui, theme, t("photo.focus_by_hand"), &mut p.focus_by_hand));
                if p.focus_by_hand {
                    with_hint(ui, "photo.focus_m_hint", |ui| widgets::labeled_slider(ui, theme, t("photo.focus_m"), &mut p.focus_m, 0.2..=50.0));
                } else {
                    small(ui, t("photo.focus_click").to_string());
                }
                if let Some(m) = p.in_focus_m {
                    small(ui, if m > 1000.0 { t("photo.in_focus_far").to_string() } else { tf("photo.in_focus", &[("metres", &format!("{m:.1}"))]) });
                }
            }
            ui.add_space(theme.spacing_sm);

            with_hint(ui, "photo.hide_me_hint", |ui| widgets::toggle(ui, theme, t("photo.hide_me"), &mut p.hide_me));
            if p.alone {
                with_hint(ui, "photo.hold_still_hint", |ui| widgets::toggle(ui, theme, t("photo.hold_still"), &mut p.hold_still));
            } else {
                small(ui, t("photo.not_alone").to_string());
            }
            ui.add_space(theme.spacing_sm);
            let words = tf("photo.take", &[("key", &shoot)]);
            if widgets::Button::primary(&words).hint("photo.take_hint").show(ui, theme) {
                p.take = true;
            }
            match &p.said {
                Some(Ok(path)) => {
                    small(ui, tf("photo.saved", &[("path", &path.display().to_string())]));
                    if widgets::Button::secondary(t("photo.show")).hint("photo.show_hint").show(ui, theme) {
                        widgets::file_caution::show_in_folder(path);
                    }
                }
                Some(Err(why)) => {
                    ui.label(RichText::new(tf("photo.not_saved", &[("why", why)])).size(theme.font_size_small).color(theme.danger()));
                }
                None => {}
            }
        });
    if !open {
        state.world.photo.asked = true;
    }
}
