//! THE GRAPHICS PRESETS (data/gui/graphics_presets.json), and the one that stays chosen: EVERYTHING AT
//! ITS BEST (2026-12-23; docs/design/graphics-settings.md, "Everything at its best").
//!
//! The operator, 2026-12-23: "Just assume I want max graphics. I want everything on my PC. ... If we add
//! higher res textures, I want them. Whatever we can to do maximize visual fidelity."
//!
//! Every other preset is a list of values, copied into the settings once. The kept one is saved as a
//! choice (`graphics_best`) and worked out again at every start ([`over`]), so a level an update adds is
//! taken by itself. "highest" in its values means the highest level of that setting's own list, by what
//! a level does ([`levels_of`]) and not by its place in the file.
//!
//! IT LIES OVER THE PERSON'S OWN SETTINGS. config.json keeps their own value of every setting and the
//! names of those held back (`graphics_held`): at a start the best is laid over all the others
//! ([`over`]), and a save takes it out again ([`Kept::take_out`]). A setting somebody changes while the
//! choice is on is held back from then on, and the choice stays on. A run with the simplest settings (or
//! a rig's low impact) lays nothing over: that run is there to be light.

use std::collections::BTreeSet;

use serde_json::{json, Map, Value};

use crate::config::AppConfig;
use crate::renderer::bounced_light_detail::{self, adapter_memory, AdapterMemory};

const FILE: &str = "gui/graphics_presets.json";
/// In place of a value: the highest level of that setting's own list.
const HIGHEST: &str = "highest";

/// One graphics preset. Its keys are config.json's names.
#[derive(Clone, Debug, Default, serde::Deserialize)]
pub struct GraphicsPreset {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub values: Map<String, Value>,
    /// A preset never listed in Settings: the rigs' "minimum" (2026-10-22, engine::low_impact, which a
    /// rig asks for while the operator uses his PC) and "simplest" (the tray's Start with the simplest
    /// settings, base service piece 1e, 2026-12-15).
    #[serde(default)]
    pub unlisted: bool,
    /// It is one of the few choices with a picture at the top of Settings > Graphics (2027-01-01), and this is its
    /// picture, in data/gui/pictures. Its words there are `graphics.overall.<id>`.
    #[serde(default)]
    pub picture: String,
    /// Its values are what the app comes with, for every setting any preset names ([`values`]).
    #[serde(default)]
    pub shipped: bool,
    /// It stays chosen, and is worked out again at each start (the notes above). One preset has it.
    #[serde(default)]
    pub kept: bool,
    /// The kept one: a level that alone takes more than this share of the graphics card's own memory is
    /// passed over for the next one down; and past this share all of it together is warned about.
    #[serde(default = "default_most_share")]
    pub most_share: f64,
    #[serde(default = "default_warn_share")]
    pub warn_share: f64,
    /// The kept one: settings held back together, the one a person changes first.
    #[serde(default)]
    pub together: Vec<Vec<String>>,
}

fn default_most_share() -> f64 {
    0.25
}

fn default_warn_share() -> f64 {
    0.5
}

#[derive(serde::Deserialize)]
struct File {
    presets: Vec<GraphicsPreset>,
}

fn parse(text: &str) -> Result<Vec<GraphicsPreset>, String> {
    serde_json::from_str::<File>(text).map(|f| f.presets).map_err(|e| e.to_string())
}

/// Every preset of the file, read from the disk each time: a click, a start, or a frame that shows the choices, so a
/// change made in a text editor is there at once.
pub fn all() -> Vec<GraphicsPreset> {
    let path = humanity_core::storage::data_dir().join(FILE);
    let read = std::fs::read_to_string(&path).map_err(|e| e.to_string());
    read.and_then(|t| parse(&humanity_core::data_words::text(FILE, t))).unwrap_or_else(|e| {
        log::warn!("[GraphicsPreset] {}: {e}", path.display());
        Vec::new()
    })
}

