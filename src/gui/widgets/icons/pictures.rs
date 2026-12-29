//! The icons' drawings: one SVG file each in `data/gui/icons/<name>.svg` (2026-12-22), the same files
//! `scripts/gen-icons.js` makes the website's `web/shared/icons.js` from, so an icon is one drawing in
//! both apps. The operator had seen the two side by side: the website's were clear at the size the
//! corners draw them, the app's own geometric ones were not.
//!
//! Each is drawn by resvg (the emoji's rasteriser) at the exact number of screen pixels it takes, in
//! white, and tinted with the theme colour it is asked for in; a file that names colours of its own
//! keeps them. Its lines are never thinner than [`THINNEST_PX`], so a small icon does not fade. The look a
//! person chose for the icons (thicker lines, a border, a glow, a shadow) is look.rs.
//!
//! A PICTURE FOR AN ICON (the operator, 2026-12-28: Life's is the mothership, a sunflower facing the sun): a
//! `<name>.webp` or `<name>.png` in the folder is shown as it is, cut round, with its own colours and no look
//! laid on, before a drawing of the same name. So anybody can put a picture of their own in its place: a square one,
//! 192 pixels or more; one that is not square is cut to its middle.
//!
//! REUSE (CLAUDE.md, the no-caches rule): a drawn icon is kept in memory, one for each pixel size,
//! tagged with [`VERSION`], which a saved change anywhere in the folder bumps
//! (engine/hot_reload_gates.rs), and with the look's own version, so an edit in Notepad or on the Theme
//! page shows at once. With the Dev page's "Turn off
//! all reuse" every icon is read and drawn again each time it is painted.
//!
//! Without the folder (a bare exe), or with a file that is no picture, [`paint`] answers false and
//! the caller paints its own drawing of old (icons.rs).

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use egui::{Color32, Pos2, Rect, TextureHandle, TextureOptions, Vec2};
use humanity_core::reuse;

use super::look;

/// The folder under `data/`.
pub const FOLDER: &str = "gui/icons";

/// A file's lines, on its 48 by 48 grid (each file's first element says so: scripts/gen-icons.js).
pub(super) const LINE: f32 = 3.0;
pub(super) const GRID: f32 = 48.0;

/// The thinnest an icon's lines are drawn, in screen pixels: under about this they turn grey.
pub(super) const THINNEST_PX: f32 = 1.2;

/// How many times the folder changed this run: what every kept drawing and the list of names carry.
static VERSION: AtomicU64 = AtomicU64::new(0);

/// A file in the folder was saved: draw every icon again.
pub fn changed() {
    VERSION.fetch_add(1, Ordering::Relaxed);
}

/// How many times the folder changed this run: what is kept of a file in it carries this.
pub fn version() -> u64 {
    VERSION.load(Ordering::Relaxed)
}

fn folder() -> PathBuf {
    humanity_core::storage::data_dir().join(FOLDER)
}

/// One icon as a texture; `own_colours` when its file names colours of its own, so no tint is laid on;
/// `under` is its border, glow and shadow (look.rs), and how many pixels that goes past it on each side.
#[derive(Clone)]
struct Picture {
    texture: TextureHandle,
    own_colours: bool,
    under: Option<(TextureHandle, u32)>,
}

/// One kept drawing (None: no file, or no picture in it, so it is not read again every frame).
struct Kept {
    picture: Option<Picture>,
    /// The folder's version and the look's.
    version: (u64, u32),
}

/// One context's drawings, by name and pixel size (a texture belongs to its context, and an in-game
/// screen has its own).
// reuse: site: each drawn icon, tagged with VERSION and the look's version; with the switch off every ask reads its file again.
#[derive(Clone, Default)]
struct Drawings(Arc<Mutex<HashMap<(String, u32), Kept>>>);

/// More sizes than a window shows at once: past this the lot is dropped and what is on screen drawn again.
const KEEP_MAX: usize = 1024;

/// The files a picture may be, the first there is taken.
pub const PICTURES: [&str; 2] = ["webp", "png"];

/// The folder's names, A to Z: every icon's, and with its file those that are pictures.
#[derive(Clone, Default)]
struct Names {
    all: Arc<Vec<String>>,
    pictures: Arc<Vec<(String, &'static str)>>,
}

/// The folder's names, and the version of the folder they were read at.
// reuse: site: the folder's list of names, tagged with VERSION; with the switch off it is read each time.
static NAMES: Mutex<Option<(u64, Names)>> = Mutex::new(None);

/// Is there a file for `name`?
pub fn has(name: &str) -> bool {
    names().binary_search_by(|n| n.as_str().cmp(name)).is_ok()
}

/// The folder's icons, A to Z.
pub fn names() -> Arc<Vec<String>> {
    kept_names().all
}

/// The file ending of `name`'s picture; None when it is a drawing, or nothing.
fn picture_ending(name: &str) -> Option<&'static str> {
    let pictures = kept_names().pictures;
    pictures.binary_search_by(|(n, _)| n.as_str().cmp(name)).ok().map(|i| pictures[i].1)
}

