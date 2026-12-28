//! The effects row's panel and its card on the Dev page (2026-12-22, docs/design/visual-effects.md
//! section 3a; the row itself is engine/effects_row.rs).
//!
//! The use key at a stand opens the panel. Its controls change that effect while it runs, on its
//! three stands and everywhere else in the game it plays; Save writes the change into its file
//! (`data/particles.ron`, or its own in `data/effects/`), notes and all, and Put back throws it away. Walking still works with the
//! panel open, and leaving the stand closes it.

use egui::RichText;
use humanity_core::i18n::{t, tf};

use super::theme::Theme;
use super::widgets::{self, with_hint, Button, Hint};
use super::GuiState;
use crate::renderer::effect_player::{Effect, Layer, Still};
use crate::renderer::particles::EmitterDef;
use crate::renderer::smoke::SmokeLook;
use crate::renderer::smoke_form::Shape;

/// What a stand shows, as the numbers that can be changed: particles by themselves (a row of
/// `data/particles.ron`), or an effect file, which is particles, lights and sounds together.
#[derive(Clone, Debug, PartialEq)]
pub enum Shown {
    Particles(EmitterDef),
    File(Effect),
}

/// An effect's shown name: its own words, or its id with the underscores gone for one nobody has
/// named yet (a mod's).
pub fn effect_name(id: &str) -> String {
    let key = format!("effects_row.name.{id}");
    if humanity_core::i18n::has(&key) {
        return humanity_core::i18n::t_dyn(&key).to_string();
    }
    let words = id.replace('_', " ");
    let mut c = words.chars();
    c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect())
}

/// The stand whose panel is open.
pub struct OpenStand {
    /// The effect the panel shows: the stand's own, or a row of particles that it sends out.
    pub effect: String,
    /// The effect on the stand.
    pub stand: String,
    /// The shown names of the effects that send it out, for a row of particles.
    pub used_by: Vec<String>,
    /// Which of the rows.
    pub row: usize,
    /// "Fire, as it is".
    pub name: String,
    /// The effect as it is now: the panel's controls write it, and the engine puts it on screen.
    pub now: Shown,
    /// The effect as the file has it, which the sliders' ranges are measured from.
    pub file: Shown,
    /// Its stands show it smaller or thinner than the game does.
    pub shown_smaller: bool,
    /// It differs from the file.
    pub changed: bool,
    pub gpu_ms: Option<f32>,
    /// How many of its particles are in the air at a time on this stand.
    pub at_once: usize,
    /// The pictures there are for its particles to wear.
    pub pictures: Vec<String>,
    /// What Save or Put back did.
    pub note: String,
    /// It is open on the player's own ghost (engine/cloud_panel.rs), not on a stand.
    pub mine: Option<Mine>,
}

/// The panel on yourself: what you can be, and how far back the camera stands so that you see all of you.
#[derive(Clone, Debug, PartialEq)]
pub struct Mine {
    /// The effects to choose from (a smoke with a shape each).
    pub looks: Vec<String>,
    pub back_m: f32,
    /// The camera can stand back: not from the middle of a cloud that is all round you.
    pub outside: bool,
    /// The last cloud that the dice dealt: its number, and how it looked then.
    pub dealt: Option<(u32, Shown)>,
    /// The cloud before the dice was pressed.
    pub before: Option<Shown>,
}

/// What the panel or the Dev page asks of the engine.
#[derive(Clone, Debug, PartialEq)]
pub enum RowAsk {
    Save(String),
    PutBack(String),
    /// Play it in its full size on the player.
    OnMe(String),
    /// Be a ghost, with this panel open on yourself.
    OnMyself,
    /// Be another cloud.
    Wear(String),
    /// A new cloud at random.
    Deal,
    /// Show another effect in the open panel: a row of particles this one sends out, or this one again.
    Look(String),
    GoThere,
    /// Go to the glass room of water at its end (flood_hall.rs).
    GoToHall,
    /// Show the next part of a row too long for the street, and go there.
    NextPart,
}

/// The row, as the interface keeps it. Whether it is there at all is a setting, `settings.effects_row`.
#[derive(Default)]
pub struct EffectsRowState {
    pub stopped: bool,
    /// There is a street outside the player's own plot for it to stand on.
    pub here: bool,
    /// The crosshair's line at a stand in reach.
    pub prompt: String,
    pub open: Option<OpenStand>,
    pub asks: Vec<RowAsk>,
    /// How many effects there are, and what all their stands cost a frame.
    pub effects: usize,
    /// Which part of the row stands there, in words; empty when all of it does.
    pub part: String,
    pub total_gpu_ms: Option<f32>,
    /// The flood hall at its end.
    pub hall: super::flood_hall::FloodPanel,
}