/// The choices with a picture, in the file's order, out of [`all`].
pub fn choices(all: &[GraphicsPreset]) -> Vec<&GraphicsPreset> {
    all.iter().filter(|p| !p.picture.is_empty()).collect()
}

/// The others Settings lists: the ones made for measuring.
pub fn listed(all: &[GraphicsPreset]) -> Vec<&GraphicsPreset> {
    all.iter().filter(|p| !p.unlisted && p.picture.is_empty()).collect()
}

/// What a preset sets: its own values, or what the app comes with for every setting the listed presets name.
pub fn values(all: &[GraphicsPreset], p: &GraphicsPreset) -> Map<String, Value> {
    if !p.shipped {
        return p.values.clone();
    }
    let Ok(Value::Object(shipped)) = serde_json::to_value(AppConfig::default()) else { return Map::new() };
    let named: BTreeSet<&String> = all.iter().filter(|p| !p.unlisted).flat_map(|p| p.values.keys()).collect();
    shipped.into_iter().filter(|(k, _)| named.contains(k)).collect()
}

/// The same value, a number as near as a saved one comes back.
pub(crate) fn same(a: &Value, b: &Value) -> bool {
    match (a.as_f64(), b.as_f64()) {
        (Some(a), Some(b)) => (a - b).abs() < 1e-4,
        _ => a == b,
    }
}

/// Which of [`choices`] the settings are at now: the kept one while it is chosen, else the one whose every value they
/// have. None: a mix of the person's own.
pub fn chosen(state: &crate::gui::GuiState, all: &[GraphicsPreset]) -> Option<usize> {
    let choices = choices(all);
    if state.prefs.settings.best.on {
        return choices.iter().position(|p| p.kept);
    }
    let now = crate::config::settings_now(state)?;
    choices.iter().position(|p| !p.kept && is_at(&now, &values(all, p)))
}

fn is_at(now: &Value, values: &Map<String, Value>) -> bool {
    !values.is_empty() && values.iter().all(|(k, v)| now.get(k).is_some_and(|n| same(n, v)))
}

/// One level of a setting's list, as the choice weighs it.
#[derive(Clone, Debug, PartialEq)]
pub struct Level {
    pub id: String,
    pub name: String,
    /// How much it does, in its own list's measure: more is better.
    pub does: f64,
    /// The video memory it holds, where that can be worked out; 0 where it cannot.
    pub bytes: u64,
}

