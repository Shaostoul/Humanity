//! LEAVES' OWN PICTURES (2026-12-25, docs/design/lighting.md section 2.4e): one small picture for each kind of leaf and petal, shared by
//! every leaf of that kind, that says how thick it is at each place, how its upper face rises and falls (its ribs, its
//! veins and what lies between) and how far it is to its outline. assets/shaders/pbr/81-leaves.wgsl `leaf_look` reads it: less light comes
//! through a rib and more between, and the ribs stand out, sunk on one side and raised on the other. The way to the outline is for what
//! follows a leaf's edge, a glow for one.
//!
//! WHAT A PICTURE HOLDS is worked out from the plant's own numbers by whoever makes its shape. Here it only becomes something the
//! graphics card can read: all kinds side by side in one texture, with smaller copies of it for the distance down to one dot a kind,
//! where a plant's material (types 20 and 23) has no colours of its own to keep there. A leaf's corners say which kind
//! theirs is and where on it they lie (`humanity_core::vertex::LeafSpot`).

use super::Renderer;

/// How many dots a kind's picture has each way. LOCKSTEP with 81-leaves.wgsl `LEAF_PX`.
pub const PX: usize = 256;
/// The most kinds side by side in a row of the texture; 255 kinds then still fit any card.
const IN_A_ROW: usize = 16;
/// The thickest a leaf can be told to be, in ordinary leaves (`leaf_look` takes it times this).
pub const MOST_THICK: f32 = 4.0;

/// The farthest from its outline a place can be told to be, in lengths of the leaf (`leaf_look` takes it times this).
pub const MOST_INSIDE: f32 = 0.25;

/// What one dot of a kind's picture says.
#[derive(Clone, Copy, Debug)]
pub struct Dot {
    /// How thick the leaf is there, 1 an ordinary leaf, or for a petal an ordinary petal.
    pub thick: f32,
    /// How high its upper face stands, in lengths of the leaf (below 0: sunk).
    pub high: f32,
    /// How far it is to the nearest place of the outline, a lobe's or a tooth's too, in lengths of the leaf; 0 on it and outside.
    pub inside: f32,
}

/// One kind's picture, `PX` by `PX`: row by row from the stalk to the tip, each from one edge of the leaf to the other as seen from above with
/// the tip up.
pub type Picture = Vec<Dot>;

/// All kinds in one texture: its size, and its copies from the largest to the one with a dot a kind.
pub struct Sheet {
    pub width: u32,
    pub height: u32,
    pub levels: Vec<Vec<u8>>,
}

/// Lays the pictures of all kinds side by side, kind 1 first. Red is how thick it is, green and blue how steep the upper face is
/// along and across: what is averaged for a smaller copy, so that a rib too fine to see leaves the leaf flat and as thick as it is on the
/// whole. The fourth is how far it is to the outline.
pub fn sheet(kinds: &[Picture]) -> Sheet {
    let across = kinds.len().clamp(1, IN_A_ROW);
    let down = kinds.len().div_ceil(IN_A_ROW).max(1);
    let (w, h) = (across * PX, down * PX);
    // A place that no kind has is an ordinary flat leaf far from any edge.
    let mut dots = vec![[1.0f32, 0.0, 0.0, MOST_INSIDE]; w * h];
    for (k, picture) in kinds.iter().enumerate() {
        assert_eq!(picture.len(), PX * PX, "the picture of leaf kind {} has {PX} dots each way", k + 1);
        let at = |along: usize, over: usize| picture[along * PX + over];
        // How much it rises over one dot, from the dot before to the dot after; at an edge, from the edge's own.
        let steep = |a: f32, b: f32, dots: usize| (b - a) * PX as f32 / dots as f32;
        for along in 0..PX {
            for over in 0..PX {
                let (a0, a1) = (along.saturating_sub(1), (along + 1).min(PX - 1));
                let (o0, o1) = (over.saturating_sub(1), (over + 1).min(PX - 1));
                dots[(k / IN_A_ROW * PX + along) * w + k % IN_A_ROW * PX + over] =
                    [at(along, over).thick, steep(at(a0, over).high, at(a1, over).high, a1 - a0), steep(at(along, o0).high, at(along, o1).high, o1 - o0), at(along, over).inside];
            }
        }
    }
    let byte = |share: f32| (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    let bytes = |dots: &[[f32; 4]]| -> Vec<u8> { dots.iter().flat_map(|d| [byte(d[0] / MOST_THICK), byte(d[1] * 0.5 + 0.5), byte(d[2] * 0.5 + 0.5), byte(d[3] / MOST_INSIDE)]).collect() };
    let mut levels = vec![bytes(&dots)];
    let mut wide = w;
    while wide > across {
        dots = (0..dots.len() / 4)
            .map(|i| {
                let (x, y) = (i % (wide / 2) * 2, i / (wide / 2) * 2);
                let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| dots[(y + dy) * wide + x + dx]);
                std::array::from_fn(|c| four.iter().map(|d| d[c]).sum::<f32>() * 0.25)
            })
            .collect();
        wide /= 2;
        levels.push(bytes(&dots));
    }
    Sheet { width: w as u32, height: h as u32, levels }
}

impl Renderer {
    /// Gives the plants' materials (types 20 and 23) the pictures of all kinds of leaves (`sheet`), or none, instead of any they had: one
    /// texture that they share. What they draw whose corners name no kind stays as it is.
    pub fn give_leaf_pictures(&mut self, materials: &[usize], pictures: Option<&Sheet>) {
        // Nothing to show: the plain white dot every material without a texture has.
        for &m in materials {
            self.materials[m].albedo_bind_group = None;
            self.materials[m].albedo_texture = None;
        }
        let mut bytes = 0;
        if let Some(s) = pictures {
            let texture = self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("Leaves' pictures"),
                size: wgpu::Extent3d { width: s.width, height: s.height, depth_or_array_layers: 1 },
                mip_level_count: s.levels.len() as u32,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: FORMAT,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for (level, dots) in s.levels.iter().enumerate() {
                super::world_build::write_texture_in_slices(&self.queue, &texture, level as u32, 0, dots, 4 * (s.width >> level), s.width >> level, s.height >> level);
            }
            // The sampler that goes smoothly from one copy to the next. A mean for the light a room throws back as if there were no
            // texture, for these are no colours.
            let view = texture.create_view(&Default::default());
            let group = super::AlbedoBindGroup { mean: Some([1.0; 3]), ..self.build_albedo_group_from_view(&view, &self.bark_sampler) };
            for &m in materials {
                self.materials[m].albedo_bind_group = Some(group.clone());
            }
            bytes = s.levels.iter().map(|l| l.len() as u64).sum();
        }
        // One texture, told once.
        for (k, &m) in materials.iter().enumerate() {
            humanity_core::frame_costs::set_vram_keyed("vram.textures", m as u64, if k == 0 { bytes } else { 0 });
        }
    }
}

/// Numbers, not colours: read as they are written.
const FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba8Unorm;

#[cfg(all(test, feature = "native"))]
#[path = "leaf_pictures_tests.rs"]
mod tests;
