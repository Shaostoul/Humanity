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

/// The folder's list of names, A to Z, and the version of the folder it was read at.
// reuse: site: the folder's list of names, tagged with VERSION; with the switch off it is read each time.
static NAMES: Mutex<Option<(u64, Arc<Vec<String>>)>> = Mutex::new(None);

/// Is there a file for `name`?
pub fn has(name: &str) -> bool {
    names().binary_search_by(|n| n.as_str().cmp(name)).is_ok()
}

/// The folder's icons, A to Z.
pub fn names() -> Arc<Vec<String>> {
    let version = VERSION.load(Ordering::Relaxed);
    let mut kept = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    match kept.as_ref() {
        Some(k) if reuse::keeps(Some(k.0), version, reuse::enabled()) => k.1.clone(),
        _ => {
            let all = Arc::new(read_names());
            *kept = Some((version, all.clone()));
            all
        }
    }
}

fn read_names() -> Vec<String> {
    let Ok(dir) = std::fs::read_dir(folder()) else { return Vec::new() };
    let mut all: Vec<String> =
        dir.flatten().filter_map(|f| f.file_name().to_str()?.strip_suffix(".svg").map(str::to_string)).collect();
    all.sort();
    all
}

/// Where `name`'s file is: what the Theme page shows and opens.
pub fn file(name: &str) -> PathBuf {
    folder().join(format!("{name}.svg"))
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
        let chosen = looks.of(name);
        let drawn = |svg: &str| Ok::<_, String>((draw(svg, px, chosen)?, look::under(svg, px, chosen, ctx.pixels_per_point())?));
        let picture = read(name).and_then(|svg| match drawn(&svg) {
            Ok(((image, own_colours), under)) => {
                let texture = ctx.load_texture(format!("icon {name} {px}px"), image, TextureOptions::LINEAR);
                let under = under.map(|(image, past)| (ctx.load_texture(format!("under icon {name} {px}px"), image, TextureOptions::LINEAR), past));
                Some(Picture { texture, own_colours, under })
            }
            Err(e) => {
                log::warn!("Icons: data/{FOLDER}/{name}.svg could not be drawn ({e}); the app's own drawing stands in");
                None
            }
        });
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
    std::fs::read_to_string(file(name)).ok()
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