/// The levels of `key`'s own list that can be drawn on this computer; none for a setting without a list.
pub fn levels_of(key: &str) -> Vec<Level> {
    use humanity_core::i18n::t_dyn;
    let level = |id: &str, name: &str, does: f64, bytes: u64| Level { id: id.to_string(), name: name.to_string(), does, bytes };
    let named = |id: &str| t_dyn(&format!("graphics.{key}_choice.{id}"));
    match key {
        "bounced_light_detail" => bounced_light_detail::detail_levels()
            .iter()
            .map(|l| level(&l.id, &l.name, f64::from(l.max_probes) + 1.0 / f64::from(l.spacing_m.max(0.01)), l.memory_bytes()))
            .collect(),
        "cloud_quality" => crate::renderer::clouds::QUALITIES.iter().map(|id| level(id, named(id), f64::from(crate::renderer::clouds::quality_param(id)), 0)).collect(),
        "effects" => crate::renderer::effect_levels::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), f64::from(l.amount) * 1000.0 + l.lamps as f64 + f64::from(u8::from(l.soft_edges) + u8::from(l.bends)), 0))
            .collect(),
        "furniture_detail" => {
            use crate::gui::furniture_detail as f;
            let full = f::full_bytes();
            // Auto is one of the others, whichever the card's memory asks for.
            let of = |l: &f::DetailLevel| l.texture_divisor.map(|d| level(&l.id, t_dyn(&l.words), if d == 0 { 0.0 } else { 1.0 / f64::from(d) }, f::level_bytes(d, full)));
            f::levels().iter().filter_map(of).collect()
        }
        "garment_textures" => {
            use crate::gui::garment_textures as g;
            // A level past what the app and its published packs hold draws nothing new.
            let most = g::packs::catalog().packs.iter().map(|p| p.px).max().unwrap_or(0).max(g::max_px(g::DEFAULT_LEVEL));
            let plan = g::shared().plan(crate::renderer::texture_pool::block_compression() != Some(false));
            let bytes = |id: &str| plan.as_ref().and_then(|p| p.level(id)).map_or(0, |l| l.bytes);
            g::levels().iter().filter(|l| l.max_px <= most).map(|l| level(&l.id, t_dyn(&l.words), f64::from(l.max_px), bytes(&l.id))).collect()
        }
        "local_shadows" => crate::renderer::local_shadows::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), l.atlas_bytes() as f64 + f64::from(l.lights), l.atlas_bytes()))
            .collect(),
        "mirror_reflections" => crate::renderer::mirror::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), f64::from(l.scale) * f64::from(l.max_side), if l.scale > 0.0 { l.most_bytes() } else { 0 }))
            .collect(),
        "near_shade" => crate::renderer::near_shade::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), f64::from(l.lines * l.steps) + f64::from(l.contact_steps), 0))
            .collect(),
        "surface_reflections" => crate::renderer::reflect::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), f64::from(u8::from(l.on)) + f64::from(l.rooms) * f64::from(l.side), if l.rooms > 0 { crate::renderer::room_capture::bytes(l.side, l.rooms) } else { 0 }))
            .collect(),
        "surface_relief" => crate::renderer::surface_relief::levels().iter().map(|l| level(&l.id, named(&l.id), f64::from(l.most) + f64::from(l.shade), 0)).collect(),
        "surface_marks" => crate::renderer::surface_marks::levels().iter().map(|l| level(&l.id, named(&l.id), f64::from(l.reach_m) * l.most as f64, 0)).collect(),
        "outside_detail" => crate::renderer::big_leaves::OUTSIDE_LEVELS.iter().zip(0..).map(|(id, n)| level(id, named(id), f64::from(n), 0)).collect(),
        "leaf_light" => crate::renderer::leaves::levels().iter().map(|l| level(&l.id, named(&l.id), f64::from(l.parts()), 0)).collect(),
        "clear_water" => crate::renderer::clear_water::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), f64::from(u8::from(l.clear)) + f64::from(l.mirror_steps) + f64::from(l.net), 0))
            .collect(),
        "lit_air" => crate::renderer::lit_air::levels()
            .iter()
            .map(|l| level(&l.id, named(&l.id), f64::from(l.cells.0) * f64::from(l.cells.1) * f64::from(l.cells.2), 0))
            .collect(),
        "sky_glow_tier" => {
            use crate::renderer::stars::{GALAXY_GLOW_DIMS, GALAXY_GLOW_ULTRA_DIMS};
            [("standard", GALAXY_GLOW_DIMS), ("ultra", GALAXY_GLOW_ULTRA_DIMS)]
                .map(|(id, (w, h))| level(id, t_dyn(&format!("graphics.star_tier_name.{id}")), f64::from(w), u64::from(w) * u64::from(h) * 4))
                .to_vec()
        }
        "single_hairs" => humanity_core::hair_recipe::single_levels().iter().map(|l| level(&l.id, named(&l.id), f64::from(l.most), 0)).collect(),
        "townspeople" => {
            let day = humanity_ship::town_life::told().day;
            // A level somebody wrote into the file themselves has no words but its own name.
            let name = |id: &str| if humanity_core::i18n::has(&format!("graphics.townspeople_choice.{id}")) { named(id).to_string() } else { id.to_string() };
            day.iter().flat_map(|d| &d.levels).map(|l| level(&l.id, &name(&l.id), f64::from(l.people), 0)).collect()
        }
        _ => Vec::new(),
    }
}