impl EffectsRowState {
    /// Whether a stand's panel or the hall's is open.
    pub fn is_open(&self) -> bool {
        self.open.is_some() || self.hall.open
    }
    /// Close the one that is; false when none was.
    pub fn close(&mut self) -> bool {
        self.open.take().is_some() | std::mem::take(&mut self.hall.open)
    }
}

/// A number slider's top: four times what the file has, and never less than `least`, so every
/// effect's slider has room both ways whatever its size.
fn top(file: f32, least: f32) -> f32 {
    (file * 4.0).max(least)
}

/// Change `pair` (the least and the most of a range) by its most, keeping the two in proportion.
fn stretch(lo: &mut f32, hi: &mut f32, to: f32) {
    *lo = if *hi > 1.0e-6 { *lo * to / *hi } else { to };
    *hi = to;
}

/// A slider from nothing, or from `lo`, with a box to type a number in.
fn number(ui: &mut egui::Ui, theme: &Theme, label: &'static str, hint: &'static str, v: &mut f32, lo: f32, hi: f32) -> bool {
    with_hint(ui, hint, |ui| widgets::labeled_slider_entry(ui, theme, t(label), v, lo..=hi, hi * 10.0, (hi - lo) / 400.0))
}

/// A slider whose box takes no more than the slider does.
fn held(ui: &mut egui::Ui, theme: &Theme, label: &'static str, hint: &'static str, v: &mut f32, lo: f32, hi: f32) -> bool {
    let changed = with_hint(ui, hint, |ui| widgets::labeled_slider_entry(ui, theme, t(label), v, lo..=hi, hi, (hi - lo) / 400.0));
    *v = v.clamp(lo, hi);
    changed
}

/// A whole smoke's sliders: the plain ones first, everything else under "More" (the operator, 2026-12-28: "like more cloud, less stars, etc.").
fn cloud(ui: &mut egui::Ui, theme: &Theme, s: &mut SmokeLook, f: &SmokeLook) {
    let shaped = s.shape != Shape::Trail;
    held(ui, theme, "effects_row.cloud", "effects_row.cloud_hint", &mut s.cloud, 0.3, 2.5);
    if shaped {
        held(ui, theme, "effects_row.billows", "effects_row.billows_hint", &mut s.billows, 0.4, 3.0);
    }
    let mut stars = s.stars as f32;
    if held(ui, theme, "effects_row.stars", "effects_row.stars_hint", &mut stars, 0.0, 20_000.0) {
        s.stars = stars.round() as u32;
    }
    // (In millimetres: a star is a few of them.)
    let mut star_mm = s.star_m * 1000.0;
    if held(ui, theme, "effects_row.star_size", "effects_row.star_size_hint", &mut star_mm, 0.5, 20.0) {
        s.star_m = star_mm / 1000.0;
    }
    held(ui, theme, "effects_row.star_light", "effects_row.star_light_hint", &mut s.star_light, 0.0, 40.0);
    held(ui, theme, "effects_row.cloud_glow", "effects_row.cloud_glow_hint", &mut s.glow, 0.0, 5.0);
    held(ui, theme, "effects_row.cloud_moves", "effects_row.cloud_moves_hint", &mut s.moves, 0.05, 3.0);
    color_row(ui, theme, "effects_row.smoke_color", "effects_row.smoke_color_hint", &mut s.color);
    color_row(ui, theme, "effects_row.edge_color", "effects_row.edge_color_hint", &mut s.edge_color);
    if !widgets::cards::fold(ui, theme, "cloud_more", t("effects_row.cloud_more"), "effects_row.cloud_more_hint") {
        return;
    }
    held(ui, theme, "effects_row.thick", "effects_row.thick_hint", &mut s.thick, 0.1, 40.0);
    if shaped {
        held(ui, theme, "effects_row.bulges", "effects_row.bulges_hint", &mut s.bulges_m, 0.01, 0.6);
    }
    held(ui, theme, "effects_row.puff_wide", "effects_row.puff_wide_hint", &mut s.wide_m, 0.02, top(f.wide_m, 1.0).min(5.0));
    held(ui, theme, "effects_row.puff_widens", "effects_row.puff_widens_hint", &mut s.widens_m, 0.0, top(f.widens_m, 1.0).min(10.0));
    held(ui, theme, "effects_row.life", "effects_row.smoke_life_hint", &mut s.lasts_s, 0.2, top(f.lasts_s, 6.0).min(20.0));
    held(ui, theme, "effects_row.wisps", "effects_row.wisps_hint", &mut s.wisps, 0.0, 4.0);
    held(ui, theme, "effects_row.streams", "effects_row.streams_hint", &mut s.streams, 0.0, top(f.streams, 8.0).min(30.0));
    held(ui, theme, "effects_row.curls", "effects_row.curls_hint", &mut s.curls, 0.0, 2.0);
    held(ui, theme, "effects_row.turns", "effects_row.turns_hint", &mut s.turns, 0.0, 3.0);
    held(ui, theme, "effects_row.edge_light", "effects_row.edge_light_hint", &mut s.edge_light, 0.0, top(f.edge_light, 1.0).min(20.0));
    held(ui, theme, "effects_row.behind_light", "effects_row.behind_light_hint", &mut s.behind_light, 0.0, 1.0);
    if !shaped {
        return;
    }
    held(ui, theme, "effects_row.flows", "effects_row.flows_hint", &mut s.flows, 0.0, 3.0);
    held(ui, theme, "effects_row.inner_light", "effects_row.inner_light_hint", &mut s.inner_light, 0.0, 20.0);
    held(ui, theme, "effects_row.room_light", "effects_row.room_light_hint", &mut s.room_light, 0.0, 2.0);
    if s.shape != Shape::Body {
        held(ui, theme, "effects_row.heart", "effects_row.heart_hint", &mut s.heart, 0.0, 100.0);
    }
    let was = s.steady.iter().map(|b| b.size).fold(0.0, f32::max);
    let mut size = was;
    if was > 0.0 && held(ui, theme, "effects_row.steady_size", "effects_row.steady_size_hint", &mut size, 0.1, 5.0) {
        s.steady.iter_mut().for_each(|b| b.size *= size / was);
    }
}

