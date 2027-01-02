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

use super::levels::{self, Level};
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
    graphics_more(ui, theme, mode, id, |_| {});
}

/// The same, with more to say once it is open, between what the setting changes and what it costs: what each of its
/// levels is, what it holds, what it does this moment.
pub(crate) fn graphics_more(ui: &mut egui::Ui, theme: &Theme, mode: crate::gui::HintDisplay, id: &str, more: impl FnOnce(&mut egui::Ui)) {
    let reg = registry();
    let Some(row) = reg.row(id) else {
        log::warn!("[Graphics] no row for {id} in data/gui/graphics_settings.ron");
        widgets::setting_hint(ui, theme, mode, "");
        return;
    };
    // The page takes one snapshot a frame (`draw_graphics_content`); a description drawn outside it
    // takes its own.
    let costs = |snap: &Snapshot| (cost_line(reg, row, snap), super::row_picture::cost_level(row, snap));
    let (cost, level) = PAGE_SNAPSHOT.with(|s| s.borrow().as_ref().map(costs)).unwrap_or_else(|| costs(&frame_costs::snapshot()));
    let hint_key = row.hint_key();
    let tip = format!("{}\n\n{}", t_dyn(&hint_key), cost);
    widgets::setting_more::show(ui, theme, mode, &tip, level, |ui| {
        widgets::glossary_words(ui, theme, t_marked_dyn(&hint_key), theme.font_size_small, theme.text_secondary());
        more(ui);
        // With every word in sight the page is for reading; the pictures come with the rows somebody opens.
        if mode == crate::gui::HintDisplay::Asked {
            super::row_picture::show(ui, theme, id);
        }
        ui.label(RichText::new(cost).size(theme.font_size_small).color(theme.text_muted()));
    });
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

/// Bounced light detail (2026-10-20, `renderer::room_probes_gpu`, data/gui/bounced_light_detail.json): how finely the
/// room light probes are laid out; each level's cap and video memory, worked out from its numbers, then the graphics
/// card's own memory. A level that would take more than a twentieth of it is warned about in sight.
fn draw_bounced_light_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail as gi;
    let all: Vec<Level> = gi::detail_levels().iter().map(|l| Level::new(&l.id, &l.name, l.words())).collect();
    let now = gi::detail_level(&state.prefs.settings.bounced_light_detail);
    let (card, warning) = gi::memory_check(now, gi::adapter_memory());
    let (name, tip) = (t("graphics.bounced_light_detail"), "settings.graphics.bounced_light_level_hint");
    if let Some(v) = levels::row(ui, theme, hint, "bounced_light_detail", name, tip, &all, &now.id, |ui| muted(ui, theme, card)) {
        state.prefs.settings.bounced_light_detail = v;
        state.prefs.settings_dirty = true;
    }
    if let Some(w) = warning {
        warn(ui, theme, w);
    }
}

/// Prepare the 3D world (2026-11-20, engine/world_prep.rs): when the world's renderer, star sky and planet surfaces
/// are built. Each choice says what it means and costs; the one this start used says what it cost on this computer
/// (this start's own times). It applies at the next start.
fn draw_world_prep(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::gui::world_prep_choice::{self as wp, Choice};
    let this_start = wp::choice();
    let (pages, ready) = wp::measured();
    let secs = |ms: u64| format!("{:.1}", ms as f64 / 1000.0);
    let says = |c: Choice| match (c == this_start, pages, ready) {
        (true, Some(p), Some(r)) => tf("graphics.world_prep_measured", &[("pages", &secs(p)), ("world", &secs(r))]),
        (true, Some(p), None) => tf("graphics.world_prep_measured_pending", &[("pages", &secs(p))]),
        _ => t_dyn(&format!("graphics.world_prep_cost.{}", c.id())).to_string(),
    };
    let all: Vec<Level> = Choice::ALL.into_iter().map(|c| Level::new(c.id(), t_dyn(&format!("graphics.world_prep_choice.{}", c.id())), says(c))).collect();
    let now = state.prefs.settings.world_prep.clone();
    if let Some(v) = levels::row(ui, theme, hint, "world_prep", t("graphics.world_prep"), "graphics.world_prep_hint", &all, &now, |_| {}) {
        state.prefs.settings.world_prep = v;
        state.prefs.settings_dirty = true;
    }
    if now != this_start.id() {
        muted(ui, theme, t("graphics.world_prep_next_start"));
    }
}

/// Effects (2026-12-22, renderer/effect_levels.rs, docs/design/visual-effects.md): how much of every fire, smoke, rain
/// and magic is drawn, from data/gui/effect_levels.json.
fn draw_effects(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.effects_choice.{id}"), &format!("graphics.effects_says.{id}"));
    let all: Vec<Level> = crate::renderer::effect_levels::levels().iter().map(|l| level(&l.id)).collect();
    let now = state.prefs.settings.effects.clone();
    if let Some(v) = levels::row(ui, theme, hint, "effects", t("graphics.effects"), "graphics.effects_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.effects = v;
        state.prefs.settings_dirty = true;
    }
}

/// Townspeople (2026-12-24, engine/town_life.rs, docs/design/crowd-simulation.md, "One town's day"): how many people a
/// town square holds, from data/crowd/town_day.ron. A level somebody wrote into the file themselves shows its own name.
fn draw_townspeople(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let Some(day) = humanity_ship::town_life::told().day else { return };
    let level = |id: &str| Level::by_key(id, &format!("graphics.townspeople_choice.{id}"), &format!("graphics.townspeople_says.{id}"));
    let all: Vec<Level> = day.levels.iter().map(|l| level(&l.id)).collect();
    let now = state.prefs.settings.townspeople.clone();
    if let Some(v) = levels::row(ui, theme, hint, "townspeople", t("graphics.townspeople"), "graphics.townspeople_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.townspeople = v;
        state.prefs.settings_dirty = true;
    }
}

/// Single hairs (2026-12-25, engine/single_hairs.rs, docs/design/bodies-from-bones.md): how many whoever stands close
/// gets, from data/characters/hair.ron, and what they come to now.
fn draw_single_hairs(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.single_hairs_choice.{id}"), &format!("graphics.single_hairs_level.{id}"));
    let all: Vec<Level> = humanity_core::hair_recipe::single_levels().iter().map(|l| level(&l.id)).collect();
    let (heads, triangles) = state.world.single_hairs;
    let now = state.prefs.settings.single_hairs.clone();
    let more = |ui: &mut egui::Ui| {
        if heads > 0 {
            muted(ui, theme, tf("graphics.single_hairs_now", &[("heads", &heads.to_string()), ("triangles", &(triangles / 1000).to_string())]));
        }
    };
    if let Some(v) = levels::row(ui, theme, hint, "single_hairs", t("graphics.single_hairs"), "graphics.single_hairs_level_hint", &all, &now, more) {
        state.prefs.settings.single_hairs = v;
        state.prefs.settings_dirty = true;
    }
}

