//! WHAT IS IN THE AIR, this frame (2026-12-23, docs/design/lit-air.md): the dust of a lived-in room, the
//! smoke over every burning fire. data/air/kinds.ron says how much and how it takes light; the drawing is
//! renderer/lit_air.rs. How thick the weather's fog is comes from the weather (engine/frame_sky_light.rs).
//!
//! It is only a picture, worked out on each computer for itself: nothing is saved or sent.

use glam::{Quat, Vec3};
use serde::Deserialize;

use crate::engine::marks::{Frames, Lies};
use crate::engine::state::EngineState;
use crate::renderer::lit_air::{AirNow, Haze, Plume, PLUMES};
use humanity_core::embedded_data::load_data_or_embedded;

/// data/air/, by its path under it.
pub(crate) const FOLDER: &str = "air/";
const FILE: &str = "air/kinds.ron";

/// How something fine in the air takes light.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Fine {
    /// Square metres of light a gram of it throws aside.
    m2_per_g: f32,
    /// How strongly it scatters red, green and blue beside that.
    colour: (f32, f32, f32),
    /// Of the light it takes out of a beam, the share it throws aside; the rest it soaks up.
    whiteness: f32,
    /// How far forward it throws light: 0 every way alike, near 1 almost straight on.
    forward: f32,
}

impl Fine {
    /// So much of it, g in each cubic metre.
    fn haze(&self, g_per_m3: f32) -> Haze {
        let s = self.m2_per_g * g_per_m3;
        Haze { scatters: Vec3::from(self.colour) * s, takes: s / self.whiteness, forward: self.forward }
    }
    fn check(&self, what: &str) -> Result<(), String> {
        let c = self.colour;
        if self.m2_per_g < 0.0 || !(0.01..=1.0).contains(&self.whiteness) || !(-0.95..=0.95).contains(&self.forward) || c.0.min(c.1).min(c.2) <= 0.0 {
            return Err(format!("{what}: m2_per_g 0 or more, whiteness 0.01 to 1, forward -0.95 to 0.95, and every colour above 0"));
        }
        Ok(())
    }
}

/// Smoke or steam going up.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct PlumeKind {
    id: String,
    /// Grams given off each second.
    grams_s: f32,
    of: Fine,
    /// Its radius where it starts and how much wider it grows per metre up, how far up it starts over
    /// what gives it off and how far it is followed, m.
    radius_m: f32,
    widens: f32,
    starts_m: f32,
    height_m: f32,
    rises_m_s: f32,
    billow_m: f32,
}

