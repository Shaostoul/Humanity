//! WHAT AN EYE MAKES OF SOMETHING MUCH BRIGHTER THAN THE REST (2026-12-23, docs/design/lighting.md section 2.8b).
//!
//! From a dark street a lit room is two hundred times brighter than the ground in front of it. A camera set for the street
//! shows the window as a white hole; a person there sees the lamp, the wallpaper and who is home, because the few cells that look at the
//! window have closed down by themselves. The Sun's light on things was held to that already (`sun_shown`); this does
//! the same for everything else, once the picture is finished: what is up to [`Numbers::beyond`] times as bright as what
//! the eye is used to is shown as it is, and of every doubling past that a share is left ([`Numbers::keeps`]). Its colour
//! stays. How far it closes down goes by the bright things round a spot, so the room behind a window keeps its light and
//! dark; and only by the bright ones, so the window gets no rim and the wall beside it no halo.
//!
//! `present.wgsl` `own_share` does it, on what [`Numbers::told`] sends.

use serde::Deserialize;

use super::curve::LUX_PER_UNIT;

/// Where it begins and how much it does (`own` in data/lighting/exposure.ron).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// How many times as bright as what the eye is used to a thing is before that part of the eye closes down.
    pub beyond: f32,
    /// How much of each doubling past that is still seen: 1 is none held back, 0 all of it.
    pub keeps: f32,
}

impl Numbers {
    /// What is wrong with them.
    pub fn check(&self) -> Result<(), String> {
        if self.beyond >= 1.0 && self.beyond.is_finite() && (0.0..=1.0).contains(&self.keeps) { Ok(()) } else { Err("own: beyond is 1 or more, and keeps is 0 to 1".into()) }
    }

    /// For the present pass, on light multiplied by `exposure`, to an eye used to `used_to` nits: the light it begins at (0:
    /// never), and what is left of a doubling.
    pub fn told(&self, exposure: f32, used_to: f32) -> [f32; 2] {
        [self.beyond * exposure * used_to / LUX_PER_UNIT, self.keeps]
    }
}

#[cfg(test)]
mod tests {
    use super::super::curve::Look;
    use super::*;

    /// By day nothing on the ground is held back, white paper in full sun included; in a dark street a lit room is.
    /// Seen red 2026-12-23 with the exposure left out.
    #[test]
    fn by_day_nothing_is_held_back_and_at_night_a_lit_room_is() {
        let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
        let shown = |nits: f32, used_to: f32| {
            let e = look.exposure_for(used_to);
            (nits * e / LUX_PER_UNIT, look.own.told(e, used_to)[0])
        };
        for (nits, used_to, held, what) in [
            (36_000.0, 7300.0, false, "a white page at noon"),
            (36_000.0, 16_000.0, false, "the same on a beach"),
            (50.0, 30.0, false, "a lit wall from inside its room"),
            (3.0, 0.4, false, "the pool under a street lamp"),
            (40.0, 0.4, true, "a lit room from the street"),
            (4000.0, 0.4, true, "a lamp's own face"),
        ] {
            let (light, from) = shown(nits, used_to);
            assert_eq!(light > from, held, "{what}: {light} against {from}");
        }
        assert!(Numbers { beyond: 0.5, keeps: 0.3 }.check().is_err() && Numbers { beyond: 8.0, keeps: 1.5 }.check().is_err());
    }
}
