//! LEAVES AND PETALS THAT GLOW (2026-12-26): `leaf_lights` in data/plants_visual.ron, whose numbers are explained there. A kind of leaf
//! (`leaf_shape`) that has a row glows after dark along its outline and its veins, fading inward by a pattern
//! (assets/shaders/pbr/88-leaf-light.wgsl; src/engine/leaf_lights.rs hands it the rows).

use std::collections::BTreeMap;

use humanity_core::uses::Uses;
use serde::Deserialize;

/// How the light fades from the outline inward. The order is the shader's numbers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Pattern {
    Smooth,
    Wisps,
    Cells,
    Freckles,
    Frost,
    Ripples,
}

impl Pattern {
    pub const ALL: [Self; 6] = [Self::Smooth, Self::Wisps, Self::Cells, Self::Freckles, Self::Frost, Self::Ripples];
}

/// How one kind of leaf or petal glows. Lengths are shares of its own length.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafLight {
    pub pattern: Pattern,
    pub depth: f32,
    #[serde(default = "tenth")]
    pub size: f32,
    #[serde(default = "half")]
    pub wild: f32,
    pub nits: f32,
    /// Left out: the leaf's or the petal's own.
    #[serde(default)]
    pub color: Option<[f32; 3]>,
    #[serde(default)]
    pub deepens: f32,
    #[serde(default)]
    pub veins: f32,
}

fn tenth() -> f32 {
    0.1
}
fn half() -> f32 {
    0.5
}

impl LeafLight {
    fn check(&self) -> Result<(), String> {
        let color = self.color.unwrap_or([1.0; 3]);
        for (name, v, lo, hi) in [
            ("depth", self.depth, 0.005, 0.25),
            ("size", self.size, 0.005, 1.0),
            ("wild", self.wild, 0.0, 1.0),
            ("nits", self.nits, 0.0, 50.0),
            ("deepens", self.deepens, 0.0, 1.0),
            ("veins", self.veins, 0.0, 1.5),
            ("color", color[0], 0.0, 1.0),
            ("color", color[1], 0.0, 1.0),
            ("color", color[2], 0.0, 1.0),
        ] {
            if !(lo..=hi).contains(&v) {
                return Err(format!("{name} is {v}: between {lo} and {hi}"));
            }
        }
        if color.iter().all(|c| *c <= 0.0) {
            return Err("color is black: it would send nothing".into());
        }
        Ok(())
    }
}

/// `leaf_lights` in data/plants_visual.ron.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LeafLights {
    pub uses: Uses,
    /// How much of its light a leaf still has once it is only a few pixels long.
    pub from_afar: f32,
    /// How far round the middle of a town they glow, metres, and how much is left far from any.
    pub town_m: f32,
    pub away: f32,
    /// How every kind that has a row glows with `uses: Real`.
    pub real: LeafLight,
    /// By the name of its shape, a row of `leaf_shapes`.
    pub kinds: BTreeMap<String, LeafLight>,
}

impl LeafLights {
    /// The kinds that glow just now, by name.
    pub fn now(&self) -> impl Iterator<Item = (&String, LeafLight)> {
        self.kinds.iter().map(|(name, l)| (name, if self.uses == Uses::Real { self.real } else { *l }))
    }

    /// What is wrong with it, `known` saying which shapes there are.
    pub fn check(&self, known: &dyn Fn(&str) -> bool) -> Result<(), String> {
        for (name, v, lo, hi) in [("from_afar", self.from_afar, 0.0, 1.0), ("town_m", self.town_m, 5.0, 5000.0), ("away", self.away, 0.0, 1.0)] {
            if !(lo..=hi).contains(&v) {
                return Err(format!("{name} is {v}: between {lo} and {hi}"));
            }
        }
        self.real.check().map_err(|e| format!("real: {e}"))?;
        for (name, l) in &self.kinds {
            if !known(name) {
                return Err(format!("leaf_shapes has no {name}"));
            }
            l.check().map_err(|e| format!("{name}: {e}"))?;
        }
        Ok(())
    }
}
