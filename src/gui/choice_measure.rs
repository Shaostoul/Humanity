//! MEASURE HERE (2027-01-01, docs/design/settings-page.md, section 7, step 4): how many frames a second Smooth, Balanced and
//! Beautiful give on this computer, where the person stands. The page asks (gui/pages/settings/choice.rs); the engine sets
//! each of them in turn with the frame limit off, counts the frames and keeps a picture (engine/choice_measure.rs).
//!
//! Each is really set, not lent to the drawing as a preview's one setting is (gui/widgets/setting_preview.rs): a choice changes
//! some sixty settings, and how finely the ground is built or which textures are loaded shows only once it is done.
//! The person's own settings come back at the end, and when they leave the page or press Stop. A save meanwhile writes
//! their own ([`Previews::lent`](crate::gui::widgets::setting_preview::Previews)), so a game closed in the middle has
//! changed nothing.
//!
//! What was read is kept while the program runs, never across runs: another day, another place, another number.

use serde_json::{json, Map, Value};

use crate::gui::graphics_presets as presets;
use crate::gui::GuiState;

/// With these the frames come as fast as they can.
const NO_LIMIT: [&str; 3] = ["vsync", "fps_foreground_unlimited", "fps_background_sync"];

/// Between the page and the engine (`Previews::measure`).
#[derive(Debug, Default)]
pub struct Measure {
    /// The button was pressed: the pictures are to be this wide, in the screen's dots.
    pub start: Option<u32>,
    pub stop: bool,
    /// The page was drawn since the engine last looked. Away from the page nothing is measured.
    pub seen: bool,
    /// Which of the choices is being tried now.
    pub at: Option<usize>,
    pub read: Vec<Reading>,
}

/// What one choice gave.
#[derive(Debug, Clone, PartialEq)]
pub struct Reading {
    pub id: String,
    pub frames_a_second: u32,
    /// The world as it looked with it, while its picture is kept.
    pub picture: Option<(egui::TextureId, egui::Vec2)>,
}

impl Measure {
    pub fn of(&self, id: &str) -> Option<&Reading> {
        self.read.iter().find(|r| r.id == id)
    }
}

/// The choices to try, each as the settings it sets, and the person's own to go back to.
#[derive(Debug, Clone, PartialEq)]
pub struct Round {
    own: Map<String, Value>,
    pub ways: Vec<(String, Map<String, Value>)>,
}

impl Round {
    pub fn new(state: &GuiState) -> Option<Self> {
        let all = presets::all();
        let choices = presets::choices(&all);
        let now = crate::config::settings_own(state)?;
        let sets: Vec<Map<String, Value>> = choices.iter().map(|p| presets::values(&all, p)).collect();
        let keys = sets.iter().flat_map(|s| s.keys().map(String::as_str)).chain(NO_LIMIT).chain(["graphics_best"]);
        let own: Map<String, Value> = keys.filter_map(|k| Some((k.to_string(), now.get(k)?.clone()))).collect();
        let ways = choices
            .iter()
            .zip(sets)
            .map(|(p, set)| {
                // The one that stays chosen is laid over the person's own, as when they press it.
                let mut way = own.clone();
                if !p.kept {
                    way.extend(set);
                }
                way.extend([("graphics_best".to_string(), json!(p.kept)), ("vsync".to_string(), json!(false))]);
                way.extend(NO_LIMIT[1..].iter().map(|k| (k.to_string(), json!(true))));
                (p.id.clone(), way)
            })
            .collect::<Vec<_>>();
        (!ways.is_empty()).then_some(Self { own, ways })
    }

    /// Set the choice at `at`, the person's own put by for any save meanwhile.
    pub fn lay(&self, state: &mut GuiState, at: usize) {
        state.prefs.settings.preview.lent = self.own.clone();
        if let Some((_, way)) = self.ways.get(at) {
            crate::config::change_settings(state, &Value::from(way.clone()));
        }
    }

    /// The person's own again.
    pub fn back(&self, state: &mut GuiState) {
        crate::config::change_settings(state, &Value::from(self.own.clone()));
        state.prefs.settings.preview.lent.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(state: &GuiState) -> Option<Value> {
        state.prefs.settings.preview.own_kept(crate::config::AppConfig::from_gui_state(state)).saved_value()
    }

    /// Whatever somebody had, a mix of their own or the one that stays chosen: every save during the round and after it writes
    /// that, and the settings are as they were.
    ///
    /// Seen red 2027-01-01 with the person's own settings not laid back between two choices: "best is really
    /// set" (0 for 2).
    #[test]
    fn the_persons_own_settings_outlast_the_round() {
        for patch in [json!({ "grass_density": 0.31, "vsync": true, "fps_foreground": 41 }), json!({ "graphics_best": true, "cloud_quality": "low" })] {
            let mut state = GuiState::default();
            assert!(crate::config::change_settings(&mut state, &patch));
            let (before, file) = (crate::config::settings_now(&state), saved(&state));
            let round = Round::new(&state).expect("choices");
            assert_eq!(round.ways.len(), 3);
            for at in 0..round.ways.len() {
                round.lay(&mut state, at);
                let s = &state.prefs.settings;
                assert!(!s.vsync && s.fps_foreground_unlimited && s.fps_background_sync, "no frame limit");
                let all = presets::all();
                assert_eq!(presets::chosen(&state, &all), Some(at), "{} is really set", round.ways[at].0);
                assert_eq!(saved(&state), file, "a save while {} is tried", round.ways[at].0);
            }
            round.back(&mut state);
            assert_eq!(crate::config::settings_now(&state), before);
            assert_eq!(saved(&state), file);
            assert!(state.prefs.settings.preview.lent.is_empty());
        }
    }
}
