//! A LIGHT YOU CARRY (2026-12-23, docs/design/lighting.md "A light you carry").
//!
//! WHAT WAS WRONG. The flashlight, the headlamp and the lanterns were rows in data/items.csv and gave
//! no light at all, so in a dark room or on a planet at night there was nothing to do but wait.
//!
//! WHAT IT DOES. The light key turns one on and off. It is a lamp like any in a ceiling: a real beam in
//! lumens that falls off with distance, throws shadows (renderer/local_shadows.rs), lights the room it is
//! in by what bounces off its walls (renderer/room_probes.rs), and that eyes adapt to. Which one, how
//! bright, how far and where it is held are data/lighting/held_lights.ron, read again when saved.
//!
//! NOBODY HAS TO OWN ONE (the gear rule, CLAUDE.md "Dual modes"): with none in the pack the key turns on
//! the one marked `always`.
//!
//! LEFT OUT. Batteries do not run down, and other players do not see yours yet.
//!
//! BUDGET (stated before it was built): one lamp, whose one shadow view is drawn every frame it moves,
//! at most 0.2 ms of graphics time; nothing while it is off; nothing sent or saved.

use glam::Vec3;
use serde::Deserialize;

use crate::engine::state::EngineState;
use crate::renderer::light::{beam_solid_angle, units, RoomLight};
use humanity_core::ecs::components::Controllable;
use humanity_systems::inventory::Inventory;

/// Under the data folder.
pub(crate) const HELD_LIGHTS_PATH: &str = "lighting/held_lights.ron";
/// How far ahead of the eyes a beam held to one side meets the middle of the view, metres.
const MEETS_M: f32 = 8.0;

/// One light, as data/lighting/held_lights.ron says it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct HeldLight {
    pub item: String,
    #[serde(default)]
    pub always: bool,
    pub lumens: f32,
    pub color: [f32; 3],
    pub range_m: f32,
    #[serde(default)]
    pub beam_deg: Option<(f32, f32)>,
    pub place_m: [f32; 3],
}

/// What the engine keeps: whether it is on, and the lights there are.
#[derive(Debug, Default)]
pub(crate) struct Carried {
    pub on: bool,
    lights: Vec<HeldLight>,
}

impl HeldLight {
    fn parse(text: &str) -> Result<Vec<Self>, String> {
        // A beam is written (5.0, 20.0), without the Some( ) of the file format's own.
        let ron = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let lights: Vec<Self> = ron.from_str(text).map_err(|e| e.to_string())?;
        for l in &lights {
            let numbers = [l.lumens, l.range_m, l.color[0], l.color[1], l.color[2], l.place_m[0], l.place_m[1], l.place_m[2]];
            if numbers.iter().any(|n| !n.is_finite()) || l.lumens < 0.0 || !(0.5..=200.0).contains(&l.range_m) {
                return Err(format!("{}: lumens must be 0 or more and range_m 0.5 to 200", l.item));
            }
            if l.beam_deg.is_some_and(|(i, o)| !(i >= 0.0 && i < o && o <= 85.0)) {
                return Err(format!("{}: beam_deg must go from the middle out, 0 to 85", l.item));
            }
        }
        if lights.iter().filter(|l| l.always).count() != 1 {
            return Err("one light, and only one, must be marked always".into());
        }
        Ok(lights)
    }

    /// The data folder's lights, or the shipped ones when the file is missing or does not read (said in
    /// the log).
    fn read() -> Vec<Self> {
        humanity_core::embedded_data::load_data_or_embedded(&humanity_core::storage::data_dir(), HELD_LIGHTS_PATH, |bytes| {
            Self::parse(std::str::from_utf8(bytes).map_err(|e| e.to_string())?)
        })
        .expect("the built-in data/lighting/held_lights.ron reads (a test reads it)")
    }

    /// The lamp it is, held by someone whose eyes are at `eye`, looking along `ahead`.
    fn lamp(&self, eye: Vec3, right: Vec3, up: Vec3, ahead: Vec3) -> RoomLight {
        let [r, u, a] = self.place_m;
        let at = eye + right * r + up * u + ahead * a;
        match self.beam_deg {
            Some((inner, outer)) => {
                let candela = units(self.lumens / beam_solid_angle(inner, outer), self.color);
                RoomLight::spot(at, self.color, candela, self.range_m, eye + ahead * MEETS_M - at, inner, outer)
            }
            None => RoomLight::lamp(at, self.color, self.lumens, self.range_m),
        }
    }
}

/// The one to turn on: the first whose item is carried, else the one everybody has.
fn pick<'a>(lights: &'a [HeldLight], carries: impl Fn(&str) -> bool) -> Option<&'a HeldLight> {
    lights.iter().find(|l| carries(&l.item)).or_else(|| lights.iter().find(|l| l.always))
}

