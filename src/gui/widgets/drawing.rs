//! A PICTURE ON A PAGE (2026-12-24): one vector file of `data/gui/pictures/`, drawn by resvg (the emoji's
//! rasteriser) at the exact number of screen pixels it takes, so it is sharp at any size. The website shows
//! the same files. The first two are the hens' sign on the map of homes (pages/home_map/sign.rs). A picture
//! of pixels (`<name>.webp`, the planets of widgets/space.rs) is read once, at its own size ([`texture`]).
//!
//! REUSE (CLAUDE.md, the no-caches rule): a drawn picture is kept in memory for its size and tagged with
//! [`VERSION`], which a saved change in the folder bumps (engine/hot_reload_gates.rs), so an edit in a text
//! editor shows at once. With the Dev page's "Turn off all reuse" it is read and drawn again each frame.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use egui::{Color32, ColorImage, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2};
use humanity_core::reuse;

/// The folder under `data/`.
pub const FOLDER: &str = "gui/pictures";

/// More sizes than a page shows at once: past this the lot is dropped and what is on screen drawn again.
const KEEP_MAX: usize = 16;

/// The largest a picture is drawn, pixels a side: less than any graphics card's largest texture.
const MOST_PX: f32 = 4096.0;

/// How many times the folder changed this run.
static VERSION: AtomicU64 = AtomicU64::new(0);

/// A file in the folder was saved: draw every picture again.
pub fn changed() {
    VERSION.fetch_add(1, Ordering::Relaxed);
}

/// How a picture stands in its box. Either way its bottom middle is the box's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Fit {
    /// It covers the box, and what is past its edges is cut off: a ground.
    Cover,
    /// All of it, as large as fits: a thing.
    Stand,
}

struct Kept {
    version: u64,
    /// None: there is no such file, or no picture in it, so it is not read again every frame.
    texture: Option<TextureHandle>,
}

/// One context's pictures: the drawn ones by name, fit and size in pixels, and the others by name.
// reuse: site: each picture on a page, tagged with VERSION; with the switch off every ask reads its file again.
#[derive(Clone, Default)]
struct Drawings(Arc<Mutex<(HashMap<(String, Fit, [u32; 2]), Kept>, HashMap<String, Kept>)>>);

/// `data/gui/pictures/<name>.svg` as it stands in `rect`, or nothing without the file.
pub fn shape(ctx: &egui::Context, rect: Rect, name: &str, fit: Fit) -> Shape {
    let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    kept(ctx, name, fit, rect.size()).map_or(Shape::Noop, |t| Shape::image(t.id(), rect, whole, Color32::WHITE))
}

/// `data/gui/pictures/<name>.svg`, all of it in `points` of the page, for a caller that places it itself.
pub fn drawn(ctx: &egui::Context, name: &str, points: Vec2) -> Option<TextureHandle> {
    kept(ctx, name, Fit::Stand, points)
}

/// `data/gui/pictures/<name>.webp` at its own size, or None without it.
pub fn texture(ctx: &egui::Context, name: &str) -> Option<TextureHandle> {
    let drawings = ctx.data_mut(|d| d.get_temp_mut_or_default::<Drawings>(egui::Id::NULL).clone());
    let mut all = drawings.0.lock().unwrap_or_else(|e| e.into_inner());
    let version = VERSION.load(Ordering::Relaxed);
    if let Some(k) = all.1.get(name).filter(|k| reuse::keeps(Some(k.version), version, reuse::enabled())) {
        return k.texture.clone();
    }
    let path = humanity_core::storage::data_dir().join(FOLDER).join(format!("{name}.webp"));
    let texture = match std::fs::read(&path).map_err(|e| e.to_string()).and_then(|bytes| read(&bytes)) {
        Ok(image) => Some(ctx.load_texture(format!("picture {name}"), image, TextureOptions::LINEAR)),
        Err(why) => {
            log::warn!("Pictures: data/{FOLDER}/{name}.webp is not shown: {why}");
            None
        }
    };
    all.1.insert(name.to_string(), Kept { version, texture: texture.clone() });
    texture
}

fn read(bytes: &[u8]) -> Result<ColorImage, String> {
    use humanity_protocol::picture_decode::{decode_picture_within, OWN_PHOTO_DECODE_BYTES};
    let picture = decode_picture_within(bytes, OWN_PHOTO_DECODE_BYTES).map_err(|e| e.to_string())?.to_rgba8();
    Ok(ColorImage::from_rgba_unmultiplied([picture.width() as usize, picture.height() as usize], picture.as_raw()))
}