/// How smooth bare skin is (2026-12-31, humanity_animation::finer): times the points data/characters/finer.ron adds to a person
/// near you. (Operator, 2026-12-31: "is there only one subsurf level or can i adjust it freely?")
fn draw_skin_smoothness(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if widgets::labeled_slider(ui, theme, t("graphics.skin_smoothness"), &mut state.prefs.settings.skin_smoothness, 0.0..=crate::config::SKIN_SMOOTHNESS_MAX) {
        state.prefs.settings_dirty = true;
    }
    graphics_more(ui, theme, hint, "skin_smoothness", |ui| {
        let smooth = state.prefs.settings.skin_smoothness;
        let points = (state.world.skin_points as f32 * smooth) as usize;
        if smooth <= 0.0 {
            muted(ui, theme, t("graphics.skin_smoothness_off"));
        } else if points > 0 {
            muted(ui, theme, tf("graphics.skin_smoothness_now", &[("triangles", &(points * 2 / 1000).to_string())]));
        }
    });
}

/// Look (2026-12-22, renderer/effect_looks.rs): the whole picture as a cartoon, a sketch, by night or by warmth, from
/// data/looks.ron (one a person added says its own name); and the line round what the use key would work on.
fn draw_look(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| {
        let key = if id.is_empty() { "plain" } else { id };
        Level { id: id.to_string(), ..Level::by_key(key, &format!("looks.name.{key}"), &format!("looks.says.{key}")) }
    };
    let all: Vec<Level> = std::iter::once("").chain(crate::renderer::effect_looks::all().looks.keys().map(String::as_str)).map(level).collect();
    let now = state.prefs.settings.look.clone();
    if let Some(v) = levels::row(ui, theme, hint, "look", t("graphics.look"), "graphics.look_choice_hint", &all, &now, |_| {}) {
        state.prefs.settings.look = v;
        state.prefs.settings_dirty = true;
    }
    if widgets::toggle(ui, theme, t("graphics.outlines"), &mut state.prefs.settings.outlines) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "outlines");
}