/// A colour, which a press opens the picker for.
fn color_row(ui: &mut egui::Ui, theme: &Theme, label: &'static str, hint: &'static str, color: &mut (f32, f32, f32)) {
    widgets::settings_row(ui, theme, t(label), |ui| {
        // A copy, taken only when the person changed it: the button's round trip through its own colour
        // space moves the numbers a little by itself.
        let mut edited = [color.0, color.1, color.2];
        if ui.color_edit_button_rgb(&mut edited).hint(hint).changed() {
            *color = edited.into();
        }
    });
}

/// The controls of an effect file: each thing it does by its name, and how much of it there is.
fn layers(ui: &mut egui::Ui, theme: &Theme, now: &mut [Layer], file: &[Layer], ask: &mut Option<RowAsk>) {
    for (i, (l, f)) in now.iter_mut().zip(file).enumerate() {
        let name = match l {
            Layer::Particles { effect, .. } => effect_name(effect),
            Layer::Light { .. } => t("effects_row.layer_light").to_string(),
            Layer::Surface(s) => humanity_core::i18n::t_dyn(&format!("effects_row.form.{:?}", s.form).to_lowercase()).to_string(),
            Layer::Beam(b) => t(if b.jagged > 0.0 { "effects_row.layer_bolt" } else { "effects_row.layer_beam" }).to_string(),
            Layer::Trail(_) => t("effects_row.layer_trail").to_string(),
            Layer::Bend(b) => humanity_core::i18n::t_dyn(&format!("effects_row.bend.{:?}", b.kind).to_lowercase()).to_string(),
            Layer::Smoke(_) => t("effects_row.layer_smoke").to_string(),
            Layer::Flames(_) => t("effects_row.layer_flames").to_string(),
            Layer::Wave(_) => t("effects_row.layer_wave").to_string(),
            Layer::Look { .. } => t("effects_row.layer_look").to_string(),
            Layer::Sound { .. } => t("effects_row.layer_sound").to_string(),
            Layer::Water { .. } => t("effects_row.layer_water").to_string(),
        };
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(name).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.push_id(i, |ui| match (l, f) {
            (Layer::Particles { effect, amount, size, speed, tint, .. }, Layer::Particles { amount: a, size: s, speed: v, .. }) => {
                number(ui, theme, "effects_row.amount", "effects_row.layer_amount_hint", amount, 0.0, top(*a, 2.0));
                number(ui, theme, "effects_row.size", "effects_row.layer_size_hint", size, 0.0, top(*s, 2.0));
                number(ui, theme, "effects_row.speed", "effects_row.layer_speed_hint", speed, 0.0, top(*v, 2.0));
                color_row(ui, theme, "effects_row.tint", "effects_row.tint_hint", tint);
                if Button::secondary(t("effects_row.change_particles")).hint("effects_row.change_particles_hint").show(ui, theme) {
                    *ask = Some(RowAsk::Look(effect.clone()));
                }
            }
            (Layer::Light { color, power, reach_m, waver, .. }, Layer::Light { power: p, reach_m: m, .. }) => {
                number(ui, theme, "effects_row.power", "effects_row.power_hint", power, 0.0, top(*p, 6.0));
                number(ui, theme, "effects_row.reach", "effects_row.reach_hint", reach_m, 0.0, top(*m, 6.0));
                number(ui, theme, "effects_row.waver", "effects_row.waver_hint", waver, 0.0, 0.045);
                color_row(ui, theme, "effects_row.light_color", "effects_row.light_color_hint", color);
            }
            (Layer::Surface(s), Layer::Surface(f)) => {
                let widest = |v: (f32, f32, f32)| v.0.max(v.1).max(v.2);
                let was = widest(s.size);
                let mut size = was;
                if number(ui, theme, "effects_row.across", "effects_row.across_hint", &mut size, 0.05, top(widest(f.size), 1.0)) && was > 0.0 {
                    let by = size / was;
                    s.size = (s.size.0 * by, s.size.1 * by, s.size.2 * by);
                }
                number(ui, theme, "effects_row.power", "effects_row.glow_hint", &mut s.light, 0.0, top(f.light, 2.0));
                number(ui, theme, "effects_row.face", "effects_row.face_hint", &mut s.face, 0.0, top(f.face, 1.0));
                number(ui, theme, "effects_row.edge", "effects_row.edge_hint", &mut s.edge, 0.0, top(f.edge, 2.0));
                number(ui, theme, "effects_row.edge_width", "effects_row.edge_width_hint", &mut s.edge_width, 0.0, 1.0);
                number(ui, theme, "effects_row.lines", "effects_row.lines_hint", &mut s.lines, 0.0, top(f.lines, 20.0));
                number(ui, theme, "effects_row.uneven", "effects_row.uneven_hint", &mut s.uneven, 0.0, 1.0);
                number(ui, theme, "effects_row.covers", "effects_row.covers_hint", &mut s.covers, 0.0, 1.0);
                color_row(ui, theme, "effects_row.light_color", "effects_row.light_color_hint", &mut s.color);
                color_row(ui, theme, "effects_row.edge_color", "effects_row.edge_color_hint", &mut s.edge_color);
            }
            (Layer::Beam(b), Layer::Beam(f)) => {
                number(ui, theme, "effects_row.width", "effects_row.width_hint", &mut b.width_m, 0.002, top(f.width_m, 0.1));
                number(ui, theme, "effects_row.power", "effects_row.glow_hint", &mut b.light, 0.0, top(f.light, 2.0));
                number(ui, theme, "effects_row.jagged", "effects_row.jagged_hint", &mut b.jagged, 0.0, 0.5);
                let mut forks = b.forks as f32;
                if number(ui, theme, "effects_row.forks", "effects_row.forks_hint", &mut forks, 0.0, 12.0) {
                    b.forks = forks.round() as u32;
                }
                color_row(ui, theme, "effects_row.light_color", "effects_row.light_color_hint", &mut b.color);
            }
            (Layer::Trail(b), Layer::Trail(f)) => {
                number(ui, theme, "effects_row.width", "effects_row.width_hint", &mut b.width_m, 0.002, top(f.width_m, 0.1));
                number(ui, theme, "effects_row.power", "effects_row.glow_hint", &mut b.light, 0.0, top(f.light, 2.0));
                number(ui, theme, "effects_row.life", "effects_row.trail_life_hint", &mut b.lasts_s, 0.05, top(f.lasts_s, 1.0));
                color_row(ui, theme, "effects_row.light_color", "effects_row.light_color_hint", &mut b.color);
            }
            (Layer::Bend(b), Layer::Bend(f)) => {
                number(ui, theme, "effects_row.across", "effects_row.across_hint", &mut b.size_m, 0.05, top(f.size_m, 1.0));
                number(ui, theme, "effects_row.push", "effects_row.push_hint", &mut b.push, 0.0, 0.5);
            }
            (Layer::Smoke(s), Layer::Smoke(f)) => {
                cloud(ui, theme, s, f);
            }
            (Layer::Flames(now), Layer::Flames(file)) => {
                let f = *file.look();
                let l = now.look_mut();
                number(ui, theme, "effects_row.fire_tall", "effects_row.fire_tall_hint", &mut l.tall_m, 0.02, top(f.tall_m, 2.0));
                number(ui, theme, "effects_row.fire_wide", "effects_row.fire_wide_hint", &mut l.wide_m, 0.05_f32.min(f.wide_m), top(f.wide_m, 1.0));
                // No quicker than its width allows (effect_flames.rs MOST_RISES).
                number(ui, theme, "effects_row.fire_pace", "effects_row.fire_pace_hint", &mut l.pace, 0.0, l.wide_m * crate::renderer::effect_flames::MOST_RISES * 0.99);
                l.pace = l.pace.min(l.wide_m * crate::renderer::effect_flames::MOST_RISES * 0.99);
                number(ui, theme, "effects_row.fire_curl", "effects_row.fire_curl_hint", &mut l.curl, 0.0, 3.0);
                number(ui, theme, "effects_row.power", "effects_row.glow_hint", &mut l.light, 0.0, top(f.light, 2.0));
                number(ui, theme, "effects_row.fire_smoke", "effects_row.fire_smoke_hint", &mut l.smoke, 0.0, top(f.smoke, 2.0).min(10.0));
                number(ui, theme, "effects_row.fire_coals", "effects_row.fire_coals_hint", &mut l.coals, 0.0, top(f.coals, 2.0));
                color_row(ui, theme, "effects_row.fire_hot", "effects_row.fire_hot_hint", &mut now.hot);
                color_row(ui, theme, "effects_row.fire_cool", "effects_row.fire_cool_hint", &mut now.cool);
            }
            (Layer::Wave(w), Layer::Wave(f)) => {
                number(ui, theme, "effects_row.reach", "effects_row.wave_reach_hint", &mut w.reach_m, 0.5, top(f.reach_m, 10.0));
                number(ui, theme, "effects_row.push", "effects_row.wave_push_hint", &mut w.strong, 0.0, top(f.strong, 2.0));
                number(ui, theme, "effects_row.power", "effects_row.glow_hint", &mut w.light, 0.0, top(f.light, 4.0));
            }
            (Layer::Look { .. }, _) => {
                ui.label(RichText::new(t("effects_row.layer_look_desc")).size(theme.font_size_small).color(theme.text_muted()));
            }
            (Layer::Water { .. }, _) => {
                ui.label(RichText::new(t("effects_row.layer_water_desc")).size(theme.font_size_small).color(theme.text_muted()));
            }
            _ => {
                ui.label(RichText::new(t("effects_row.layer_sound_desc")).size(theme.font_size_small).color(theme.text_muted()));
            }
        });
    }
}

