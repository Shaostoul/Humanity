//! A SETTING SHOWN BEFORE IT IS CHOSEN (2027-01-01, docs/design/ui-system.md, "Lively controls"): the world you stand in,
//! at the left of a line as the settings are, at its right as they would be. The engine draws both
//! (engine/setting_preview.rs) while this is on the screen; where no world is loaded, the pictures shipped for the
//! setting stand in (data/gui/pictures/settings/<setting>/<choice>.webp). It says so when the two look the same from
//! where you stand, and it says so when there is nothing to show.
//!
//! ```ignore
//! setting_preview::show(ui, theme, state, 480.0, &Ask { change: &[("local_shadows", "off".into())], now: "Now: Full", other: "Off" });
//! ```

use egui::{RichText, Ui, Vec2};
use humanity_core::i18n::{t, tf};
use serde_json::{Map, Value};

use super::before_after::{self, Side};
use super::lively::{self, Picture};
use crate::gui::settings_state::SettingsState;
use crate::gui::theme::Theme;
use crate::gui::GuiState;

/// The settings that can be lent to the drawing, by their name in config.json, and the exchange of one.
macro_rules! lendable {
    ($($key:ident),* $(,)?) => {
        pub const KEYS: &[&str] = &[$(stringify!($key)),*];

        /// Puts `value` in the setting's place and the setting's own into `value`. A value of the wrong kind, or a name
        /// that is not here, changes nothing and leaves `value` the setting's own.
        pub(crate) fn swap(settings: &mut SettingsState, key: &str, value: &mut Value) {
            match key {
                $(stringify!($key) => {
                    let own = serde_json::json!(settings.$key);
                    match serde_json::from_value(std::mem::replace(value, own)) {
                        Ok(v) => settings.$key = v,
                        Err(e) => log::warn!("[SettingPreview] {key}: {e}"),
                    }
                })*
                _ => log::warn!("[SettingPreview] {key} cannot be previewed"),
            }
        }

        /// What the setting is now.
        pub(crate) fn value_of(settings: &SettingsState, key: &str) -> Value {
            match key {
                $(stringify!($key) => serde_json::json!(settings.$key),)*
                _ => Value::Null,
            }
        }
    };
}

lendable!(
    anti_aliasing, clear_water, effects, film_blur, grass_density, grass_detail, grass_far_m, leaf_light, lit_air, local_shadows,
    mirror_reflections, near_shade, near_tree_budget, picture_look, plant_glow, real_waves, render_distance, render_scale,
    shadow_strength, sharpening, sun_shadows, surface_reflections, surface_relief, tree_model_distance, veg_tree_card_m, water_clarity,
);

/// What a page asks to see.
pub struct Ask<'a> {
    /// The settings as they would be, by their names in config.json ([`KEYS`]).
    pub change: &'a [(&'a str, Value)],
    /// What each side is called: "Now: Full", "Off".
    pub now: &'a str,
    pub other: &'a str,
}

/// The same, as the engine is told it.
#[derive(Debug, Clone, PartialEq)]
pub struct Wanted {
    pub change: Map<String, Value>,
    /// What those settings are now: another choice made is another preview.
    pub own: Map<String, Value>,
    /// How wide it is shown, in the screen's dots.
    pub across: u32,
}

impl Wanted {
    /// A preview of the same settings, whatever their values.
    pub(crate) fn of_same(&self, other: &Self) -> bool {
        self.change.keys().eq(other.change.keys())
    }

    pub(crate) fn names(&self) -> String {
        self.change.keys().cloned().collect::<Vec<_>>().join(", ")
    }
}

/// Both pictures, drawn.
#[derive(Debug, Clone)]
pub struct Shown {
    pub want: Wanted,
    /// As it is, and as it would be.
    pub pictures: [egui::TextureId; 2],
    pub size: Vec2,
    /// From here nobody can tell them apart; None until that has been looked at.
    pub same: Option<bool>,
    pub speed: Speed,
}