impl PlumeKind {
    /// Grams in a cubic metre where it starts: what is given off in a second fills what rises in one.
    fn g_per_m3(&self) -> f32 {
        self.grams_s / (std::f32::consts::PI * self.radius_m * self.radius_m * self.rises_m_s)
    }
    /// One over `at`, straight up along `up`, in a wind of `wind` m/s.
    fn over(&self, at: Vec3, up: Vec3, wind: Vec3) -> Plume {
        let level = wind - up * wind.dot(up);
        Plume {
            base: at + up * self.starts_m,
            up,
            radius_m: self.radius_m,
            widens: self.widens,
            height_m: self.height_m,
            // (Down among trees and houses the wind is about half of what the weather says.)
            lean: (level * (0.5 / self.rises_m_s)).clamp_length_max(1.5),
            rises_m_s: self.rises_m_s,
            billow_m: self.billow_m,
            haze: self.of.haze(self.g_per_m3()),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Kinds {
    /// The dust in a room, and how many milligrams a cubic metre holds.
    room_dust: Fine,
    room_dust_mg_m3: f32,
    /// How far forward fog throws light.
    fog_forward: f32,
    plumes: Vec<PlumeKind>,
    /// The plume over a burning fire.
    fire: String,
}

impl Kinds {
    fn parse(text: &str) -> Result<Self, String> {
        let k: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        k.room_dust.check("room_dust")?;
        for p in &k.plumes {
            p.of.check(&p.id)?;
            if p.grams_s < 0.0 || p.widens < 0.0 || [p.radius_m, p.height_m, p.rises_m_s, p.billow_m].iter().any(|v| *v <= 0.0) {
                return Err(format!("{}: grams_s and widens 0 or more; radius_m, height_m, rises_m_s and billow_m above 0", p.id));
            }
        }
        if !(-0.95..=0.95).contains(&k.fog_forward) {
            return Err("fog_forward goes from -0.95 to 0.95".into());
        }
        if !k.plumes.iter().any(|p| p.id == k.fire) {
            return Err(format!("fire names a plume \"{}\" that is not in plumes", k.fire));
        }
        Ok(k)
    }
    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in air/kinds.ron reads (a test reads it)")
    }
}

#[derive(Default)]
pub(crate) struct Air {
    kinds: Option<Kinds>,
    /// Showcase pin `air`: a level's id.
    pub(crate) pin: Option<String>,
    /// Showcase `smoke`: one more fire's smoke, where the eye looked when it was asked for.
    smoke: Option<Lies>,
}

impl Air {
    /// A file under data/air/ was saved.
    pub(crate) fn reread(&mut self) {
        self.kinds = None;
    }
}

/// Showcase `smoke`: "1" sets a fire's smoke 4 m ahead of the eye, at its feet; anything else takes it away.
pub(crate) fn show_smoke(state: &mut EngineState, on: bool) {
    let up = state.camera.up.normalize_or(Vec3::Y);
    let ahead = state.camera.view_matrix().row(2).truncate() * -1.0;
    let level = (ahead - up * ahead.dot(up)).normalize_or(up.any_orthonormal_vector());
    let at = state.camera.position + level * 4.0 - up * 1.6;
    state.air.smoke = on.then(|| Frames::now(state).lay(at, Quat::from_rotation_arc(Vec3::Y, up)));
}

/// This frame's air, handed to the renderer. Call before the scene is drawn, with the scene's frames set.
pub(crate) fn run(state: &mut EngineState) {
    let chosen = state.air.pin.clone().unwrap_or_else(|| state.gui_state.prefs.settings.lit_air.clone());
    let frames = Frames::now(state);
    let seconds = state.anim_clock_pin.unwrap_or_else(|| state.start_time.elapsed().as_secs_f32());
    let Some(g) = state.gpu.as_mut().filter(|g| g.renderer.world_built()) else { return };
    let kinds = state.air.kinds.get_or_insert_with(Kinds::read);
    let [wx, wy, wz, speed] = g.renderer.foliage_wind;
    let wind = Vec3::new(wx, wy, wz) * speed.max(0.0);
    let mut plumes = Vec::new();
    let mut add = |id: &str, lies: &Lies, wind: Vec3| {
        if let (Some(k), Some((at, turn))) = (kinds.plumes.iter().find(|k| k.id == id), frames.to_render(lies)) {
            plumes.push(k.over(at, turn * Vec3::Y, wind));
        }
    };
    if let Some(b) = &frames.body {
        for (at, burning) in humanity_systems::construction::fires::places(&state.game_world.world, b) {
            if burning {
                let up = at.normalize_or(glam::DVec3::Y);
                add(&kinds.fire, &Lies::Planet { body: b.clone(), at, turn: glam::DQuat::from_rotation_arc(glam::DVec3::Y, up) }, wind);
            }
        }
    }
    if let Some(l) = &state.air.smoke {
        add(&kinds.fire, l, if frames.body.is_some() { wind } else { Vec3::ZERO });
    }
    // The nearest ones, when there are more than can be drawn.
    plumes.sort_by(|a, b| a.base.distance_squared(frames.eye).total_cmp(&b.base.distance_squared(frames.eye)));
    plumes.truncate(PLUMES);
    // None round the figure of the Characters screen (engine/showroom_stage.rs).
    let rooms = g.renderer.room_gi.near && !state.gui_state.build.showroom_active;
    g.renderer.lit_air.level = chosen;
    g.renderer.lit_air.now = AirNow {
        dust: rooms.then(|| kinds.room_dust.haze(kinds.room_dust_mg_m3 / 1000.0)),
        fog_forward: kinds.fog_forward,
        plumes,
        seconds,
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Kinds {
        Kinds::parse(humanity_core::embedded_data::AIR_KINDS_RON).expect("data/air/kinds.ron")
    }

    #[test]
    fn the_file_reads_and_a_bad_one_is_refused() {
        let text = humanity_core::embedded_data::AIR_KINDS_RON;
        shipped();
        assert!(Kinds::parse(&text.replace("fire: \"wood_smoke\"", "fire: \"fog\"")).unwrap_err().contains("fog"));
        assert!(Kinds::parse(&text.replace("rises_m_s: ", "rises_m_s: -")).unwrap_err().contains("rises_m_s"));
    }

    /// What goes up in a second is what the fire gives off in one, at the start as the file says and, since
    /// the shader thins it by its width, at every height.
    #[test]
    fn a_plume_carries_what_the_fire_gives_off() {
        for k in &shipped().plumes {
            let p = k.over(Vec3::ZERO, Vec3::Y, Vec3::ZERO);
            let area = std::f32::consts::PI * p.radius_m * p.radius_m;
            let grams = p.haze.scatters.y / (k.of.m2_per_g * k.of.colour.1) * area * p.rises_m_s;
            assert!((grams / k.grams_s - 1.0).abs() < 1.0e-4, "{}: {grams} g/s", k.id);
        }
    }

    #[test]
    fn the_wind_leans_it_and_never_lays_it_flat() {
        let kinds = shipped();
        let k = &kinds.plumes[0];
        let breeze = k.over(Vec3::ZERO, Vec3::Y, Vec3::new(1.0, 3.0, 0.0)).lean;
        assert!(breeze.x > 0.0 && breeze.y == 0.0, "only the level part of the wind leans it");
        assert!(k.over(Vec3::ZERO, Vec3::Y, Vec3::X * 40.0).lean.length() <= 1.5 + 1.0e-5);
    }

    /// Dust in a room dims nothing you could notice across it, or every wall would look grey.
    #[test]
    fn a_rooms_dust_hides_nothing() {
        let k = shipped();
        let taken = 1.0 - (-k.room_dust.haze(k.room_dust_mg_m3 / 1000.0).takes * 10.0).exp();
        assert!(taken > 0.0 && taken < 0.01, "{taken} of a wall 10 m off");
    }
}
