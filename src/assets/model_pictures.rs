//! A model file as the home's machines and furniture draw it (docs/design/blender-models.md,
//! 2026-12-22): its first mesh, one run of triangles for each of its materials, and what each
//! material says its surface is, handed to `renderer::model_materials` with the material's factors
//! already multiplied in.

use super::{downscale_rgba_if_needed, format_has_alpha, image_base, image_data_to_rgba8, import_without_images, white_key_alpha_if_cutout, AssetManager, GltfCpuMesh};
use crate::renderer::model_materials::{ModelPictures, Picture, SurfacePictures};
use gltf::material::AlphaMode;

/// One of a model's materials: the run of the mesh's index list it covers, its pictures (none when
/// they were not asked for, or when the file leaves the look to the thing's own row), and whether it
/// is clear glass, drawn with the see-through things.
pub struct ModelPart {
    pub indices: std::ops::Range<usize>,
    pub pictures: ModelPictures,
    pub clear: bool,
}

/// Multiply one channel of `p` by `by`, about `from` (0 for a plain factor; glTF's occlusion strength
/// is `1 + strength * (occlusion - 1)`, a factor about 1).
fn scale_channel(p: &mut Picture, channel: usize, by: f32, from: f32) {
    if (by - 1.0).abs() > 1e-4 {
        for t in p.rgba.chunks_exact_mut(4) {
            t[channel] = (((t[channel] as f32 / 255.0 - from) * by + from).clamp(0.0, 1.0) * 255.0 + 0.5) as u8;
        }
    }
}

/// One texel of a colour given in light, for a material that names no picture.
fn one_colour([r, g, b]: [f32; 3]) -> Picture {
    let byte = |v: f32| (v.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0 + 0.5) as u8;
    Picture { rgba: vec![byte(r), byte(g), byte(b), 255], w: 1, h: 1 }
}

/// Clear glass: a material that is blended and not solid all over.
fn is_clear(m: &gltf::Material) -> bool {
    m.alpha_mode() == AlphaMode::Blend && m.pbr_metallic_roughness().base_color_factor()[3] < 0.999
}

