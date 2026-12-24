//! A MODEL'S OWN SURFACE (docs/design/blender-models.md, 2026-12-22): the material a home's machine
//! or piece of furniture draws with when its file says what each spot is made of. Until then every
//! model drew with one fixed gloss and no metal, so a chrome ring was grey plastic.
//!
//! A model that carries glTF's metallic-roughness picture draws as [`MATERIAL_TYPE_MODEL`]: its
//! colour, how open each spot is to the light round it, how rough, how metal, its fine relief and
//! what it gives off by itself, each per texel. A model with a colour alone (the Kenney furniture's
//! palettes, every plant) draws as material type 19, whose alpha is a cutout.
//!
//! TWO PICTURES ON THE GPU, FOUR BYTES A TEXEL EACH, not glTF's four:
//! * the colour (sRGB), with how open the spot is ("occlusion") in its alpha, at the material's
//!   albedo slot;
//! * the surface: the relief's x and y, the roughness, the metal, at group 3 binding 11, the slot the
//!   ring floors use for their far homes (`plot_pictures.rs`). No other material reads that slot,
//!   so nothing is added to the 14 sampled textures of 16 the megashader binds, and no bind group
//!   layout changes. What a model gives off by itself is a second layer of it, there only when the
//!   file has a glow picture.
//!
//! EVERY PICTURE CARRIES ITS SMALLER COPIES (renderer roadmap, section 0, the first row: until
//! 2026-12-22 a model's or a plant's picture was one size, and shimmered with every step). A leaf
//! sheet's copies keep its cover ([`picture_levels`]). The copies are made off the frame's thread:
//! this is plain arithmetic, called where the files are read.

use super::Renderer;

/// Material type 30: a model with its own surface pictures (`90-fragment-main.wgsl`). A type of its
/// own and not a branch of 19, whose alpha is a cutout (here it is occlusion) and which the wind moves.
/// `params`: metal and roughness unused (they are per texel), `params.w` 0. `params2`: x is 1 when
/// the surface picture carries relief, yzw the light it gives off (black for nearly every model). The
/// base colour's alpha is how solid it is: under 1 for clear glass, drawn with the see-through things.
pub const MATERIAL_TYPE_MODEL: f32 = 30.0;

/// Where material type 19 cuts a leaf from its sheet (90-fragment-main.wgsl).
const LEAF_CUT: f32 = 0.35;

/// RGBA8 pixels, row 0 at the top.
#[derive(Debug, Clone, PartialEq)]
pub struct Picture {
    pub rgba: Vec<u8>,
    pub w: u32,
    pub h: u32,
}

/// What a model file says its surface is, each factor already multiplied in (`assets::model_pictures`).
#[derive(Debug, Clone, PartialEq)]
pub struct SurfacePictures {
    /// Red: how open the spot is to the light round it. Green: roughness. Blue: metal.
    pub orm: Picture,
    /// The relief, glTF's tangent-space normal map.
    pub normal: Option<Picture>,
    /// What it gives off by itself: a colour in light, and the picture that says where.
    pub glow: Option<([f32; 3], Option<Picture>)>,
    /// How solid it is: 1, or less for clear glass.
    pub solid: f32,
}

/// The pictures one of a model file's materials carries.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct ModelPictures {
    pub base: Option<Picture>,
    pub surface: Option<SurfacePictures>,
}

/// A picture and its smaller copies, biggest first, each half the last.
#[derive(Debug, Clone, PartialEq)]
pub struct Levels {
    pub w: u32,
    pub h: u32,
    pub levels: Vec<Vec<u8>>,
}

impl Levels {
    pub fn bytes(&self) -> u64 {
        self.levels.iter().map(|l| l.len() as u64).sum()
    }
}