/// How fast each way runs here.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Speed {
    /// The graphics card does not say how long it takes.
    Unknown,
    /// Being looked at still.
    Measuring,
    /// No more apart than the same way is from itself a moment later.
    Alike,
    /// What a frame takes, in milliseconds, as it is and as it would be: the processor's part or the graphics card's,
    /// whichever is longer.
    Each([f32; 2]),
}

/// Between the page and the engine (`SettingsState::preview`).
#[derive(Debug, Default)]
pub struct Previews {
    /// What the page shows previews of this frame, in its order.
    pub asked: Vec<Wanted>,
    pub shown: Vec<Shown>,
    /// Is there a world to draw it with?
    pub can: bool,
    /// While another choice is lent to the drawing: the person's own values.
    pub lent: Map<String, Value>,
    /// "Measure here": the three choices for all of graphics, tried one after the other (gui/choice_measure.rs).
    pub measure: crate::gui::choice_measure::Measure,
}

impl Previews {
    /// The settings about to be saved, with the person's own values where others are lent.
    pub(crate) fn own_kept(&self, cfg: crate::config::AppConfig) -> crate::config::AppConfig {
        if self.lent.is_empty() {
            return cfg;
        }
        let Ok(mut all) = serde_json::to_value(&cfg) else { return cfg };
        if let Some(all) = all.as_object_mut() {
            all.extend(self.lent.clone());
        }
        serde_json::from_value(all).unwrap_or(cfg)
    }
}

/// The name of the picture shipped for a choice: its own word, or on and off.
fn shipped_name(key: &str, value: &Value) -> Option<String> {
    let choice = match value {
        Value::String(s) => s.as_str(),
        Value::Bool(true) => "on",
        Value::Bool(false) => "off",
        _ => return None,
    };
    Some(format!("gui/pictures/settings/{key}/{choice}.webp"))
}

/// Draw it `width` wide (16 to 9), or as wide as there is room for.
pub fn show(ui: &mut Ui, theme: &Theme, state: &mut GuiState, width: f32, ask: &Ask) {
    let change = Map::from_iter(ask.change.iter().map(|(k, v)| (k.to_string(), v.clone())));
    let own = Map::from_iter(ask.change.iter().map(|(k, _)| (k.to_string(), value_of(&state.prefs.settings, k))));
    let shipped = |values: &Map<String, Value>| {
        let name = values.iter().find_map(|(k, v)| shipped_name(k, v))?;
        humanity_core::storage::data_dir().join(&name).is_file().then_some(name)
    };
    let images = &mut state.chat.image_cache;
    let stand_in = shipped(&own).zip(shipped(&change)).map(|(a, b)| [lively::shipped(images, &a), lively::shipped(images, &b)]);
    let (can, shown) = (state.prefs.settings.preview.can, state.prefs.settings.preview.shown.clone());
    let asked = draw(ui, theme, can, &shown, stand_in, width, own, change, ask.now, ask.other);
    state.prefs.settings.preview.asked.extend(asked);
}