/// The light key.
pub(crate) fn toggle(state: &mut EngineState) {
    state.carried_light.on = !state.carried_light.on;
}

/// data/lighting/held_lights.ron was saved: read it again on the next frame it is needed.
pub(crate) fn reread(state: &mut EngineState) {
    state.carried_light.lights.clear();
}

/// The light in your hand this frame, in render space; None while it is off.
pub(crate) fn lamp(state: &mut EngineState) -> Option<RoomLight> {
    if !state.carried_light.on {
        return None;
    }
    if state.carried_light.lights.is_empty() {
        state.carried_light.lights = HeldLight::read();
    }
    let world = &state.game_world.world;
    let mut players = world.query::<(&Inventory, &Controllable)>();
    let pack = players.iter().next().map(|(inv, _)| inv);
    let light = pick(&state.carried_light.lights, |id| pack.is_some_and(|p| p.has_item(id, 1)))?;
    // The way the view looks, from the view itself (first person, over the shoulder, on a planet), and
    // the player's own eyes: from over the shoulder the view stands behind them.
    let view = state.camera.view_matrix().inverse();
    let along = |v: Vec3| view.transform_vector3(v).normalize_or_zero();
    Some(light.lamp(state.camera.position, along(Vec3::X), along(Vec3::Y), along(Vec3::NEG_Z)))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Vec<HeldLight> {
        HeldLight::parse(humanity_core::embedded_data::LIGHTING_HELD_LIGHTS_RON).expect("the shipped lights read")
    }

    /// It joins the lamps before the nearest are picked (renderer/lamp_slabs.rs): with one more than the slices
    /// hold every pixel asks every lamp.
    #[test]
    fn it_is_one_of_the_lamps_that_are_kept() {
        let frame = include_str!("frame_world_passes.rs");
        let at = |what: &str| frame.find(what).unwrap_or_else(|| panic!("the frame has {what}"));
        assert!(at("held_light::lamp(state)") < at("lamp_slabs::keep_nearest("), "added after the cut");
    }

    /// Every light is a thing you can have, and the best one you have is the one that comes on;
    /// with nothing in the pack there is still a light.
    #[test]
    fn the_key_turns_on_the_best_light_you_have() {
        let lights = shipped();
        let items = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/items.csv"));
        for l in &lights {
            assert!(items.lines().any(|row| row.starts_with(&format!("{},", l.item))), "{} is in data/items.csv", l.item);
        }
        let on = |pack: &[&str]| pick(&lights, |id| pack.contains(&id)).unwrap().item.clone();
        assert_eq!(on(&[]), "flashlight_0");
        assert_eq!(on(&["lantern_oil_0"]), "lantern_oil_0");
        assert_eq!(on(&["lantern_oil_0", "headlamp_0"]), "headlamp_0");
    }

    /// A flashlight's beam: on its axis a wall 5 m off gets about 58 lux (300 lumens in a 20 degree
    /// beam is 1,450 candela), and the beam held at the hip crosses the middle of the view 8 m ahead.
    #[test]
    fn a_flashlight_is_as_bright_as_a_real_one() {
        let lights = shipped();
        let torch = lights.iter().find(|l| l.always).unwrap().lamp(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        let candela = torch.intensity * crate::renderer::light::luminance(torch.color) * crate::renderer::light::LUX_PER_UNIT;
        assert!((1_300.0..1_600.0).contains(&candela), "{candela} candela");
        let (to, d) = (Vec3::NEG_Z * MEETS_M - torch.pos, torch.dir);
        assert!(to.normalize().dot(d) > 0.99999, "it meets the view: {to} along {d}");
        assert!(torch.pos.z < -0.3, "it is ahead of the body: {}", torch.pos);
        // A lantern shines all round.
        let lantern = lights.iter().find(|l| l.item == "lantern_battery_0").unwrap().lamp(Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::NEG_Z);
        assert_eq!(lantern.cos_outer, -1.0);
    }

    /// A file that would leave someone in the dark, or a beam inside out, is refused with a reason.
    #[test]
    fn a_file_that_cannot_work_is_refused() {
        let one = |always: bool, beam: &str| {
            format!("[(item: \"flashlight_0\", always: {always}, lumens: 1.0, color: (1.0, 1.0, 1.0), range_m: 5.0, beam_deg: {beam}, place_m: (0.0, 0.0, 0.3))]")
        };
        assert!(HeldLight::parse(&one(true, "(5.0, 20.0)")).is_ok());
        assert!(HeldLight::parse(&one(false, "(5.0, 20.0)")).unwrap_err().contains("always"));
        assert!(HeldLight::parse(&one(true, "(20.0, 5.0)")).unwrap_err().contains("beam_deg"));
    }
}
