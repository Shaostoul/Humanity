//! Settings > Graphics (moved out of settings.rs on 2026-11-10; docs/design/graphics-settings.md).
//! Child of settings.rs.
//!
//! EVERY CONTROL SAYS WHAT IT CHANGES AND WHAT IT COSTS. The operator, 2026-11-10: "I want to make
//! sure when people change graphics settings they know what they're actually changing." So each
//! control here is followed by [`graphics_hint`]: its description by key (what you will see
//! differently) and its cost on this computer, worked out the way its row in
//! data/gui/graphics_settings.ron says: MEASURED live from the engine's own timers and memory
//! counters (the Performance page's numbers: the graphics card's time each frame in the passes the
//! control drives, the processor's, the video memory), WORKED OUT from the choice (shown beside it),
//! a DOWNLOAD whose size is on its button, or nothing measurable, with why. The test
//! `every_graphics_control_states_its_cost` fails when a control has no row or a row no cost.
//!
//! The website has no twin of this page: it draws no 3D world.

use super::*;

use crate::gui::widgets::{with_hint, Hint};
use humanity_core::frame_costs::{self, GpuTiming, Snapshot};
use humanity_core::i18n::{t, t_dyn, t_marked_dyn, tf, tn};

/// How one control's cost is known (data/gui/graphics_settings.ron's `cost`).
#[derive(Debug, Clone, serde::Deserialize, PartialEq)]
pub(crate) enum Cost {
    /// It turns these passes on or off, or scales them: the graphics card's time, measured live.
    Gpu(Vec<String>),
    /// It changes work inside these passes, which do other work too: their time, measured live.
    Shares(Vec<String>),
    /// It changes these processor stages: measured live.
    Cpu(Vec<String>),
    /// It changes these video memory allocations: measured live.
    Memory(Vec<String>),
    /// It caps or paces frames: the frame time and rate, measured live.
    Frame,
    /// Its own lines work the cost out from the choice and show it beside each choice.
    Computed,
    /// It downloads; the sizes are on its buttons.
    Download,
    /// Nothing measurable; the words (by key) say why.
    Free(String),
}

/// One control's row.
#[derive(Debug, Clone, serde::Deserialize, PartialEq)]
pub(crate) struct Row {
    pub id: String,
    /// Its name's and hint's keys when they are not `graphics.<id>` and `graphics.<id>_hint` (the
    /// furniture and garment sections keep their own words).
    #[serde(default)]
    pub words: Option<String>,
    #[serde(default)]
    pub hint: Option<String>,
    pub cost: Vec<Cost>,
}

impl Row {
    pub fn hint_key(&self) -> String {
        self.hint.clone().unwrap_or_else(|| format!("graphics.{}_hint", self.id))
    }
}

/// data/gui/graphics_settings.ron.
#[derive(Debug, Clone, serde::Deserialize, PartialEq, Default)]
pub(crate) struct Registry {
    /// Each measured id's plain name, by key.
    pub passes: std::collections::BTreeMap<String, String>,
    pub settings: Vec<Row>,
}

impl Registry {
    pub fn row(&self, id: &str) -> Option<&Row> {
        self.settings.iter().find(|r| r.id == id)
    }
}

/// The compiled-in registry (embedded like the Performance page's, so a stripped install has it).
pub(crate) const REGISTRY_SRC: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/gui/graphics_settings.ron"));

pub(crate) fn registry() -> &'static Registry {
    static REG: std::sync::OnceLock<Registry> = std::sync::OnceLock::new();
    REG.get_or_init(|| {
        ron::from_str(REGISTRY_SRC).unwrap_or_else(|e| {
            log::error!("data/gui/graphics_settings.ron did not read ({e}); the Graphics page shows no costs");
            Registry::default()
        })
    })
}

/// The plain names of `ids`, each once, joined ("the cloud passes").
fn pass_names(reg: &Registry, ids: &[String]) -> String {
    let mut names: Vec<&str> = Vec::new();
    for id in ids {
        let name = reg.passes.get(id).map_or(id.as_str(), |k| t_dyn(k));
        if !names.contains(&name) {
            names.push(name);
        }
    }
    names.join(t("common.list_separator"))
}

/// The cost line for `row` from `snap` (the engine's measurements), in words.
pub(crate) fn cost_line(reg: &Registry, row: &Row, snap: &Snapshot) -> String {
    let ms = |ids: &[String]| ids.iter().map(|i| snap.value(i)).sum::<f64>();
    let mut parts: Vec<String> = Vec::new();
    // Before the world has drawn a frame: one line naming everything it will be measured from.
    if !snap.has_frames {
        let mut ids: Vec<String> = Vec::new();
        let mut frame = false;
        for c in &row.cost {
            match c {
                Cost::Gpu(i) | Cost::Shares(i) | Cost::Cpu(i) | Cost::Memory(i) => ids.extend(i.iter().cloned()),
                Cost::Frame => frame = true,
                _ => {}
            }
        }
        if !ids.is_empty() || frame {
            let mut what = pass_names(reg, &ids);
            if frame {
                what = humanity_core::i18n::clauses(&[&what, t("graphics.cost.frames")]);
            }
            parts.push(tf("graphics.cost.unmeasured", &[("what", &what)]));
        }
    }
    for c in &row.cost {
        let part = match c {
            Cost::Gpu(_) | Cost::Shares(_) | Cost::Cpu(_) | Cost::Memory(_) | Cost::Frame if !snap.has_frames => continue,
            Cost::Gpu(ids) | Cost::Shares(ids) if snap.gpu_timing == GpuTiming::CpuFallback && !ids.iter().any(|i| snap.gpu_measurable(i)) => {
                tf("graphics.cost.unmeasurable", &[("what", &pass_names(reg, ids))])
            }
            Cost::Gpu(ids) => {
                let v = ms(ids);
                if v <= 0.0 {
                    tf("graphics.cost.gpu_idle", &[("what", &pass_names(reg, ids))])
                } else {
                    tf("graphics.cost.gpu", &[("ms", &format!("{v:.2}")), ("what", &pass_names(reg, ids))])
                }
            }
            Cost::Shares(ids) => tf("graphics.cost.shares", &[("what", &pass_names(reg, ids)), ("ms", &format!("{:.2}", ms(ids)))]),
            Cost::Cpu(ids) => tf("graphics.cost.cpu", &[("ms", &format!("{:.2}", ms(ids))), ("what", &pass_names(reg, ids))]),
            Cost::Memory(ids) => tf("graphics.cost.memory", &[("memory", &crate::renderer::bounced_light_detail::mb_words(ms(ids) as u64)), ("what", &pass_names(reg, ids))]),
            Cost::Frame => {
                let f = snap.frame_ms.max(0.001);
                tf("graphics.cost.frame", &[("ms", &format!("{f:.1}")), ("fps", &format!("{:.0}", 1000.0 / f))])
            }
            Cost::Computed => t("graphics.cost.computed").to_string(),
            Cost::Download => t("graphics.cost.download").to_string(),
            Cost::Free(key) => t_dyn(key).to_string(),
        };
        parts.push(part);
    }
    humanity_core::i18n::sentences(&std::iter::once(t("graphics.cost.label")).chain(parts.iter().map(String::as_str)).collect::<Vec<_>>())
}

thread_local! {
    /// The engine's measurements as this frame's page draws them: taken once when the page starts
    /// drawing and let go when it ends (one snapshot a frame, not one a control), so nothing in it
    /// outlives the frame it was taken for.
    static PAGE_SNAPSHOT: std::cell::RefCell<Option<Snapshot>> = const { std::cell::RefCell::new(None) };
}

/// The description under a graphics control: its hint (what you will see differently, by key, with
/// its glossary marks) and its cost on this computer ([`cost_line`]), shown the way the person's
/// hint mode asks (inline, behind a (?), or not at all). Every control on this page is followed by
/// one; `every_graphics_control_states_its_cost` holds it.
pub(crate) fn graphics_hint(ui: &mut egui::Ui, theme: &Theme, mode: crate::gui::HintDisplay, id: &str) {
    use crate::gui::HintDisplay;
    let reg = registry();
    let Some(row) = reg.row(id) else {
        log::warn!("[Graphics] no row for {id} in data/gui/graphics_settings.ron");
        widgets::setting_hint(ui, theme, mode, "");
        return;
    };
    // The page takes one snapshot a frame (`draw_graphics_content`); a description drawn outside it
    // takes its own.
    let cost = PAGE_SNAPSHOT.with(|s| match s.borrow().as_ref() {
        Some(snap) => cost_line(reg, row, snap),
        None => cost_line(reg, row, &frame_costs::snapshot()),
    });
    let hint_key = row.hint_key();
    match mode {
        HintDisplay::Full => {
            let saved = ui.spacing().item_spacing.y;
            ui.spacing_mut().item_spacing.y = theme.spacing_xs;
            widgets::glossary_words(ui, theme, t_marked_dyn(&hint_key), theme.font_size_small, theme.text_muted());
            ui.label(RichText::new(cost).size(theme.font_size_small).color(theme.text_muted()).italics());
            ui.spacing_mut().item_spacing.y = saved;
            ui.add_space(theme.spacing_md);
        }
        _ => widgets::setting_hint(ui, theme, mode, &format!("{}\n\n{}", t_dyn(&hint_key), cost)),
    }
}

/// The key of a window mode's name (`graphics.window_mode_choice.<key>`).
fn window_mode_key(mode: crate::config::WindowMode) -> &'static str {
    use crate::config::WindowMode as W;
    match mode {
        W::Windowed => "windowed",
        W::WindowedFullscreen => "windowed_fullscreen",
        W::BorderlessWindowed => "borderless_windowed",
        W::BorderlessFullscreen => "borderless_fullscreen",
        W::ExclusiveFullscreen => "exclusive_fullscreen",
    }
}

/// The key of a downloadable star catalogue's words (`graphics.star_tier_name.<key>`).
fn star_tier_key(tier: crate::renderer::stars::StarCatalogTier) -> &'static str {
    use crate::renderer::stars::StarCatalogTier as S;
    match tier {
        S::Extended => "extended",
        S::Ultra => "ultra",
    }
}

fn muted(ui: &mut egui::Ui, theme: &Theme, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(theme.text_muted()).size(theme.font_size_small));
}

fn warn(ui: &mut egui::Ui, theme: &Theme, text: impl Into<String>) {
    ui.label(RichText::new(text.into()).color(theme.warning()).size(theme.font_size_small));
}

fn group_label(ui: &mut egui::Ui, theme: &Theme, key: &str) {
    crate::gui::widgets::named_rows::heading(ui, theme, t_dyn(key));
}

