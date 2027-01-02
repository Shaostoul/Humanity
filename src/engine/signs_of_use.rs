//! SIGNS OF USE (2027-01-01, docs/design/surface-marks.md, "Signs of use"): what people leave on the paving round the benches, bins, taps and
//! notice boards of the streets: the stone polished where their shoes rest, crumbs, a spilled coffee, drops under a tap. Which and where is
//! data/marks/used.ron, by machine; where a thing stands deals its own, so everybody aboard sees the same ones and nothing is kept or sent.
//! They are marks like the others (engine/marks.rs), and only on paving: crumbs lie in the grass unseen.

use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use serde::Deserialize;

use super::street_grass::dice;
use crate::engine::state::EngineState;

/// data/marks/used.ron.
pub(crate) type Used = BTreeMap<String, Vec<Sign>>;

/// One row of it.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Sign {
    pub kind: String,
    at: (f32, f32),
    #[serde(default)]
    spread: (f32, f32),
    #[serde(default = "one")]
    many: u32,
    #[serde(default = "all")]
    chance: f32,
    #[serde(default = "all")]
    strength: f32,
    #[serde(default)]
    both: bool,
}

fn one() -> u32 {
    1
}

fn all() -> f32 {
    1.0
}

/// A thing on paving: its machine, its foot in ship metres, and which way it looks, degrees.
pub(crate) type Stands = (String, Vec3, f32);

/// One mark: its kind's id, where (ship metres), which way it lies, its number and how plain it is.
pub(crate) struct Left<'a> {
    pub kind: &'a str,
    pub at: Vec3,
    pub ahead: Vec3,
    pub seed: u16,
    pub strength: f32,
}

/// What a file holds, or what is wrong with it. `known`: is there such a kind of mark.
pub(crate) fn parse(text: &str, known: impl Fn(&str) -> bool) -> Result<Used, String> {
    let used: Used = ron::from_str(text).map_err(|e| e.to_string())?;
    for (machine, s) in used.iter().flat_map(|(m, rows)| rows.iter().map(move |s| (m, s))) {
        let wrong = |what: &str| Err(format!("{machine}, {}: {what}", s.kind));
        if !known(&s.kind) {
            return wrong("no kind of mark is called that");
        }
        if [s.at.0, s.at.1, s.spread.0, s.spread.1].iter().any(|v| v.is_nan() || v.abs() > 3.0) || s.spread.0 < 0.0 || s.spread.1 < 0.0 {
            return wrong("at and spread go up to 3 m, and spread is not less than 0");
        }
        if !(1..=20).contains(&s.many) || !(0.0..=1.0).contains(&s.chance) || !(0.0..=1.0).contains(&s.strength) {
            return wrong("many goes from 1 to 20, chance and strength from 0 to 1");
        }
    }
    Ok(used)
}

/// Those of the things the ship sets out within `reach` of `eye` (ship metres) that stand on paving.
pub(crate) fn on_paving(state: &EngineState, reach: f32) -> Vec<Stands> {
    let eye = state.eye_home();
    let floors: Vec<_> = state.zone_view.street_things().into_iter().flat_map(|(_, f)| f.flatten()).collect();
    let paved = |p: Vec3| {
        let (x, z) = (f64::from(p.x), f64::from(p.z));
        // In the halls under the homes everything is.
        p.y < -4.0 || floors.iter().any(|f| (f.ends_x[0]..=f.ends_x[1]).contains(&x) && f.plate_at(z).rem_euclid(f.per()) == 0)
    };
    let foot = |t: &humanity_ship::shown_home::Shown| Vec3::new(t.placed.pos.0, t.placed.floor_y, t.placed.pos.2);
    super::set_out::near(state).iter().map(|t| (t, foot(t))).filter(|(_, p)| p.distance(eye) < reach && paved(*p)).map(|(t, p)| (t.kind.clone(), p, t.placed.rotation)).collect()
}

/// What lies round one of them.
pub(crate) fn round<'a>(used: &'a Used, (machine, foot, faces): &Stands) -> Vec<Left<'a>> {
    let Some(rows) = used.get(machine) else { return Vec::new() };
    let front = Quat::from_rotation_y(faces.to_radians());
    // To the decimetre, so that it is the same from wherever it is reckoned.
    let place = humanity_ship::wall_paintings::seed(&[foot.x, foot.z].map(|v| (v * 10.0).round() as i64 as u64));
    let mut out = Vec::new();
    for (n, s) in rows.iter().enumerate() {
        for side in 0..1 + u32::from(s.both) {
            for k in 0..s.many {
                let own = place.wrapping_add(((n as u32) << 10) + (side << 8) + k * 7);
                let die = |i: u32| dice([i64::from(own), 0, 0, 0], i);
                if die(0) >= s.chance {
                    continue;
                }
                let off = Vec3::new(s.at.0 + (2.0 * die(1) - 1.0) * s.spread.0, 0.0, s.at.1 + (2.0 * die(2) - 1.0) * s.spread.1);
                let turned = if side == 1 { front * Quat::from_rotation_y(std::f32::consts::PI) } else { front };
                // Lengthwise away from the thing, more or less.
                let ahead = turned * Quat::from_rotation_y((die(3) - 0.5) * 1.2) * Vec3::Z;
                out.push(Left { kind: &s.kind, at: *foot + turned * off, ahead, seed: (die(4) * 65_535.0) as u16, strength: s.strength * (0.75 + 0.25 * die(5)) });
            }
        }
    }
    out
}

#[cfg(test)]
#[path = "signs_of_use_tests.rs"]
mod tests;
