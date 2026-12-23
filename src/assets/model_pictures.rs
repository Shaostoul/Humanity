//! A model file's pictures, read for the home's machines and furniture
//! (docs/design/blender-models.md, 2026-12-22): its colour, and, when its material names a
//! metallic-roughness picture, the whole surface glTF describes, handed to
//! `renderer::model_materials` with the material's factors already multiplied in.

use super::{downscale_rgba_if_needed, format_has_alpha, image_base, image_data_to_rgba8, import_without_images, white_key_alpha_if_cutout, AssetManager, GltfCpuMesh};
use crate::renderer::model_materials::{ModelPictures, Picture, SurfacePictures};

/// Multiply one channel of `p` by `by`, about `from` (0 for a plain factor; glTF's occlusion strength
/// is `1 + strength * (occlusion - 1)`, a factor about 1).
fn scale_channel(p: &mut Picture, channel: usize, by: f32, from: f32) {
    if (by - 1.0).abs() > 1e-4 {
        for t in p.rgba.chunks_exact_mut(4) {
            t[channel] = (((t[channel] as f32 / 255.0 - from) * by + from).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

impl AssetManager {
    /// A model's first mesh's first primitive and its pictures.
    ///
    /// A model whose material names a metallic-roughness picture is an OBJECT, so its colour is never
    /// taken for a leaf on a white sheet (`white_key_alpha_if_cutout`): Blender writes an opaque
    /// picture without an alpha channel, and a white washing machine came out full of holes.
    pub fn parse_gltf_model(&self, relative_path: &str) -> Result<(GltfCpuMesh, ModelPictures), String> {
        let path = self.resolve_model_path(relative_path);
        let (document, buffers) = import_without_images(&path)?;
        let mesh = Self::decode_first_primitive(&document, &buffers, relative_path)?;
        let read = |texture: gltf::Texture, what: &str| -> Option<(Picture, bool)> {
            let data = gltf::image::Data::from_source(texture.source().source(), Some(image_base(&path)), &buffers)
                .map_err(|e| log::warn!("{relative_path}: its {what} picture did not decode ({e})"))
                .ok()?;
            let Some(rgba) = image_data_to_rgba8(&data) else {
                log::warn!("{relative_path}: its {what} picture has the unsupported pixel format {:?}", data.format);
                return None;
            };
            let (rgba, w, h) = downscale_rgba_if_needed(rgba, data.width, data.height, relative_path)?;
            Some((Picture { rgba, w, h }, format_has_alpha(data.format)))
        };
        let Some(material) = document.meshes().next().and_then(|m| m.primitives().next()).map(|p| p.material()) else {
            return Ok((mesh, ModelPictures::default()));
        };
        let pbr = material.pbr_metallic_roughness();
        let base = pbr.base_color_texture().and_then(|t| read(t.texture(), "colour"));
        let Some((mut orm, _)) = pbr.metallic_roughness_texture().and_then(|t| read(t.texture(), "metal and gloss")) else {
            let base = base.map(|(p, alpha)| Picture { rgba: white_key_alpha_if_cutout(p.rgba, alpha, relative_path), ..p });
            return Ok((mesh, ModelPictures { base, surface: None }));
        };
        scale_channel(&mut orm, 1, pbr.roughness_factor(), 0.0);
        scale_channel(&mut orm, 2, pbr.metallic_factor(), 0.0);
        // The openness: the same picture's red channel when the file packs them together (every
        // exporter does), else its own picture's, else open everywhere.
        let packed_in = pbr.metallic_roughness_texture().map(|t| t.texture().source().index());
        match material.occlusion_texture() {
            Some(o) if Some(o.texture().source().index()) == packed_in => scale_channel(&mut orm, 0, o.strength(), 1.0),
            Some(o) => {
                let strength = o.strength();
                let own = read(o.texture(), "openness").and_then(|(p, _)| {
                    let img = image::RgbaImage::from_raw(p.w, p.h, p.rgba)?;
                    Some(image::imageops::resize(&img, orm.w, orm.h, image::imageops::FilterType::Triangle).into_raw())
                });
                for (i, t) in orm.rgba.chunks_exact_mut(4).enumerate() {
                    t[0] = own.as_ref().map_or(255, |o| o[i * 4]);
                }
                scale_channel(&mut orm, 0, strength, 1.0);
            }
            None => orm.rgba.chunks_exact_mut(4).for_each(|t| t[0] = 255),
        }
        let normal = material.normal_texture().and_then(|n| {
            let (mut p, _) = read(n.texture(), "relief")?;
            scale_channel(&mut p, 0, n.scale(), 0.5);
            scale_channel(&mut p, 1, n.scale(), 0.5);
            Some(p)
        });
        Ok((mesh, ModelPictures { base: base.map(|(p, _)| p), surface: Some(SurfacePictures { orm, normal }) }))
    }
}
