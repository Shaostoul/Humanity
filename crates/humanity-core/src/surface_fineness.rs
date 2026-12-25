//! How fine a surface is up close (docs/design/surface-relief.md, "Soft edges and detail at every size",
//! 2026-12-24): how wide its hard edges are rounded, and bumps of every size with one colour and one gloss that
//! follow them; and what years of use and weather leave on it (`Lived`). Shared by a ship's looks (data/ship/looks.ron) and the other kinds of surface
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

/// What years of use and weather leave on a surface (2026-12-24, assets/shaders/pbr/91-lived-in.wgsl): how much of each,
/// 0 none to 1. Where each comes the shader works out: nothing is placed by hand.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Lived {
    /// On tops, over their edges, in joints and at the foot, out of doors.
    pub moss: f32,
    /// Round pale and yellow colonies, out of doors.
    pub lichen: f32,
    /// Soil the rain throws up on the lowest 20 cm of what stands out of doors.
    pub splash: f32,
    /// Dark runs down from an upper edge the rain reaches.
    pub streaks: f32,
    /// Paint gone from the edges, and `under`, sRGB, is what shows there.
    pub worn: f32,
    /// On tops and along inner corners, indoors.
    pub dust: f32,
    pub under: (u8, u8, u8),
}

impl Default for Lived {
    fn default() -> Self {
        Lived { moss: 0.0, lichen: 0.0, splash: 0.0, streaks: 0.0, worn: 0.0, dust: 0.0, under: (150, 118, 84) }
    }
}

impl Lived {
    /// What is wrong with it, in words for whoever edits the file.
    pub fn check(&self) -> Result<(), String> {
        if [self.moss, self.lichen, self.splash, self.streaks, self.worn, self.dust].iter().any(|v| !(0.0..=1.0).contains(v)) {
            return Err("lived: moss, lichen, splash, streaks, worn and dust go from 0 to 1".into());
        }
        Ok(())
    }
}

/// What a material carries (the shader's `material.relief`): how raised it is, how fine up close (two rows), and what
/// time has left on it (two rows).
pub type Rows = [[f32; 4]; 5];

/// Those rows. `raised` and `edge_mm` are millimetres.
pub fn rows(raised_mm: [f32; 4], edge_mm: f32, detail: Option<&Detail>, lived: Option<&Lived>) -> Rows {
    let mut rows = Rows::default();
    rows[0] = raised_mm.map(|mm| mm * 0.001);
    rows[1][0] = edge_mm * 0.001;
    if let Some(d) = detail {
        rows[1] = [edge_mm * 0.001, d.high_mm * 0.001, d.widest_mm * 0.001, d.falls];
        rows[2] = [d.worn, d.colour, d.gloss, 0.0];
    }
    if let Some(l) = lived {
        let under = (l.under.0 as u32) << 16 | (l.under.1 as u32) << 8 | l.under.2 as u32;
        rows[3] = [l.moss, l.lichen, l.splash, l.streaks];
        rows[4] = [l.worn, l.dust, under as f32, 0.0];
    }
    rows
}