/// A model's pictures as the GPU takes them.
#[derive(Debug, Clone, PartialEq)]
pub enum ModelLook {
    /// One colour picture and nothing else: material type 19.
    Plain(Levels),
    /// Its own surface: material type 30. `glow`: the light it gives off and where.
    Surfaced { base: Levels, surface: Levels, relief: bool, glow: Option<([f32; 3], Option<Levels>)>, solid: f32 },
}

impl ModelLook {
    /// What it takes in video memory.
    pub fn bytes(&self) -> u64 {
        match self {
            ModelLook::Plain(p) => p.bytes(),
            ModelLook::Surfaced { base, surface, glow, .. } => {
                base.bytes() + surface.bytes() + glow.as_ref().and_then(|g| g.1.as_ref()).map_or(0, Levels::bytes)
            }
        }
    }

    /// Is any of it seen through?
    pub fn clear(&self) -> bool {
        matches!(self, ModelLook::Surfaced { solid, .. } if *solid < 0.999)
    }

    /// One white texel, for a model that is not being drawn.
    pub fn pixel() -> Self {
        ModelLook::Plain(Levels { w: 1, h: 1, levels: vec![vec![255; 4]] })
    }
}

/// The most texels a side the surface picture keeps. Its colour keeps 1,024: together 6.7 MB with
/// their smaller copies, inside the 8 MB a medium model may take (docs/design/simready-props.md,
/// section 9), against 10.7 MB with both whole. Block compression would keep both whole in 2.7 MB:
/// a later rung (docs/design/blender-models.md).
pub const SURFACE_PX: u32 = 512;

fn to_light(byte: u8) -> f32 {
    let c = byte as f32 / 255.0;
    if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
}

fn to_srgb(v: f32) -> u8 {
    let c = if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 };
    (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8
}

/// Both ways as tables: a home reads some thirty models, a million texels each.
fn tables() -> &'static ([f32; 256], Vec<u8>) {
    static T: std::sync::OnceLock<([f32; 256], Vec<u8>)> = std::sync::OnceLock::new();
    T.get_or_init(|| (std::array::from_fn(|i| to_light(i as u8)), (0..=16_384).map(|i| to_srgb(i as f32 / 16_384.0)).collect()))
}

/// Halve a picture until it is one texel; `mix` makes one texel of the four under it.
fn halved(rgba: Vec<u8>, w: u32, h: u32, mix: impl Fn([&[u8]; 4]) -> [u8; 4]) -> Levels {
    let mut levels = vec![rgba];
    let (mut lw, mut lh) = (w, h);
    while lw > 1 || lh > 1 {
        let (nw, nh) = ((lw / 2).max(1), (lh / 2).max(1));
        let src = &levels[levels.len() - 1];
        let mut out = Vec::with_capacity((nw * nh * 4) as usize);
        for y in 0..nh {
            let rows = [(y * 2).min(lh - 1) * lw, (y * 2 + 1).min(lh - 1) * lw];
            for x in 0..nw {
                let cols = [(x * 2).min(lw - 1), (x * 2 + 1).min(lw - 1)];
                let at = |r: usize, c: usize| {
                    let i = ((rows[r] + cols[c]) * 4) as usize;
                    &src[i..i + 4]
                };
                out.extend_from_slice(&mix([at(0, 0), at(0, 1), at(1, 0), at(1, 1)]));
            }
        }
        levels.push(out);
        (lw, lh) = (nw, nh);
    }
    Levels { w, h, levels }
}

fn mean(four: [&[u8]; 4], c: usize) -> u8 {
    ((four.iter().map(|t| t[c] as u32).sum::<u32>() + 2) / 4) as u8
}

/// The colour's copies: averaged as LIGHT, not as the encoded numbers, which would darken every
/// mixed texel; the openness in its alpha as it is.
fn colour_levels(rgba: Vec<u8>, w: u32, h: u32) -> Levels {
    let (light, srgb) = tables();
    halved(rgba, w, h, |four| {
        let c = |c: usize| srgb[(four.iter().map(|t| light[t[c] as usize]).sum::<f32>() * 0.25 * 16_384.0 + 0.5) as usize];
        [c(0), c(1), c(2), mean(four, 3)]
    })
}

