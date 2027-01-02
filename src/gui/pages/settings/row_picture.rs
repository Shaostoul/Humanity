//! A PICTURE IN A SETTING'S ROW (2027-01-01, docs/design/settings-page.md, section 7, step 5): press the ? of a graphics
//! setting in the world, and under its words stands the place you are in, drawn as it is now and with the other way of that
//! one setting (gui/widgets/setting_preview.rs). And WHAT IT COSTS, as four small bars at the end of its line, where the
//! engine measures what that setting alone costs.
//!
//! The rows know only their own setting, not the page's whole state, so the page lends them what they need for the time it is
//! drawn ([`page`]), as it does with the engine's measurements (graphics.rs, PAGE_SNAPSHOT).

use std::cell::RefCell;

use egui::Ui;
use humanity_core::frame_costs::Snapshot;
use humanity_core::i18n::{t, t_dyn, tf};
use serde_json::{json, Map, Value};

use super::graphics::{Cost, Row};
use crate::gui::graphics_presets as presets;
use crate::gui::theme::Theme;
use crate::gui::widgets::setting_preview::{self, Shown, Wanted};
use crate::gui::GuiState;

/// How wide a row's picture is, in points, where there is room.
const WIDE: f32 = 460.0;

struct Lent {
    shown: Vec<Shown>,
    asked: Vec<Wanted>,
    /// What every setting that can be shown is now.
    now: Map<String, Value>,
}

thread_local! {
    /// Set while the page is drawn and taken back after it, so nothing in it outlives its frame.
    static PAGE: RefCell<Option<Lent>> = const { RefCell::new(None) };
}

/// Draw the page with its rows' pictures at hand. Out of the world there are none.
pub(super) fn page(state: &mut GuiState, draw: impl FnOnce(&mut GuiState)) {
    let settings = &state.prefs.settings;
    let lent = settings.preview.can.then(|| Lent {
        shown: settings.preview.shown.clone(),
        asked: Vec::new(),
        now: setting_preview::KEYS.iter().map(|k| (k.to_string(), setting_preview::value_of(settings, k))).collect(),
    });
    PAGE.with(|p| *p.borrow_mut() = lent);
    draw(state);
    if let Some(lent) = PAGE.with(|p| p.borrow_mut().take()) {
        state.prefs.settings.preview.asked.extend(lent.asked);
    }
}

/// The picture of setting `id` in its opened row. Nothing for a setting that has none, and for the everyday ones, whose
/// picture stands beside them.
pub(super) fn show(ui: &mut Ui, theme: &Theme, id: &str) {
    if super::everyday::PICTURED.contains(&id) {
        return;
    }
    PAGE.with(|page| {
        let mut page = page.borrow_mut();
        let Some(page) = page.as_mut() else { return };
        let Some((now, (value, name))) = page.now.get(id).and_then(|now| Some((now.clone(), other_way(id, now)?))) else { return };
        let of = |v: Value| Map::from_iter([(id.to_string(), v)]);
        ui.add_space(theme.spacing_xs);
        let asked = setting_preview::draw(ui, theme, true, &page.shown, None, WIDE, of(now), of(value), t("lively.preview_as_now"), &name);
        page.asked.extend(asked);
    });
}

/// The other side of a setting's picture and what it is called: the least of its levels, or the most where it is at the least;
/// on for off; else what it is in one of the choices for all of graphics.
fn other_way(id: &str, now: &Value) -> Option<(Value, String)> {
    let mut levels = presets::levels_of(id);
    levels.sort_by(|a, b| a.does.total_cmp(&b.does));
    if let Some((least, most)) = levels.first().zip(levels.last()).filter(|(a, b)| a.id != b.id) {
        let other = if now.as_str() == Some(least.id.as_str()) { most } else { least };
        return Some((json!(other.id), other.name.clone()));
    }
    if let Some(on) = now.as_bool() {
        return Some((json!(!on), on_off(!on)));
    }
    if id == "anti_aliasing" {
        let other = crate::renderer::taa::MODES.iter().find(|m| now.as_str() != Some(**m))?;
        return Some((json!(other), t_dyn(&format!("graphics.anti_aliasing_choice.{other}")).to_string()));
    }
    if id == "picture_look" {
        use crate::renderer::picture_look::{looks, NATURAL};
        let all = looks();
        let other = if now.as_str() == Some(NATURAL) { all.first()?.id.as_str() } else { NATURAL };
        let named = all.iter().find(|l| l.id == other).and_then(|l| l.name.clone());
        return Some((json!(other), named.unwrap_or_else(|| t_dyn(&format!("graphics.picture_look_choice.{other}")).to_string())));
    }
    let all = presets::all();
    let alike = |v: &Value| (v.is_number() && now.is_number() || v.is_string() && now.is_string()) && !presets::same(v, now);
    let as_in = presets::choices(&all).into_iter().find_map(|p| {
        let value = presets::values(&all, p).remove(id).filter(alike)?;
        let name = t_dyn(&format!("graphics.overall.{}", p.id));
        Some((value, tf("graphics.as_in", &[("name", &name)])))
    });
    // A strength no choice sets: without it, or with the whole of it.
    as_in.or_else(|| {
        let other = if now.as_f64()? > 0.0 { 0.0_f32 } else { 1.0 };
        Some((json!(other), on_off(other > 0.0)))
    })
}