/// What one material says. `read` decodes a picture and says whether its file had an alpha channel.
/// `alone`: the model's only material.
///
/// A material that says how metal or glossy it is, by a picture or by its numbers, or that has relief,
/// gives off light or is clear, is an OBJECT: its colour is never taken for a leaf on a white sheet
/// (`white_key_alpha_if_cutout`), or a white washing machine comes out full of holes (Blender writes an
/// opaque picture without an alpha channel). One that says it has holes itself (glTF's alpha MASK, or
/// BLEND with a solid colour), and a matte one with a colour alone, keep the plain cutout path.
fn pictures_of(m: &gltf::Material, alone: bool, relative_path: &str, read: &dyn Fn(gltf::Texture, &str) -> Option<(Picture, bool)>) -> ModelPictures {
    let pbr = m.pbr_metallic_roughness();
    let clear = is_clear(m);
    let pictured = pbr.base_color_texture().is_some() || pbr.metallic_roughness_texture().is_some();
    if alone && !pictured && !clear {
        return ModelPictures::default();
    }
    let [r, g, b, solid] = pbr.base_color_factor();
    let light = m.emissive_factor().map(|v| v * m.emissive_strength().unwrap_or(1.0));
    let lit = light.iter().any(|&v| v > 0.0);
    let metal_and_gloss = pbr.metallic_roughness_texture().map(|t| read(t.texture(), "metal and gloss"));
    let own = (m.alpha_mode() == AlphaMode::Opaque || clear)
        && match &metal_and_gloss {
            Some(p) => p.is_some(),
            None => clear || lit || m.normal_texture().is_some() || pbr.metallic_factor() > 0.01 || pbr.roughness_factor() < 0.8,
        };
    let base = pbr.base_color_texture().and_then(|t| read(t.texture(), "colour"));
    if !own {
        let base = match base {
            Some((p, alpha)) => Some(Picture { rgba: white_key_alpha_if_cutout(p.rgba, alpha, relative_path), ..p }),
            // One of several materials: the row's one colour cannot stand for it.
            None => (!alone).then(|| one_colour([r, g, b])),
        };
        return ModelPictures { base, surface: None };
    }
    let mut orm = metal_and_gloss.flatten().map_or_else(|| Picture { rgba: vec![255; 4], w: 1, h: 1 }, |(p, _)| p);
    scale_channel(&mut orm, 1, pbr.roughness_factor(), 0.0);
    scale_channel(&mut orm, 2, pbr.metallic_factor(), 0.0);
    // The openness: the same picture's red channel when the file packs them together (every exporter
    // does), else its own picture's, else open everywhere.
    let packed_in = pbr.metallic_roughness_texture().map(|t| t.texture().source().index());
    match m.occlusion_texture() {
        Some(o) if Some(o.texture().source().index()) == packed_in => scale_channel(&mut orm, 0, o.strength(), 1.0),
        Some(o) => {
            let strength = o.strength();
            let own = read(o.texture(), "openness").and_then(|(p, _)| {
                // The metal and gloss may be one texel, from the numbers: made the openness's size.
                let (w, h) = (orm.w.max(p.w), orm.h.max(p.h));
                let sized = |p: &Picture| {
                    let img = image::RgbaImage::from_raw(p.w, p.h, p.rgba.clone())?;
                    Some(Picture { rgba: image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle).into_raw(), w, h })
                };
                orm = sized(&orm)?;
                sized(&p)
            });
            for (i, t) in orm.rgba.chunks_exact_mut(4).enumerate() {
                t[0] = own.as_ref().map_or(255, |o| o.rgba[i * 4]);
            }
            scale_channel(&mut orm, 0, strength, 1.0);
        }
        None => orm.rgba.chunks_exact_mut(4).for_each(|t| t[0] = 255),
    }
    let normal = m.normal_texture().and_then(|n| {
        let (mut p, _) = read(n.texture(), "relief")?;
        scale_channel(&mut p, 0, n.scale(), 0.5);
        scale_channel(&mut p, 1, n.scale(), 0.5);
        Some(p)
    });
    let glow = lit.then(|| (light, m.emissive_texture().and_then(|t| read(t.texture(), "glow")).map(|(p, _)| p)));
    // The colour's own factor, given in linear light: close enough on the encoded numbers through the
    // 2.2 power. A file with no colour picture is that one colour all over.
    let base = match base {
        Some((mut p, _)) => {
            for (channel, f) in [r, g, b].into_iter().enumerate() {
                scale_channel(&mut p, channel, f.powf(1.0 / 2.2), 0.0);
            }
            p
        }
        None => {
            let one = one_colour([r, g, b]);
            Picture { rgba: one.rgba.repeat((orm.w * orm.h) as usize), w: orm.w, h: orm.h }
        }
    };
    ModelPictures { base: Some(base), surface: Some(SurfacePictures { orm, normal, glow, solid: if clear { solid } else { 1.0 } }) }
}