/// A leaf sheet's copies. Each texel's colour is averaged by how solid it is, so the colour under the
/// clear part never bleeds into an edge, and each copy's alpha is then scaled until as much of it
/// passes the cut as of the sheet itself: a plain average falls under the cut everywhere, and a tree
/// thins to nothing as it goes away (`billboard_bake::build_mip_chain` does the same for its own
/// square sprites). It stops at 4 texels, where cover can no longer be counted.
fn leaf_levels(rgba: Vec<u8>, w: u32, h: u32) -> Levels {
    use super::billboard_bake::{alpha_coverage, rescale_alpha_to_coverage, CLUSTER_MIP_MIN_PX};
    let (light, srgb) = tables();
    let cover = alpha_coverage(&rgba, LEAF_CUT);
    let mut out = halved(rgba, w, h, |four| {
        let solid: f32 = four.iter().map(|t| t[3] as f32).sum();
        let c = |c: usize| {
            let v = if solid > 0.0 {
                four.iter().map(|t| light[t[c] as usize] * t[3] as f32).sum::<f32>() / solid
            } else {
                four.iter().map(|t| light[t[c] as usize]).sum::<f32>() * 0.25
            };
            srgb[(v * 16_384.0 + 0.5) as usize]
        };
        [c(0), c(1), c(2), mean(four, 3)]
    });
    let kept = (0..out.levels.len()).take_while(|&i| i == 0 || (w >> i).min(h >> i) >= CLUSTER_MIP_MIN_PX).count();
    out.levels.truncate(kept);
    for l in out.levels.iter_mut().skip(1) {
        rescale_alpha_to_coverage(l, LEAF_CUT, cover);
    }
    out
}

/// A colour picture ready to draw with: a leaf sheet's copies keep its cover, any other's are plain
/// averages. A palette of a few flat squares stays one size: each triangle of such a model reads one
/// point of it, so its copies would never be read.
pub fn picture_levels(p: Picture) -> Levels {
    if p.w * p.h <= 64 {
        Levels { w: p.w, h: p.h, levels: vec![p.rgba] }
    } else if p.rgba.chunks_exact(4).all(|t| t[3] == 255) {
        colour_levels(p.rgba, p.w, p.h)
    } else {
        leaf_levels(p.rgba, p.w, p.h)
    }
}

/// The pictures of a skin that was painted here and not read from a file (`humanity_animation::grown::skin`): the colour with how
/// open each spot is, and the relief, roughness and metal, as the GPU takes them, `px` wide and high.
pub fn painted(colour: Vec<u8>, surface: Vec<u8>, px: u32) -> ModelLook {
    ModelLook::Surfaced { base: colour_levels(colour, px, px), surface: surface_levels(surface, px, px), relief: true, glow: None, solid: 1.0 }
}

/// The surface's copies. Where the relief under one texel points several ways, the copy is smoother
/// than the thing was, so its roughness is raised by as much (Toksvig 2005,
/// `ground_textures::toksvig_roughness`): without it a brushed panel turns to glitter across a room.
fn surface_levels(rgba: Vec<u8>, w: u32, h: u32) -> Levels {
    halved(rgba, w, h, |four| {
        let mut sum = glam::Vec3::ZERO;
        for t in four {
            let (x, y) = (unpack(t[0]), unpack(t[1]));
            sum += glam::Vec3::new(x, y, (1.0 - x * x - y * y).max(0.0).sqrt());
        }
        let long = (sum * 0.25).length();
        let n = sum.normalize_or(glam::Vec3::Z);
        let rough = super::ground_textures::toksvig_roughness(four.iter().map(|t| t[2] as f32).sum::<f32>() / (4.0 * 255.0), long);
        [pack(n.x), pack(n.y), (rough * 255.0 + 0.5) as u8, mean(four, 3)]
    })
}