fn kept(ctx: &egui::Context, name: &str, fit: Fit, points: Vec2) -> Option<TextureHandle> {
    let px = (points * ctx.pixels_per_point()).round().clamp(Vec2::splat(1.0), Vec2::splat(MOST_PX));
    let size = [px.x as u32, px.y as u32];
    let drawings = ctx.data_mut(|d| d.get_temp_mut_or_default::<Drawings>(egui::Id::NULL).clone());
    let mut all = drawings.0.lock().unwrap_or_else(|e| e.into_inner());
    let kept = &mut all.0;
    let (key, version) = ((name.to_string(), fit, size), VERSION.load(Ordering::Relaxed));
    match kept.get(&key).filter(|k| reuse::keeps(Some(k.version), version, reuse::enabled())) {
        Some(k) => k.texture.clone(),
        None => {
            let path = humanity_core::storage::data_dir().join(FOLDER).join(format!("{name}.svg"));
            let drawn = std::fs::read(&path).map_err(|e| e.to_string()).and_then(|svg| draw(&svg, size, fit));
            let texture = match drawn {
                Ok(image) => Some(ctx.load_texture(format!("picture {name}"), image, TextureOptions::LINEAR)),
                Err(why) => {
                    log::warn!("Pictures: data/{FOLDER}/{name}.svg is not shown: {why}");
                    None
                }
            };
            if kept.len() >= KEEP_MAX {
                kept.clear();
            }
            // Replacing an entry drops its old texture: egui frees it after this frame is painted.
            kept.insert(key, Kept { version, texture: texture.clone() });
            texture
        }
    }
}

/// The file's picture in a box of `size` pixels.
fn draw(svg: &[u8], size: [u32; 2], fit: Fit) -> Result<ColorImage, String> {
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(svg, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| e.to_string())?;
    let (w, h) = (tree.size().width(), tree.size().height());
    let (bw, bh) = (size[0] as f32, size[1] as f32);
    let scale = match fit {
        Fit::Cover => (bw / w).max(bh / h),
        Fit::Stand => (bw / w).min(bh / h),
    };
    let mut out = tiny_skia::Pixmap::new(size[0], size[1]).ok_or("no room for it")?;
    let at = tiny_skia::Transform::from_row(scale, 0.0, 0.0, scale, (bw - w * scale) / 2.0, bh - h * scale);
    resvg::render(&tree, at, &mut out.as_mut());
    Ok(ColorImage::from_rgba_premultiplied([size[0] as usize, size[1] as usize], out.data()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A box twice as wide as the drawing, whose top half is red and bottom half blue: covering it, the
    /// drawing's top is cut off; standing in it, all of it shows with room on both sides.
    #[test]
    fn a_picture_covers_its_box_or_stands_in_it() {
        let svg = br##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 10 10" width="10" height="10"><rect width="10" height="5" fill="#f00"/><rect y="5" width="10" height="5" fill="#00f"/></svg>"##;
        let at = |image: &ColorImage, x: usize, y: usize| image.pixels()[y * image.width() + x].to_array();
        let (red, blue) = ([255, 0, 0, 255], [0, 0, 255, 255]);
        let cover = draw(svg, [40, 20], Fit::Cover).unwrap();
        assert_eq!((at(&cover, 1, 1), at(&cover, 38, 18)), (blue, blue), "its bottom half fills the box");
        let stand = draw(svg, [40, 20], Fit::Stand).unwrap();
        assert_eq!((at(&stand, 20, 1), at(&stand, 20, 18)), (red, blue));
        assert_eq!((at(&stand, 1, 10)[3], at(&stand, 38, 10)[3]), (0, 0), "room on both sides");
    }

    /// Every picture of the folder is one the app can draw, and holds no words: those are in en.json, by key.
    #[test]
    fn every_picture_of_the_folder_draws() {
        let mut folders = vec![humanity_core::storage::data_dir().join(FOLDER)];
        let mut files = Vec::new();
        while let Some(folder) = folders.pop() {
            for file in std::fs::read_dir(&folder).unwrap().flatten() {
                if file.path().is_dir() { folders.push(file.path()) } else { files.push(file) }
            }
        }
        let mut seen = 0;
        for file in files {
            let bytes = std::fs::read(file.path()).unwrap();
            assert!(!String::from_utf8_lossy(&bytes).contains("<text"), "{file:?} holds words");
            let pixels = file.path().extension().is_none_or(|e| e != "svg");
            let image = if pixels { read(&bytes) } else { draw(&bytes, [200, 120], Fit::Stand) }.unwrap_or_else(|e| panic!("{file:?}: {e}"));
            assert!(image.pixels().iter().any(|p| p.a() > 200), "{file:?} draws nothing");
            seen += 1;
        }
        assert!(seen >= 2);
    }
}