/// Room light shadows (2026-11-10, renderer/local_shadows.rs, docs/design/local-light-shadows.md): the levels from
/// data/gui/shadow_levels.json, each with what it shadows and its video memory worked out from its own numbers, the
/// card's memory against the chosen level, and what the shadows are doing this frame.
pub(super) fn draw_local_shadows(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::{adapter_memory, mb_words};
    use crate::renderer::local_shadows as ls;
    let says = |level: &ls::ShadowLevel| {
        if level.atlas == 0 {
            return t("graphics.local_shadows_level_off").to_string();
        }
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
    let all: Vec<Level> = ls::levels().iter().map(|l| Level::new(&l.id, t_dyn(&format!("graphics.local_shadows_choice.{}", l.id)), says(l))).collect();
    let level = ls::level(&state.prefs.settings.local_shadows);
    // The card's own memory against the chosen level (the hardware-notice rule): an eighth of it is where the line
    // warns, in sight, as the garment textures' does.
    let used = level.atlas_bytes();
    let card = adapter_memory().and_then(|a| a.dedicated_bytes.filter(|b| *b > 0).map(|b| (a.name.clone(), b)));
    let much = card.as_ref().filter(|(_, own)| level.atlas > 0 && used * 8 > *own).map(|(_, own)| *own);
    let more = |ui: &mut egui::Ui| {
        if level.atlas > 0 {
            // The share of it the partial casters' transmittance atlas holds (renderer/shadow_transmit.rs).
            muted(ui, theme, tf("graphics.local_shadows_transmit", &[("memory", &mb_words(used)), ("transmit", &mb_words(level.transmit_bytes()))]));
            muted(ui, theme, match &card {
                Some((card, own)) => {
                    let share = used as f64 / *own as f64 * 100.0;
                    tf("graphics.local_shadows_card", &[("card", card), ("own", &mb_words(*own)), ("used", &mb_words(used)), ("share", &format!("{share:.1}"))])
                }
                None => t("graphics.local_shadows_card_unknown").to_string(),
            });
        }
        shadows_now(ui, theme);
    };
    if let Some(v) = levels::row(ui, theme, hint, "local_shadows", t("graphics.local_shadows"), "graphics.local_shadows_level_hint", &all, &level.id, more) {
        state.prefs.settings.local_shadows = v;
        state.prefs.settings_dirty = true;
    }
    if let Some(own) = much {
        warn(ui, theme, tf("graphics.local_shadows_card_warn", &[("used", &mb_words(used)), ("own", &mb_words(own))]));
    }
}

/// What the shadows did this frame (the renderer publishes it with the frame costs).
fn shadows_now(ui: &mut egui::Ui, theme: &Theme) {
    use crate::renderer::shadow_gpu::{mask_ids, DrawPath};
    let Some(s) = crate::renderer::local_shadows::published_stats() else { return };
    // What the shading carries (shadows rung 1b): at Off the lookups are compiled out, so Off costs the scene pass
    // nothing; for the second or two the other variant takes to build after a change, the line says the shading still
    // holds the lookups.
    if s.lookups_building {
        muted(ui, theme, t("graphics.local_shadows_code_building"));
    } else if s.atlas == 0 && !s.lookups_compiled {
        muted(ui, theme, t("graphics.local_shadows_code_out"));
    }
    if s.atlas == 0 {
        return;
    }
    let n = |v: u32| v.to_string();
    muted(
        ui,
        theme,
        tf(
            "graphics.local_shadows_now",
            &[("shadowed", &n(s.shadowed)), ("kept", &n(s.kept)), ("lights", &n(s.lights)), ("over", &n(s.over_budget)), ("views", &n(s.views))],
        ),
    );
    // Who sends the shadow casters' draws (the hardware-notice rule, 2026-11-13, renderer/shadow_gpu.rs): the
    // graphics card from its own list, or the processor one by one on a card without the features, named.
    match s.path {
        DrawPath::Gpu => muted(ui, theme, t("graphics.local_shadows_gpu_driven")),
        DrawPath::CpuPinned => muted(ui, theme, t("graphics.local_shadows_gpu_pinned")),
        DrawPath::CpuNoFeature => {
            let missing: Vec<String> = mask_ids(s.gpu_missing).iter().map(|id| t_dyn(&format!("graphics.local_shadows_feature.{id}")).to_string()).collect();
            muted(ui, theme, tf("graphics.local_shadows_gpu_missing", &[("missing", &missing.join(t("common.list_separator")))]));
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
    graphics_more(ui, theme, hint, "ship_detail", |ui| {
        let (detail, reach) = (state.prefs.settings.ship_detail, state.world.homes_reach);
        if detail <= 0.0 {
            muted(ui, theme, t("graphics.ship_detail_off"));
        } else if let Some(r) = reach {
            let r = r.times(f64::from(detail));
            let m = |v: f64| format!("{v:.0}");
            muted(ui, theme, tf("graphics.ship_detail_now", &[("homes", &m(r.plain_m)), ("windows", &m(r.whole_m)), ("trees", &m(r.trees_m))]));
        }
    });
}

/// The near shade (2026-12-23, renderer/near_shade.rs, docs/design/near-shade.md): how finely the dark in corners,
/// under things and at their feet is worked out.
fn draw_near_shade(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.near_shade_choice.{id}"), &format!("graphics.near_shade_level.{id}"));
    let all: Vec<Level> = crate::renderer::near_shade::levels().iter().map(|l| level(&l.id)).collect();
    let now = state.prefs.settings.near_shade.clone();
    if let Some(v) = levels::row(ui, theme, hint, "near_shade", t("graphics.near_shade"), "graphics.near_shade_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.near_shade = v;
        state.prefs.settings_dirty = true;
    }
}

/// Surface relief (2026-12-23, renderer/surface_relief.rs, docs/design/surface-relief.md): how finely raised
/// stones, bark and joints are worked out.
fn draw_surface_relief(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.surface_relief_choice.{id}"), &format!("graphics.surface_relief_level.{id}"));
    let all: Vec<Level> = crate::renderer::surface_relief::levels().iter().map(|l| level(&l.id)).collect();
    let now = state.prefs.settings.surface_relief.clone();
    if let Some(v) = levels::row(ui, theme, hint, "surface_relief", t("graphics.surface_relief"), "graphics.surface_relief_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.surface_relief = v;
        state.prefs.settings_dirty = true;
    }
}

/// The look of the picture (2026-12-23, renderer/picture_look.rs): "natural" and whatever looks the data file has.
/// Photo mode's panel shows the same choice, without `hint`: this page's description and cost.
pub(crate) fn draw_picture_look(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: Option<crate::gui::HintDisplay>) {
    use crate::renderer::picture_look::{looks, NATURAL};
    let level = |id: &str, own: Option<&str>| match own {
        Some(name) => Level::new(id, name, ""),
        None => Level::new(id, t_dyn(&format!("graphics.picture_look_choice.{id}")), ""),
    };
    let all: Vec<Level> = std::iter::once(level(NATURAL, None)).chain(looks().iter().map(|l| level(&l.id, l.name.as_deref()))).collect();
    let now = state.prefs.settings.picture_look.clone();
    let (name, tip) = (t("graphics.picture_look"), "graphics.picture_look_choice_hint");
    let chosen = match hint {
        Some(hint) => levels::row(ui, theme, hint, "picture_look", name, tip, &all, &now, |_| {}),
        None => levels::pick(ui, theme, "picture_look", name, tip, &all, &now),
    };
    let s = &mut state.prefs.settings;
    let mut changed = chosen.is_some();
    if let Some(v) = chosen {
        s.picture_look = v;
    }
    if s.picture_look != NATURAL {
        changed |= widgets::with_hint(ui, "graphics.picture_look_strength_hint", |ui| {
            widgets::labeled_slider(ui, theme, t("graphics.picture_look_strength"), &mut s.picture_look_strength, 0.0..=1.0)
        });
        if let Some(hint) = hint {
            graphics_hint(ui, theme, hint, "picture_look_strength");
        }
    }
    state.prefs.settings_dirty |= changed;
}

/// The glass roof over the ship's rings by day (2026-12-25): the rows of `roofs` in data/ship/sunline.ron, read as they stand
/// while this is on the screen, so a row somebody adds in Notepad is here at once.
fn draw_ship_roof(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let roofs = match humanity_ship::sunline::Sunline::load(&humanity_core::storage::data_dir()) {
        Ok(sunline) => sunline.roofs,
        Err(e) => return warn(ui, theme, e),
    };
    let level = |id: &str, own: Option<String>| match own {
        Some(name) => Level::new(id, name, ""),
        None => Level::new(id, t_dyn(&format!("graphics.ship_roof_choice.{id}")), ""),
    };
    let all: Vec<Level> = roofs.into_iter().map(|r| level(&r.id, r.name)).collect();
    let now = state.prefs.settings.ship_roof.clone();
    if let Some(v) = levels::row(ui, theme, hint, "ship_roof", t("graphics.ship_roof"), "graphics.ship_roof_choice_hint", &all, &now, |_| {}) {
        state.prefs.settings.ship_roof = v;
        state.prefs.settings_dirty = true;
    }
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
    graphics_more(ui, theme, hint, "hdr_display", |ui| match (told.hdr, aim) {
        (_, Some(a)) => muted(ui, theme, tf("graphics.hdr_display_on", &[("peak", &nits(a.peak)), ("white", &nits(a.white)), ("times", &format!("{:.1}", a.peak / a.white))])),
        (Some(false), None) => muted(ui, theme, t("graphics.hdr_display_standard")),
        (None, None) => muted(ui, theme, t("graphics.hdr_display_unknown")),
        (Some(true), None) => {}
    });
    if s.hdr_display && told.hdr == Some(true) {
        if aim.is_none() {
            warn(ui, theme, t("graphics.hdr_display_no_room"));
        }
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
    use crate::renderer::camera_blur as blur;
    let level = |id: &str, l: &str| Level::by_key(l, &format!("graphics.{id}_choice.{l}"), &format!("graphics.{id}_level.{l}"));
    let tip = "graphics.camera_blur_choice_hint";
    let s = &mut state.prefs.settings;
    let all: Vec<Level> = blur::FOCUS_CHOICES.iter().map(|l| level("depth_of_field", l)).collect();
    let mut changed = false;
    if let Some(v) = levels::row(ui, theme, hint, "depth_of_field", t("graphics.depth_of_field"), tip, &all, &s.depth_of_field, |_| {}) {
        (s.depth_of_field, changed) = (v, true);
    }
    let all: Vec<Level> = blur::MOTION_CHOICES.iter().map(|l| level("motion_blur", l)).collect();
    if let Some(v) = levels::row(ui, theme, hint, "motion_blur", t("graphics.motion_blur"), tip, &all, &s.motion_blur, |_| {}) {
        (s.motion_blur, changed) = (v, true);
    }
    if s.motion_blur != blur::DEFAULT_CHOICE {
        changed |= widgets::labeled_slider(ui, theme, t("graphics.motion_blur_strength"), &mut s.motion_blur_strength, 0.0..=blur::MAX_STRENGTH);
        graphics_hint(ui, theme, hint, "motion_blur_strength");
    }
    state.prefs.settings_dirty |= changed;
    // Photo mode opens over the world, so its button takes you there.
    let key = state.prefs.keybinds.key_words(humanity_core::input::bindings::GameAction::PhotoMode);
    widgets::settings_row(ui, theme, t("controls.action.photo_mode"), |ui| {
        if widgets::Button::secondary(&tf("graphics.photo_mode", &[("key", &key)])).hint("graphics.photo_mode_hint").disabled(!state.world.world_entered).show(ui, theme) {
            state.world.photo.asked = true;
            state.enter_world();
        }
    });
    graphics_hint(ui, theme, hint, "photo_mode");
}

/// Leaves and grass (2026-12-25, renderer/leaves.rs, docs/design/lighting.md section 2.4e): whether light comes through
/// them, whether they shade each other inside a plant, and whether they shine.
fn draw_leaf_light(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.leaf_light_choice.{id}"), &format!("graphics.leaf_light_level.{id}"));
    let all: Vec<Level> = crate::renderer::leaves::levels().iter().map(|l| level(&l.id)).collect();
    let now = state.prefs.settings.leaf_light.clone();
    if let Some(v) = levels::row(ui, theme, hint, "leaf_light", t("graphics.leaf_light"), "graphics.leaf_light_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.leaf_light = v;
        state.prefs.settings_dirty = true;
    }
}

/// The ship's outside (2026-12-26, engine/big_leaves.rs; its petals and its metal, assets/shaders/leaf_film.wgsl and ship_metal.wgsl): how
/// finely it is drawn.
fn draw_outside_detail(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.outside_detail_choice.{id}"), &format!("graphics.outside_detail_level.{id}"));
    let all: Vec<Level> = crate::renderer::big_leaves::OUTSIDE_LEVELS.into_iter().map(level).collect();
    let now = state.prefs.settings.outside_detail.clone();
    if let Some(v) = levels::row(ui, theme, hint, "outside_detail", t("graphics.outside_detail"), "graphics.outside_detail_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.outside_detail = v;
        state.prefs.settings_dirty = true;
    }
}

/// What the whole ship is painted in (2027-01-01, docs/design/ship-looks.md): her bare metal, then every file of data/patterns/ that suits
/// a ship, read anew each second while this is on the screen, so one that somebody makes in Notepad is here at once.
fn draw_ship_paint(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use humanity_core::patterns::{Pattern, Suits};
    type Listed = std::sync::Arc<Vec<Level>>;
    let (now, kept) = (ui.input(|i| i.time), egui::Id::unique("ship_paints_read"));
    let read = ui.data(|d| d.get_temp::<(f64, Listed)>(kept)).filter(|(at, _)| humanity_core::reuse::enabled() && (0.0..1.0).contains(&(now - at)));
    let (_, all) = read.unwrap_or_else(|| {
        let data = humanity_core::storage::data_dir();
        let mut all = vec![Level::new("", t("graphics.ship_paint_bare"), t("graphics.ship_paint_bare_says"))];
        for id in Pattern::all(&data) {
            match Pattern::named(&data, &id) {
                Ok(p) if !p.is_for(Suits::Ship) => {}
                Ok(p) => {
                    let named = Level::by_key(&id, &format!("patterns.name.{id}"), &format!("patterns.says.{id}"));
                    all.push(Level { name: p.name.unwrap_or(named.name), says: p.says.unwrap_or(named.says), ..Level::new(id, "", "") });
                }
                // One with a slip in it is listed too, with what is wrong.
                Err(wrong) => all.push(Level::new(id.clone(), id, wrong)),
            }
        }
        let anew = (now, Listed::new(all));
        ui.data_mut(|d| d.insert_temp(kept, anew.clone()));
        anew
    });
    let paint = state.prefs.settings.ship_paint.clone();
    if let Some(v) = levels::row(ui, theme, hint, "ship_paint", t("graphics.ship_paint"), "graphics.ship_paint_choice_hint", &all, &paint, |_| {}) {
        state.prefs.settings.ship_paint = v;
        state.prefs.settings_dirty = true;
    }
}

/// Water surface (2026-12-23, renderer/clear_water.rs, docs/design/water-rendering.md section 2.7): whether the sea
/// near the eye bends and mirrors what is there.
pub(super) fn draw_clear_water(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let level = |id: &str| Level::by_key(id, &format!("graphics.clear_water_choice.{id}"), &format!("graphics.clear_water_level.{id}"));
    let all: Vec<Level> = crate::renderer::clear_water::levels().iter().map(|l| level(&l.id)).collect();
    let now = state.prefs.settings.clear_water.clone();
    if let Some(v) = levels::row(ui, theme, hint, "clear_water", t("graphics.clear_water"), "graphics.clear_water_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.clear_water = v;
        state.prefs.settings_dirty = true;
    }
}

/// Light in the air (2026-12-23, renderer/lit_air.rs, docs/design/lit-air.md): how finely dust, fog and smoke
/// that hold light are worked out, and how far off.
fn draw_lit_air(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let says = |l: &crate::renderer::lit_air::AirLevel| {
        if l.on() {
            tf("graphics.lit_air_level", &[("reach", &format!("{:.0}", l.reach_m)), ("memory", &format!("{:.0} MB", l.bytes() as f64 / 1.0e6))])
        } else {
            t("graphics.lit_air_level_off").to_string()
        }
    };
    let all: Vec<Level> =
        crate::renderer::lit_air::levels().iter().map(|l| Level::new(&l.id, t_dyn(&format!("graphics.lit_air_choice.{}", l.id)), says(l))).collect();
    let now = state.prefs.settings.lit_air.clone();
    if let Some(v) = levels::row(ui, theme, hint, "lit_air", t("graphics.lit_air"), "graphics.lit_air_level_hint", &all, &now, |_| {}) {
        state.prefs.settings.lit_air = v;
        state.prefs.settings_dirty = true;
    }
}

/// Surface marks (2026-12-23, renderer/surface_marks.rs, docs/design/surface-marks.md): how many stains and
/// prints are drawn, and how far off.
fn draw_surface_marks(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::surface_marks as marks;
    let says = |level: &marks::MarksLevel| {
        if level.most == 0 {
            return t("graphics.surface_marks_level_off").to_string();
        }
        let layers = marks::LAYERS_ALWAYS + level.art.len();
        tf("graphics.surface_marks_level", &[("most", &level.most.to_string()), ("reach", &format!("{:.0}", level.reach_m)), ("layers", &layers.to_string())])
    };
    let all: Vec<Level> = marks::levels().iter().map(|l| Level::new(&l.id, t_dyn(&format!("graphics.surface_marks_choice.{}", l.id)), says(l))).collect();
    let now = state.prefs.settings.surface_marks.clone();
    let more = |ui: &mut egui::Ui| {
        // What the streets have at the level you are on, layer by layer.
        let level = marks::level(&now);
        if level.most > 0 {
            let more = level.art.iter().map(|a| t_dyn(&format!("graphics.surface_marks_layer.{}", a.id())).to_string());
            let all: Vec<String> = std::iter::once(t("graphics.surface_marks_layer.always").to_string()).chain(more).collect();
            muted(ui, theme, tf("graphics.surface_marks_streets", &[("layers", &all.join(", "))]));
        }
    };
    if let Some(v) = levels::row(ui, theme, hint, "surface_marks", t("graphics.surface_marks"), "graphics.surface_marks_level_hint", &all, &now, more) {
        state.prefs.settings.surface_marks = v;
        state.prefs.settings_dirty = true;
    }
}

/// Far gardens (2026-12-21, renderer/plant_impostors.rs, docs/design/plant-impostors.md): on, past the
/// gardens' 3D models their trees and bushes go on as pictures of themselves, lit live, to the far
/// side of the ship's floor; off, a garden there is its soil and beds. A picture's memory is worked
/// out beside it (one a kind of tree or bush and its growth); its time is measured (gpu.impostors).
fn draw_far_gardens(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::mb_words;
    use humanity_ship::gardens::{FAR_M, PICTURE_M};
    if widgets::toggle(ui, theme, t("graphics.far_gardens"), &mut state.prefs.settings.far_gardens) {
        state.prefs.settings_dirty = true;
    }
    graphics_more(ui, theme, hint, "far_gardens", |ui| {
        let m = |v: f32| format!("{v:.0}");
        muted(ui, theme, if state.prefs.settings.far_gardens {
            let used = crate::renderer::plant_impostors::picture_bytes(1);
            tf("graphics.far_gardens_on", &[("used", &mb_words(used)), ("from", &m(FAR_M)), ("to", &m(PICTURE_M))])
        } else {
            tf("graphics.far_gardens_off", &[("from", &m(FAR_M))])
        });
    });
}

/// This window's size in the screen's own dots: what the world is drawn at.
fn window_dots(ui: &egui::Ui) -> (u32, u32) {
    let px = ui.ctx().content_rect().size() * ui.ctx().pixels_per_point();
    (px.x.round().max(1.0) as u32, px.y.round().max(1.0) as u32)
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
    graphics_more(ui, theme, hint, "film_blur", |ui| {
        let (w, h) = window_dots(ui);
        muted(ui, theme, if state.prefs.settings.film_blur {
            let used = crate::renderer::film_blur::pyramid_bytes(w, h);
            tf("graphics.film_blur_on", &[("used", &mb_words(used)), ("size", &format!("{w} x {h}"))])
        } else {
            t("graphics.film_blur_off").to_string()
        });
    });
}

/// Render scale (2026-12-23, renderer/render_scale.rs, docs/design/render-scale.md): each level with the pixels it draws
/// for a window of `window` pixels, and a warning where that is too few to be sharp.
fn draw_render_scale(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay, window: (u32, u32)) {
    use crate::renderer::taa::render_scale::{self as scale, size_at, BLURRY_LINES};
    let size = |(w, h): (u32, u32)| format!("{w} x {h}");
    let says = |share: f32| tf("graphics.render_scale_says", &[("drawn", &size(size_at(window, share))), ("shown", &size(window))]);
    let steps = scale::levels();
    let all: Vec<Level> = steps.iter().map(|l| Level::new(&l.id, t_dyn(&format!("graphics.render_scale_choice.{}", l.id)), says(l.share))).collect();
    let now = state.prefs.settings.render_scale.clone();
    if let Some(v) = levels::row(ui, theme, hint, "render_scale", t("graphics.render_scale"), "graphics.render_scale_choice_hint", &all, &now, |_| {}) {
        state.prefs.settings.render_scale = v;
        state.prefs.settings_dirty = true;
    }
    let drawn = steps.iter().find(|l| l.id == now).map_or(window, |l| size_at(window, l.share));
    if drawn.1 < BLURRY_LINES && drawn != window {
        warn(ui, theme, tf("graphics.render_scale_blurry", &[("lines", &drawn.1.to_string())]));
    }
}

/// Anti-aliasing (2026-11-13, renderer/taa.rs, docs/design/renderer-roadmap.md section 3.6): the
/// modes with what each changes, the history's video memory at this window's size against the card's
/// own (the hardware-notice rule: compute shaders and float textures every card runs, so no card is
/// refused), and why the vendor upscalers are not offered.
pub(super) fn draw_anti_aliasing(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    use crate::renderer::bounced_light_detail::{adapter_memory, mb_words};
    use crate::renderer::taa;
    let level = |id: &str| Level::by_key(id, &format!("graphics.anti_aliasing_choice.{id}"), &format!("graphics.anti_aliasing_says.{id}"));
    let all: Vec<Level> = taa::MODES.iter().map(|id| level(id)).collect();
    let now = state.prefs.settings.anti_aliasing.clone();
    let (w, h) = window_dots(ui);
    let used = taa::Taa::history_bytes_at(w, h);
    let card = adapter_memory().and_then(|a| a.dedicated_bytes.filter(|b| *b > 0).map(|b| (a.name.clone(), b)));
    let more = |ui: &mut egui::Ui| {
        if now == "temporal" {
            muted(ui, theme, match &card {
                Some((card, own)) => {
                    let share = used as f64 / *own as f64 * 100.0;
                    tf("graphics.anti_aliasing_card", &[("card", card), ("own", &mb_words(*own)), ("used", &mb_words(used)), ("share", &format!("{share:.1}")), ("size", &format!("{w} x {h}"))])
                }
                None => tf("graphics.anti_aliasing_memory", &[("used", &mb_words(used)), ("size", &format!("{w} x {h}"))]),
            });
        }
        muted(ui, theme, t("graphics.anti_aliasing_vendor"));
    };
    if let Some(v) = levels::row(ui, theme, hint, "anti_aliasing", t("graphics.anti_aliasing"), "graphics.anti_aliasing_choice_hint", &all, &now, more) {
        state.prefs.settings.anti_aliasing = v;
        state.prefs.settings_dirty = true;
    }
    if let Some((_, own)) = card.filter(|(_, own)| now == "temporal" && used * 8 > *own) {
        warn(ui, theme, tf("graphics.anti_aliasing_card_warn", &[("used", &mb_words(used)), ("own", &mb_words(own))]));
    }
}

/// What goes with the temporal way of smoothing edges: how many pixels are drawn, and how sharp they are made again.
fn draw_scale_and_sharpening(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if state.prefs.settings.anti_aliasing != "temporal" {
        return;
    }
    let window = window_dots(ui);
    draw_render_scale(ui, theme, state, hint, window);
    if widgets::labeled_slider(ui, theme, t("graphics.sharpening"), &mut state.prefs.settings.sharpening, 0.0..=1.0) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "sharpening");
}

pub(crate) fn draw_graphics_content(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let hint = state.prefs.settings.hint_display;
    // The costs each control's line reads, measured this frame: the expensive inventory (the
    // driver's memory report) is sampled while the page is watched.
    frame_costs::watch();
    PAGE_SNAPSHOT.with(|s| *s.borrow_mut() = Some(frame_costs::snapshot()));
    super::row_picture::page(state, |state| draw_page(ui, theme, state, hint));
    PAGE_SNAPSHOT.with(|s| *s.borrow_mut() = None);
}

/// One choice, the everyday settings beside a live picture, and every other setting in groups that open.
fn draw_page(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if !choice::draw_choice(ui, theme, state) {
        return;
    }
    best::draw_best(ui, theme, state, hint);
    ui.add_space(theme.spacing_lg);
    everyday::draw(ui, theme, state, hint);
    ui.add_space(theme.spacing_lg);
    widgets::named_rows::heading(ui, theme, t("graphics.every_setting"));
    ui.add_space(theme.spacing_xs);
    group(ui, theme, state, "picture", |ui, state| group_picture(ui, theme, state, hint));
    group(ui, theme, state, "light", |ui, state| group_light(ui, theme, state, hint));
    group(ui, theme, state, "plants", |ui, state| group_plants(ui, theme, state, hint));
    group(ui, theme, state, "water", |ui, state| group_water(ui, theme, state, hint));
    group(ui, theme, state, "things", |ui, state| group_things(ui, theme, state, hint));
    group(ui, theme, state, "people", |ui, state| group_people(ui, theme, state, hint));
    group(ui, theme, state, "ground", |ui, state| group_ground(ui, theme, state, hint));
    group(ui, theme, state, "sky", |ui, state| group_sky(ui, theme, state, hint));
    group(ui, theme, state, "window", |ui, state| group_window(ui, theme, state, hint));
    group(ui, theme, state, "building", |ui, state| group_building(ui, theme, state, hint));
}

/// A group of settings that opens, by its key in `graphics.group`.
fn group(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, id: &'static str, draw: impl FnOnce(&mut egui::Ui, &mut GuiState)) {
    let (name, says) = (t_dyn(&format!("graphics.group.{id}")), t_dyn(&format!("graphics.group_says.{id}")));
    // Lent out while the rows are drawn: they have the rest of the state to themselves.
    let mut open = std::mem::take(&mut state.prefs.settings.folds);
    widgets::fold::show(ui, theme, &mut open, id, name, says, |ui| draw(ui, state));
    state.prefs.settings.folds.append(&mut open);
}

/// The picture: its brightness is among the everyday settings (everyday.rs), with how its edges are smoothed.
fn group_picture(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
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
    draw_scale_and_sharpening(ui, theme, state, hint);
    if widgets::labeled_slider(ui, theme, t("graphics.bloom_strength"), &mut state.prefs.settings.bloom_strength, 0.0..=crate::renderer::bloom::MAX_STRENGTH) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "bloom_strength");
    draw_picture_look(ui, theme, state, Some(hint));
    draw_look(ui, theme, state, hint);
    draw_camera_blur(ui, theme, state, hint);
    draw_film_blur(ui, theme, state, hint);
    super::pictures::draw_pictures(ui, theme, state, hint);
}

/// Light and shadows, but for the room light shadows (everyday.rs).
fn group_light(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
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
    graphics_more(ui, theme, hint, "open_sky", |ui| {
        let level = crate::renderer::local_shadows::level(&state.prefs.settings.local_shadows);
        if state.prefs.settings.open_sky && level.sky_views > 0 {
            muted(ui, theme, tf("graphics.open_sky_on", &[("views", &level.sky_views.to_string()), ("reach", &format!("{:.0}", level.sky_extent_m))]));
        }
    });
    if state.prefs.settings.open_sky && crate::renderer::local_shadows::level(&state.prefs.settings.local_shadows).sky_views == 0 {
        muted(ui, theme, t("graphics.open_sky_needs_shadows"));
    }
    if widgets::labeled_slider(ui, theme, t("graphics.shadow_strength"), &mut state.prefs.settings.shadow_strength, 0.0..=1.0) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "shadow_strength");
    draw_near_shade(ui, theme, state, hint);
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
    draw_lit_air(ui, theme, state, hint);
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
    draw_ship_roof(ui, theme, state, hint);
}

/// How far the far trees were asked for, how far the ground can show them, and how far they come, in metres.
fn tree_cards(state: &GuiState) -> (f32, f32, f32) {
    let requested = state.prefs.settings.veg_tree_card_m;
    let reach = humanity_terrain::far_trees::measured_card_reach_m();
    (requested, reach, humanity_terrain::far_trees::effective_card_far_m(requested, reach))
}

/// Plants and grass, but for how much grass there is (everyday.rs).
fn group_plants(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    draw_leaf_light(ui, theme, state, hint);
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
    // The honest bit: the budget, not the distance, is what usually ends the model stage, and the engine handles
    // running out gracefully (it tracks how far models actually reached and hands over to cards exactly there).
    graphics_more(ui, theme, hint, "near_tree_budget", |ui| {
        let tris_m = state.prefs.settings.near_tree_budget.max(1.0) * 155_000.0 / 1.0e6;
        muted(ui, theme, tf("graphics.near_tree_budget_cost", &[("tris", &format!("{tris_m:.1}"))]));
    });
    if widgets::labeled_slider_entry(ui, theme, &tf("graphics.veg_tree_card_m", &[("tree", &tree_label)]), &mut state.prefs.settings.veg_tree_card_m, 100.0..=3000.0, crate::config::TREE_CARD_MAX_M, 10.0) {
        state.prefs.settings_dirty = true;
    }
    // THE REQUESTED NUMBER NEXT TO THE REAL ONE (v0.1111). Cards are baked into terrain patches at the 215 m detail level,
    // so this slider can only reveal trees as far as the terrain LOD actually built that level, which depends on 'Terrain
    // sharpness' and 'Terrain patch budget', not on this control. The engine measures the reach every selection.
    graphics_more(ui, theme, hint, "veg_tree_card_m", |ui| {
        let (requested, reach, effective) = tree_cards(state);
        let n = |v: f32| format!("{v:.0}");
        muted(ui, theme, if reach.is_finite() {
            tf("graphics.veg_tree_card_effective", &[("effective", &n(effective)), ("requested", &n(requested)), ("reach", &n(reach))])
        } else {
            t("graphics.veg_tree_card_unmeasured").to_string()
        });
    });
    let (requested, reach, effective) = tree_cards(state);
    if reach.is_finite() && effective < requested - 1.0 {
        warn(ui, theme, tf("graphics.veg_tree_card_too_far", &[("effective", &format!("{effective:.0}")), ("requested", &format!("{requested:.0}"))]));
    }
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
    graphics_more(ui, theme, hint, "grass_far_m", |ui| {
        let (far, cover) = (state.prefs.settings.grass_far_m, state.prefs.settings.grass_density);
        let harvest = grass_harvest_estimate(far, cover);
        let (drawn, walk) = (grass_drawn_estimate(far, cover), grass_harvest_walk_multiple(far));
        let parts = [
            ("far", &format!("{far:.0}") as &dyn std::fmt::Display),
            ("drawn", &thousands(drawn)),
            ("tris", &thousands(drawn * 90.0)),
            ("harvest", &thousands(harvest)),
            ("walk", &format!("{walk:.1}")),
        ];
        muted(ui, theme, tf("graphics.grass_far_cost", &parts));
    });
    let (far, cover, cap) = (state.prefs.settings.grass_far_m, state.prefs.settings.grass_density, state.prefs.settings.grass_harvest_cap);
    let harvest = grass_harvest_estimate(far, cover);
    if harvest >= cap {
        // The defect class this whole increment is guarding against: a control that looks like it worked. The harvest
        // walks nearest-first and BREAKS at the cap, so the field ends in a hard circle instead of fading.
        warn(ui, theme, tf("graphics.grass_far_over_cap", &[("harvest", &thousands(harvest)), ("cap", &thousands(cap)), ("fits", &format!("{:.0}", grass_far_within_cap(cap, cover)))]));
    }
    if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_harvest_cap"), &mut state.prefs.settings.grass_harvest_cap, 50_000.0..=500_000.0, crate::config::GRASS_HARVEST_CAP_MAX, 500.0) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "grass_harvest_cap");
    if widgets::labeled_slider_entry(ui, theme, t("graphics.grass_detail"), &mut state.prefs.settings.grass_detail, 0.0..=1.0, 1.0, 0.01) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "grass_detail");
    if widgets::labeled_slider(ui, theme, t("graphics.plant_glow"), &mut state.prefs.settings.plant_glow, 0.0..=crate::config::PLANT_GLOW_MAX) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "plant_glow");
    draw_far_gardens(ui, theme, state, hint);
    // Far-tree card sheet (v0.1022, default off since v0.1029): kept
    // for A/B against the upcoming impostor system.
    if widgets::toggle(ui, theme, t("graphics.far_tree_sheet"), &mut state.prefs.settings.far_tree_sheet) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "far_tree_sheet");
}