/// A relief number as the shader reads it back (90-fragment-main.wgsl, type 30): 128 is exactly flat.
fn unpack(b: u8) -> f32 {
    ((b as f32 - 128.0) / 127.0).max(-1.0)
}

fn pack(v: f32) -> u8 {
    (v.clamp(-1.0, 1.0) * 127.0 + 128.5) as u8
}

impl Levels {
    /// Without the copies wider or taller than `px` (the last one is always kept).
    fn at_most(mut self, px: u32) -> Self {
        while self.levels.len() > 1 && self.w.max(self.h) > px.max(1) {
            self.levels.remove(0);
            (self.w, self.h) = ((self.w / 2).max(1), (self.h / 2).max(1));
        }
        self
    }
}

/// `p` at `w` by `h`, smoothly.
fn sized(p: &Picture, w: u32, h: u32) -> Vec<u8> {
    if (p.w, p.h) == (w, h) {
        return p.rgba.clone();
    }
    let img = image::RgbaImage::from_raw(p.w, p.h, p.rgba.clone()).expect("a picture holds w * h texels");
    image::imageops::resize(&img, w, h, image::imageops::FilterType::Triangle).into_raw()
}

/// A model's pictures made ready for the GPU, the longest side of each divided by the Furniture detail
/// level's `divisor` (1 as it ships, 2 half each side). None for a model with no picture at all,
/// which draws in its row's flat colour.
pub fn model_look(pictures: ModelPictures, divisor: u32) -> Option<ModelLook> {
    let divisor = divisor.max(1);
    let Some(s) = pictures.surface else {
        return pictures.base.map(|p| {
            let px = p.w.max(p.h) / divisor;
            ModelLook::Plain(picture_levels(p).at_most(px))
        });
    };
    let (sw, sh) = s.normal.as_ref().map_or((s.orm.w, s.orm.h), |n| (s.orm.w.max(n.w), s.orm.h.max(n.h)));
    // The colour, white where the file has none, with the openness in its alpha.
    let (bw, bh) = pictures.base.as_ref().map_or((sw, sh), |p| (p.w, p.h));
    let mut base = pictures.base.map_or_else(|| vec![255; (bw * bh * 4) as usize], |p| p.rgba);
    let open = sized(&s.orm, bw, bh);
    for (b, o) in base.chunks_exact_mut(4).zip(open.chunks_exact(4)) {
        b[3] = o[0];
    }
    let orm = sized(&s.orm, sw, sh);
    let relief = s.normal.as_ref().map(|n| sized(n, sw, sh));
    let mut surface = Vec::with_capacity(orm.len());
    for (i, t) in orm.chunks_exact(4).enumerate() {
        let (nx, ny) = relief.as_ref().map_or((128, 128), |r| (r[i * 4], r[i * 4 + 1]));
        surface.extend_from_slice(&[nx, ny, t[1], t[2]]);
    }
    let px = sw.max(sh).min(SURFACE_PX) / divisor;
    Some(ModelLook::Surfaced {
        base: colour_levels(base, bw, bh).at_most(bw.max(bh) / divisor),
        surface: surface_levels(surface, sw, sh).at_most(px),
        relief: relief.is_some(),
        // The glow is a layer of the surface picture, so it is made its size.
        glow: s.glow.map(|(light, p)| (light, p.map(|p| colour_levels(sized(&p, sw, sh), sw, sh).at_most(px)))),
        solid: s.solid,
    })
}

