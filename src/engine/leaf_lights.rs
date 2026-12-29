//! WHICH LEAVES GLOW, FOR THE SHADER (2026-12-26, docs/design/surface-marks.md "Plants that glow"): `leaf_lights` in data/plants_visual.ron as
//! the table assets/shaders/pbr/88-leaf-light.wgsl reads: how bright a nit is just now, then for each kind of leaf which row is its own,
//! then the rows. A plant's light is only its own surface's, so it lights nothing beside it and costs no lamp.

use humanity_terrain::leaf_light::LeafLight;
use humanity_terrain::leaf_shape::LeafShape;
use humanity_terrain::plant_mesh::PlantVisualRegistry;

use crate::renderer::light;

/// LOCKSTEP with 88-leaf-light.wgsl: how many rows say which kind has which row (four kinds each), and how many a kind's own are.
const KINDS: usize = 64;
const ROWS: usize = 3;
/// The most kinds that can glow, so that the table fits its place (`surface_marks::LEAF_LIGHT_ROWS`).
pub const MOST: usize = 60;

/// The table for these plants, dark until `lit`. None glow: empty.
pub(crate) fn table(all: &PlantVisualRegistry) -> Result<Vec<[f32; 4]>, String> {
    let Some(lights) = &all.leaf_lights else { return Ok(Vec::new()) };
    lights.check(&|name| all.leaf_shapes.contains_key(name))?;
    if lights.kinds.len() > MOST {
        return Err(format!("{} kinds glow: at most {MOST} can", lights.kinds.len()));
    }
    let mut out = vec![[0.0; 4]; 1 + KINDS];
    out[0] = [0.0, lights.from_afar, lights.town_m, lights.away];
    for (nth, (name, l)) in lights.now().enumerate() {
        // A kind's number is the place of its name, from 1 (`LeafSpot::kind`), and only 254 have one.
        let Some(kind) = all.leaf_shapes.keys().take(254).position(|k| k == name) else { continue };
        out[1 + kind / 4][kind % 4] = (nth + 1) as f32;
        let shape = &all.leaf_shapes[name];
        let [r, g, b] = l.color.unwrap_or([-1.0; 3]);
        out.push([r, g, b, l.nits]);
        out.push([l.pattern as u8 as f32, l.depth, l.size, l.wild]);
        out.push([shape.wide, mean(&l, shape), l.veins, l.deepens]);
    }
    debug_assert_eq!(out.len(), 1 + KINDS + ROWS * lights.kinds.len());
    Ok(out)
}

/// The table with as much light as the person has set (`strength`).
pub(crate) fn lit(table: &mut [[f32; 4]], strength: f32) {
    if let Some(first) = table.first_mut() {
        first[0] = light::units(1.0, [1.0; 3]) * strength;
    }
}

/// How bright a leaf of this shape is on average, which it is from afar: `leaf_light` of the shader over its picture, whose patterns all
/// have the smooth one's light on average (a test compares).
fn mean(l: &LeafLight, shape: &LeafShape) -> f32 {
    const PX: usize = 96;
    let rib = |thick: f32| ((((thick - 1.2) * 0.5).clamp(0.0, 1.0) - 0.08) / 0.62).clamp(0.0, 1.0);
    let (sum, n) = shape.picture(PX).iter().filter(|d| d.inside > 0.0).fold((0.0f32, 0.0f32), |(sum, n), d| {
        let v = rib(d.thick);
        let near = 0.86 * (1.0 - d.inside / l.depth).clamp(0.0, 1.0).powf(1.7) + 0.5 * (-(d.inside / 0.012).powi(2)).exp();
        (sum + near.max(v * v * (3.0 - 2.0 * v) * l.veins), n + 1.0)
    });
    sum / n.max(1.0)
}

#[cfg(test)]
#[path = "leaf_lights_tests.rs"]
mod tests;