/// The controls of one row of particles.
fn controls(ui: &mut egui::Ui, theme: &Theme, d: &mut EmitterDef, file: &EmitterDef, pictures: &[String]) {
    let row = |ui: &mut egui::Ui, label, hint, v: &mut f32, lo, hi| number(ui, theme, label, hint, v, lo, hi);
    if d.burst > 0 {
        let mut n = d.burst as f32;
        if row(ui, "effects_row.amount", "effects_row.amount_burst_hint", &mut n, 0.0, top(file.burst as f32, 40.0)) {
            d.burst = n.round().max(1.0) as usize;
        }
    } else {
        row(ui, "effects_row.amount", "effects_row.amount_hint", &mut d.spawn_rate, 0.0, top(file.spawn_rate, 40.0));
    }
    let biggest = |sizes: &[f32]| sizes.iter().copied().fold(0.0, f32::max);
    let mut size = biggest(&d.size);
    if row(ui, "effects_row.size", "effects_row.size_hint", &mut size, 0.0, top(biggest(&file.size), 0.05)) {
        resize(&mut d.size, size);
    }
    let mut speed = d.speed_max;
    if row(ui, "effects_row.speed", "effects_row.speed_hint", &mut speed, 0.0, top(file.speed_max, 1.0)) {
        stretch(&mut d.speed_min, &mut d.speed_max, speed);
    }
    let mut life = d.lifetime_max;
    if row(ui, "effects_row.life", "effects_row.life_hint", &mut life, 0.05, top(file.lifetime_max, 1.0)) {
        stretch(&mut d.lifetime_min, &mut d.lifetime_max, life);
    }
    row(ui, "effects_row.spread", "effects_row.spread_hint", &mut d.spread_angle_deg, 0.0, 180.0);
    signed(ui, theme, "effects_row.rise", "effects_row.rise_hint", &mut d.gravity.y, 12.0);
    signed(ui, theme, "effects_row.wind", "effects_row.wind_hint", &mut d.gravity.x, 6.0);
    row(ui, "effects_row.light", "effects_row.light_hint", &mut d.emissive, 0.0, 12.0);
    row(ui, "effects_row.covers", "effects_row.covers_hint", &mut d.covers, 0.0, 1.0);
    steps(ui, theme, "effects_row.colors", &mut d.color, |ui, c| {
        // A copy, taken only when the person changed it: the button's round trip through its own
        // colour space moves the numbers a little by itself (the Planet Tuner met this first).
        let mut edited = *c;
        if ui.color_edit_button_rgba_unmultiplied(&mut edited).hint("effects_row.colors_hint").changed() {
            *c = edited;
        }
    });
    steps(ui, theme, "effects_row.sizes", &mut d.size, |ui, s| {
        let _ = ui.add(egui::DragValue::new(s).range(0.0..=100.0).speed(0.002).max_decimals(3)).hint("effects_row.sizes_hint");
    });
    widgets::settings_row(ui, theme, t("effects_row.picture"), |ui| {
        let shown = if d.picture.is_empty() { t("effects_row.picture_none").to_string() } else { picture_name(&d.picture) };
        let _ = egui::ComboBox::from_id_salt("effects_row_picture")
            .selected_text(shown)
            .show_ui(ui, |ui| {
                ui.selectable_value(&mut d.picture, String::new(), t("effects_row.picture_none")).hint("effects_row.picture_option_hint");
                for p in pictures {
                    ui.selectable_value(&mut d.picture, p.clone(), picture_name(p)).hint("effects_row.picture_option_hint");
                }
            })
            .response
            .hint("effects_row.picture_hint");
    });
    row(ui, "effects_row.spin", "effects_row.spin_hint", &mut d.spin, 0.0, 2.0);
    row(ui, "effects_row.soft", "effects_row.soft_hint", &mut d.soft_m, 0.0, top(file.soft_m, 1.0));
    row(ui, "effects_row.air", "effects_row.air_hint", &mut d.drag, 0.0, top(file.drag, 4.0));
    row(ui, "effects_row.swirl", "effects_row.swirl_hint", &mut d.swirl, 0.0, top(file.swirl, 4.0));
    row(ui, "effects_row.swirl_size", "effects_row.swirl_size_hint", &mut d.swirl_m, 0.05, top(file.swirl_m, 2.0));
    row(ui, "effects_row.bounce", "effects_row.bounce_hint", &mut d.bounce, 0.0, 1.0);
}