impl Renderer {
    /// The material `look` draws with: material `slot` given these pictures in place (its old ones
    /// freed, every object that draws with it unchanged), or a new one.
    pub fn set_model_material(&mut self, slot: Option<usize>, look: &ModelLook) -> usize {
        const WHITE: [f32; 4] = [1.0; 4];
        match look {
            ModelLook::Plain(p) => {
                let idx = slot.unwrap_or_else(|| self.add_material_full(WHITE, 0.0, 0.85, 19.0, 0.0));
                self.update_material_full(idx, WHITE, 0.0, 0.85, 19.0, 0.0);
                self.update_material_params2(idx, [0.0; 4]);
                self.give_picture(idx, p);
                idx
            }
            ModelLook::Surfaced { base, surface, relief, glow, solid } => {
                let look_of = [1.0, 1.0, 1.0, *solid];
                let idx = slot.unwrap_or_else(|| self.add_material_full(look_of, 0.0, 0.5, MATERIAL_TYPE_MODEL, 0.0));
                self.update_material_full(idx, look_of, 0.0, 0.5, MATERIAL_TYPE_MODEL, 0.0);
                let [r, g, b] = glow.as_ref().map_or([0.0; 3], |g| g.0);
                self.update_material_params2(idx, [if *relief { 1.0 } else { 0.0 }, r, g, b]);
                let colour = self.upload_levels(&[base], wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureViewDimension::D2);
                let layers: Vec<&Levels> = std::iter::once(surface).chain(glow.as_ref().and_then(|g| g.1.as_ref())).collect();
                let data = self.upload_levels(&layers, wgpu::TextureFormat::Rgba8Unorm, wgpu::TextureViewDimension::D2Array);
                // The tiling sampler: smooth between the smaller copies, and sharp on a side seen at
                // a slant. A model's own pictures never wrap (its UVs stay inside them).
                let group = self.build_albedo_group_with(&colour, &self.bark_sampler, &self.tree_atlas_view, &data);
                self.materials[idx].albedo_bind_group = Some(group);
                self.materials[idx].albedo_texture = None;
                humanity_core::frame_costs::set_vram_keyed("vram.textures", idx as u64, look.bytes());
                idx
            }
        }
    }

    /// A new material that draws `p` as it is, cut at its clear parts (type 19): the photographed
    /// trees and plants. `sway`: what type 19 takes in `params.w`, 1 for leaves the wind moves, -2 for
    /// leaves in still air, 0 for a thing that lets no light through.
    pub fn add_picture_material(&mut self, p: &Levels, sway: f32) -> usize {
        let idx = self.add_material_full([1.0; 4], 0.0, 0.9, 19.0, sway);
        self.give_picture(idx, p);
        idx
    }

    fn give_picture(&mut self, idx: usize, p: &Levels) {
        let view = self.upload_levels(&[p], wgpu::TextureFormat::Rgba8UnormSrgb, wgpu::TextureViewDimension::D2);
        self.materials[idx].albedo_bind_group = Some(self.build_albedo_group_from_view(&view, &self.bark_sampler));
        self.materials[idx].albedo_texture = None;
        humanity_core::frame_costs::set_vram_keyed("vram.textures", idx as u64, p.bytes());
    }