/// The same where the page's state is not at hand: `shown` is what the engine has drawn, `own` and `change` the settings as they
/// are and as they would be, `stand_in` the pictures shipped for them. What it hands back is to be asked of the engine.
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw(
    ui: &mut Ui,
    theme: &Theme,
    can: bool,
    shown: &[Shown],
    stand_in: Option<[Picture; 2]>,
    width: f32,
    own: Map<String, Value>,
    change: Map<String, Value>,
    now_name: &str,
    other_name: &str,
) -> Option<Wanted> {
    let wide = width.min(ui.available_width()).max(1.0);
    let size = Vec2::new(wide, (wide * 9.0 / 16.0).round());
    let want = Wanted { change, own, across: (wide * ui.ctx().pixels_per_point()).round() as u32 };
    let asked = ui.is_rect_visible(egui::Rect::from_min_size(ui.cursor().min, size)).then(|| want.clone());
    // The last two stay while the next are drawn, if they are of the same settings.
    let drawn = shown.iter().find(|s| s.want == want).or_else(|| shown.iter().find(|s| s.want.of_same(&want))).filter(|_| can);
    let ready = drawn.is_some_and(|s| s.want == want);
    let (now, other) = match (drawn, stand_in) {
        (Some(s), _) => (Picture::Texture(s.pictures[0], s.size), Picture::Texture(s.pictures[1], s.size)),
        (None, Some([a, b])) => (a, b),
        (None, None) if can => (Picture::Waiting, Picture::Waiting),
        // No world, and no pictures of this setting yet: words, and no empty frame.
        (None, None) => {
            ui.label(RichText::new(t("lively.preview_nothing")).size(theme.font_size_body).color(theme.text_secondary()));
            return asked;
        }
    };
    let salt = egui::Id::unique(("hos_setting_preview", want.names()));
    super::hint::with_hint(ui, "lively.preview_hint", |ui| {
        before_after::show_kept(ui, theme, salt, size, &Side { picture: now, name: now_name }, &Side { picture: other, name: other_name })
    });
    let said = match drawn {
        _ if !can => t("lively.preview_no_world"),
        Some(s) if ready && s.same == Some(true) => t("lively.preview_same"),
        Some(_) if ready => t("lively.preview_here"),
        _ => t("lively.preview_drawing"),
    };
    ui.label(RichText::new(said).size(theme.font_size_small).color(theme.text_secondary()));
    // A line from the start, so that nothing below it moves when the answer is there.
    let speed = match drawn.filter(|_| ready).map_or(Speed::Unknown, |s| s.speed) {
        Speed::Unknown => None,
        Speed::Measuring => Some(t("lively.preview_speed_wait").to_string()),
        Speed::Alike => Some(t("lively.preview_speed_alike").to_string()),
        Speed::Each([now, other]) => Some(tf("lively.preview_speed", &[("now", &frames_a_second(now)), ("other", &frames_a_second(other))])),
    };
    if let Some(said) = speed {
        ui.label(RichText::new(said).size(theme.font_size_small).color(theme.text_secondary()));
    }
    asked
}

/// How many frames of this length a second holds, as one would say it.
pub fn frames_a_second(ms: f32) -> u32 {
    (1000.0 / ms.max(1.0)).round() as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every name here is a setting of config.json: what a save writes back is the person's own.
    #[test]
    fn every_setting_that_can_be_lent_is_saved_by_that_name() {
        let state = GuiState::default();
        let all = serde_json::to_value(crate::config::AppConfig::from_gui_state(&state)).unwrap();
        for key in KEYS {
            assert_eq!(all.get(key), Some(&value_of(&state.prefs.settings, key)), "{key}");
        }
    }

    /// Lent and given back is as it was, and a save meanwhile keeps the person's own.
    #[test]
    fn what_is_lent_comes_back() {
        let mut state = GuiState::default();
        let own = state.prefs.settings.local_shadows.clone();
        let mut value = Value::from("off");
        swap(&mut state.prefs.settings, "local_shadows", &mut value);
        assert_eq!((state.prefs.settings.local_shadows.as_str(), &value), ("off", &Value::from(own.clone())));
        state.prefs.settings.preview.lent.insert("local_shadows".into(), value.clone());
        let saved = state.prefs.settings.preview.own_kept(crate::config::AppConfig::from_gui_state(&state));
        assert_eq!(saved.local_shadows, own);
        swap(&mut state.prefs.settings, "local_shadows", &mut value);
        assert_eq!((state.prefs.settings.local_shadows.as_str(), value), (own.as_str(), Value::from("off")));
        let mut wrong = Value::from(3);
        swap(&mut state.prefs.settings, "local_shadows", &mut wrong);
        assert_eq!((state.prefs.settings.local_shadows.as_str(), wrong), (own.as_str(), Value::from(own.clone())));
    }

    #[test]
    fn a_choice_has_a_picture_by_its_name() {
        assert_eq!(shipped_name("leaf_light", &"full".into()).as_deref(), Some("gui/pictures/settings/leaf_light/full.webp"));
        assert_eq!(shipped_name("sun_shadows", &false.into()).as_deref(), Some("gui/pictures/settings/sun_shadows/off.webp"));
        assert_eq!(shipped_name("grass_density", &1.5.into()), None);
    }
}