/// A level the choice passed over, since it alone would take too much of the card's memory.
#[derive(Clone, Debug, PartialEq)]
pub struct Passed {
    pub key: String,
    pub name: String,
    pub bytes: u64,
}

/// What the kept preset means on this computer.
#[derive(Clone, Debug, Default, PartialEq)]
struct Best {
    values: Map<String, Value>,
    passed: Vec<Passed>,
}

/// The card's own memory; None for one that shares the computer's, or has not said.
pub fn own_memory(card: Option<&AdapterMemory>) -> Option<u64> {
    card.filter(|c| !c.integrated).and_then(|c| c.dedicated_bytes).filter(|b| *b > 0)
}

/// The kept preset `p` worked out for a card with `memory`, `lists` naming each setting's levels.
fn worked_out(p: &GraphicsPreset, memory: Option<u64>, lists: impl Fn(&str) -> Vec<Level>) -> Best {
    let mut best = Best::default();
    let most = memory.map_or(u64::MAX, |m| (m as f64 * p.most_share) as u64);
    for (key, value) in &p.values {
        if value.as_str() != Some(HIGHEST) {
            best.values.insert(key.clone(), value.clone());
            continue;
        }
        let mut levels = lists(key);
        levels.sort_by(|a, b| a.does.total_cmp(&b.does));
        // The highest that fits; when none does, the one that takes the least.
        let taken = levels.iter().rposition(|l| l.bytes <= most).or_else(|| (0..levels.len()).min_by_key(|i| levels[*i].bytes));
        let Some(taken) = taken else {
            log::warn!("[GraphicsPreset] {}: {key} has no list of levels to take the highest of", p.id);
            continue;
        };
        if let Some(top) = levels.last().filter(|_| taken + 1 < levels.len()) {
            best.passed.push(Passed { key: key.clone(), name: top.name.clone(), bytes: top.bytes });
        }
        best.values.insert(key.clone(), Value::from(levels[taken].id.clone()));
    }
    best
}

/// The kept choice in a running program (`SettingsState::best`).
#[derive(Clone, Debug, Default)]
pub struct Kept {
    pub on: bool,
    /// The settings held back: what they are set to is what is used.
    pub held: BTreeSet<String>,
    pub passed: Vec<Passed>,
    /// Nothing is laid over: this run has the simplest settings, or a rig's.
    pub simple: bool,
    /// The preset's own `most_share` and `warn_share`, for the page.
    pub shares: (f64, f64),
    /// Every setting it covers as it was laid; one that differs now was changed since.
    laid: Map<String, Value>,
    /// The person's own value beneath each one that was laid over.
    own: Map<String, Value>,
    together: Vec<Vec<String>>,
}

impl Kept {
    /// What `key` is set to is the choice's own now, not the person's.
    pub fn covers(&self, key: &str) -> bool {
        self.own.contains_key(key)
    }

    /// `held` with the settings that go with one of them.
    fn with_partners(&self, mut held: BTreeSet<String>) -> BTreeSet<String> {
        for group in self.together.iter().filter(|g| g.first().is_some_and(|f| held.contains(f))).cloned().collect::<Vec<_>>() {
            held.extend(group);
        }
        held
    }

    /// The settings changed since they were laid, `now` being the settings as they are.
    fn changed(&self, now: &Value) -> BTreeSet<String> {
        let differs = |(k, laid): &(&String, &Value)| now.get(k.as_str()).is_some_and(|v| !crate::engine::low_impact::same(v, laid));
        self.laid.iter().filter(|(k, _)| !self.held.contains(*k)).filter(differs).map(|(k, _)| k.clone()).collect()
    }