fn on_off(on: bool) -> String {
    t(if on { "graphics.way_on" } else { "graphics.way_off" }).to_string()
}

/// How much of the computer a setting takes now, 0 to 4, from what the engine measures of it alone. None where it measures
/// nothing (no world yet, a card that cannot be timed) or only a pass the setting shares with others: a full bar there would
/// say of one setting what belongs to ten.
pub(super) fn cost_level(row: &Row, snap: &Snapshot) -> Option<u8> {
    if !snap.has_frames {
        return None;
    }
    let (mut ms, mut mb): (Option<f64>, Option<f64>) = (None, None);
    for cost in &row.cost {
        match cost {
            Cost::Shares(_) => return None,
            Cost::Gpu(ids) | Cost::Cpu(ids) => {
                if ids.iter().any(|i| i.starts_with("gpu.") && !snap.gpu_measurable(i)) {
                    return None;
                }
                *ms.get_or_insert(0.0) += ids.iter().map(|i| snap.value(i)).sum::<f64>();
            }
            Cost::Memory(ids) => *mb.get_or_insert(0.0) += ids.iter().map(|i| snap.value(i)).sum::<f64>() / (1024.0 * 1024.0),
            _ => {}
        }
    }
    let steps = |v: f64, at: [f64; 4]| at.iter().filter(|a| v >= **a).count() as u8;
    ms.map(|v| steps(v, MS)).max(mb.map(|v| steps(v, MB)))
}

/// From how much on a bar lights up: milliseconds of a frame (a smooth 60 a second has 16.7), and megabytes of the card's
/// memory.
const MS: [f64; 4] = [0.05, 0.5, 1.5, 4.0];
const MB: [f64; 4] = [16.0, 64.0, 256.0, 1024.0];

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_core::frame_costs::{Entry, GpuTiming};

    /// Every setting that can be shown has another side, of its own kind and never the one it is at; and back from there too.
    ///
    /// Seen red 2027-01-01 with the other way the same as the one in use: "clear_water: "full" and "full"".
    #[test]
    fn every_setting_that_can_be_shown_has_another_way() {
        let state = GuiState::default();
        for id in setting_preview::KEYS {
            let now = setting_preview::value_of(&state.prefs.settings, id);
            let (other, name) = other_way(id, &now).unwrap_or_else(|| panic!("{id} at {now} has no other way"));
            assert!(!presets::same(&other, &now) && !name.is_empty(), "{id}: {now} and {other}");
            let mut settings = GuiState::default().prefs.settings;
            let mut lent = other.clone();
            setting_preview::swap(&mut settings, id, &mut lent);
            assert!(presets::same(&setting_preview::value_of(&settings, id), &other), "{id} can be {other}");
            let (back, _) = other_way(id, &other).unwrap_or_else(|| panic!("{id} at {other} has no other way"));
            assert!(!presets::same(&back, &other), "{id}: {other} and {back}");
        }
    }

    /// Seen red 2027-01-01 with the bars drawn before the world was: "no world yet" (Some(4)).
    #[test]
    fn the_bars_say_only_what_is_measured_of_the_setting_alone() {
        let gpu = vec![Entry { id: "gpu.a", value: 0.6 }, Entry { id: "gpu.b", value: 5.0 }];
        let mut snap = Snapshot { gpu, cpu: vec![], vram: vec![], ram: vec![], frame_ms: 8.3, gpu_timing: GpuTiming::Timestamps, has_frames: true, gpu_untimed_passes: 0 };
        let row = |cost: Vec<Cost>| Row { id: "x".into(), words: None, hint: None, cost };
        let ids = |s: &str| vec![s.to_string()];
        assert_eq!(cost_level(&row(vec![Cost::Gpu(ids("gpu.a"))]), &snap), Some(2));
        assert_eq!(cost_level(&row(vec![Cost::Gpu(ids("gpu.b"))]), &snap), Some(4));
        assert_eq!(cost_level(&row(vec![Cost::Gpu(ids("gpu.none"))]), &snap), Some(0));
        assert_eq!(cost_level(&row(vec![Cost::Shares(ids("gpu.b"))]), &snap), None, "a pass it shares");
        assert_eq!(cost_level(&row(vec![Cost::Download]), &snap), None);
        snap.has_frames = false;
        assert_eq!(cost_level(&row(vec![Cost::Gpu(ids("gpu.b"))]), &snap), None, "no world yet");
    }
}