/// Water, clouds and weather, but for the water's surface (everyday.rs).
fn group_water(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    // Real waves (2026-12-23, engine/sea.rs): live; what is drawn and what holds a swimmer change together.
    if widgets::toggle(ui, theme, t("graphics.real_waves"), &mut state.prefs.settings.real_waves) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "real_waves");
    // Underwater clarity (v0.1054). Deliberately a slider rather than a
    // toggle: the operator wants the physical fade AND the ability to keep
    // seeing far underwater for exploration.
    if widgets::labeled_slider(ui, theme, t("graphics.water_clarity"), &mut state.prefs.settings.water_clarity, 0.0..=1.0) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "water_clarity");
    if widgets::labeled_slider(ui, theme, t("graphics.water_detail_depth"), &mut state.prefs.settings.water_detail_depth, 14.0..=20.0) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "water_detail_depth");
    // Animated procedural cloud deck (clouds increment 1): a second
    // translucent shell under the atmosphere, on planets whose RON
    // declares cloud_coverage. Applies live.
    if widgets::toggle(ui, theme, t("graphics.planet_clouds"), &mut state.prefs.settings.planet_clouds) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "planet_clouds");
    // Cloud quality ladder (clouds increment 3). Applies live: the cloud material is made per (body, quality), so
    // flipping tiers rebuilds it the next frame the deck draws.
    if state.prefs.settings.planet_clouds {
        let all: Vec<Level> = crate::renderer::clouds::QUALITIES.iter().map(|q| Level::new(*q, t_dyn(&format!("graphics.cloud_quality_choice.{q}")), "")).collect();
        let now = state.prefs.settings.cloud_quality.clone();
        if let Some(v) = levels::row(ui, theme, hint, "cloud_quality", t("graphics.cloud_quality"), "settings.graphics.cloud_quality_choice_hint", &all, &now, |_| {}) {
            state.prefs.settings.cloud_quality = v;
            state.prefs.settings_dirty = true;
        }
    }
    // Live weather (v0.874): NASA GIBS MODIS cloud fraction placed on
    // the game sky. Fetcher spawns once per session; the toggle gates
    // both the spawn and per-frame uploads.
    if state.prefs.settings.planet_clouds {
        if widgets::toggle(ui, theme, t("graphics.live_weather"), &mut state.prefs.settings.live_weather) {
            state.prefs.settings_dirty = true;
        }
        // Whose clouds they are and how old, or that none came.
        graphics_more(ui, theme, hint, "live_weather", |ui| {
            use crate::net::live_weather::{news, News};
            if state.prefs.settings.live_weather {
                muted(ui, theme, match news() {
                    News::Looking => t("graphics.live_weather_looking").to_string(),
                    News::Nothing => t("graphics.live_weather_nothing").to_string(),
                    News::Newest(days) => tn("graphics.live_weather_newest", days, &[]),
                    News::Old(days) => tn("graphics.live_weather_old", days, &[]),
                });
            }
        });
    }
    // Lightning and thunder in storms (2026-12-23, engine/lightning.rs).
    if widgets::toggle(ui, theme, t("graphics.lightning"), &mut state.prefs.settings.lightning) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "lightning");
}