/// A slider that goes both ways from nothing.
fn signed(ui: &mut egui::Ui, theme: &Theme, label: &'static str, hint: &'static str, v: &mut f32, most: f32) {
    with_hint(ui, hint, |ui| widgets::labeled_slider_entry(ui, theme, t(label), v, -most..=most, most * 4.0, most / 200.0));
}

/// Bring the biggest of the steps to `to` and the others with it; from nothing at all, every step.
fn resize(sizes: &mut [f32], to: f32) {
    let was = sizes.iter().copied().fold(0.0, f32::max);
    sizes.iter_mut().for_each(|s| *s = if was > 1.0e-6 { *s * to / was } else { to });
}

/// A picture's name as a person reads it: its own words, or its file's name for one of theirs.
fn picture_name(p: &str) -> String {
    let key = format!("effects_row.picture_name.{p}");
    if humanity_core::i18n::has(&key) { humanity_core::i18n::t_dyn(&key).to_string() } else { p.replace('_', " ") }
}

/// The steps something goes through in a particle's life, side by side, with a button that adds one
/// more at the end and one that takes the last away.
fn steps<T: Clone>(ui: &mut egui::Ui, theme: &Theme, label: &'static str, all: &mut Vec<T>, mut one: impl FnMut(&mut egui::Ui, &mut T)) {
    widgets::settings_row(ui, theme, t(label), |ui| {
        ui.horizontal_wrapped(|ui| {
            all.iter_mut().for_each(|s| one(ui, s));
            if all.len() < 8 && Button::secondary(t("effects_row.step_add")).hint("effects_row.step_add_hint").show(ui, theme) {
                all.extend(all.last().cloned());
            }
            if all.len() > 1 && Button::secondary(t("effects_row.step_remove")).hint("effects_row.step_remove_hint").show(ui, theme) {
                all.pop();
            }
        });
    });
}

