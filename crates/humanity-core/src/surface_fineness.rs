//! How fine a surface is up close (docs/design/surface-relief.md, "Soft edges and detail at every size",
//! 2026-12-24): how wide its hard edges are rounded, and bumps of every size with one colour and one gloss that
//! follow them. Shared by a ship's looks (data/ship/looks.ron) and the other kinds of surface
//! (data/materials/surface_relief.ron), so both files say it with the same words.

use serde::{Deserialize, Serialize};

/// Bumps on bumps, as real stone and plaster have them. Every number is judged by eye against the real thing.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Detail {
    /// How high the widest bumps are, millimetres, and how wide.
    pub high_mm: f32,
    pub widest_mm: f32,
    /// How high the next size is beside the one before it, each 2.17 times narrower: 0.46 keeps every size as
    /// steep as the last, more is rougher the closer one looks, less is smoother.
    pub falls: f32,
    /// How much smoother the tops are than the hollows, 0 to 1: weather and hands wear the tops first.
    #[serde(default)]
    pub worn: f32,
    /// How much lighter the tops are than the hollows, 0 to 1.
    #[serde(default)]
    pub colour: f32,
    /// How much glossier the tops are, 0 to 1.
    #[serde(default)]
    pub gloss: f32,
}

impl Detail {
    /// What is wrong with it, in words for whoever edits the file.
    pub fn check(&self) -> Result<(), String> {
        if !(0.0..=200.0).contains(&self.high_mm) || !(1.0..=5000.0).contains(&self.widest_mm) {
            return Err(format!("detail: {} mm high and {} mm wide; at most 200 high, and 1 to 5000 wide", self.high_mm, self.widest_mm));
        }
        if [self.falls, self.worn, self.colour, self.gloss].iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("detail: falls, worn, colour and gloss go from 0 to 1".into());
        }
        Ok(())
    }
}

/// The last two rows of the shader's `material.relief`: metres, then the shares.
pub fn rows(edge_mm: f32, detail: Option<&Detail>) -> [[f32; 4]; 2] {
    match detail {
        Some(d) => [[edge_mm * 0.001, d.high_mm * 0.001, d.widest_mm * 0.001, d.falls], [d.worn, d.colour, d.gloss, 0.0]],
        None => [[edge_mm * 0.001, 0.0, 0.0, 0.0], [0.0; 4]],
    }
}