/// Surfaces and things, and the packs they come in.
fn group_things(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    if widgets::toggle(ui, theme, t("graphics.surface_finishes"), &mut state.prefs.settings.surface_finishes) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "surface_finishes");
    draw_surface_marks(ui, theme, state, hint);
    draw_surface_relief(ui, theme, state, hint);
    // Clear pipes and tanks (2026-12-24, engine/clear_vessels.rs): the home's tanks are built again with the other wall.
    if widgets::toggle(ui, theme, t("graphics.clear_vessels"), &mut state.prefs.settings.clear_vessels) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "clear_vessels");
    draw_outside_detail(ui, theme, state, hint);
    draw_ship_paint(ui, theme, state, hint);
    // ── Furniture: detail level and model packs (settings/furniture.rs) ──
    furniture::draw_furniture(ui, theme, state, hint);

    // ── Garment textures: the people's clothes and hair (settings/garments.rs) ──
    garments::draw_garment_textures(ui, theme, state, hint);
    new_packs::draw_new_packs(ui, theme, state, hint);
}

/// People and effects.
fn group_people(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    draw_townspeople(ui, theme, state, hint);
    draw_single_hairs(ui, theme, state, hint);
    draw_skin_smoothness(ui, theme, state, hint);
    draw_effects(ui, theme, state, hint);
}

