//! The pictures the effects' particles wear: every PNG in `data/effects/pictures/`, as one texture of
//! many pages (2026-12-22, docs/design/visual-effects.md, block 2).
//!
//! A picture is a row of square pages, played in order over a particle's life: flames that lick, smoke
//! that thins into wisps, a leaf that turns over. White takes the effect's colour. The shipped ones are
//! drawn by `scripts/gen-effect-pictures.js`; a person drops a PNG of their own in the folder and
//! names it in an effect, and it is on screen when the file is saved. An effect that names no picture,
//! or one that is not there, wears the plain soft dot, which is made here and so is always there.

use std::collections::BTreeMap;
use std::path::Path;

/// The folder, under the data folder.
pub const DIR: &str = "effects/pictures";
/// A page's side in pixels: a picture of another size is brought to it.
pub const SIDE: u32 = 256;
/// The most pages in all (22 MB on the card with their smaller copies).
const MOST_PAGES: usize = 64;

/// The pictures, read and ready for the graphics card.
pub struct Pictures {
    /// Each picture's first page, and how many it has.
    at: BTreeMap<String, (u32, u32)>,
    /// The pages, colour with alpha, `SIDE` squared.
    pages: Vec<Vec<u8>>,
    /// A new number each time the folder is read, so the card is sent them once.
    read_no: u32,
}

/// Only the soft dot: what there is before the folder is read.
impl Default for Pictures {
    fn default() -> Self {
        Self { at: BTreeMap::new(), pages: vec![dot()], read_no: 0 }
    }
}

/// The soft round dot every particle was before there were pictures.
fn dot() -> Vec<u8> {
    let half = SIDE as f32 * 0.5;
    let texel = |i: u32| {
        let (x, y) = ((i % SIDE) as f32 + 0.5 - half, (i / SIDE) as f32 + 0.5 - half);
        let soft = (1.0 - (x * x + y * y) / (half * half)).max(0.0);
        [255, 255, 255, (soft * soft * 255.0).round() as u8]
    };
    (0..SIDE * SIDE).flat_map(texel).collect()
}

impl Pictures {
    /// Read the folder. A file that is not a row of square pages, or that would go over the most
    /// pages, is left out and said in the log; the rest are there.
    pub fn read(data_dir: &Path) -> Self {
        static READ: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        let mut out = Self { read_no: READ.fetch_add(1, std::sync::atomic::Ordering::Relaxed), ..Default::default() };
        let Ok(dir) = std::fs::read_dir(data_dir.join(DIR)) else {
            log::warn!("data/{DIR} is not there: every effect wears the plain soft dot");
            return out;
        };
        let mut files: Vec<_> = dir.flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e.eq_ignore_ascii_case("png"))).collect();
        files.sort();
        for file in files {
            let Some(name) = file.file_stem().and_then(|n| n.to_str()).map(str::to_string) else { continue };
            match pages_of(&file) {
                Ok(pages) if out.pages.len() + pages.len() <= MOST_PAGES => {
                    out.at.insert(name, (out.pages.len() as u32, pages.len() as u32));
                    out.pages.extend(pages);
                }
                Ok(_) => log::error!("data/{DIR}/{name}.png is left out: there are {MOST_PAGES} pages already"),
                Err(e) => log::error!("data/{DIR}/{name}.png is left out: {e}"),
            }
        }
        out
    }

    /// A picture's first page and how many it has; the soft dot for a name there is no picture of.
    pub fn find(&self, name: &str) -> (u32, u32) {
        self.at.get(name).copied().unwrap_or((0, 1))
    }

    /// Whether there is a picture of that name (the empty name is the soft dot's).
    pub fn has(&self, name: &str) -> bool {
        name.is_empty() || self.at.contains_key(name)
    }

    /// Every name, in the alphabet's order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.at.keys().map(String::as_str)
    }

    /// Which reading of the folder this is.
    pub fn read_no(&self) -> u32 {
        self.read_no
    }

    /// How many pages the texture has: never fewer than two, or it is not an array on every card.
    fn layers(&self) -> u32 {
        (self.pages.len() as u32).max(2)
    }

    /// What they take on the card, the smaller copies included.
    pub fn bytes(&self) -> u64 {
        u64::from(self.layers()) * u64::from(SIDE * SIDE * 4) * 4 / 3
    }

    /// All the pages on the graphics card, each with its smaller copies.
    pub fn upload(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> wgpu::TextureView {
        let levels = SIDE.ilog2() + 1;
        let texture = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("Effect pictures"),
            size: wgpu::Extent3d { width: SIDE, height: SIDE, depth_or_array_layers: self.layers() },
            mip_level_count: levels,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8UnormSrgb,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        for (page, texels) in self.pages.iter().enumerate() {
            let mut level = texels.clone();
            for mip in 0..levels {
                let side = SIDE >> mip;
                queue.write_texture(
                    wgpu::TexelCopyTextureInfo { texture: &texture, mip_level: mip, origin: wgpu::Origin3d { x: 0, y: 0, z: page as u32 }, aspect: wgpu::TextureAspect::All },
                    &level,
                    wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(side * 4), rows_per_image: Some(side) },
                    wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 1 },
                );
                level = halved(&level, side);
            }
        }
        texture.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
    }
}

/// A file's pages, each brought to `SIDE`.
fn pages_of(file: &Path) -> Result<Vec<Vec<u8>>, String> {
    let picture = image::open(file).map_err(|e| e.to_string())?.to_rgba8();
    let (w, h) = picture.dimensions();
    if h == 0 || w % h != 0 {
        return Err(format!("it is {w} by {h} pixels, which is not a row of square pages"));
    }
    let page = |i: u32| {
        let one = image::imageops::crop_imm(&picture, i * h, 0, h, h).to_image();
        if h == SIDE { one.into_raw() } else { image::imageops::resize(&one, SIDE, SIDE, image::imageops::FilterType::Triangle).into_raw() }
    };
    Ok((0..w / h).map(page).collect())
}

/// The same picture at half the size. Colours are weighed by how solid they are, or the unseen
/// colour of see-through texels would bleed in as a dark or bright rim.
fn halved(texels: &[u8], side: u32) -> Vec<u8> {
    let half = (side / 2).max(1);
    let mut out = Vec::with_capacity((half * half * 4) as usize);
    for y in 0..half {
        for x in 0..half {
            let four = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(dx, dy)| {
                let i = (((y * 2 + dy).min(side - 1) * side + (x * 2 + dx).min(side - 1)) * 4) as usize;
                [texels[i], texels[i + 1], texels[i + 2], texels[i + 3]].map(u32::from)
            });
            let solid: u32 = four.iter().map(|t| t[3]).sum();
            for k in 0..3 {
                let v = if solid == 0 { four.iter().map(|t| t[k]).sum::<u32>() / 4 } else { four.iter().map(|t| t[k] * t[3]).sum::<u32>() / solid };
                out.push(v as u8);
            }
            out.push((solid / 4) as u8);
        }
    }
    out
}

#[cfg(test)]
#[path = "effect_pictures_tests.rs"]
mod tests;