/// Thousandths of a second, to the hundredth, and "under 0.01" below that: a sign must not claim an
/// effect costs nothing, nor change every second for a difference nobody can use.
pub(crate) fn ms_words(ms: f32) -> String {
    if ms < 0.01 { t("effects_row.under").to_string() } else { format!("{ms:.2}") }
}

/// "0.03 ms of each frame on the graphics card".
fn cost_words(gpu_ms: Option<f32>) -> String {
    gpu_ms.map_or_else(|| t("effects_row.cost_unknown").to_string(), |ms| tf("effects_row.cost", &[("gpu", &ms_words(ms))]))
}

/// The open stand's panel, over the world.
pub fn draw_panel(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // With Reduce motion or Soften flashes on, an effect's other version is what plays, so it is what is changed here.
    let still = state.prefs.settings.soft_light();
    let row = &mut state.world_dev.effects_row;
    let Some(o) = &mut row.open else { return };
    let (mut close, mut ask) = (false, None);
    let small = |text: String| RichText::new(text).size(theme.font_size_small).color(theme.text_muted());
    crate::gui::layers::area(ctx, egui::Id::unique("effects_row_panel"), crate::gui::layers::Layer::PageFloat)
        .anchor(egui::Align2::RIGHT_CENTER, egui::vec2(-12.0, 0.0))
        .show(ctx, |ui| {
            egui::Frame::popup(ui.style()).inner_margin(egui::Margin::same(12)).show(ui, |ui| {
                ui.set_width(380.0_f32.min(ctx.content_rect().width() - 48.0));
                ui.label(RichText::new(&o.name).size(theme.font_size_heading).strong().color(theme.accent()));
                if o.mine.is_none() {
                    ui.label(small(tf("effects_row.in_the_air", &[("n", &o.at_once)])));
                }
                ui.label(small(cost_words(o.gpu_ms)));
                if let Some(m) = &mut o.mine {
                    let names: Vec<String> = m.looks.iter().map(|l| effect_name(l)).collect();
                    let chosen = m.looks.iter().position(|l| *l == o.effect).unwrap_or(usize::MAX);
                    let picked = with_hint(ui, "effects_row.wear_hint", |ui| ui.horizontal_wrapped(|ui| widgets::cover_tile::choice_pills(ui, theme, &names, chosen, &[])).inner);
                    ask = picked.map(|i| RowAsk::Wear(m.looks[i].clone()));
                    ui.horizontal_wrapped(|ui| {
                        if Button::primary(t("effects_row.surprise")).hint("effects_row.surprise_hint").show(ui, theme) {
                            ask = Some(RowAsk::Deal);
                        }
                        ui.add_enabled_ui(m.before.is_some(), |ui| {
                            if Button::secondary(t("effects_row.cloud_before")).hint("effects_row.cloud_before_hint").show(ui, theme) {
                                // The two change places, so the same button goes forward again.
                                m.before = m.before.take().map(|b| std::mem::replace(&mut o.now, b));
                            }
                        });
                    });
                    // Its number, as long as no slider was moved since.
                    if let Some((number, _)) = m.dealt.as_ref().filter(|(_, was)| *was == o.now) {
                        ui.label(small(tf("effects_row.cloud_number", &[("n", number)])));
                    }
                    if m.outside {
                        held(ui, theme, "effects_row.back", "effects_row.back_hint", &mut m.back_m, 0.0, 8.0);
                    }
                }
                if o.shown_smaller {
                    ui.label(small(t("effects_row.shown_smaller").to_string()));
                }
                if still && matches!(&o.file, Shown::File(e) if matches!(e.still, Still::Instead(_))) {
                    ui.label(small(t("effects_row.still_shown").to_string()));
                }
                if !o.used_by.is_empty() {
                    ui.label(small(tf("effects_row.used_by", &[("effects", &o.used_by.join(", "))])));
                }
                ui.add_space(theme.spacing_xs);
                let room = (ctx.content_rect().height() - 260.0).max(160.0);
                // Its full height at once (`min_scrolled_height`): left to the space under its own top, a
                // panel anchored by its middle grows for several frames, and its buttons with it.
                egui::ScrollArea::vertical().id_salt("effects_row_controls").max_height(room).min_scrolled_height(room).show(ui, |ui| match (&mut o.now, &o.file) {
                    (Shown::Particles(d), Shown::Particles(file)) => controls(ui, theme, d, file, &o.pictures),
                    (Shown::File(e), Shown::File(file)) => layers(ui, theme, e.layers_mut(still), file.layers(still), &mut ask),
                    _ => {}
                });
                ui.add_space(theme.spacing_xs);
                ui.horizontal_wrapped(|ui| {
                    ui.add_enabled_ui(o.changed, |ui| {
                        if Button::primary(t("effects_row.save")).hint("effects_row.save_hint").show(ui, theme) {
                            ask = Some(RowAsk::Save(o.effect.clone()));
                        }
                        if Button::secondary(t("effects_row.put_back")).hint("effects_row.put_back_hint").show(ui, theme) {
                            ask = Some(RowAsk::PutBack(o.effect.clone()));
                        }
                    });
                    if o.stand != o.effect && Button::secondary(&tf("effects_row.back_to", &[("effect", &effect_name(&o.stand))])).hint("effects_row.back_to_hint").show(ui, theme) {
                        ask = Some(RowAsk::Look(o.stand.clone()));
                    }
                    if o.mine.is_none() {
                        ui.add_enabled_ui(matches!(o.now, Shown::File(_)), |ui| {
                            if Button::secondary(t("effects_row.on_me")).hint("effects_row.on_me_hint").show(ui, theme) {
                                ask = Some(RowAsk::OnMe(o.effect.clone()));
                            }
                        });
                        stop_button(ui, theme, &mut row.stopped);
                    }
                    if Button::secondary(t("common.close")).hint("effects_row.close_hint").show(ui, theme) {
                        close = true;
                    }
                });
                if !o.note.is_empty() {
                    ui.label(small(o.note.clone()));
                }
            });
        });
    row.asks.extend(ask);
    if close {
        row.open = None;
    }
}

