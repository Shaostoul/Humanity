//! LEAVES AND GRASS IN THE LIGHT (2026-12-25, docs/design/lighting.md section 2.4e), four things a plant's light was without:
//! light that comes THROUGH a leaf, from the sky and the lamps too; the SHADE inside a plant and on a lawn under a tree; the
//! SHEEN of leaves and blades; and the VEINS in a leaf, which let less light through than what lies between (leaf_pictures.rs). data/lighting/leaves.ron says how much of each and which level of Settings has which.
//!
//! The light is worked out in assets/shaders/pbr/81-leaves.wgsl and the tail every surface shares; how deep a leaf sits in its
//! plant, once when the plant is built, in leaf_depth.rs. The far plants' pictures (plant_impostor.wgsl) are lit the same way.

use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;

/// Its file under the data folder.
pub const FILE: &str = "lighting/leaves.ron";
/// The level a new install starts at.
pub const DEFAULT_LEVEL: &str = "full";

/// One of the levels Settings offers.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    pub through: bool,
    pub shade: bool,
    pub sheen: bool,
    pub veins: bool,
}

impl Level {
    /// Which of the four it has, one bit each, as 81-leaves.wgsl reads them (`LEAF_THROUGH`, `LEAF_SHADE`, `LEAF_SHEEN`, `LEAF_VEINS`).
    pub fn parts(&self) -> u32 {
        u32::from(self.through) | u32::from(self.shade) << 1 | u32::from(self.sheen) << 2 | u32::from(self.veins) << 3
    }
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leaves {
    pub levels: Vec<Level>,
    pub green_passes: (f32, f32, f32),
    pub petal_passes: f32,
    pub leaf_rough: f32,
    pub blade_rough: f32,
    pub inside: Inside,
}

/// How the shade inside a plant is worked out (leaf_depth.rs), each as the file says.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inside {
    pub shades: f32,
    pub cell_m: f32,
    pub least: f32,
}

impl Leaves {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let l: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !l.levels.iter().any(|v| v.id == DEFAULT_LEVEL) {
            return Err(format!("there is no level called {DEFAULT_LEVEL}"));
        }
        let (r, g, b) = l.green_passes;
        let within = [
            ("green_passes", r.min(g).min(b), 0.0, 5.0),
            ("green_passes", r.max(g).max(b), 0.0, 5.0),
            ("petal_passes", l.petal_passes, 0.0, 5.0),
            ("leaf_rough", l.leaf_rough, 0.1, 1.0),
            ("blade_rough", l.blade_rough, 0.1, 1.0),
            ("shades", l.inside.shades, 0.0, 2.0),
            ("cell_m", l.inside.cell_m, 0.02, 0.5),
            ("least", l.inside.least, 0.01, 1.0),
        ];
        match within.into_iter().find(|(_, v, lo, hi)| !(lo..=hi).contains(&v)) {
            Some((what, v, lo, hi)) => Err(format!("{what} must be {lo} to {hi}, not {v}")),
            None => Ok(l),
        }
    }

    /// The file as it is now, or the built-in one where it does not read.
    pub fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in lighting/leaves.ron reads (a test reads it)")
    }

    /// The level `id` names, or the default's.
    pub fn level(&self, id: &str) -> &Level {
        let named = |id: &str| self.levels.iter().find(|l| l.id == id);
        named(id).or_else(|| named(DEFAULT_LEVEL)).expect("parse wants the default")
    }
}

/// The levels Settings offers, read once a run.
pub fn levels() -> &'static [Level] {
    static LEVELS: std::sync::OnceLock<Vec<Level>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| Leaves::read().levels)
}

/// The renderer's own.
pub struct LeafLight {
    leaves: Leaves,
    /// The level Settings chose.
    pub level: String,
    /// The showcase pin `leaf_light`, whatever Settings says (`Pin::parse`).
    pub pin: Option<Pin>,
}

/// What the showcase pin asks for: a level, or some of the four by themselves, to measure each alone.
#[derive(Debug, Clone, PartialEq)]
pub enum Pin {
    Level(String),
    Parts(u32),
}

impl Pin {
    /// "auto" is Settings; a level's id; "none"; or one or more of "through", "shade", "sheen" and "veins" with a + between.
    pub fn parse(text: &str) -> Option<Self> {
        let part = |t: &str| match t {
            "none" => Some(0),
            "through" => Some(1),
            "shade" => Some(2),
            "sheen" => Some(4),
            "veins" => Some(8),
            _ => None,
        };
        match text {
            "auto" => None,
            t => Some(t.split('+').map(part).try_fold(0, |all, p| Some(all | p?)).map_or_else(|| Self::Level(t.to_string()), Self::Parts)),
        }
    }
}

impl Default for LeafLight {
    fn default() -> Self {
        Self { leaves: Leaves::read(), level: DEFAULT_LEVEL.to_string(), pin: None }
    }
}

impl LeafLight {
    /// Which of the four parts are on (`Level::parts`).
    fn parts(&self) -> u32 {
        match &self.pin {
            Some(Pin::Parts(p)) => *p,
            Some(Pin::Level(id)) => self.leaves.level(id).parts(),
            None => self.leaves.level(&self.level).parts(),
        }
    }

    /// How the shade inside a plant is worked out, while it is on.
    pub fn inside(&self) -> Option<Inside> {
        (self.parts() & 2 != 0).then_some(self.leaves.inside)
    }

    /// The camera block's rows (`CameraUniforms::leaves`): what a green leaf passes on, by colour, and which of the three
    /// parts are on; then the roughness of a leaf and of a blade, and what a petal passes on.
    pub fn camera_rows(&self) -> [[f32; 4]; 2] {
        let l = &self.leaves;
        let (r, g, b) = l.green_passes;
        [[r, g, b, self.parts() as f32], [l.leaf_rough, l.blade_rough, l.petal_passes, 0.0]]
    }

    /// data/lighting/leaves.ron was saved.
    pub fn reread(&mut self) {
        self.leaves = Leaves::read();
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "leaves_tests.rs"]
mod tests;