impl AssetManager {
    /// A model's first mesh with every one of its materials, solid ones first, and, when `pictures`
    /// asks for them, their pictures. The first mesh only: a SimReady prop's others are the same thing
    /// again, coarser, and the shapes it collides as.
    pub fn parse_gltf_model(&self, relative_path: &str, pictures: bool) -> Result<(GltfCpuMesh, Vec<ModelPart>), String> {
        let path = self.resolve_model_path(relative_path);
        let (document, buffers) = import_without_images(&path)?;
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
        let model = document.meshes().next().ok_or_else(|| format!("No meshes in {relative_path}"))?;
        let mut primitives: Vec<gltf::Primitive> = model.primitives().filter(|p| p.mode() == gltf::mesh::Mode::Triangles).collect();
        primitives.sort_by_key(|p| is_clear(&p.material()));
        if primitives.is_empty() {
            return Err(format!("No triangles in the first mesh of {relative_path}"));
        }
        let mut mesh = GltfCpuMesh { vertices: Vec::new(), indices: Vec::new() };
        let mut parts = Vec::with_capacity(primitives.len());
        for p in &primitives {
            let one = Self::decode_primitive(p, &buffers, relative_path)?;
            let (first, from) = (mesh.vertices.len() as u32, mesh.indices.len());
            mesh.vertices.extend(one.vertices);
            mesh.indices.extend(one.indices.iter().map(|i| i + first));
            let m = p.material();
            parts.push(ModelPart {
                indices: from..mesh.indices.len(),
                pictures: if pictures { pictures_of(&m, primitives.len() == 1, relative_path, &read) } else { ModelPictures::default() },
                clear: is_clear(&m),
            });
        }
        Ok((mesh, parts))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(rel: &str) -> ModelPictures {
        let manager = AssetManager::new(std::path::PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data"));
        let (mesh, mut parts) = manager.parse_gltf_model(rel, true).unwrap_or_else(|e| panic!("{rel}: {e}"));
        assert_eq!((parts.len(), parts[0].indices.clone(), parts[0].clear), (1, 0..mesh.indices.len(), false), "{rel}: one solid material");
        parts.remove(0).pictures
    }

    fn share(p: &Picture, is: impl Fn(&[u8]) -> bool) -> f32 {
        p.rgba.chunks_exact(4).filter(|t| is(t)).count() as f32 / (p.w * p.h) as f32
    }

    /// THE WASHING MACHINE ARRIVES WHOLE: its white cabinet is not taken for a sheet with a leaf cut
    /// out of it, and its chrome is metal, polished and not white. Seen red (2026-12-22) with the plain
    /// path's `white_key_alpha_if_cutout` applied to it: "79% of its colour is see-through".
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

    /// A MODEL OF SEVERAL MATERIALS keeps each one's triangles and look: two boxes' worth of glTF,
    /// written here, a steel frame that says so in numbers alone, a lit lamp and a clear pane. The
    /// pane comes last, whatever order the file has them in.
    #[test]
    fn every_material_of_a_model_is_read() {
        let dir = std::env::temp_dir().join(format!("hos_model_parts_{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a scratch folder");
        let mut bin = Vec::new();
        for p in [[0.0f32, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]] {
            p.iter().for_each(|v| bin.extend_from_slice(&v.to_le_bytes()));
        }
        [0u16, 1, 2].iter().for_each(|i| bin.extend_from_slice(&i.to_le_bytes()));
        std::fs::write(dir.join("parts.bin"), &bin).expect("written");
        std::fs::write(
            dir.join("parts.gltf"),
            r#"{"asset":{"version":"2.0"},"scenes":[{"nodes":[0]}],"nodes":[{"mesh":0}],
            "extensionsUsed":["KHR_materials_emissive_strength"],
            "meshes":[{"primitives":[
              {"attributes":{"POSITION":0},"indices":1,"material":0},
              {"attributes":{"POSITION":0},"indices":1,"material":1},
              {"attributes":{"POSITION":0},"indices":1,"material":2}]}],
            "materials":[
              {"alphaMode":"BLEND","pbrMetallicRoughness":{"baseColorFactor":[1,1,1,0.2],"metallicFactor":0,"roughnessFactor":0.05}},
              {"pbrMetallicRoughness":{"baseColorFactor":[0.5,0.5,0.5,1],"metallicFactor":1,"roughnessFactor":0.2}},
              {"pbrMetallicRoughness":{"metallicFactor":0,"roughnessFactor":1},"emissiveFactor":[1,0.5,0],
               "extensions":{"KHR_materials_emissive_strength":{"emissiveStrength":4}}}],
            "accessors":[
              {"bufferView":0,"componentType":5126,"count":3,"type":"VEC3","min":[0,0,0],"max":[1,1,0]},
              {"bufferView":1,"componentType":5123,"count":3,"type":"SCALAR"}],
            "bufferViews":[{"buffer":0,"byteOffset":0,"byteLength":36},{"buffer":0,"byteOffset":36,"byteLength":6}],
            "buffers":[{"uri":"parts.bin","byteLength":42}]}"#,
        )
        .expect("written");
        let read = AssetManager::new(dir.clone()).parse_gltf_model(dir.join("parts.gltf").to_str().expect("a path"), true);
        let _ = std::fs::remove_dir_all(&dir);
        let (mesh, parts) = read.expect("it reads");
        assert_eq!((mesh.vertices.len(), mesh.indices.as_slice()), (9, &[0u32, 1, 2, 3, 4, 5, 6, 7, 8][..]));
        assert_eq!(parts.iter().map(|p| (p.indices.clone(), p.clear)).collect::<Vec<_>>(), [(0..3, false), (3..6, false), (6..9, true)]);
        let s = |i: usize| parts[i].pictures.surface.as_ref().expect("its own surface");
        assert_eq!((&s(0).orm.rgba[1..3], s(0).solid), (&[51u8, 255][..], 1.0), "steel: gloss 0.2, all metal");
        assert_eq!(parts[0].pictures.base.as_ref().map(|b| b.rgba[0]), Some(186), "half of the light is 186 of 255");
        assert_eq!(s(1).glow, Some(([4.0, 2.0, 0.0], None)), "the lamp gives off its colour times its strength");
        assert_eq!((s(2).orm.rgba[2], s(2).solid), (0, 0.2), "the pane is glass, a fifth solid");
    }
}