/// Stop them all, or start them again.
fn stop_button(ui: &mut egui::Ui, theme: &Theme, stopped: &mut bool) {
    let (words, hint) = if *stopped { ("effects_row.start_all", "effects_row.start_all_hint") } else { ("effects_row.stop_all", "effects_row.stop_all_hint") };
    if Button::secondary(t(words)).hint(hint).show(ui, theme) {
        *stopped = !*stopped;
    }
}

/// The Dev page's card: show the row, stop it, go to it, and what it costs.
pub fn draw_card(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let (row, prefs) = (&mut state.world_dev.effects_row, &mut state.prefs);
    let mut go = false;
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("effects_row.title")).size(theme.font_size_body).strong().color(theme.text_primary()));
        ui.label(RichText::new(t("effects_row.desc")).size(theme.font_size_small).color(theme.text_muted()));
        if Button::primary(t("effects_row.on_myself")).hint("effects_row.on_myself_hint").show(ui, theme) {
            row.asks.push(RowAsk::OnMyself);
            go = true;
        }
        if with_hint(ui, "effects_row.show_hint", |ui| widgets::toggle(ui, theme, t("effects_row.show"), &mut prefs.settings.effects_row)) {
            prefs.settings_dirty = true;
        }
        if !prefs.settings.effects_row {
            return;
        }
        if !row.here {
            ui.label(RichText::new(t("effects_row.not_here")).size(theme.font_size_small).color(theme.text_muted()));
            return;
        }
        ui.horizontal_wrapped(|ui| {
            if Button::primary(t("effects_row.go")).hint("effects_row.go_hint").show(ui, theme) {
                row.asks.push(RowAsk::GoThere);
                go = true;
            }
            if !row.part.is_empty() && Button::secondary(t("effects_row.next_part")).hint("effects_row.next_part_hint").show(ui, theme) {
                row.asks.push(RowAsk::NextPart);
                go = true;
            }
            if row.hall.stands && Button::secondary(t("flood_hall.go")).hint("flood_hall.go_hint").show(ui, theme) {
                row.asks.push(RowAsk::GoToHall);
                go = true;
            }
            stop_button(ui, theme, &mut row.stopped);
        });
        if !row.part.is_empty() {
            ui.label(RichText::new(row.part.as_str()).size(theme.font_size_small).color(theme.text_muted()));
        }
        if row.effects > 0 {
            for words in [tf("effects_row.totals", &[("n", &row.effects)]), cost_words(row.total_gpu_ms)] {
                ui.label(RichText::new(words).size(theme.font_size_small).color(theme.text_muted()));
            }
        }
    });
    if go {
        state.enter_world();
    }
}

#[cfg(test)]
#[path = "effects_row_tests.rs"]
pub(in crate::gui) mod tests;