    /// `out`, settings about to be saved or changed by another program: the person's own again, but for
    /// what they hold back. `now` is the settings as they are in this run (the same, or with a run's
    /// simplest settings still in it).
    pub fn take_out(&self, now: &Value, out: &mut Value) {
        let Some(out) = out.as_object_mut().filter(|_| self.on) else { return };
        let changed = self.changed(now);
        for (k, own) in self.own.iter().filter(|(k, _)| !changed.contains(*k)) {
            out.insert(k.clone(), own.clone());
        }
        let held = self.with_partners(self.held.union(&changed).cloned().collect());
        out.insert("graphics_held".to_string(), Value::from(held.into_iter().collect::<Vec<_>>()));
    }
}

/// `cfg` with the kept choice laid over it, for a program to run with, and what [`take_out`](Kept::take_out)
/// needs to undo it. None: `cfg` is what it runs with.
pub fn over(cfg: &AppConfig) -> (Kept, Option<AppConfig>) {
    let off = Kept { held: cfg.graphics_held.iter().cloned().collect(), ..Default::default() };
    if !cfg.graphics_best {
        return (off, None);
    }
    let Some(preset) = all().into_iter().find(|p| p.kept) else {
        log::warn!("[GraphicsPreset] everything at its best was chosen, and {FILE} has no preset that stays chosen");
        return (Kept { on: true, ..off }, None);
    };
    let best = worked_out(&preset, own_memory(adapter_memory()), levels_of);
    laid_over(cfg, &preset, best, crate::engine::low_impact::on())
}

fn laid_over(cfg: &AppConfig, preset: &GraphicsPreset, best: Best, simple: bool) -> (Kept, Option<AppConfig>) {
    let mut kept = Kept { on: true, simple, passed: best.passed, together: preset.together.clone(), shares: (preset.most_share, preset.warn_share), ..Default::default() };
    kept.held = kept.with_partners(cfg.graphics_held.iter().cloned().collect());
    let Ok(now) = serde_json::to_value(cfg) else { return (kept, None) };
    // A snapshot of a running program has it laid over already.
    let mut v = now.clone();
    cfg.best_laid.take_out(&now, &mut v);
    for (k, value) in best.values {
        let Some(own) = v.get(&k).cloned() else {
            log::warn!("[GraphicsPreset] {}: there is no setting {k}", preset.id);
            continue;
        };
        if simple || kept.held.contains(&k) {
            kept.laid.insert(k, own);
        } else {
            v[&k] = value.clone();
            kept.laid.insert(k.clone(), value);
            kept.own.insert(k, own);
        }
    }
    kept.passed.retain(|p| !simple && !kept.held.contains(&p.key));
    let run = serde_json::from_value(v).map_err(|e| log::warn!("[GraphicsPreset] {}: a value of the wrong kind ({e}); nothing is laid over", preset.id));
    (kept, run.ok())
}

/// Read back what was laid, now that the program holds it: a number the program held to its limits is not
/// one the person changed.
pub fn read_back(state: &mut crate::gui::GuiState) {
    if !state.prefs.settings.best.on {
        return;
    }
    let Some(now) = crate::config::settings_now(state) else { return };
    for (k, v) in state.prefs.settings.best.laid.iter_mut() {
        if let Some(n) = now.get(k) {
            *v = n.clone();
        }
    }
}

/// Before the settings are saved: one changed since the choice was laid is held back from now on, and what
/// goes with it is the person's own again.
pub fn settle(state: &mut crate::gui::GuiState) {
    if !state.prefs.settings.best.on {
        return;
    }
    let Some(now) = crate::config::settings_now(state) else { return };
    let changed = state.prefs.settings.best.changed(&now);
    if !changed.is_empty() {
        log::info!("[GraphicsPreset] held back from the best: {}", changed.into_iter().collect::<Vec<_>>().join(", "));
        crate::config::change_settings(state, &json!({}));
    }
}

