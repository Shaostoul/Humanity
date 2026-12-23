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
    /// A model's first mesh's first primitive and, when `pictures` asks for them, its pictures.
    ///
    /// A model whose material names a metallic-roughness picture is an OBJECT, so its colour is never
    /// taken for a leaf on a white sheet (`white_key_alpha_if_cutout`): Blender writes an opaque
    /// picture without an alpha channel, and a white washing machine came out full of holes. One that
    /// says it has holes itself (glTF's alpha MASK or BLEND) keeps the plain cutout path.
    pub fn parse_gltf_model(&self, relative_path: &str, pictures: bool) -> Result<(GltfCpuMesh, ModelPictures), String> {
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
        let Some(material) = document.meshes().next().and_then(|m| m.primitives().next()).map(|p| p.material()).filter(|_| pictures) else {
            return Ok((mesh, ModelPictures::default()));
        };
        let solid = material.alpha_mode() == gltf::material::AlphaMode::Opaque;
        let pbr = material.pbr_metallic_roughness();
        let base = pbr.base_color_texture().and_then(|t| read(t.texture(), "colour"));
        let Some((mut orm, _)) = pbr.metallic_roughness_texture().filter(|_| solid).and_then(|t| read(t.texture(), "metal and gloss")) else {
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
        // The colour's own factor, given in linear light: close enough on the encoded numbers through
        // the 2.2 power. A file with no colour picture is that one colour all over.
        let mut base = base.map_or_else(|| Picture { rgba: vec![255; orm.rgba.len()], w: orm.w, h: orm.h }, |(p, _)| p);
        for (channel, f) in pbr.base_color_factor().into_iter().take(3).enumerate() {
            scale_channel(&mut base, channel, f.powf(1.0 / 2.2), 0.0);
        }
        Ok((mesh, ModelPictures { base: Some(base), surface: Some(SurfacePictures { orm, normal }) }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(rel: &str) -> ModelPictures {
        let manager = AssetManager::new(std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data"));
        manager.parse_gltf_model(rel, true).unwrap_or_else(|e| panic!("{rel}: {e}")).1
    }

    fn share(p: &Picture, is: impl Fn(&[u8]) -> bool) -> f32 {
        p.rgba.chunks_exact(4).filter(|t| is(t)).count() as f32 / (p.w * p.h) as f32
    }

    /// THE WASHING MACHINE ARRIVES WHOLE: its white cabinet is not taken for a sheet with a leaf cut
    /// out of it, and its chrome is metal, polished and not white. Seen red (2026-12-22) with the plain
    /// path's `white_key_alpha_if_cutout` applied to it: "61% of its colour is see-through".
    #[test]
    fn a_white_machine_keeps_its_walls_and_its_chrome() {
        let p = read("assets/models/machines/washer/washer.glb");
        let (base, surface) = (p.base.expect("a colour"), p.surface.expect("a surface"));
        let holes = share(&base, |t| t[3] < 255);
        assert_eq!(holes, 0.0, "{:.0}% of its colour is see-through", holes * 100.0);
        assert!(share(&base, |t| t[0] > 220 && t[1] > 220 && t[2] > 220) > 0.3, "most of it is white enamel");
        let metal = share(&surface.orm, |t| t[2] > 200);
        assert!((0.02..0.4).contains(&metal), "its ring, handle and buttons are metal, its cabinet is not: {metal}");
        assert!(share(&surface.orm, |t| t[2] > 200 && t[1] < 30) > 0.8 * metal, "and the metal is polished");
        assert!(surface.normal.is_none(), "it needs no relief");
    }

    /// A SimReady prop brings its relief, its gloss and its openness, and a Kenney palette stays the
    /// one plain colour it always was.
    #[test]
    fn a_prop_brings_its_relief_and_a_palette_stays_plain() {
        let p = read("assets/models/simready/washbasin_a01/washbasin_a01.glb");
        let s = p.surface.expect("a surface");
        assert!(s.normal.is_some_and(|n| share(&n, |t| t[0].abs_diff(128) > 6 || t[1].abs_diff(128) > 6) > 0.01), "its relief leans somewhere");
        assert!(share(&s.orm, |t| t[0] < 250) > 0.05, "some of it is sheltered");
        let palette = read("assets/models/furniture/kitchenfridge/kitchenfridge.gltf");
        assert!(palette.base.is_some() && palette.surface.is_none());
    }
}