    /// `layers`, all one size, as one picture.
    fn upload_levels(&self, layers: &[&Levels], format: wgpu::TextureFormat, dimension: wgpu::TextureViewDimension) -> wgpu::TextureView {
        let p = layers[0];
        let texture = self.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Model picture"),
            size: wgpu::Extent3d { width: p.w, height: p.h, depth_or_array_layers: layers.len() as u32 },
            mip_level_count: p.levels.len() as u32,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (z, layer) in layers.iter().enumerate() {
            for (mip, texels) in layer.levels.iter().enumerate() {
                let (w, h) = ((p.w >> mip).max(1), (p.h >> mip).max(1));
                self.queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: mip as u32, origin: wgpu::Origin3d { x: 0, y: 0, z: z as u32 }, aspect: wgpu::TextureAspect::All },
                    texels,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(4 * w), rows_per_image: Some(h) },
                    wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
                );
            }
        }
        texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(dimension), ..Default::default() })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flat(rgba: [u8; 4], w: u32, h: u32) -> Picture {
        Picture { rgba: rgba.repeat((w * h) as usize), w, h }
    }

    /// The colour keeps its bytes and takes the openness into its alpha, and the surface picture packs
    /// the relief, the roughness and the metal in the order the shader reads them, at every size.
    #[test]
    fn a_surfaced_model_packs_its_pictures_the_way_the_shader_reads_them() {
        let pictures = ModelPictures {
            base: Some(flat([200, 100, 50, 255], 8, 8)),
            surface: Some(SurfacePictures {
                orm: flat([90, 60, 250, 255], 4, 4),
                normal: Some(flat([140, 120, 255, 255], 2, 2)),
                glow: Some(([3.0, 2.0, 1.0], Some(flat([255, 128, 0, 255], 2, 2)))),
                solid: 1.0,
            }),
        };
        let look = model_look(pictures.clone(), 1).expect("a look");
        assert!(!look.clear());
        let ModelLook::Surfaced { base, surface, relief, glow, .. } = look else { panic!("a model with a surface picture is surfaced") };
        assert!(relief);
        let Some((light, Some(lit))) = glow else { panic!("its glow comes with its picture") };
        assert_eq!((light, lit.w, lit.h, lit.levels.len()), ([3.0, 2.0, 1.0], surface.w, surface.h, surface.levels.len()), "a layer of the surface picture, so its size");
        assert_eq!((base.w, base.h, base.levels.len()), (8, 8, 4), "8, 4, 2 and 1 texel");
        assert_eq!((surface.w, surface.h, surface.levels.len()), (4, 4, 3));
        for l in &base.levels {
            assert!(l.chunks_exact(4).all(|t| t == [200, 100, 50, 90]), "colour kept, openness in alpha: {:?}", &l[..4]);
        }
        for l in &surface.levels {
            assert!(l.chunks_exact(4).all(|t| t == [140, 120, 60, 250]), "relief x, relief y, roughness, metal: {:?}", &l[..4]);
        }
        // Simple halves each side of both.
        let Some(ModelLook::Surfaced { base, surface, .. }) = model_look(pictures, 2) else { panic!("still surfaced") };
        assert_eq!((base.w, base.levels.len(), surface.w, surface.levels.len()), (4, 3, 2, 2));
        assert_eq!(base.levels[0].len(), 4 * 4 * 4, "the biggest copy kept is the one its size names");
    }

    /// A MEDIUM MODEL FITS ITS 8 MB: a 1,024 colour with a 1,024 surface takes 6.7 (the surface kept
    /// at 512), and the Simple level a quarter of that.
    #[test]
    fn a_1024_model_keeps_inside_its_memory_budget() {
        let whole = |glow: bool| ModelPictures {
            base: Some(flat([200, 200, 200, 255], 1024, 1024)),
            surface: Some(SurfacePictures {
                orm: flat([255, 60, 0, 255], 1024, 1024),
                normal: None,
                glow: glow.then(|| ([1.0; 3], Some(flat([9, 9, 9, 255], 1024, 1024)))),
                solid: 1.0,
            }),
        };
        let full = model_look(whole(false), 1).unwrap().bytes();
        let simple = model_look(whole(false), 2).unwrap().bytes();
        let lit = model_look(whole(true), 1).unwrap().bytes();
        assert!(lit > full && lit <= 8 << 20, "with a glow {lit}, without {full}");
        println!("full {full}, simple {simple}");
        assert!(full < 7 << 20 && simple * 4 < full + 64, "full {full}, simple {simple}");
    }

    /// A model with one colour picture keeps the plain path: a palette its one size at every detail
    /// level, a photograph every smaller copy, Simple without the biggest. One with none has no look.
    #[test]
    fn a_model_with_only_a_colour_stays_plain() {
        let look = |w: u32, h: u32, divisor: u32| match model_look(ModelPictures { base: Some(flat([1, 2, 3, 255], w, h)), surface: None }, divisor) {
            Some(ModelLook::Plain(l)) => (l.w, l.h, l.levels.len()),
            other => panic!("plain, not {other:?}"),
        };
        assert_eq!((look(8, 8, 1), look(8, 8, 2)), ((8, 8, 1), (8, 8, 1)));
        assert_eq!((look(64, 32, 1), look(64, 32, 2)), ((64, 32, 7), (32, 16, 6)));
        assert_eq!(model_look(ModelPictures::default(), 1), None);
    }

    /// A LEAF SHEET KEEPS ITS COVER: thin leaves over a clear ground, as much of every smaller copy
    /// passes the cut as of the sheet, and the clear ground's black never darkens them.
    #[test]
    fn a_leaf_sheet_keeps_its_cover_as_it_shrinks() {
        let (w, h) = (128u32, 64u32);
        // Bits of stalk one texel wide and five high, strewn over a sixth of the sheet.
        let strewn = |x: u32, y: u32| {
            let v = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
            let v = (v ^ (v >> 13)).wrapping_mul(1_274_126_177);
            (v ^ (v >> 16)) % 6 == 0
        };
        let sheet: Vec<u8> = (0..w * h).flat_map(|i| if strewn(i % w, i / w / 5) { [60, 160, 40, 255] } else { [0, 0, 0, 0] }).collect();
        let cover = |l: &[u8]| l.chunks_exact(4).filter(|t| t[3] as f32 >= LEAF_CUT * 255.0).count() as f32 / (l.len() / 4) as f32;
        let whole = cover(&sheet);
        let l = picture_levels(Picture { rgba: sheet, w, h });
        assert_eq!(l.levels.len(), 5, "128 x 64 down to 8 x 4");
        // What a plain average leaves of it, for the comparison the rescale is there for.
        let plain = halved(l.levels[0].clone(), w, h, |four| [0, 0, 0, mean(four, 3)]);
        assert!(cover(&plain.levels[3]) < 0.05, "a plain average loses the leaves: {}", cover(&plain.levels[3]));
        for (i, level) in l.levels.iter().enumerate() {
            let c = cover(level);
            assert!((c - whole).abs() <= 0.12, "copy {i} keeps the cover: {c} of {whole}");
            assert!(level.chunks_exact(4).filter(|t| t[3] >= 90).all(|t| t[..3] == [60, 160, 40]), "copy {i}: no black at a leaf's edge");
        }
    }

    /// Black beside white averages to the middle of the LIGHT (188 in sRGB), and the openness to the
    /// middle of the numbers (128).
    #[test]
    fn smaller_copies_average_colour_as_light() {
        let two = vec![0, 0, 0, 0, 255, 255, 255, 255];
        assert_eq!(colour_levels(two, 2, 1).levels[1], [188, 188, 188, 128]);
        let (light, srgb) = tables();
        for b in 0..=255u8 {
            assert_eq!(srgb[(light[b as usize] * 16_384.0 + 0.5) as usize], b, "a flat colour keeps its byte");
        }
    }

    /// A relief that leans two ways flattens in the copy, and the copy is rougher for it; a flat one
    /// keeps its gloss exactly.
    #[test]
    fn a_smaller_copy_of_a_relief_is_rougher() {
        let two = |a: u8, b: u8| surface_levels(vec![a, 128, 51, 255, b, 128, 51, 255], 2, 1).levels[1].clone();
        let bumpy = two(190, 66);
        assert_eq!((bumpy[0], bumpy[1], bumpy[3]), (128, 128, 255), "the leans cancel and the metal stays: {bumpy:?}");
        assert!(bumpy[2] > 80, "a gloss of 0.2 over a relief 30 degrees each way widens: {bumpy:?}");
        assert_eq!(two(128, 128), [128, 128, 51, 255]);
        for v in 0..=255u8 {
            assert_eq!(pack(unpack(v)), v.max(1), "a lean survives being packed");
        }
    }
}
