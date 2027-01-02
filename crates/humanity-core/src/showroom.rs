//! Character-select showroom data (v0.441): the backdrops you can preview your avatar
//! against. Pure data (serde); the showroom render + camera live in `lib.rs` (native) and
//! the panel in `gui::pages::showroom`.

use serde::Deserialize;
use std::path::Path;

/// One showroom backdrop: a ground tint + ambient level the avatar is previewed against.
#[derive(Debug, Clone, Deserialize)]
pub struct Backdrop {
    pub id: String,
    pub name: String,
    /// Linear RGB of the ground (disc, or planet sphere) under the avatar.
    pub ground: (f32, f32, f32),
    /// Ambient light level 0..1 (brightens the avatar).
    pub ambient: f32,
    /// If true, the avatar stands on a planet SPHERE (a body like Earth/Mars/the Moon)
    /// rather than a flat ground disc. v0.449. serde-default so old data parses.
    #[serde(default)]
    pub sphere: bool,
}

/// One lamp of the little photo studio round the figure (`Stage`). It goes round with the camera.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StageLamp {
    /// Degrees round the figure from where the person looks: 0 at their back, positive to their left.
    pub round: f32,
    /// Metres over the stand's top, and from the figure's middle.
    pub up: f32,
    pub away: f32,
    pub lumens: f32,
    /// Red, green, blue, 0 to 1.
    pub colour: (f32, f32, f32),
}

/// The Characters screen's lamps and how its camera moves: `data/showroom/stage.ron`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stage {
    pub lamps: Vec<StageLamp>,
    /// How bright a white shirt facing the person is shown, whatever stands behind the figure: 1 is the screen's own white.
    pub white_shown: f32,
    /// For skin that gives back less light than the first of these, the white shirt is shown brighter too, up to so many times.
    pub dark_skin: (f32, f32),
    /// How many times brighter or dimmer than written above the lamps may get for it, (least, most).
    pub brighter: (f32, f32),
    /// How far a lamp's light goes, metres.
    pub reach_m: f32,
    /// How much the page's camera sees from top to bottom, degrees: a photographer's lens, whatever Settings has for the game.
    pub lens_deg: f32,
    /// How far from the figure the camera starts, and how near and how far the wheel takes it, metres.
    pub opens_m: f32,
    /// How far round from straight in front of the figure the camera starts, degrees.
    pub opens_round: f32,
    pub nearest_m: f32,
    pub farthest_m: f32,
    /// What the camera looks at, as a share of the figure's height: from `opens_m` and farther, and at the nearest.
    pub looks_at_far: f32,
    pub looks_at_near: f32,
    /// How long "Turn round" takes for one whole turn, seconds.
    pub turns_s: f32,
}

/// The stage's file under the data folder.
pub const STAGE_FILE: &str = "showroom/stage.ron";

impl Stage {
    /// The person's own `data/showroom/stage.ron`, or the one built into the exe when theirs is absent or does not read.
    pub fn read(data_dir: &Path) -> Self {
        crate::embedded_data::load_data_or_embedded(data_dir, STAGE_FILE, crate::data_parse::parse_ron::<Stage>).expect("the built-in stage.ron reads (a test reads it)")
    }

    /// How far round the figure is `s` seconds after "Turn round" was pressed, radians to its left: one whole turn that starts and
    /// stops gently, and then it looks at you again.
    pub fn turned(&self, s: f32) -> f32 {
        let t = s / self.turns_s.max(0.1);
        if t < 1.0 { std::f32::consts::TAU * t * t * (3.0 - 2.0 * t) } else { 0.0 }
    }

    /// How high the camera looks, metres over the stand, at a figure `height_m` tall from `away_m`: the whole of it from
    /// where the screen opens, and the nearer the camera, the nearer to the face.
    pub fn looks_at(&self, height_m: f32, away_m: f32) -> f32 {
        let near = ((self.opens_m - away_m) / (self.opens_m - self.nearest_m).max(0.01)).clamp(0.0, 1.0);
        // Most of the way up by half the way in: what a person comes nearer for is the face.
        let up = near * (2.0 - near);
        height_m * (self.looks_at_far + (self.looks_at_near - self.looks_at_far) * up)
    }
}

/// Load the backdrop list from `data/showroom/backdrops.ron`, or the copy built into the exe when
/// the file is absent or does not read. A list with none in it gives a single neutral one, so the
/// showroom always has at least one.
pub fn load_backdrops(data_dir: &Path) -> Vec<Backdrop> {
    match crate::embedded_data::load_data_or_embedded(data_dir, "showroom/backdrops.ron", crate::data_parse::parse_ron::<Vec<Backdrop>>) {
        Ok(v) if !v.is_empty() => v,
        _ => fallback(),
    }
}

fn fallback() -> Vec<Backdrop> {
    vec![Backdrop { id: "space".into(), name: "Floating in space".into(), ground: (0.05, 0.05, 0.08), ambient: 0.3, sphere: false }]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The stage built into the exe reads, and the one in the data folder is the same.
    #[test]
    fn the_shipped_stage_reads() {
        let shipped = Stage::read(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        assert_eq!(shipped, Stage::read(std::path::Path::new("no such folder")));
        assert!(!shipped.lamps.is_empty() && shipped.nearest_m < shipped.opens_m && shipped.opens_m < shipped.farthest_m);
    }

    #[test]
    fn parses_shipped_backdrops() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let b = load_backdrops(&dir);
        assert!(b.len() >= 5, "shipped backdrops should parse, got {}", b.len());
        assert!(b.iter().any(|x| x.id == "mars"), "mars backdrop present");
    }
}