/// Settings > Graphics > Light and sky > Bounced light detail (2026-10-20):
/// how finely the room light probes are laid out (`renderer::room_probes_gpu`,
/// the levels in data/gui/bounced_light_detail.json). One row per level with
/// its cap and its video memory, both worked out from the level's numbers;
/// then the graphics card's own memory and a warning when the chosen level
/// would take more than a twentieth of it. Applies live through
/// `engine::room_gi` the next frame.
fn draw_bounced_light_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail as gi;
    group_label(ui, theme, "graphics.bounced_light_detail");
    // A grid, so the four memory figures line up for comparing.
    crate::gui::widgets::fitted_grid("bounced_light_detail_levels", 2, ui).show(ui, |ui| {
        for level in gi::detail_levels() {
            let sel = gi::detail_level(&state.prefs.settings.bounced_light_detail).id == level.id;
            if ui.selectable_label(sel, RichText::new(level.name.as_str()).size(theme.font_size_small)).hint("settings.graphics.bounced_light_level_hint").clicked() && !sel {
                state.prefs.settings.bounced_light_detail = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, level.words());
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "bounced_light_detail");
    let level = gi::detail_level(&state.prefs.settings.bounced_light_detail);
    let (card, warning) = gi::memory_check(level, gi::adapter_memory());
    muted(ui, theme, card);
    if let Some(w) = warning {
        warn(ui, theme, w);
    }
}

/// Settings > Graphics > General > Prepare the 3D world (2026-11-20, engine/world_prep.rs): when the
/// world's renderer, star sky and planet surfaces are built. Each choice says what it means and
/// costs; the one this start used says what it cost on this computer (this start's own times). It
/// applies at the next start.
fn draw_world_prep(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::world_prep_choice::{self as wp, Choice};
    group_label(ui, theme, "graphics.world_prep");
    let this_start = wp::choice();
    let (pages, ready) = wp::measured();
    let secs = |ms: u64| format!("{:.1}", ms as f64 / 1000.0);
    crate::gui::widgets::fitted_grid("world_prep_choices", 2, ui).show(ui, |ui| {
        for c in Choice::ALL {
            let sel = state.prefs.settings.world_prep == c.id();
            let name = t_dyn(&format!("graphics.world_prep_choice.{}", c.id()));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.world_prep_hint").clicked() && !sel {
                state.prefs.settings.world_prep = c.id().to_string();
                state.prefs.settings_dirty = true;
            }
            let words = match (c == this_start, pages, ready) {
                (true, Some(p), Some(r)) => tf("graphics.world_prep_measured", &[("pages", &secs(p)), ("world", &secs(r))]),
                (true, Some(p), None) => tf("graphics.world_prep_measured_pending", &[("pages", &secs(p))]),
                _ => t_dyn(&format!("graphics.world_prep_cost.{}", c.id())).to_string(),
            };
            muted(ui, theme, words);
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "world_prep");
    if state.prefs.settings.world_prep != this_start.id() {
        muted(ui, theme, t("graphics.world_prep_next_start"));
    }
}

/// Effects (2026-12-22, renderer/effect_levels.rs, docs/design/visual-effects.md): how much of every
/// fire, smoke, rain and magic is drawn, a level a line, from data/gui/effect_levels.json.
fn draw_effects(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    group_label(ui, theme, "graphics.effects");
    crate::gui::widgets::fitted_grid("effect_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::effect_levels::levels().iter() {
            let sel = state.prefs.settings.effects == level.id;
            let name = t_dyn(&format!("graphics.effects_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.effects_level_hint").clicked() && !sel {
                state.prefs.settings.effects = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.effects_says.{}", level.id)).to_string());
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "effects");
}

/// Townspeople (2026-12-24, engine/town_life.rs, docs/design/crowd-simulation.md, "One town's day"): how
/// many people a town square holds, a level a line, from data/crowd/town_day.ron. A level somebody wrote
/// into the file themselves shows its own name.
fn draw_townspeople(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let Some(day) = humanity_ship::town_life::told().day else { return };
    group_label(ui, theme, "graphics.townspeople");
    let words = |key: String, or: String| if humanity_core::i18n::has(&key) { t_dyn(&key).to_string() } else { or };
    crate::gui::widgets::fitted_grid("townspeople_levels", 2, ui).show(ui, |ui| {
        for level in &day.levels {
            let sel = state.prefs.settings.townspeople == level.id;
            let name = words(format!("graphics.townspeople_choice.{}", level.id), level.id.clone());
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.townspeople_level_hint").clicked() && !sel {
                state.prefs.settings.townspeople = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, words(format!("graphics.townspeople_says.{}", level.id), String::new()));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "townspeople");
}

/// Single hairs (2026-12-25, engine/single_hairs.rs, docs/design/bodies-from-bones.md): how many whoever stands close
/// gets, a level a line, from data/characters/hair.ron, and what they come to now.
fn draw_single_hairs(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    group_label(ui, theme, "graphics.single_hairs");
    crate::gui::widgets::fitted_grid("single_hairs_levels", 2, ui).show(ui, |ui| {
        for level in humanity_core::hair_recipe::single_levels() {
            let sel = state.prefs.settings.single_hairs == level.id;
            let name = t_dyn(&format!("graphics.single_hairs_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.single_hairs_level_hint").clicked() && !sel {
                state.prefs.settings.single_hairs = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.single_hairs_level.{}", level.id)));
            ui.end_row();
        }
    });
    let (heads, triangles) = state.world.single_hairs;
    if heads > 0 {
        muted(ui, theme, tf("graphics.single_hairs_now", &[("heads", &heads.to_string()), ("triangles", &(triangles / 1000).to_string())]));
    }
    graphics_hint(ui, theme, hint, "single_hairs");
}

/// How smooth bare skin is (2026-12-31, humanity_animation::finer): times the points data/characters/finer.ron adds to a person
/// near you. (Operator, 2026-12-31: "is there only one subsurf level or can i adjust it freely?")
fn draw_skin_smoothness(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if widgets::labeled_slider(ui, theme, t("graphics.skin_smoothness"), &mut state.prefs.settings.skin_smoothness, 0.0..=crate::config::SKIN_SMOOTHNESS_MAX) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "skin_smoothness");
    let points = (state.world.skin_points as f32 * state.prefs.settings.skin_smoothness) as usize;
    if state.prefs.settings.skin_smoothness <= 0.0 {
        muted(ui, theme, t("graphics.skin_smoothness_off"));
    } else if points > 0 {
        muted(ui, theme, tf("graphics.skin_smoothness_now", &[("triangles", &(points * 2 / 1000).to_string())]));
    }
}

/// Look (2026-12-22, renderer/effect_looks.rs): the whole picture as a cartoon, a sketch, by night or by
/// warmth, a line each from data/looks.ron; and the line round what the use key would work on.
fn draw_look(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    group_label(ui, theme, "graphics.look");
    let looks = crate::renderer::effect_looks::all();
    crate::gui::widgets::fitted_grid("looks", 2, ui).show(ui, |ui| {
        for id in std::iter::once("").chain(looks.looks.keys().map(String::as_str)) {
            let sel = state.prefs.settings.look == id;
            let key = if id.is_empty() { "plain" } else { id };
            // One a person added has no words: its own name says it.
            let name = format!("looks.name.{key}");
            let name = if humanity_core::i18n::has(&name) { t_dyn(&name).to_string() } else { id.replace('_', " ") };
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.look_choice_hint").clicked() && !sel {
                state.prefs.settings.look = id.to_string();
                state.prefs.settings_dirty = true;
            }
            let says = format!("looks.says.{key}");
            muted(ui, theme, if humanity_core::i18n::has(&says) { t_dyn(&says).to_string() } else { String::new() });
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "look");
    if widgets::toggle(ui, theme, t("graphics.outlines"), &mut state.prefs.settings.outlines) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "outlines");
}

/// Room light shadows (2026-11-10, renderer/local_shadows.rs, docs/design/local-light-shadows.md): the
/// levels from data/gui/shadow_levels.json, each with what it shadows and its video memory worked out
/// from its own numbers, the card's memory against the chosen level, and what the shadows are doing
/// this frame.
fn draw_local_shadows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::{adapter_memory, mb_words};
    use crate::renderer::local_shadows as ls;
    group_label(ui, theme, "graphics.local_shadows");
    crate::gui::widgets::fitted_grid("local_shadow_levels", 2, ui).show(ui, |ui| {
        for level in ls::levels() {
            let sel = ls::level(&state.prefs.settings.local_shadows).id == level.id;
            let name = t_dyn(&format!("graphics.local_shadows_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.local_shadows_level_hint").clicked() && !sel {
                state.prefs.settings.local_shadows = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            let words = if level.atlas == 0 {
                t("graphics.local_shadows_level_off").to_string()
            } else {
                tf(
                    "graphics.local_shadows_level",
                    &[
                        ("lights", &level.lights.to_string()),
                        ("kept", &level.kept_lights.to_string()),
                        ("face", &level.face.to_string()),
                        ("sun", &format!("{:.1}", level.sun_texel_cm())),
                        ("taps", &level.taps.to_string()),
                        ("memory", &mb_words(level.atlas_bytes())),
                    ],
                )
            };
            muted(ui, theme, words);
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "local_shadows");
    // The card's own memory against the chosen level (the hardware-notice rule): an eighth of it is
    // where the line warns, as the garment textures' does.
    let level = ls::level(&state.prefs.settings.local_shadows);
    if level.atlas > 0 {
        // The share of it the partial casters' transmittance atlas holds (renderer/shadow_transmit.rs).
        muted(ui, theme, tf("graphics.local_shadows_transmit", &[("memory", &mb_words(level.atlas_bytes())), ("transmit", &mb_words(level.transmit_bytes()))]));
        let used = level.atlas_bytes();
        match adapter_memory().and_then(|a| a.dedicated_bytes.filter(|b| *b > 0).map(|b| (a.name.clone(), b))) {
            Some((card, own)) => {
                let share = used as f64 / own as f64 * 100.0;
                muted(
                    ui,
                    theme,
                    tf(
                        "graphics.local_shadows_card",
                        &[("card", &card), ("own", &mb_words(own)), ("used", &mb_words(used)), ("share", &format!("{share:.1}"))],
                    ),
                );
                if used * 8 > own {
                    warn(ui, theme, tf("graphics.local_shadows_card_warn", &[("used", &mb_words(used)), ("own", &mb_words(own))]));
                }
            }
            None => muted(ui, theme, t("graphics.local_shadows_card_unknown")),
        }
    }
    // What the shadows did this frame (the renderer publishes it with the frame costs).
    if let Some(s) = crate::renderer::local_shadows::published_stats() {
        // What the shading carries (shadows rung 1b): at Off the lookups are compiled out, so Off
        // costs the scene pass nothing; for the second or two the other variant takes to build after
        // a change, the line says the shading still holds the lookups.
        if s.lookups_building {
            muted(ui, theme, t("graphics.local_shadows_code_building"));
        } else if s.atlas == 0 && !s.lookups_compiled {
            muted(ui, theme, t("graphics.local_shadows_code_out"));
        }
        if s.atlas > 0 {
            muted(
                ui,
                theme,
                tf(
                    "graphics.local_shadows_now",
                    &[
                        ("shadowed", &s.shadowed.to_string()),
                        ("kept", &s.kept.to_string()),
                        ("lights", &s.lights.to_string()),
                        ("over", &s.over_budget.to_string()),
                        ("views", &s.views.to_string()),
                    ],
                ),
            );
            // Who sends the shadow casters' draws (the hardware-notice rule, 2026-11-13,
            // renderer/shadow_gpu.rs): the graphics card from its own list, or the processor one by one
            // on a card without the features, named.
            use crate::renderer::shadow_gpu::{mask_ids, DrawPath};
            match s.path {
                DrawPath::Gpu => muted(ui, theme, t("graphics.local_shadows_gpu_driven")),
                DrawPath::CpuPinned => muted(ui, theme, t("graphics.local_shadows_gpu_pinned")),
                DrawPath::CpuNoFeature => {
                    let missing: Vec<String> = mask_ids(s.gpu_missing).iter().map(|id| t_dyn(&format!("graphics.local_shadows_feature.{id}")).to_string()).collect();
                    muted(ui, theme, tf("graphics.local_shadows_gpu_missing", &[("missing", &missing.join(t("common.list_separator")))]));
                }
            }
        }
    }
}

/// How far the ship's detail is drawn (2026-12-23, engine/zone_view.rs `detail`): times the distances of
/// data/ship/drums.ron, for the homes on the far plots and their trees; 0 leaves the flat pictures of them
/// alone. The page says the distances the choice comes to.
fn draw_ship_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if widgets::labeled_slider(ui, theme, t("graphics.ship_detail"), &mut state.prefs.settings.ship_detail, 0.0..=crate::config::SHIP_DETAIL_MAX) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "ship_detail");
    if state.prefs.settings.ship_detail <= 0.0 {
        muted(ui, theme, t("graphics.ship_detail_off"));
    } else if let Some(r) = state.world.homes_reach {
        let r = r.times(f64::from(state.prefs.settings.ship_detail));
        let m = |v: f64| format!("{v:.0}");
        muted(ui, theme, tf("graphics.ship_detail_now", &[("homes", &m(r.plain_m)), ("windows", &m(r.whole_m)), ("trees", &m(r.trees_m))]));
    }
}

/// The near shade (2026-12-23, renderer/near_shade.rs, docs/design/near-shade.md): how finely the dark in corners,
/// under things and at their feet is worked out.
fn draw_near_shade(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.near_shade"));
    crate::gui::widgets::fitted_grid("near_shade_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::near_shade::levels() {
            let sel = state.prefs.settings.near_shade == level.id;
            let name = t_dyn(&format!("graphics.near_shade_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.near_shade_level_hint").clicked() && !sel {
                state.prefs.settings.near_shade = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.near_shade_level.{}", level.id)));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "near_shade");
}

/// Surface relief (2026-12-23, renderer/surface_relief.rs, docs/design/surface-relief.md): how finely raised
/// stones, bark and joints are worked out.
fn draw_surface_relief(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.surface_relief"));
    crate::gui::widgets::fitted_grid("surface_relief_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::surface_relief::levels() {
            let sel = state.prefs.settings.surface_relief == level.id;
            let name = t_dyn(&format!("graphics.surface_relief_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.surface_relief_level_hint").clicked() && !sel {
                state.prefs.settings.surface_relief = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.surface_relief_level.{}", level.id)));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "surface_relief");
}

/// The look of the picture (2026-12-23, renderer/picture_look.rs): "natural" and whatever looks the data file has.
/// Photo mode's panel shows the same choice, without `hint`: this page's description and cost.
pub(crate) fn draw_picture_look(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: Option<crate::gui::HintDisplay>) {
    use crate::gui::widgets::Hint;
    use crate::renderer::picture_look::{looks, NATURAL};
    let looks = looks();
    let mut changed = false;
    let s = &mut state.prefs.settings;
    ui.horizontal_wrapped(|ui| {
        for (id, own_name) in std::iter::once((NATURAL, None)).chain(looks.iter().map(|l| (l.id.as_str(), l.name.as_deref()))) {
            let name = own_name.unwrap_or_else(|| t_dyn(&format!("graphics.picture_look_choice.{id}")));
            if ui.selectable_label(s.picture_look == id, RichText::new(name).size(theme.font_size_small)).hint("graphics.picture_look_choice_hint").clicked() {
                (s.picture_look, changed) = (id.to_string(), true);
            }
        }
    });
    if s.picture_look != NATURAL {
        changed |= widgets::with_hint(ui, "graphics.picture_look_strength_hint", |ui| {
            widgets::labeled_slider(ui, theme, t("graphics.picture_look_strength"), &mut s.picture_look_strength, 0.0..=1.0)
        });
    }
    state.prefs.settings_dirty |= changed;
    if let Some(hint) = hint {
        graphics_hint(ui, theme, hint, "picture_look");
    }
}

/// The glass roof over the ship's rings by day (2026-12-25): the rows of `roofs` in data/ship/sunline.ron, read as they stand
/// while this is on the screen, so a row somebody adds in Notepad is here at once.
fn draw_ship_roof(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    use humanity_ship::sunline::Sunline;
    ui.label(RichText::new(t("graphics.ship_roof")).color(theme.text_secondary()).strong());
    match Sunline::load(&humanity_core::storage::data_dir()) {
        Ok(sunline) => {
            ui.horizontal_wrapped(|ui| {
                for roof in sunline.roofs {
                    let sel = state.prefs.settings.ship_roof == roof.id;
                    let name = roof.name.clone().unwrap_or_else(|| t_dyn(&format!("graphics.ship_roof_choice.{}", roof.id)).to_string());
                    if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.ship_roof_choice_hint").clicked() && !sel {
                        state.prefs.settings.ship_roof = roof.id;
                        state.prefs.settings_dirty = true;
                    }
                }
            });
        }
        Err(e) => warn(ui, theme, e),
    }
    graphics_hint(ui, theme, hint, "ship_roof");
}

/// HDR display (2026-12-23, renderer/hdr_display.rs, docs/design/hdr-display.md): what Windows says of the display, and
/// what is done with it. A display in standard range is told what it would take, never left to wonder.
fn draw_hdr_display(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::scene_target::hdr_display::{ask_again, limits, said};
    ask_again(); // the answer is on the screen, so it is kept fresh
    let ((told, aim), l) = (said(), limits());
    let nits = |v: f32| format!("{v:.0}");
    let s = &mut state.prefs.settings;
    let mut changed = widgets::toggle(ui, theme, t("graphics.hdr_display"), &mut s.hdr_display);
    graphics_hint(ui, theme, hint, "hdr_display");
    match (told.hdr, aim) {
        (_, Some(a)) => muted(ui, theme, tf("graphics.hdr_display_on", &[("peak", &nits(a.peak)), ("white", &nits(a.white)), ("times", &format!("{:.1}", a.peak / a.white))])),
        (Some(false), None) => muted(ui, theme, t("graphics.hdr_display_standard")),
        (None, None) => muted(ui, theme, t("graphics.hdr_display_unknown")),
        (Some(true), None) if s.hdr_display => warn(ui, theme, t("graphics.hdr_display_no_room")),
        (Some(true), None) => {}
    }
    if s.hdr_display && told.hdr == Some(true) {
        changed |= widgets::toggle(ui, theme, t("graphics.hdr_from_display"), &mut s.hdr_from_display);
        graphics_hint(ui, theme, hint, "hdr_from_display");
        if !s.hdr_from_display {
            changed |= widgets::labeled_slider(ui, theme, t("graphics.hdr_peak_nits"), &mut s.hdr_peak_nits, l.peak_range.0..=l.peak_range.1);
            graphics_hint(ui, theme, hint, "hdr_peak_nits");
            changed |= widgets::labeled_slider(ui, theme, t("graphics.hdr_white_nits"), &mut s.hdr_white_nits, l.white_range.0..=l.white_range.1);
            graphics_hint(ui, theme, hint, "hdr_white_nits");
        }
    }
    state.prefs.settings_dirty |= changed;
}

/// Depth of field and motion blur (2026-12-23, renderer/camera_blur.rs, docs/design/camera-blur.md): a camera's look,
/// both off until a person chooses otherwise.
fn draw_camera_blur(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    use crate::renderer::camera_blur as blur;
    let mut changed = false;
    let mut choose = |ui: &mut egui::Ui, id: &str, name: &str, choices: &[&str], now: &mut String| {
        crate::gui::widgets::named_rows::heading(ui, theme, name);
        crate::gui::widgets::fitted_grid(id, 2, ui).show(ui, |ui| {
            for choice in choices {
                let words = t_dyn(&format!("graphics.{id}_choice.{choice}"));
                let sel = now.as_str() == *choice;
                if ui.selectable_label(sel, RichText::new(words).size(theme.font_size_small)).hint("graphics.camera_blur_choice_hint").clicked() && !sel {
                    *now = (*choice).to_string();
                    changed = true;
                }
                muted(ui, theme, t_dyn(&format!("graphics.{id}_level.{choice}")));
                ui.end_row();
            }
        });
    };
    let s = &mut state.prefs.settings;
    choose(ui, "depth_of_field", t("graphics.depth_of_field"), blur::FOCUS_CHOICES, &mut s.depth_of_field);
    graphics_hint(ui, theme, hint, "depth_of_field");
    choose(ui, "motion_blur", t("graphics.motion_blur"), blur::MOTION_CHOICES, &mut s.motion_blur);
    graphics_hint(ui, theme, hint, "motion_blur");
    if s.motion_blur != blur::DEFAULT_CHOICE {
        changed |= widgets::labeled_slider(ui, theme, t("graphics.motion_blur_strength"), &mut s.motion_blur_strength, 0.0..=blur::MAX_STRENGTH);
        graphics_hint(ui, theme, hint, "motion_blur_strength");
    }
    state.prefs.settings_dirty |= changed;
    // Photo mode opens over the world, so its button takes you there.
    let key = state.prefs.keybinds.key_words(humanity_core::input::bindings::GameAction::PhotoMode);
    if widgets::Button::secondary(&tf("graphics.photo_mode", &[("key", &key)])).hint("graphics.photo_mode_hint").disabled(!state.world.world_entered).show(ui, theme) {
        state.world.photo.asked = true;
        state.enter_world();
    }
    graphics_hint(ui, theme, hint, "photo_mode");
}

/// Leaves and grass (2026-12-25, renderer/leaves.rs, docs/design/lighting.md section 2.4e): whether light comes through
/// them, whether they shade each other inside a plant, and whether they shine.
fn draw_leaf_light(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    ui.label(RichText::new(t("graphics.leaf_light")).color(theme.text_secondary()).strong());
    crate::gui::widgets::fitted_grid("leaf_light_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::leaves::levels() {
            let sel = state.prefs.settings.leaf_light == level.id;
            let name = t_dyn(&format!("graphics.leaf_light_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.leaf_light_level_hint").clicked() && !sel {
                state.prefs.settings.leaf_light = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.leaf_light_level.{}", level.id)));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "leaf_light");
}

/// The ship's outside (2026-12-26, engine/big_leaves.rs; its petals and its metal, assets/shaders/leaf_film.wgsl and ship_metal.wgsl): how
/// finely it is drawn.
fn draw_outside_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    ui.label(RichText::new(t("graphics.outside_detail")).color(theme.text_secondary()).strong());
    crate::gui::widgets::fitted_grid("outside_detail_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::big_leaves::OUTSIDE_LEVELS {
            let sel = state.prefs.settings.outside_detail == level;
            let name = t_dyn(&format!("graphics.outside_detail_choice.{level}"));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.outside_detail_level_hint").clicked() && !sel {
                state.prefs.settings.outside_detail = level.to_string();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.outside_detail_level.{level}")));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "outside_detail");
}

/// What the whole ship is painted in (2027-01-01, docs/design/ship-looks.md): her bare metal, then every file of data/patterns/ that suits
/// a ship, read anew each second while this is on the screen, so one that somebody makes in Notepad is here at once.
fn draw_ship_paint(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    use humanity_core::patterns::{Pattern, Suits};
    type Listed = std::sync::Arc<Vec<(String, Result<Pattern, String>)>>;
    ui.label(RichText::new(t("graphics.ship_paint")).color(theme.text_secondary()).strong());
    let (now, kept) = (ui.input(|i| i.time), egui::Id::unique("ship_paints_read"));
    let read = ui.data(|d| d.get_temp::<(f64, Listed)>(kept)).filter(|(at, _)| humanity_core::reuse::enabled() && (0.0..1.0).contains(&(now - at)));
    let (_, listed) = read.unwrap_or_else(|| {
        let data = humanity_core::storage::data_dir();
        let all = Pattern::all(&data).into_iter().map(|id| (id.clone(), Pattern::named(&data, &id)));
        // One with a slip in it is listed too, with what is wrong.
        let anew = (now, Listed::new(all.filter(|(_, p)| p.as_ref().map_or(true, |p| p.is_for(Suits::Ship))).collect()));
        ui.data_mut(|d| d.insert_temp(kept, anew.clone()));
        anew
    });
    crate::gui::widgets::fitted_grid("ship_paints", 2, ui).show(ui, |ui| {
        let mut row = |id: &str, name: &str, says: Result<&str, &String>| {
            let sel = state.prefs.settings.ship_paint == id;
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.ship_paint_choice_hint").clicked() && !sel {
                state.prefs.settings.ship_paint = id.to_string();
                state.prefs.settings_dirty = true;
            }
            match says {
                Ok(says) => muted(ui, theme, says),
                Err(wrong) => warn(ui, theme, wrong),
            }
            ui.end_row();
        };
        row("", t("graphics.ship_paint_bare"), Ok(t("graphics.ship_paint_bare_says")));
        for (id, read) in listed.iter() {
            match read {
                Ok(p) => {
                    let name = p.name.as_deref().unwrap_or_else(|| t_dyn(&format!("patterns.name.{id}")));
                    row(id, name, Ok(p.says.as_deref().unwrap_or_else(|| t_dyn(&format!("patterns.says.{id}")))));
                }
                Err(wrong) => row(id, id, Err(wrong)),
            }
        }
    });
    graphics_hint(ui, theme, hint, "ship_paint");
}

/// Water surface (2026-12-23, renderer/clear_water.rs, docs/design/water-rendering.md section 2.7): whether the sea
/// near the eye bends and mirrors what is there.
fn draw_clear_water(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.clear_water"));
    crate::gui::widgets::fitted_grid("clear_water_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::clear_water::levels() {
            let sel = state.prefs.settings.clear_water == level.id;
            let name = t_dyn(&format!("graphics.clear_water_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.clear_water_level_hint").clicked() && !sel {
                state.prefs.settings.clear_water = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.clear_water_level.{}", level.id)));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "clear_water");
}

/// Light in the air (2026-12-23, renderer/lit_air.rs, docs/design/lit-air.md): how finely dust, fog and smoke
/// that hold light are worked out, and how far off.
fn draw_lit_air(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.lit_air"));
    crate::gui::widgets::fitted_grid("lit_air_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::lit_air::levels() {
            let sel = state.prefs.settings.lit_air == level.id;
            let name = t_dyn(&format!("graphics.lit_air_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.lit_air_level_hint").clicked() && !sel {
                state.prefs.settings.lit_air = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            let words = if level.on() {
                tf("graphics.lit_air_level", &[("reach", &format!("{:.0}", level.reach_m)), ("memory", &format!("{:.0} MB", level.bytes() as f64 / 1.0e6))])
            } else {
                t("graphics.lit_air_level_off").to_string()
            };
            muted(ui, theme, words);
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "lit_air");
}

/// Surface marks (2026-12-23, renderer/surface_marks.rs, docs/design/surface-marks.md): how many stains and
/// prints are drawn, and how far off.
fn draw_surface_marks(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::widgets::Hint;
    crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.surface_marks"));
    crate::gui::widgets::fitted_grid("surface_marks_levels", 2, ui).show(ui, |ui| {
        for level in crate::renderer::surface_marks::levels() {
            let sel = state.prefs.settings.surface_marks == level.id;
            let name = t_dyn(&format!("graphics.surface_marks_choice.{}", level.id));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.surface_marks_level_hint").clicked() && !sel {
                state.prefs.settings.surface_marks = level.id.clone();
                state.prefs.settings_dirty = true;
            }
            let words = if level.most == 0 {
                t("graphics.surface_marks_level_off").to_string()
            } else {
                let layers = crate::renderer::surface_marks::LAYERS_ALWAYS + level.art.len();
                tf("graphics.surface_marks_level", &[("most", &level.most.to_string()), ("reach", &format!("{:.0}", level.reach_m)), ("layers", &layers.to_string())])
            };
            muted(ui, theme, words);
            ui.end_row();
        }
    });
    // What the streets have at the level you are on, layer by layer.
    let level = crate::renderer::surface_marks::level(&state.prefs.settings.surface_marks);
    if level.most > 0 {
        let more = level.art.iter().map(|a| t_dyn(&format!("graphics.surface_marks_layer.{}", a.id())).to_string());
        let all: Vec<String> = std::iter::once(t("graphics.surface_marks_layer.always").to_string()).chain(more).collect();
        muted(ui, theme, tf("graphics.surface_marks_streets", &[("layers", &all.join(", "))]));
    }
    graphics_hint(ui, theme, hint, "surface_marks");
}

/// Far gardens (2026-12-21, renderer/plant_impostors.rs, docs/design/plant-impostors.md): on, past the
/// gardens' 3D models their trees and bushes go on as pictures of themselves, lit live, to the far
/// side of the ship's floor; off, a garden there is its soil and beds. A picture's memory is worked
/// out beside it (one a kind of tree or bush and its growth); its time is measured (gpu.impostors).
fn draw_far_gardens(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::mb_words;
    if widgets::toggle(ui, theme, t("graphics.far_gardens"), &mut state.prefs.settings.far_gardens) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "far_gardens");
    if state.prefs.settings.far_gardens {
        let used = crate::renderer::plant_impostors::picture_bytes(1);
        let m = |v: f32| format!("{v:.0}");
        muted(
            ui,
            theme,
            tf(
                "graphics.far_gardens_on",
                &[("used", &mb_words(used)), ("from", &m(humanity_ship::gardens::FAR_M)), ("to", &m(humanity_ship::gardens::PICTURE_M))],
            ),
        );
    } else {
        muted(ui, theme, tf("graphics.far_gardens_off", &[("from", &format!("{:.0}", humanity_ship::gardens::FAR_M))]));
    }
}

/// Frosted plastic (2026-11-13, renderer/film_blur.rs, docs/design/local-light-shadows.md section 10):
/// on, what is behind a fruiting tent's cover is blurred as fogged plastic blurs it (the farther
/// behind, the softer); off, the cover is a plain milky veil over a sharp view. The colour pyramid's
/// memory at this window's size is worked out beside it; its time is measured (gpu.film_blur).
fn draw_film_blur(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::mb_words;
    if widgets::toggle(ui, theme, t("graphics.film_blur"), &mut state.prefs.settings.film_blur) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "film_blur");
    if state.prefs.settings.film_blur {
        // The pyramid at this window's size, in physical pixels (the render's size).
        let px = ui.ctx().content_rect().size() * ui.ctx().pixels_per_point();
        let (w, h) = (px.x.round().max(1.0) as u32, px.y.round().max(1.0) as u32);
        let used = crate::renderer::film_blur::pyramid_bytes(w, h);
        muted(ui, theme, tf("graphics.film_blur_on", &[("used", &mb_words(used)), ("size", &format!("{w} x {h}"))]));
    } else {
        muted(ui, theme, t("graphics.film_blur_off"));
    }
}

/// Render scale (2026-12-23, renderer/render_scale.rs, docs/design/render-scale.md): each level with the pixels it draws
/// for a window of `window` pixels, and a warning where that is too few to be sharp.
fn draw_render_scale(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay, window: (u32, u32)) {
    use crate::renderer::taa::render_scale::{levels, size_at, BLURRY_LINES};
    group_label(ui, theme, "graphics.render_scale");
    let size = |(w, h): (u32, u32)| format!("{w} x {h}");
    let (mut drawn, mut changed) = (window, false);
    crate::gui::widgets::fitted_grid("render_scale_levels", 2, ui).show(ui, |ui| {
        let s = &mut state.prefs.settings;
        for l in levels().iter() {
            let (name, at) = (t_dyn(&format!("graphics.render_scale_choice.{}", l.id)), size_at(window, l.share));
            if ui.selectable_label(s.render_scale == l.id, RichText::new(name).size(theme.font_size_small)).hint("graphics.render_scale_choice_hint").clicked() {
                (s.render_scale, changed) = (l.id.clone(), true);
            }
            muted(ui, theme, tf("graphics.render_scale_says", &[("drawn", &size(at)), ("shown", &size(window))]));
            ui.end_row();
            if s.render_scale == l.id {
                drawn = at;
            }
        }
    });
    state.prefs.settings_dirty |= changed;
    if drawn.1 < BLURRY_LINES && drawn != window {
        warn(ui, theme, tf("graphics.render_scale_blurry", &[("lines", &drawn.1.to_string())]));
    }
    graphics_hint(ui, theme, hint, "render_scale");
}

/// Anti-aliasing (2026-11-13, renderer/taa.rs, docs/design/renderer-roadmap.md section 3.6): the
/// modes with what each changes, the history's video memory at this window's size against the card's
/// own (the hardware-notice rule: compute shaders and float textures every card runs, so no card is
/// refused), the sharpening under Temporal, and why the vendor upscalers are not offered.
fn draw_anti_aliasing(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::{adapter_memory, mb_words};
    use crate::renderer::taa;
    group_label(ui, theme, "graphics.anti_aliasing");
    crate::gui::widgets::fitted_grid("anti_aliasing_modes", 2, ui).show(ui, |ui| {
        for id in taa::MODES {
            let sel = state.prefs.settings.anti_aliasing == *id;
            let name = t_dyn(&format!("graphics.anti_aliasing_choice.{id}"));
            if ui.selectable_label(sel, RichText::new(name).size(theme.font_size_small)).hint("graphics.anti_aliasing_choice_hint").clicked() && !sel {
                state.prefs.settings.anti_aliasing = id.to_string();
                state.prefs.settings_dirty = true;
            }
            muted(ui, theme, t_dyn(&format!("graphics.anti_aliasing_says.{id}")));
            ui.end_row();
        }
    });
    graphics_hint(ui, theme, hint, "anti_aliasing");
    if state.prefs.settings.anti_aliasing == "temporal" {
        // The history at this window's size, in physical pixels.
        let px = ui.ctx().content_rect().size() * ui.ctx().pixels_per_point();
        let (w, h) = (px.x.round().max(1.0) as u32, px.y.round().max(1.0) as u32);
        let used = taa::Taa::history_bytes_at(w, h);
        let size = format!("{w} x {h}");
        match adapter_memory().and_then(|a| a.dedicated_bytes.filter(|b| *b > 0).map(|b| (a.name.clone(), b))) {
            Some((card, own)) => {
                let share = used as f64 / own as f64 * 100.0;
                muted(
                    ui,
                    theme,
                    tf("graphics.anti_aliasing_card", &[("card", &card), ("own", &mb_words(own)), ("used", &mb_words(used)), ("share", &format!("{share:.1}")), ("size", &size)]),
                );
                if used * 8 > own {
                    warn(ui, theme, tf("graphics.anti_aliasing_card_warn", &[("used", &mb_words(used)), ("own", &mb_words(own))]));
                }
            }
            None => muted(ui, theme, tf("graphics.anti_aliasing_memory", &[("used", &mb_words(used)), ("size", &size)])),
        }
        draw_render_scale(ui, theme, state, hint, (w, h));
        if widgets::labeled_slider(ui, theme, t("graphics.sharpening"), &mut state.prefs.settings.sharpening, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "sharpening");
    }
    muted(ui, theme, t("graphics.anti_aliasing_vendor"));
}

pub(crate) fn draw_graphics_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    // The section accent drives every subsection header below, so the whole
    // ladder (section title > subsection > group label) wears one colour.
    let accent = section_accent(SettingsCategory::Graphics, theme);
    // The costs each control's line reads, measured this frame: the expensive inventory (the
    // driver's memory report) is sampled while the page is watched.
    frame_costs::watch();
    PAGE_SNAPSHOT.with(|s| *s.borrow_mut() = Some(frame_costs::snapshot()));
    draw_page(ui, theme, state, hint, accent);
    PAGE_SNAPSHOT.with(|s| *s.borrow_mut() = None);
}

fn draw_page(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay, accent: Color32) {
    widgets::card(ui, theme, |ui| {
        // ── General: universal traits (window, frame pacing, camera) ──
        widgets::subsection_header(ui, theme, accent, t("graphics.section_general"), "");
        // Window presentation mode (v0.454). Default = Windowed fullscreen (maximized, title
        // bar + taskbar still visible). Selecting a mode applies it immediately.
        group_label(ui, theme, "graphics.window_mode");
        ui.horizontal_wrapped(|ui| {
            for mode in crate::config::WindowMode::ALL {
                let selected = state.prefs.settings.window_mode == mode;
                if ui.selectable_label(selected, t_dyn(&format!("graphics.window_mode_choice.{}", window_mode_key(mode)))).hint("settings.graphics.window_mode_choice_hint").clicked() && !selected {
                    state.prefs.settings.window_mode = mode;
                    state.prefs.settings_dirty = true;
                }
            }
        });
        graphics_hint(ui, theme, hint, "window_mode");
        // Graphics presets (v0.1289, data/gui/graphics_presets.json). "Ultra
        // (reference)" is what the probe rig measures and what every
        // performance number in PRIORITIES means by Ultra, so an operator on
        // it sees what the rig sees; "Extreme" is every slider at its limit.
        // The presets' names and notes are the data file's own words.
        group_label(ui, theme, "graphics.presets");
        ui.horizontal_wrapped(|ui| {
            for p in crate::gui::graphics_presets::listed() {
                // The one that stays chosen shows it, and a second press ends it.
                let on = p.kept && state.prefs.settings.best.on;
                if ui.add(egui::Button::new(p.name.as_str()).selected(on)).on_hover_text(p.note.as_str()).clicked() {
                    if on {
                        crate::gui::graphics_presets::end(state);
                    } else {
                        crate::gui::graphics_presets::choose(state, &p);
                    }
                }
            }
        });
        graphics_hint(ui, theme, hint, "presets");
        best::draw_best(ui, theme, state, hint);
        new_packs::draw_new_packs(ui, theme, state, hint);
        if widgets::toggle(ui, theme, t("graphics.vsync"), &mut state.prefs.settings.vsync) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "vsync");
        // Frame-rate caps (v0.1016, operator request: "set background and
        // foreground FPS"). Foreground = window focused; background =
        // alt-tabbed away (e.g. chatting on the website while the game
        // runs). The pacing itself lives in the redraw loop.
        if with_hint(ui, "settings.graphics.fps_foreground_unlimited_hint", |ui| {
            widgets::toggle(ui, theme, t("graphics.fps_foreground_unlimited"), &mut state.prefs.settings.fps_foreground_unlimited)
        }) {
            state.prefs.settings_dirty = true;
        }
        if !state.prefs.settings.fps_foreground_unlimited {
            let mut v = state.prefs.settings.fps_foreground as f32;
            if with_hint(ui, "settings.graphics.fps_foreground_cap_hint", |ui| widgets::labeled_slider(ui, theme, t("graphics.fps_foreground"), &mut v, 10.0..=240.0)) {
                state.prefs.settings.fps_foreground = v.round() as u32;
                state.prefs.settings_dirty = true;
            }
        }
        graphics_hint(ui, theme, hint, "fps_foreground");
        if with_hint(ui, "settings.graphics.fps_background_sync_hint", |ui| {
            widgets::toggle(ui, theme, t("graphics.fps_background_sync"), &mut state.prefs.settings.fps_background_sync)
        }) {
            state.prefs.settings_dirty = true;
        }
        if !state.prefs.settings.fps_background_sync {
            let mut v = state.prefs.settings.fps_background as f32;
            if with_hint(ui, "settings.graphics.fps_background_cap_hint", |ui| widgets::labeled_slider(ui, theme, t("graphics.fps_background"), &mut v, 5.0..=240.0)) {
                state.prefs.settings.fps_background = v.round() as u32;
                state.prefs.settings_dirty = true;
            }
        }
        graphics_hint(ui, theme, hint, "fps_background");
        if widgets::labeled_slider(ui, theme, t("graphics.fov"), &mut state.prefs.settings.fov, 60.0..=120.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "fov");
        if widgets::labeled_slider(ui, theme, t("graphics.render_distance"), &mut state.prefs.settings.render_distance, 50.0..=2000.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "render_distance");
        draw_world_prep(ui, theme, state, hint);

        widgets::subsection_header(ui, theme, accent, t("graphics.section_planets"), t("graphics.section_planets_note"));
        widgets::setting_hint(ui, theme, hint, t("graphics.section_planets_hint"));
        // Procedural fractal surfaces (oceans, continents, polar caps) vs the
        // old flat single-color spheres. Data lives in data/planets/<id>.ron.
        if widgets::toggle(ui, theme, t("graphics.planet_detail"), &mut state.prefs.settings.planet_detail) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_detail");
        if widgets::labeled_slider(ui, theme, t("graphics.planet_lod_px"), &mut state.prefs.settings.planet_lod_px, 4.0..=64.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_lod_px");
        // Ceiling raised 7 -> 9 (2026-07-11) for FTL close approaches; the
        // top levels only trigger when one planet fills the screen (see
        // terrain::planet::MAX_SKY_SUBDIVISION for the face/memory table).
        if widgets::labeled_slider(ui, theme, t("graphics.planet_max_subdiv"), &mut state.prefs.settings.planet_max_subdiv, 0.0..=9.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_max_subdiv");
        widgets::subsection_header(ui, theme, accent, t("graphics.section_ground"), t("graphics.section_ground_note"));
        // Chunked planetary LOD (2026-07-11): quadtree surface patches that
        // follow the camera once a planet fills the screen, replacing the
        // heavy uniform level 8-9 spheres near heightmap planets (Earth).
        if widgets::toggle(ui, theme, t("graphics.planet_chunked"), &mut state.prefs.settings.planet_chunked) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_chunked");
        // Geomorph crossfades (v0.920): LOD swaps dissolve instead of pop.
        if widgets::toggle(ui, theme, t("graphics.terrain_lod_fade"), &mut state.prefs.settings.terrain_lod_fade) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "terrain_lod_fade");
        // Planet LOD knobs (v0.873, operator: "I want to see more real
        // terrain further away from me... add settings for all these
        // variables"). All four apply live next frame.
        if widgets::labeled_slider(ui, theme, t("graphics.terrain_split_px"), &mut state.prefs.settings.terrain_split_px, 2.0..=24.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "terrain_split_px");
        if widgets::labeled_slider(ui, theme, t("graphics.terrain_patch_budget"), &mut state.prefs.settings.terrain_patch_budget, 256.0..=12288.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "terrain_patch_budget");
        if widgets::labeled_slider(ui, theme, t("graphics.terrain_detail_distance"), &mut state.prefs.settings.terrain_detail_distance, 0.5..=3.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "terrain_detail_distance");
        if widgets::labeled_slider(ui, theme, t("graphics.terrain_builds_per_frame"), &mut state.prefs.settings.terrain_builds_per_frame, 6.0..=64.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "terrain_builds_per_frame");
        // ── Detail distances by item type (v0.965, operator: "a settings
        // section dedicated to the LODs of everything organized by type of
        // item") ── every row a live control; categories whose ladder
        // stages have not shipped yet are listed muted rather than given
        // lying sliders (honest-UI rule). Rows and labels come from the
        // LOD category registry (data/vegetation/lod_categories.ron).
        widgets::subsection_header(ui, theme, accent, t("graphics.section_distances"), "");
        widgets::setting_hint(ui, theme, hint, t("graphics.section_distances_hint"));
        // v0.1109 (operator: "sliders or maybe just number selectors so we can
        // go to any value ... then I wouldn't have to ask you to increase the
        // ceiling"): every distance here is a slider PLUS a number box. The
        // slider covers the band worth dragging; the box goes all the way to
        // the engine ceiling. Ceilings live in one place (config::TREE_MODEL_MAX_M
        // and friends) so the box, the saved config and the engine's clamp agree.
        widgets::setting_hint(ui, theme, hint, t("graphics.section_distances_entry_hint"));
        if !VEG_AWAITING_WIRING.is_empty() {
            // Better a blunt notice than a control that quietly does nothing.
            // This block deletes itself the moment the engine reads them; a
            // test fails if it is left standing after that.
            let names: Vec<&str> = VEG_AWAITING_WIRING.iter().map(|(_, label)| *label).collect();
            warn(ui, theme, tf("graphics.not_connected", &[("names", &names.join(t("common.list_separator")))]));
        }
        let tree_label = humanity_core::lod_registry::category("tree").map_or(t("graphics.trees"), |c| c.label.as_str());
        if widgets::labeled_slider_entry(ui, theme, &tf("graphics.tree_model_distance", &[("tree", &tree_label)]), &mut state.prefs.settings.tree_model_distance, 0.0..=400.0, crate::config::TREE_MODEL_MAX_M, 2.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "tree_model_distance");
        if widgets::labeled_slider_entry(ui, theme, &tf("graphics.near_tree_budget", &[("tree", &tree_label)]), &mut state.prefs.settings.near_tree_budget, 32.0..=1024.0, crate::config::NEAR_TREE_BUDGET_MAX, 4.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "near_tree_budget");
        {
            // The honest bit: the budget, not the distance, is what usually
            // ends the model stage, and the engine handles running out
            // GRACEFULLY (it tracks how far models actually reached and hands
            // over to cards exactly there). The triangles are worked out.
            let budget = state.prefs.settings.near_tree_budget.max(1.0);
            let tris_m = budget * 155_000.0 / 1.0e6;
            muted(ui, theme, tf("graphics.near_tree_budget_cost", &[("tris", &format!("{tris_m:.1}"))]));
        }
        if widgets::labeled_slider_entry(ui, theme, &tf("graphics.veg_tree_card_m", &[("tree", &tree_label)]), &mut state.prefs.settings.veg_tree_card_m, 100.0..=3000.0, crate::config::TREE_CARD_MAX_M, 10.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "veg_tree_card_m");
        {
            // THE REQUESTED NUMBER NEXT TO THE REAL ONE (v0.1111). Cards are
            // baked into terrain patches at the 215 m detail level, so this
            // slider can only reveal trees as far as the terrain LOD actually
            // built that level - which depends on 'Terrain sharpness' and
            // 'Terrain patch budget', not on this control. The engine measures
            // the reach every selection; print it.
            let requested = state.prefs.settings.veg_tree_card_m;
            let reach = humanity_terrain::far_trees::measured_card_reach_m();
            if reach.is_finite() {
                let effective = humanity_terrain::far_trees::effective_card_far_m(requested, reach);
                let n = |v: f32| format!("{v:.0}");
                muted(ui, theme, tf("graphics.veg_tree_card_effective", &[("effective", &n(effective)), ("requested", &n(requested)), ("reach", &n(reach))]));
                if effective < requested - 1.0 {
                    warn(ui, theme, tf("graphics.veg_tree_card_too_far", &[("effective", &n(effective)), ("requested", &n(requested))]));
                }
            } else {
                muted(ui, theme, t("graphics.veg_tree_card_unmeasured"));
            }
        }
        draw_far_gardens(ui, theme, state, hint);
        draw_ship_detail(ui, theme, state, hint);
        // TREES, GRASS COVER and GRASS DETAIL are three separate controls
        // (v0.1106). ZERO MEANS OFF on all three (2026-09-18); the number box
        // beside each slider is there so exactly 0 can be TYPED, not just
        // dragged to; the range constants are the same ones the terrain code
        // counts with.
        if widgets::labeled_slider_entry(ui, theme, t("graphics.tree_density"), &mut state.prefs.settings.tree_density, humanity_terrain::planet_chunks::TREE_DENSITY_MIN..=humanity_terrain::planet_chunks::TREE_DENSITY_MAX, humanity_terrain::planet_chunks::TREE_DENSITY_MAX, 0.01) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "tree_density");
        // GRASS DRAW DISTANCE (v0.1109). The operator's headline ask: "I would
        // like to see how the game performs when I extend the grass to render
        // further away." Everything under it is a live estimate rather than a
        // static sentence, because the two costs that matter (instance count
        // and harvest walk) both depend on the COVERAGE slider as well.
        if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_far_m"), &mut state.prefs.settings.grass_far_m, 12.0..=80.0, crate::config::GRASS_FAR_MAX_M, 0.5) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "grass_far_m");
        {
            let far = state.prefs.settings.grass_far_m;
            let cover = state.prefs.settings.grass_density;
            let drawn = grass_drawn_estimate(far, cover);
            let harvest = grass_harvest_estimate(far, cover);
            let walk = grass_harvest_walk_multiple(far);
            let cap = state.prefs.settings.grass_harvest_cap;
            muted(
                ui,
                theme,
                tf(
                    "graphics.grass_far_cost",
                    &[("far", &format!("{far:.0}")), ("drawn", &thousands(drawn)), ("tris", &thousands(drawn * 90.0)), ("harvest", &thousands(harvest)), ("walk", &format!("{walk:.1}"))],
                ),
            );
            if harvest >= cap {
                // The defect class this whole increment is guarding against: a
                // control that looks like it worked. The harvest walks
                // nearest-first and BREAKS at the cap, so the field ends in a
                // hard circle instead of fading.
                warn(ui, theme, tf("graphics.grass_far_over_cap", &[("harvest", &thousands(harvest)), ("cap", &thousands(cap)), ("fits", &format!("{:.0}", grass_far_within_cap(cap, cover)))]));
            }
        }
        if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_harvest_cap"), &mut state.prefs.settings.grass_harvest_cap, 50_000.0..=500_000.0, crate::config::GRASS_HARVEST_CAP_MAX, 500.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "grass_harvest_cap");
        if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_density"), &mut state.prefs.settings.grass_density, humanity_terrain::grass::GRASS_COVER_MIN..=humanity_terrain::grass::GRASS_COVER_MAX, humanity_terrain::grass::GRASS_COVER_MAX, 0.02) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "grass_density");
        if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_detail"), &mut state.prefs.settings.grass_detail, 0.0..=1.0, 1.0, 0.01) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "grass_detail");
        if widgets::labeled_slider(ui, theme, t("graphics.plant_glow"), &mut state.prefs.settings.plant_glow, 0.0..=crate::config::PLANT_GLOW_MAX) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "plant_glow");
        if widgets::labeled_slider(ui, theme, t("graphics.water_detail_depth"), &mut state.prefs.settings.water_detail_depth, 14.0..=20.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "water_detail_depth");
        for cat in humanity_core::lod_registry::categories() {
            if cat.id == "tree" || cat.id == "water" {
                continue; // live sliders above own these
            }
            // v0.971: types whose live controls sit elsewhere say WHERE;
            // types with no shipped stages say so. Nothing is omitted and
            // nothing gets a dead slider (honest-UI rule).
            let line = if cat.controls_note.is_empty() {
                tf("graphics.lod_unshipped", &[("label", &cat.label)])
            } else {
                tf("graphics.lod_note", &[("label", &cat.label), ("note", &cat.controls_note)])
            };
            ui.label(RichText::new(line).color(theme.text_muted()).size(theme.font_size_small).italics());
        }
        // Image (2026-11-13, docs/design/renderer-roadmap.md section 3.6): how the picture is finished.
        widgets::subsection_header(ui, theme, accent, t("graphics.section_image"), "");
        // How bright, and how fast eyes get used to it (2026-12-22, renderer/exposure.rs).
        let stops = crate::renderer::exposure::MAX_STOPS;
        if widgets::labeled_slider(ui, theme, t("graphics.brightness_stops"), &mut state.prefs.settings.brightness_stops, -stops..=stops) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "brightness_stops");
        if widgets::toggle(ui, theme, t("graphics.eyes_adapt_gradually"), &mut state.prefs.settings.eyes_adapt_gradually) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "eyes_adapt_gradually");
        if widgets::toggle(ui, theme, t("graphics.eyes_adapt_colour"), &mut state.prefs.settings.eyes_adapt_colour) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "eyes_adapt_colour");
        if widgets::toggle(ui, theme, t("graphics.night_sight"), &mut state.prefs.settings.night_sight) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "night_sight");
        draw_anti_aliasing(ui, theme, state, hint);
        draw_film_blur(ui, theme, state, hint);
        if widgets::labeled_slider(ui, theme, t("graphics.bloom_strength"), &mut state.prefs.settings.bloom_strength, 0.0..=crate::renderer::bloom::MAX_STRENGTH) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "bloom_strength");
        crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.picture_look"));
        draw_picture_look(ui, theme, state, Some(hint));
        draw_hdr_display(ui, theme, state, hint);
        draw_camera_blur(ui, theme, state, hint);
        super::pictures::draw_pictures(ui, theme, state, hint);
        widgets::subsection_header(ui, theme, accent, t("graphics.section_light"), "");
        draw_ship_roof(ui, theme, state, hint);
        // Lighting passes (v0.907): the three surface-lighting features
        // gained user controls. All apply live next frame.
        if widgets::toggle(ui, theme, t("graphics.sun_shadows"), &mut state.prefs.settings.sun_shadows) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "sun_shadows");
        // Drawn into the shadow atlas, so there is none of it while Room light shadows is off.
        if widgets::toggle(ui, theme, t("graphics.open_sky"), &mut state.prefs.settings.open_sky) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "open_sky");
        let level = crate::renderer::local_shadows::level(&state.prefs.settings.local_shadows);
        if state.prefs.settings.open_sky && level.sky_views == 0 {
            muted(ui, theme, t("graphics.open_sky_needs_shadows"));
        } else if state.prefs.settings.open_sky {
            muted(ui, theme, tf("graphics.open_sky_on", &[("views", &level.sky_views.to_string()), ("reach", &format!("{:.0}", level.sky_extent_m))]));
        }
        draw_local_shadows(ui, theme, state, hint);
        if widgets::toggle(ui, theme, t("graphics.screens_light"), &mut state.prefs.settings.screens_light) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "screens_light");
        // "Many lights at once" (renamed from "Tiled light lists" on 2026-08-25, renderer
        // jargon nobody would search for; the term is kept in the hint for anyone who knows it).
        if widgets::toggle(ui, theme, t("graphics.lights_tiled"), &mut state.prefs.settings.lights_tiled) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "lights_tiled");
        draw_bounced_light_detail(ui, theme, state, hint);
        // Surface reflections (2026-12-22, docs/design/renderer-roadmap.md section 4): its own file.
        reflections::draw_surface_reflections(ui, theme, state, hint);
        // Mirror reflections (2026-11-21, docs/design/mirrors.md): its own file.
        mirrors::draw_mirror_reflections(ui, theme, state, hint);
        if widgets::toggle(ui, theme, t("graphics.surface_finishes"), &mut state.prefs.settings.surface_finishes) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "surface_finishes");
        draw_surface_marks(ui, theme, state, hint);
        draw_near_shade(ui, theme, state, hint);
        draw_surface_relief(ui, theme, state, hint);
        draw_leaf_light(ui, theme, state, hint);
        draw_outside_detail(ui, theme, state, hint);
        draw_ship_paint(ui, theme, state, hint);
        draw_clear_water(ui, theme, state, hint);
        // Real waves (2026-12-23, engine/sea.rs): live; what is drawn and what holds a swimmer change together.
        if widgets::toggle(ui, theme, t("graphics.real_waves"), &mut state.prefs.settings.real_waves) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "real_waves");
        // Clear pipes and tanks (2026-12-24, engine/clear_vessels.rs): the home's tanks are built again with the other wall.
        if widgets::toggle(ui, theme, t("graphics.clear_vessels"), &mut state.prefs.settings.clear_vessels) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "clear_vessels");
        draw_lit_air(ui, theme, state, hint);
        if widgets::labeled_slider(ui, theme, t("graphics.shadow_strength"), &mut state.prefs.settings.shadow_strength, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "shadow_strength");
        if widgets::labeled_slider(ui, theme, t("graphics.aerial_strength"), &mut state.prefs.settings.aerial_strength, 0.0..=2.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "aerial_strength");
        if widgets::labeled_slider(ui, theme, t("graphics.godray_intensity"), &mut state.prefs.settings.godray_intensity, 0.0..=1.5) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "godray_intensity");
        // The Sun's glare (2026-10-21, renderer/sun_disc.rs) is the diffraction of the camera's
        // opening, and how wide it spreads depends on how wide that opening is. It was a dev key
        // only (showcase `sun_aperture_mm`) until the GUI-first rule caught it (2026-10-22).
        if widgets::labeled_slider(ui, theme, t("graphics.sun_aperture_mm"), &mut state.prefs.settings.sun_aperture_mm, 1.0..=100.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "sun_aperture_mm");
        draw_effects(ui, theme, state, hint);
        draw_townspeople(ui, theme, state, hint);
        draw_single_hairs(ui, theme, state, hint);
        draw_skin_smoothness(ui, theme, state, hint);
        draw_look(ui, theme, state, hint);
        // Analytic scattering atmosphere (v0.807): per-pixel single
        // scattering on the planet air shells. Off = the pre-v0.807 fresnel
        // tint, kept forever-dev style as the A/B reference + a safety hatch.
        if widgets::toggle(ui, theme, t("graphics.planet_atmo_scatter"), &mut state.prefs.settings.planet_atmo_scatter) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_atmo_scatter");
        // Animated procedural cloud deck (clouds increment 1): a second
        // translucent shell under the atmosphere, on planets whose RON
        // declares cloud_coverage. Applies live.
        if widgets::toggle(ui, theme, t("graphics.planet_clouds"), &mut state.prefs.settings.planet_clouds) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_clouds");
        // Live weather (v0.874): NASA GIBS MODIS cloud fraction placed on
        // the game sky. Fetcher spawns once per session; the toggle gates
        // both the spawn and per-frame uploads.
        if state.prefs.settings.planet_clouds {
            if widgets::toggle(ui, theme, t("graphics.live_weather"), &mut state.prefs.settings.live_weather) {
                state.prefs.settings_dirty = true;
            }
            graphics_hint(ui, theme, hint, "live_weather");
            // Whose clouds they are and how old, or that none came.
            if state.prefs.settings.live_weather {
                use crate::net::live_weather::{news, News};
                muted(ui, theme, match news() {
                    News::Looking => t("graphics.live_weather_looking").to_string(),
                    News::Nothing => t("graphics.live_weather_nothing").to_string(),
                    News::Newest(days) => tn("graphics.live_weather_newest", days, &[]),
                    News::Old(days) => tn("graphics.live_weather_old", days, &[]),
                });
            }
        }
        // Lightning and thunder in storms (2026-12-23, engine/lightning.rs).
        if widgets::toggle(ui, theme, t("graphics.lightning"), &mut state.prefs.settings.lightning) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "lightning");
        // Cloud quality ladder (clouds increment 3). Applies live: the cloud
        // material is made per (body, quality), so flipping tiers rebuilds
        // it the next frame the deck draws.
        if state.prefs.settings.planet_clouds {
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t("graphics.cloud_quality")).color(theme.text_secondary()));
                for val in crate::renderer::clouds::QUALITIES.iter().copied() {
                    let sel = state.prefs.settings.cloud_quality == val;
                    if ui.selectable_label(sel, RichText::new(t_dyn(&format!("graphics.cloud_quality_choice.{val}"))).size(theme.font_size_small)).hint("settings.graphics.cloud_quality_choice_hint").clicked() && !sel {
                        state.prefs.settings.cloud_quality = val.to_string();
                        state.prefs.settings_dirty = true;
                    }
                }
            });
            graphics_hint(ui, theme, hint, "cloud_quality");
        }
        // Close-range surface detail (v0.816): animated ocean waves + land
        // micro-texture on planets with real imagery. Applies live.
        if widgets::toggle(ui, theme, t("graphics.planet_surface_detail"), &mut state.prefs.settings.planet_surface_detail) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "planet_surface_detail");
        // Underwater clarity (v0.1054). Deliberately a slider rather than a
        // toggle: the operator wants the physical fade AND the ability to keep
        // seeing far underwater for exploration.
        if widgets::labeled_slider(ui, theme, t("graphics.water_clarity"), &mut state.prefs.settings.water_clarity, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "water_clarity");

        // ── Sky / map lines (v0.786, operator sky settings) ──
        ui.add_space(theme.spacing_md);
        group_label(ui, theme, "graphics.sky_lines");
        widgets::setting_hint(ui, theme, hint, t("graphics.sky_lines_hint"));
        ui.horizontal_wrapped(|ui| {
            ui.label(RichText::new(t("graphics.sky_orbit_mode")).color(theme.text_secondary()));
            for val in ["off", "planets", "planets_moons"] {
                let sel = state.prefs.settings.sky_orbit_mode == val;
                if ui.selectable_label(sel, RichText::new(t_dyn(&format!("graphics.sky_orbit_mode_choice.{val}"))).size(theme.font_size_small)).hint("settings.graphics.sky_orbit_choice_hint").clicked() && !sel {
                    state.prefs.settings.sky_orbit_mode = val.to_string();
                    state.prefs.settings_dirty = true;
                }
            }
        });
        graphics_hint(ui, theme, hint, "sky_orbit_mode");
        if widgets::toggle(ui, theme, t("graphics.sky_constellations"), &mut state.prefs.settings.sky_constellations) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "sky_constellations");
        // Milky Way glow (2026-07-10): the baked all-sky texture of real
        // integrated catalog starlight (data/galaxy_glow.png), drawn behind
        // the star points. Both controls apply live.
        if with_hint(ui, "settings.graphics.milkyway_glow_toggle_hint", |ui| {
            widgets::toggle(ui, theme, t("graphics.sky_milkyway_glow"), &mut state.prefs.settings.sky_milkyway_glow)
        }) {
            state.prefs.settings_dirty = true;
        }
        if state.prefs.settings.sky_milkyway_glow {
            if with_hint(ui, "settings.graphics.milkyway_intensity_hint", |ui| {
                widgets::labeled_slider(ui, theme, t("graphics.sky_milkyway_intensity"), &mut state.prefs.settings.sky_milkyway_intensity, 0.0..=2.0)
            }) {
                state.prefs.settings_dirty = true;
            }
        }
        graphics_hint(ui, theme, hint, "sky_milkyway_glow");
        if state.prefs.settings.sky_milkyway_glow {
            // Its texture's memory, worked out: RGBA8 with no mip levels (renderer/stars.rs).
            let ultra = state.prefs.settings.sky_glow_tier == "ultra" && state.world.galaxy_glow_installed.is_some();
            let (w, h): (u64, u64) = if ultra { (16384, 8192) } else { (8192, 4096) };
            muted(ui, theme, tf("graphics.glow_memory", &[("memory", &crate::renderer::bounced_light_detail::mb_words(w * h * 4)), ("width", &w.to_string()), ("height", &h.to_string())]));
        }
        // Glow texture tier (2026-07-11): Standard ships with the app; Ultra
        // is a one-time download fetched exactly like the star catalog tiers
        // below (background thread, progress bar, retry on FAILED). The
        // chooser only offers Ultra once the file is installed; while absent
        // the Download button stands in for it.
        if state.prefs.settings.sky_milkyway_glow {
            ui.add_space(theme.spacing_xs);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(t("graphics.sky_glow_tier")).color(theme.text_secondary()).size(theme.font_size_small));
                let std_sel = state.prefs.settings.sky_glow_tier != "ultra";
                if ui.selectable_label(std_sel, RichText::new(t("graphics.sky_glow_standard")).size(theme.font_size_small)).hint("settings.graphics.glow_standard_hint").clicked() && !std_sel {
                    state.prefs.settings.sky_glow_tier = "standard".to_string();
                    state.prefs.settings_dirty = true;
                }
                match state.world.galaxy_glow_installed {
                    Some(bytes) => {
                        let ultra_sel = state.prefs.settings.sky_glow_tier == "ultra";
                        let words = tf("graphics.sky_glow_ultra_installed", &[("mb", &(bytes / 1_048_576).to_string())]);
                        if ui.selectable_label(ultra_sel, RichText::new(words).size(theme.font_size_small)).hint("settings.graphics.glow_ultra_hint").clicked() && !ultra_sel {
                            state.prefs.settings.sky_glow_tier = "ultra".to_string();
                            state.prefs.settings_dirty = true;
                        }
                    }
                    None => {
                        // Same one-download-at-a-time rule as the catalog
                        // buttons: disabled while ACTIVELY transferring, a
                        // FAILED attempt re-enables (retry replaces the dead
                        // handle in lib.rs).
                        let downloading = state.world.galaxy_glow_dl.as_ref().and_then(|(_, p)| p.lock().ok().map(|g| !g.2.failed())).unwrap_or(false);
                        let words = tf("graphics.sky_glow_download", &[("size", &crate::renderer::bounced_light_detail::mb_words(crate::renderer::stars::GALAXY_GLOW_ULTRA_BYTES))]);
                        if ui.add_enabled(!downloading, egui::Button::new(words)).hint("settings.graphics.glow_download_hint").clicked() {
                            state.world.galaxy_glow_download = Some(true);
                        }
                    }
                }
            });
            if let Some((_, dl)) = &state.world.galaxy_glow_dl {
                if let Ok(g) = dl.lock() {
                    let (done, total, ref status) = *g;
                    if status.failed() {
                        // Render a failure as a plain danger-colored line, NOT white text
                        // on the filled orange progress bar (operator feedback 2026-07-15).
                        ui.label(RichText::new(tf("graphics.sky_glow_failed", &[("status", &status.words().to_lowercase())])).color(theme.danger()).size(theme.font_size_small));
                    } else {
                        let frac = if total > 0 { done as f32 / total as f32 } else { 0.0 };
                        let words = tf("graphics.sky_glow_progress", &[("status", &status.words()), ("done", &(done / 1_048_576).to_string()), ("total", &(total.max(1) / 1_048_576).to_string())]);
                        ui.add(egui::ProgressBar::new(frac).text(words));
                    }
                }
            }
            if state.world.galaxy_glow_installed.is_some() && state.world.galaxy_glow_dl.is_none() && ui.button(t("graphics.sky_glow_remove")).hint("settings.graphics.glow_remove_hint").clicked() {
                state.world.galaxy_glow_remove = true;
            }
            graphics_hint(ui, theme, hint, "sky_glow_tier");
        }
        // Star halos (2026-07-11): soft photographic glow + a faint 4-point
        // diffraction cross on the ~50 brightest stars (mag <= 2), drawn
        // additively over the star points. Applies live.
        if widgets::toggle(ui, theme, t("graphics.sky_star_halos"), &mut state.prefs.settings.sky_star_halos) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "sky_star_halos");
        // Stars beside a sunlit hull or Earth (renderer/sky_frame.rs `beside_light`). Applies live.
        if widgets::labeled_slider(ui, theme, t("graphics.sky_stars_in_light"), &mut state.prefs.settings.sky_stars_in_light, 0.0..=1.0) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "sky_stars_in_light");

        // ── Star catalog (v0.800 rung 2; 2026-07-11 rung 4: 3-tier chooser) ──
        // Standard ships with the app; Extended (ATHYG) and Ultra (Gaia G<14)
        // are one-time downloads from GitHub release assets, dropped beside
        // stars.bin. The loader prefers the biggest installed catalog on the
        // next world entry.
        {
            use crate::renderer::stars::StarCatalogTier;
            ui.add_space(theme.spacing_md);
            group_label(ui, theme, "graphics.star_catalog");
            // Which tier actually renders: mirror of StarCatalog::load's
            // prefer order (biggest installed wins).
            let active = StarCatalogTier::ALL
                .iter()
                .rev()
                .find(|t| state.world.star_catalog_installed[t.index()].is_some())
                .map_or("standard", |t| star_tier_key(*t));
            let active = t_dyn(&format!("graphics.star_tier_name.{active}"));
            ui.label(RichText::new(tf("graphics.star_catalog_active", &[("tier", &active)])).color(theme.text_secondary()).size(theme.font_size_small));
            ui.add_space(theme.spacing_xs);

            // Render-tier CEILING (2026-07-12 dev tooling): caps which catalog
            // actually LOADS, independent of what is downloaded. Applies next
            // world entry. HUMANITY_STAR_TIER overrides this for scripted boots.
            ui.label(RichText::new(t("graphics.star_catalog_tier")).size(theme.font_size_small).color(theme.text_secondary()));
            ui.horizontal_wrapped(|ui| {
                for val in ["auto", "standard", "extended", "ultra"] {
                    let selected = state.prefs.settings.star_catalog_tier == val;
                    if ui.selectable_label(selected, t_dyn(&format!("graphics.star_catalog_tier_choice.{val}"))).hint("settings.graphics.star_catalog_tier_choice_hint").clicked() && !selected {
                        state.prefs.settings.star_catalog_tier = val.to_string();
                        state.prefs.settings_dirty = true;
                    }
                }
            });
            graphics_hint(ui, theme, hint, "star_catalog_tier");

            // Standard tier: always installed, nothing to download or remove.
            muted(ui, theme, t("graphics.star_catalog_standard"));
            ui.add_space(theme.spacing_xs);

            // One download slot: every Download button disables while a
            // transfer is ACTIVELY running; a FAILED attempt re-enables them
            // (the retry click replaces the dead handle in lib.rs).
            let downloading = state.world.star_catalog_dl.as_ref().and_then(|(_, p)| p.lock().ok().map(|g| !g.2.failed())).unwrap_or(false);
            for tier in StarCatalogTier::ALL {
                let key = star_tier_key(tier);
                let name = t_dyn(&format!("graphics.star_tier_name.{key}"));
                let blurb = t_dyn(&format!("graphics.star_tier_blurb.{key}"));
                match state.world.star_catalog_installed[tier.index()] {
                    Some(bytes) => {
                        muted(ui, theme, tf("graphics.star_catalog_installed", &[("tier", &name), ("blurb", &blurb), ("mb", &(bytes / 1_048_576).to_string())]));
                        if ui.button(tf("graphics.star_catalog_remove", &[("tier", &name)])).hint("settings.graphics.star_catalog_remove_hint").clicked() {
                            state.world.star_catalog_remove = Some(tier);
                        }
                    }
                    None => {
                        muted(ui, theme, tf("graphics.star_catalog_offered", &[("tier", &name), ("blurb", &blurb)]));
                        let words = tf("graphics.star_catalog_download", &[("tier", &name), ("size", &crate::renderer::bounced_light_detail::mb_words(tier.download_bytes()))]);
                        if ui.add_enabled(!downloading, egui::Button::new(words)).hint("settings.graphics.star_catalog_download_button_hint").clicked() {
                            state.world.star_catalog_download = Some(tier);
                        }
                    }
                }
                ui.add_space(theme.spacing_xs);
            }
            if let Some((tier, dl)) = &state.world.star_catalog_dl {
                if let Ok(g) = dl.lock() {
                    let (done, total, ref status) = *g;
                    let frac = if total > 0 { done as f32 / total as f32 } else { 0.0 };
                    let name = t_dyn(&format!("graphics.star_tier_name.{}", star_tier_key(*tier)));
                    let words = tf("graphics.star_catalog_progress", &[("tier", &name), ("status", &status.words()), ("done", &(done / 1_048_576).to_string()), ("total", &(total.max(1) / 1_048_576).to_string())]);
                    ui.add(egui::ProgressBar::new(frac).text(words));
                }
            }
            graphics_hint(ui, theme, hint, "star_catalog_download");
            muted(ui, theme, t("graphics.star_catalog_footer"));
        }

        // ── Experimental: default-off features kept for A/B and early access ──
        widgets::subsection_header(ui, theme, accent, t("graphics.section_experimental"), "");
        // Far-tree card sheet (v0.1022, default off since v0.1029): kept
        // for A/B against the upcoming impostor system.
        if widgets::toggle(ui, theme, t("graphics.far_tree_sheet"), &mut state.prefs.settings.far_tree_sheet) {
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "far_tree_sheet");

        // ── Furniture: detail level and model packs (settings/furniture.rs) ──
        furniture::draw_furniture(ui, theme, state, hint, accent);

        // ── Garment textures: the people's clothes and hair (settings/garments.rs) ──
        garments::draw_garment_textures(ui, theme, state, hint, accent);

        // ── Machine labels and Home view ──
        widgets::subsection_header(ui, theme, accent, t("graphics.section_labels"), "");
        group_label(ui, theme, "graphics.machine_labels");
        let mut reach = state.prefs.settings.label_reach;
        with_hint(ui, "settings.graphics.machine_label_dot_hint", |ui| {
            widgets::labeled_slider(ui, theme, t("graphics.machine_label_dot"), &mut reach.dot_m, 2.0..=60.0)
        });
        with_hint(ui, "settings.graphics.machine_label_name_hint", |ui| {
            widgets::labeled_slider(ui, theme, t("graphics.machine_label_name"), &mut reach.name_m, 1.0..=40.0)
        });
        with_hint(ui, "settings.graphics.machine_label_card_hint", |ui| {
            widgets::labeled_slider(ui, theme, t("graphics.machine_label_card"), &mut reach.card_m, 1.0..=30.0)
        });
        if reach != state.prefs.settings.label_reach {
            state.prefs.settings.label_reach = reach;
            state.prefs.settings_dirty = true;
        }
        graphics_hint(ui, theme, hint, "machine_labels");

        ui.add_space(theme.spacing_md);
        group_label(ui, theme, "graphics.home");
        // Construction mode (v0.453): the home roof. Off by default so the sky shows through
        // the open top; on seals it. Also toggled with the R key in-world.
        widgets::toggle(ui, theme, t("graphics.show_roof"), &mut state.world.show_roof);
        graphics_hint(ui, theme, hint, "show_roof");

        // The ship generator's zone view (2026-12-18, engine/zone_view.rs): the generated ship's
        // shell in its zone kinds' flat colours, whole or cut open. Also stepped with Z.
        ui.horizontal_wrapped(|ui| {
            ui.label(t("graphics.zone_view"));
            for v in crate::gui::areas::world::ZoneView::ALL {
                let sel = state.world.zone_view == v;
                if ui.selectable_label(sel, t_dyn(&format!("graphics.zone_view_choice.{}", v.id()))).hint("graphics.zone_view_hint").clicked() {
                    state.world.zone_view = v;
                }
            }
        });
        graphics_hint(ui, theme, hint, "zone_view");
        // The zone view's look (goal 2, 2026-12-18, data/ship/looks.ron): zone colours, or each
        // surface as what it is made of. Also swapped with X.
        ui.horizontal_wrapped(|ui| {
            ui.label(t("graphics.zone_look"));
            for v in crate::gui::areas::world::ZoneLook::ALL {
                let sel = state.world.zone_look == v;
                if ui.selectable_label(sel, t_dyn(&format!("graphics.zone_look_choice.{}", v.id()))).hint("graphics.zone_look_hint").clicked() {
                    state.world.zone_look = v;
                }
            }
        });
        graphics_hint(ui, theme, hint, "zone_look");
    });
}