/// Is `name` a picture, shown round and in its own colours, and not a drawing in lines?
pub fn is_picture(name: &str) -> bool {
    picture_ending(name).is_some()
}

fn kept_names() -> Names {
    let version = VERSION.load(Ordering::Relaxed);
    let mut kept = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    match kept.as_ref() {
        Some(k) if reuse::keeps(Some(k.0), version, reuse::enabled()) => k.1.clone(),
        _ => {
            let all = read_names();
            *kept = Some((version, all.clone()));
            all
        }
    }
}

fn read_names() -> Names {
    let Ok(dir) = std::fs::read_dir(folder()) else { return Names::default() };
    let files: Vec<String> = dir.flatten().filter_map(|f| f.file_name().to_str().map(str::to_string)).collect();
    let ending = |end: &str| files.iter().filter_map(|f| f.strip_suffix(end)?.strip_suffix('.').map(str::to_string)).collect::<Vec<_>>();
    // Sorted with the endings in their order, so of two pictures with one name the first ending's stays.
    let mut pictures: Vec<(String, usize)> = PICTURES.iter().enumerate().flat_map(|(k, end)| ending(end).into_iter().map(move |n| (n, k))).collect();
    pictures.sort();
    pictures.dedup_by(|b, a| a.0 == b.0);
    let mut all = ending("svg");
    all.extend(pictures.iter().map(|(n, _)| n.clone()));
    all.sort();
    all.dedup();
    Names { all: Arc::new(all), pictures: Arc::new(pictures.into_iter().map(|(n, k)| (n, PICTURES[k])).collect()) }
}

/// Where `name`'s file is: what the Theme page shows and opens.
pub fn file(name: &str) -> PathBuf {
    folder().join(format!("{name}.{}", picture_ending(name).unwrap_or("svg")))
}

/// While it lives, no icon on this thread has a file, so a test sees the app's own drawings.
#[cfg(test)]
pub(crate) struct WithoutFiles;