/// How far and how finely the ground, the planets and the ship are drawn, but for how far one sees (everyday.rs).
fn group_ground(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    draw_ship_detail(ui, theme, state, hint);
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
    // Close-range surface detail (v0.816): animated ocean waves + land
    // micro-texture on planets with real imagery. Applies live.
    if widgets::toggle(ui, theme, t("graphics.planet_surface_detail"), &mut state.prefs.settings.planet_surface_detail) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "planet_surface_detail");
    // Analytic scattering atmosphere (v0.807): per-pixel single
    // scattering on the planet air shells. Off = the pre-v0.807 fresnel
    // tint, kept forever-dev style as the A/B reference + a safety hatch.
    if widgets::toggle(ui, theme, t("graphics.planet_atmo_scatter"), &mut state.prefs.settings.planet_atmo_scatter) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "planet_atmo_scatter");
    if widgets::labeled_slider(ui, theme, t("graphics.aerial_strength"), &mut state.prefs.settings.aerial_strength, 0.0..=2.0) {
        state.prefs.settings_dirty = true;
    }
    graphics_hint(ui, theme, hint, "aerial_strength");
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
}

/// The sky and its stars.
fn group_sky(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    // Sky and map lines (v0.786, operator sky settings).
    let all = ["off", "planets", "planets_moons"].map(|v| Level::new(v, t_dyn(&format!("graphics.sky_orbit_mode_choice.{v}")), ""));
    let now = state.prefs.settings.sky_orbit_mode.clone();
    if let Some(v) = levels::row(ui, theme, hint, "sky_orbit_mode", t("graphics.sky_orbit_mode"), "settings.graphics.sky_orbit_choice_hint", &all, &now, |ui| muted(ui, theme, t("graphics.sky_lines_hint"))) {
        state.prefs.settings.sky_orbit_mode = v;
        state.prefs.settings_dirty = true;
    }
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
    graphics_more(ui, theme, hint, "sky_milkyway_glow", |ui| {
        let ultra = state.prefs.settings.sky_glow_tier == "ultra" && state.world.galaxy_glow_installed.is_some();
        if state.prefs.settings.sky_milkyway_glow {
            // Its texture's memory, worked out: RGBA8 with no mip levels (renderer/stars.rs).
            let (w, h): (u64, u64) = if ultra { (16384, 8192) } else { (8192, 4096) };
            muted(ui, theme, tf("graphics.glow_memory", &[("memory", &crate::renderer::bounced_light_detail::mb_words(w * h * 4)), ("width", &w.to_string()), ("height", &h.to_string())]));
        }
    });
    // Glow texture tier (2026-07-11): Standard ships with the app; Ultra
    // is a one-time download fetched exactly like the star catalog tiers
    // below (background thread, progress bar, retry on FAILED). The
    // chooser only offers Ultra once the file is installed; while absent
    // the Download button stands in for it.
    if state.prefs.settings.sky_milkyway_glow {
        ui.add_space(theme.spacing_xs);
        widgets::settings_row(ui, theme, t("graphics.sky_glow_tier").trim_end_matches(':'), |ui| {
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
        crate::gui::widgets::named_rows::heading(ui, theme, t("graphics.star_catalog_more"));
        graphics_hint(ui, theme, hint, "star_catalog_download");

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
        muted(ui, theme, t("graphics.star_catalog_footer"));
    }
}

/// The window and its frames.
fn group_window(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    // Window presentation mode (v0.454). Windowed fullscreen (maximized, title bar and taskbar still visible) is what the
    // app comes with. Selecting a mode applies it immediately.
    use crate::config::WindowMode;
    let all = WindowMode::ALL.map(|m| Level::new(window_mode_key(m), t_dyn(&format!("graphics.window_mode_choice.{}", window_mode_key(m))), ""));
    let now = window_mode_key(state.prefs.settings.window_mode);
    if let Some(v) = levels::row(ui, theme, hint, "window_mode", t("graphics.window_mode"), "settings.graphics.window_mode_choice_hint", &all, now, |_| {}) {
        if let Some(mode) = WindowMode::ALL.into_iter().find(|m| window_mode_key(*m) == v) {
            state.prefs.settings.window_mode = mode;
            state.prefs.settings_dirty = true;
        }
    }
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
    draw_hdr_display(ui, theme, state, hint);
    draw_world_prep(ui, theme, state, hint);
}

/// For building and testing: the ready-made settings that measurements are made with, the machines' labels, and the ways to look into the ship.
fn group_building(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, hint: crate::gui::HintDisplay) {
    let all = crate::gui::graphics_presets::all();
    // "Ultra (reference)" is what the probe rig measures and what every performance number in PRIORITIES means by Ultra;
    // "Extreme" is every slider at its limit. Their names and notes are the data file's own words.
    widgets::settings_row(ui, theme, t("graphics.presets"), |ui| {
        for p in crate::gui::graphics_presets::listed(&all) {
            if ui.button(p.name.as_str()).on_hover_text(p.note.as_str()).clicked() {
                crate::gui::graphics_presets::choose(state, p);
            }
        }
    });
    graphics_hint(ui, theme, hint, "presets");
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
    // Construction mode (v0.453): the home roof. Off by default so the sky shows through
    // the open top; on seals it. Also toggled with the R key in-world.
    widgets::toggle(ui, theme, t("graphics.show_roof"), &mut state.world.show_roof);
    graphics_hint(ui, theme, hint, "show_roof");
    // The ship generator's zone view (2026-12-18, engine/zone_view.rs): the generated ship's shell in its zone kinds'
    // flat colours, whole or cut open. Also stepped with Z.
    use crate::gui::areas::world::{ZoneLook, ZoneView};
    let all: Vec<Level> = ZoneView::ALL.iter().map(|v| Level::new(v.id(), t_dyn(&format!("graphics.zone_view_choice.{}", v.id())), "")).collect();
    if let Some(id) = levels::row(ui, theme, hint, "zone_view", t("graphics.zone_view"), "graphics.zone_view_hint", &all, state.world.zone_view.id(), |_| {}) {
        state.world.zone_view = ZoneView::ALL.into_iter().find(|v| v.id() == id).unwrap_or(state.world.zone_view);
    }
    // The zone view's look (goal 2, 2026-12-18, data/ship/looks.ron): zone colours, or each surface as what it is made
    // of. Also swapped with X.
    let all: Vec<Level> = ZoneLook::ALL.iter().map(|v| Level::new(v.id(), t_dyn(&format!("graphics.zone_look_choice.{}", v.id())), "")).collect();
    if let Some(id) = levels::row(ui, theme, hint, "zone_look", t("graphics.zone_look"), "graphics.zone_look_hint", &all, state.world.zone_look.id(), |_| {}) {
        state.world.zone_look = ZoneLook::ALL.into_iter().find(|v| v.id() == id).unwrap_or(state.world.zone_look);
    }
}
