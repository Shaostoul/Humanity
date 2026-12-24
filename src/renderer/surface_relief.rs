//! SURFACE RELIEF (2026-12-23, docs/design/surface-relief.md): stones, bark and the joints between bricks and
//! boards are raised instead of painted on, and shade each other. assets/shaders/pbr/89-surface-relief.wgsl does
//! it (parallax occlusion mapping, Tatarchuk 2006); this holds data/materials/surface_relief.ron, the level
//! Settings chose, and what of both goes to the camera's block (`rows`) and to each material (`of_type`).

use std::collections::BTreeMap;

use humanity_core::embedded_data::load_data_or_embedded;
use serde::Deserialize;

use super::Renderer;

/// Its file under the data folder.
pub const FILE: &str = "materials/surface_relief.ron";
/// The level a new install starts at.
pub const DEFAULT_LEVEL: &str = "full";
/// The most ground materials the camera's block has room for (two rows of four).
pub const GROUND_ROOM: usize = 8;

/// How finely the relief is worked out. No steps is off.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Level {
    pub id: String,
    pub most: u32,
    pub least: u32,
    pub shade: u32,
}

/// How raised a kind of surface is, millimetres (the file says what each is).
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Kind {
    pub joint_mm: f32,
    pub round_mm: f32,
    pub uneven_mm: f32,
    pub grain_mm: f32,
}

impl Kind {
    /// The shader's `material.relief`: the same four in metres.
    fn pack(&self) -> [f32; 4] {
        [self.joint_mm, self.round_mm, self.uneven_mm, self.grain_mm].map(|mm| mm * 0.001)
    }
}

/// The type of a ship's look (`humanity_ship::ship_looks::MATERIAL_TYPE`, which a relay's build has not).
const SHIP_LOOK: f32 = 29.0;

/// The material types (90-fragment-main.wgsl) that take their relief from the file, by its names. A ship's look
/// (type 29) brings its own (`humanity_ship::ship_looks::Look::shader_relief`).
const KINDS: [(&str, f32); 6] = [("panels", 0.0), ("concrete", 2.0), ("wood", 3.0), ("leather", 7.0), ("rust", 9.0), ("bark", 22.0)];

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relief {
    pub reach_m: f32,
    pub levels: Vec<Level>,
    pub ground_mm: BTreeMap<String, f32>,
    pub kinds: BTreeMap<String, Kind>,
}

impl Relief {
    pub(crate) fn parse(text: &str) -> Result<Self, String> {
        let r: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(1.0..=100.0).contains(&r.reach_m) {
            return Err("reach_m goes from 1 to 100".into());
        }
        if !r.levels.iter().any(|l| l.id == DEFAULT_LEVEL) {
            return Err(format!("there is no level called {DEFAULT_LEVEL}"));
        }
        if let Some(l) = r.levels.iter().find(|l| l.most > 64 || l.least > l.most || l.shade > 32) {
            return Err(format!("{}: at most 64 steps down and 32 of shade, and least no more than most", l.id));
        }
        if let Some((id, mm)) = r.ground_mm.iter().find(|(_, mm)| !(0.0..=500.0).contains(*mm)) {
            return Err(format!("ground_mm: {id} is {mm}, and goes from 0 to 500"));
        }
        for (id, k) in &r.kinds {
            if !KINDS.iter().any(|(name, _)| name == id) {
                return Err(format!("kinds: there is no kind called {id}"));
            }
            if k.joint_mm.abs() > 200.0 || [k.round_mm, k.uneven_mm, k.grain_mm].iter().any(|mm| !(0.0..=200.0).contains(mm)) {
                return Err(format!("kinds: {id} goes past 200 mm, or below 0 where only joint_mm may"));
            }
        }
        Ok(r)
    }

    fn read() -> Self {
        load_data_or_embedded(&humanity_core::storage::data_dir(), FILE, |b| Self::parse(std::str::from_utf8(b).map_err(|e| e.to_string())?))
            .expect("the built-in materials/surface_relief.ron reads (a test reads it)")
    }

    /// The level `id` names, or the default's.
    pub fn level(&self, id: &str) -> &Level {
        let named = |id: &str| self.levels.iter().find(|l| l.id == id);
        named(id).or_else(|| named(DEFAULT_LEVEL)).expect("parse wants the default")
    }

    /// The camera's rows: how to look, then how deep each of the `grounds` goes, in their order.
    fn rows(&self, level: &Level, grounds: &[String]) -> [[f32; 4]; 3] {
        let mut rows = [[0.0; 4]; 3];
        if level.most > 0 {
            rows[0] = [level.most as f32, level.least as f32, self.reach_m, level.shade as f32];
            for (i, id) in grounds.iter().take(GROUND_ROOM).enumerate() {
                rows[1 + i / 4][i % 4] = self.ground_mm.get(id).copied().unwrap_or(0.0) * 0.001;
            }
        }
        rows
    }
}

/// The levels Settings offers, read once a run.
pub fn levels() -> &'static [Level] {
    static LEVELS: std::sync::OnceLock<Vec<Level>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| Relief::read().levels)
}

/// The renderer's own: the file as last read, and which level shows.
pub struct SurfaceRelief {
    rows: Relief,
    grounds: Vec<String>,
    /// The level Settings chose.
    pub level: String,
    /// The showcase pin `surface_relief`: a level whatever Settings says.
    pub pin: Option<String>,
}

impl Default for SurfaceRelief {
    fn default() -> Self {
        let grounds = super::ground_textures::material_table().materials.into_iter().map(|m| m.id).collect();
        Self { rows: Relief::read(), grounds, level: DEFAULT_LEVEL.to_string(), pin: None }
    }
}

impl SurfaceRelief {
    /// The camera's rows for this frame (`Camera::relief`).
    pub fn camera_rows(&self) -> [[f32; 4]; 3] {
        self.rows.rows(self.rows.level(self.pin.as_deref().unwrap_or(&self.level)), &self.grounds)
    }

    /// What a material of `material_type` has of its own; None for a ship's look, which brings it.
    pub fn of_type(&self, material_type: f32) -> Option<[f32; 4]> {
        if material_type == SHIP_LOOK {
            return None;
        }
        let kind = KINDS.iter().find(|(_, t)| *t == material_type).and_then(|(id, _)| self.rows.kinds.get(*id));
        Some(kind.map(Kind::pack).unwrap_or_default())
    }
}

impl Renderer {
    /// Give material `idx` its look's relief (`Look::shader_relief`).
    pub fn set_relief(&mut self, idx: usize, relief: [f32; 4]) {
        let Some(mat) = self.materials.get_mut(idx) else { return };
        if mat.relief != relief {
            mat.relief = relief;
            self.queue.write_buffer(&mat.buffer, std::mem::offset_of!(super::pipeline::MaterialUniforms, relief) as u64, bytemuck::bytes_of(&relief));
        }
    }

    /// data/materials/surface_relief.ron was saved.
    pub fn reread_relief(&mut self) {
        self.surface_relief.rows = Relief::read();
        for idx in 0..self.materials.len() {
            if let Some(relief) = self.surface_relief.of_type(self.materials[idx].material_type) {
                self.set_relief(idx, relief);
            }
        }
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "surface_relief_tests.rs"]
mod tests;