#[cfg(test)]
thread_local! {
    static NO_FILES: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
pub(crate) fn without_files() -> WithoutFiles {
    NO_FILES.with(|n| n.set(true));
    WithoutFiles
}

#[cfg(test)]
impl Drop for WithoutFiles {
    fn drop(&mut self) {
        NO_FILES.with(|n| n.set(false));
    }
}

/// Paint `name`'s file in the middle of `rect`, as large as fits, in `color`; false when it has none.
pub fn paint(painter: &egui::Painter, rect: Rect, color: Color32, name: &str) -> bool {
    paint_as(painter, rect, color, name, false)
}

/// [`paint`], as the icon of what is `chosen` when it is: the page that is open, the one picked of many.
pub fn paint_as(painter: &egui::Painter, rect: Rect, color: Color32, name: &str, chosen: bool) -> bool {
    paint_at(painter, rect, color, name, chosen, 0.0)
}

/// [`paint`], turned by `angle` (radians, clockwise) round the middle of `rect`.
pub fn paint_turned(painter: &egui::Painter, rect: Rect, color: Color32, name: &str, angle: f32) -> bool {
    paint_at(painter, rect, color, name, false, angle)
}

fn paint_at(painter: &egui::Painter, rect: Rect, color: Color32, name: &str, chosen: bool, angle: f32) -> bool {
    #[cfg(test)]
    if NO_FILES.with(|n| n.get()) {
        return false;
    }
    let ctx = painter.ctx();
    let scale = ctx.pixels_per_point();
    let looks = look::looks(ctx);
    let how = looks.of(name);
    let state = look::State { pointed: look::pointed(painter, rect, how), chosen };
    let larger = if state.pointed { how.hover_size } else { 1.0 };
    let px = (rect.width().min(rect.height()) * how.size * larger * scale).round().clamp(1.0, 1024.0) as u32;
    let drawings = ctx.data_mut(|d| d.get_temp_mut_or_default::<Drawings>(egui::Id::NULL).clone());
    let Some(picture) = drawings.picture(ctx, name, px, &looks, reuse::enabled()) else { return false };
    // On whole pixels: half a pixel off, every line would blur over two.
    let size = px as f32 / scale;
    let on_pixel = |middle: f32| ((middle - size / 2.0) * scale).round() / scale;
    let at = Rect::from_min_size(Pos2::new(on_pixel(rect.center().x), on_pixel(rect.center().y)), Vec2::splat(size));
    let whole = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let as_solid = Color32::from_white_alpha(color.a());
    let image = |texture: &TextureHandle, at: Rect, tint: Color32| {
        if angle == 0.0 {
            painter.image(texture.id(), at, whole, tint);
            return;
        }
        let mut mesh = egui::Mesh::with_texture(texture.id());
        mesh.add_rect_with_uv(at, whole, tint);
        mesh.rotate(egui::emath::Rot2::from_angle(angle), at.center());
        painter.add(egui::Shape::mesh(mesh));
    };
    if let Some((under, past)) = &picture.under {
        image(under, at.expand(*past as f32 / scale), as_solid);
    }
    image(&picture.texture, at, if picture.own_colours { as_solid } else { look::ink(how, color, state) });
    true
}

impl Drawings {
    fn picture(&self, ctx: &egui::Context, name: &str, px: u32, looks: &look::Looks, reuse: bool) -> Option<Picture> {
        let version = (version(), looks.version);
        let key = (name.to_string(), px);
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = kept.get(&key) {
            if reuse::keeps(Some(k.version), version, reuse) {
                return k.picture.clone();
            }
        }
        let shown = is_picture(name).then(|| std::fs::read(file(name)).map_err(|e| e.to_string()).and_then(|bytes| round_picture(&bytes, px)));
        let chosen = looks.of(name);
        let drawn = |svg: &str| Ok::<_, String>((draw(svg, px, chosen)?, look::under(svg, px, chosen, ctx.pixels_per_point())?));
        let picture = match shown {
            Some(Ok(image)) => {
                let texture = ctx.load_texture(format!("icon {name} {px}px"), image, TextureOptions::LINEAR);
                Some(Picture { texture, own_colours: true, under: None })
            }
            Some(Err(e)) => {
                log::warn!("Icons: {} is no picture ({e}); the app's own drawing stands in", file(name).display());
                None
            }
            None => read(name).and_then(|svg| match drawn(&svg) {
            Ok(((image, own_colours), under)) => {
                let texture = ctx.load_texture(format!("icon {name} {px}px"), image, TextureOptions::LINEAR);
                let under = under.map(|(image, past)| (ctx.load_texture(format!("under icon {name} {px}px"), image, TextureOptions::LINEAR), past));
                Some(Picture { texture, own_colours, under })
            }
            Err(e) => {
                log::warn!("Icons: data/{FOLDER}/{name}.svg could not be drawn ({e}); the app's own drawing stands in");
                None
            }
            }),
        };
        if kept.len() >= KEEP_MAX {
            kept.clear();
        }
        // Replacing an entry drops its old texture: egui frees it after this frame is painted.
        kept.insert(key, Kept { picture: picture.clone(), version });
        picture
    }
}

/// `name`'s file. A name is small letters, digits and hyphens, so none reaches outside the folder.
fn read(name: &str) -> Option<String> {
    let plain = !name.is_empty() && name.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    if !plain {
        return None;
    }
    std::fs::read_to_string(folder().join(format!("{name}.svg"))).ok()
}

/// A picture's middle square `px` pixels wide, cut round with a soft edge.
fn round_picture(bytes: &[u8], px: u32) -> Result<egui::ColorImage, String> {
    let mut whole = image::load_from_memory(bytes).map_err(|e| e.to_string())?.to_rgba8();
    let side = whole.width().min(whole.height());
    let (x, y) = ((whole.width() - side) / 2, (whole.height() - side) / 2);
    // By its share of light, so what is see-through does not darken an edge as it is made smaller.
    whole.pixels_mut().for_each(|p| (0..3).for_each(|c| p[c] = (p[c] as u32 * p[3] as u32 / 255) as u8));
    let square = image::imageops::crop_imm(&whole, x, y, side, side).to_image();
    let mut small = image::imageops::resize(&square, px, px, image::imageops::FilterType::Triangle);
    let r = px as f32 / 2.0;
    for (x, y, p) in small.enumerate_pixels_mut() {
        let edge = (r - (x as f32 + 0.5 - r).hypot(y as f32 + 0.5 - r) + 0.5).clamp(0.0, 1.0);
        (0..4).for_each(|c| p[c] = (p[c] as f32 * edge).round() as u8);
    }
    Ok(egui::ColorImage::from_rgba_premultiplied([px as usize; 2], small.as_raw()))
}

/// The drawing `px` pixels square as `look` has it, its `currentColor` in white, and whether it has colours
/// of its own.
fn draw(svg: &str, px: u32, look: &crate::gui::theme::icon_look::IconLook) -> Result<(egui::ColorImage, bool), String> {
    let svg = look::styled(&svg.replace("currentColor", "white"), look, px, true);
    let image = crate::gui::widgets::emoji::pack::rasterise(svg.as_bytes(), px, crate::gui::widgets::emoji::outline::Outline::NONE)?;
    let own_colours = image.pixels().iter().any(|p| p.r() != p.a() || p.g() != p.a() || p.b() != p.a());
    Ok((image, own_colours))
}

#[cfg(test)]
#[path = "pictures_tests.rs"]
mod tests;