/// Choose a preset. The kept one stays chosen, and holds back what was held before; any other sets its
/// values once and ends the choice.
///
/// The person's own mix is put by first (`graphics_own`), so [`choose_own`] has it again: a press to see what Smooth looks
/// like must not cost anybody the evening they spent on their settings.
pub fn choose(state: &mut crate::gui::GuiState, p: &GraphicsPreset) {
    let all = all();
    let mut patch = if p.kept { Map::new() } else { values(&all, p) };
    if let Some(own) = own_mix(state, &all).filter(|_| !p.kept) {
        patch.insert("graphics_own".to_string(), Value::Object(own));
    }
    patch.insert("graphics_best".to_string(), Value::from(p.kept));
    if crate::config::change_settings(state, &Value::from(patch)) {
        log::info!("[GraphicsPreset] {} was chosen", p.id);
    }
}

/// The person's own settings as a mix of their own, beneath the kept choice where that is on. None: they are one of the
/// other choices as it stands, so there is nothing to put by.
fn own_mix(state: &crate::gui::GuiState, all: &[GraphicsPreset]) -> Option<Map<String, Value>> {
    let own = crate::config::settings_own(state)?;
    if choices(all).iter().any(|p| !p.kept && is_at(&own, &values(all, p))) {
        return None;
    }
    let named: BTreeSet<&String> = all.iter().filter(|p| !p.unlisted).flat_map(|p| p.values.keys()).collect();
    Some(named.into_iter().filter_map(|k| Some((k.clone(), own.get(k)?.clone()))).collect())
}

/// Back to the person's own mix. While the kept choice is on it lies beneath it; else it is what was put by. False: there
/// is none yet.
pub fn choose_own(state: &mut crate::gui::GuiState) -> bool {
    if state.prefs.settings.best.on {
        end(state);
        return true;
    }
    let mut patch = state.prefs.settings.graphics_own.clone();
    if patch.is_empty() {
        return false;
    }
    // Put by once: from here on the settings themselves are it.
    patch.insert("graphics_own".to_string(), Value::Null);
    crate::config::change_settings(state, &Value::from(patch))
}

/// End the choice: every setting it covered is the person's own again.
pub fn end(state: &mut crate::gui::GuiState) {
    crate::config::change_settings(state, &json!({ "graphics_best": false }));
}

/// Give a setting that was held back to the best again, and what goes with it.
pub fn give_back(state: &mut crate::gui::GuiState, key: &str) {
    let best = &state.prefs.settings.best;
    let gone = best.with_partners(BTreeSet::from([key.to_string()]));
    let held: Vec<&String> = best.held.difference(&gone).collect();
    let patch = json!({ "graphics_held": held });
    crate::config::change_settings(state, &patch);
}

/// What the settings hold in video memory now, as far as it can be worked out, the most first: each
/// setting's key and its bytes.
pub fn holds(state: &crate::gui::GuiState) -> Vec<(String, u64)> {
    let Some(now) = crate::config::settings_now(state) else { return Vec::new() };
    let keys = state.prefs.settings.best.laid.keys();
    let bytes = |k: &String| levels_of(k).into_iter().find(|l| Some(l.id.as_str()) == now.get(k).and_then(Value::as_str)).map(|l| (k.clone(), l.bytes));
    let mut out: Vec<(String, u64)> = keys.filter_map(bytes).filter(|(_, b)| *b > 0).collect();
    out.sort_by_key(|(_, b)| std::cmp::Reverse(*b));
    out
}

/// The settings held back, each group by its first, with what it is set to.
pub fn held_back(state: &crate::gui::GuiState) -> Vec<(String, Value)> {
    let best = &state.prefs.settings.best;
    let Some(now) = crate::config::settings_now(state) else { return Vec::new() };
    let follows = |k: &&String| best.together.iter().any(|g| g.iter().skip(1).any(|f| f == *k) && g.first().is_some_and(|f| best.held.contains(f)));
    best.held.iter().filter(|k| best.laid.contains_key(*k) && !follows(k)).filter_map(|k| Some((k.clone(), now.get(k)?.clone()))).collect()
}

#[cfg(test)]
#[path = "graphics_presets_tests.rs"]
mod tests;
