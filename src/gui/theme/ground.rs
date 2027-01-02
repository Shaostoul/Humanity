//! What lies behind the pages, drawn (ground_look.rs has the values): a pattern or a picture under every
//! panel, one piece across the window, however the page is divided; a tint over it; and the boxes on it as
//! solid as the person likes.
//!
//! HOW. At the end of a pass an egui plugin looks through what the pages drew on the root layer and puts
//! its own shapes right after each large box filled in one of the panels' colours, so a page draws its
//! panel as it always did. Popups, menus and hints are on layers of their own and stay solid. It costs a
//! look at each shape of that layer, and one textured box for each panel; nothing while the look is plain.
//!
//! The files are `data/gui/backgrounds/`: an SVG is a pattern, laid tile by tile, and a JPEG, PNG or WebP a
//! picture that covers the window. A file a person puts there, or adds on the Theme page, is there at once.
//!
//! REUSE (CLAUDE.md, the no-caches rule): what was read of a file is kept in memory, tagged with the version
//! of the folder (ready.rs), which a saved change bumps (engine/hot_reload_gates.rs). A picture is read on a
//! thread of its own, so a large one stops nothing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

use egui::epaint::RectShape;
use egui::layers::ShapeIdx;
use egui::{Color32, ColorImage, CornerRadius, Pos2, Rect, Shape, TextureHandle, TextureOptions, Vec2};
use humanity_core::reuse;

use super::ground_look::GroundLook;
use super::ready::{self, ReadyMade};
use super::Theme;

/// The folder under data/.
pub const FOLDER: &str = "gui/backgrounds";

/// The files it may hold.
pub const KINDS: [&str; 5] = ["svg", "jpg", "jpeg", "png", "webp"];

/// The largest file read.
pub const MOST_BYTES: u64 = 40 * 1024 * 1024;

/// The longest side a picture is kept at, in pixels: a 4K window's.
const MOST_PIXELS: u32 = 3840;

/// The longest side of a pattern's tile, in pixels.
const MOST_TILE: f32 = 2048.0;

/// A panel is at least this large, in points; what is smaller is a button or a mark.
const LEAST: Vec2 = Vec2::splat(64.0);
/// And a box on it.
const LEAST_BOX: Vec2 = Vec2::new(64.0, 40.0);

/// A file, read.
#[derive(Clone)]
pub struct Ground {
    texture: TextureHandle,
    /// In screen pixels: a pattern's tile, or the whole picture.
    size: Vec2,
    /// Its colours are its own, so the look's is not laid on.
    own_colours: bool,
    /// The palest and the darkest of it that words have to stand out from ([`extremes`]).
    extremes: [Color32; 2],
}

/// What became of a file that was asked for.
#[derive(Clone)]
pub enum Read {
    Reading,
    /// It is not there, or is no picture the app can read.
    Missing,
    There(Ground),
}

struct Kept {
    version: u64,
    read: Arc<Mutex<Read>>,
}

/// One context's files, by name and size in pixels (a texture belongs to its context).
// reuse: site: each pattern and picture as it was read, tagged with the folder's version; with the switch off every ask reads its file again.
#[derive(Clone, Default)]
struct Files(Arc<Mutex<HashMap<(String, u32), Kept>>>);

fn folder() -> PathBuf {
    humanity_core::storage::data_dir().join(FOLDER)
}

/// Where a file of the folder is; "" for the folder.
pub fn path(file: &str) -> PathBuf {
    folder().join(file)
}

/// How a picture the person adds is named there: a number and nothing of its own name, because a theme they
/// send names its file.
const MINE: &str = "mine-";

/// Whether `file` is a picture a person added.
pub fn is_mine(file: &str) -> bool {
    file.starts_with(MINE)
}

/// The folder's files with the names shown, the patterns first, each kind A to Z.
pub fn all() -> Arc<Vec<(String, String)>> {
    ready::kept("backgrounds", || {
        let mut all: Vec<(String, String)> = std::fs::read_dir(folder())
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|f| f.file_name().into_string().ok())
            .filter(|f| kind(f).is_some())
            .map(|f| {
                let stem = f.rsplit_once('.').map_or(f.as_str(), |(stem, _)| stem).to_string();
                let shown = match stem.strip_prefix(MINE) {
                    Some(n) => humanity_core::i18n::tf("theme_page.panels.mine", &[("n", &n)]),
                    None => ready::words(&format!("theme_page.panels.names.{stem}"), &stem),
                };
                (f, shown)
            })
            .collect();
        all.sort_by_cached_key(|(file, name)| (!GroundLook::is_pattern(file), name.to_lowercase()));
        all
    })
}

fn kind(file: &str) -> Option<&'static str> {
    let end = file.rsplit_once('.')?.1.to_ascii_lowercase();
    KINDS.into_iter().find(|k| *k == end)
}

/// Put a copy of the person's own picture in the folder, never over a file that is there; the name it has
/// there. Err is the key of what to say.
pub fn add(from: &Path) -> Result<String, &'static str> {
    add_to(&folder(), from)
}

fn add_to(folder: &Path, from: &Path) -> Result<String, &'static str> {
    let unread = |_| "theme_page.themes.unreadable";
    if std::fs::metadata(from).map_err(unread)?.len() > MOST_BYTES {
        return Err("theme_page.panels.too_big");
    }
    let bytes = std::fs::read(from).map_err(unread)?;
    let end = from.file_name().and_then(|n| kind(&n.to_string_lossy())).ok_or("theme_page.panels.no_picture")?;
    decode(&format!("it.{end}"), &bytes, 64.0, 64).map_err(|_| "theme_page.panels.no_picture")?;
    let mut number = 1;
    loop {
        // One number for the picture, whatever its kind; the same picture again is the one that is there.
        let there = KINDS.map(|k| format!("{MINE}{number}.{k}")).into_iter().find(|f| folder.join(f).exists());
        match there {
            Some(file) if file.ends_with(end) && std::fs::read(folder.join(&file)).is_ok_and(|old| old == bytes) => return Ok(file),
            Some(_) => number += 1,
            None => break,
        }
    }
    let file = format!("{MINE}{number}.{end}");
    std::fs::create_dir_all(folder).and_then(|()| std::fs::write(folder.join(&file), &bytes)).map_err(|e| {
        log::warn!("Theme: {file} was not written: {e}");
        "theme_page.not_saved"
    })?;
    ready::changed();
    Ok(file)
}

/// The file's picture: a pattern's tile `px` pixels wide for each 100 of its own, a picture with its longest
/// side at most `most`.
fn decode(file: &str, bytes: &[u8], px: f32, most: u32) -> Result<(ColorImage, bool), String> {
    if !GroundLook::is_pattern(file) {
        let picture = humanity_protocol::picture_decode::decode_picture_within(bytes, humanity_protocol::picture_decode::OWN_PHOTO_DECODE_BYTES).map_err(|e| e.to_string())?;
        let picture = if picture.width().max(picture.height()) > most { picture.thumbnail(most, most) } else { picture }.to_rgba8();
        return Ok((ColorImage::from_rgba_unmultiplied([picture.width() as usize, picture.height() as usize], picture.as_raw()), true));
    }
    use resvg::{tiny_skia, usvg};
    let tree = usvg::Tree::from_data(bytes, &usvg::Options::default(), &usvg::Resolvers::default()).map_err(|e| e.to_string())?;
    let (w, h) = (tree.size().width(), tree.size().height());
    // A whole number of pixels each way, so the tiles meet; as large as asked, and never past a texture.
    let scale = (px / 100.0).min(MOST_TILE / w.max(h));
    let side = |v: f32| ((v * scale).round() as u32).clamp(1, MOST_TILE as u32);
    let mut tile = tiny_skia::Pixmap::new(side(w), side(h)).ok_or("no room for it")?;
    let fit = tiny_skia::Transform::from_scale(tile.width() as f32 / w, tile.height() as f32 / h);
    resvg::render(&tree, fit, &mut tile.as_mut());
    // Drawn in black: the ink is the look's, so only how much of it there is counts.
    let own_colours = tile.pixels().iter().any(|p| p.red() != 0 || p.green() != 0 || p.blue() != 0);
    let size = [tile.width() as usize, tile.height() as usize];
    let pixels = if own_colours { tile.data().to_vec() } else { tile.pixels().iter().flat_map(|p| [p.alpha(); 4]).collect() };
    Ok((ColorImage::from_rgba_premultiplied(size, &pixels), own_colours))
}

/// The palest and the darkest the words may stand on: a picture's, without its few brightest points, such as
/// stars; a pattern's ink where it is most solid, and where there is none of it.
fn extremes(image: &ColorImage, pattern: bool) -> [Color32; 2] {
    let light = |c: &Color32| 0.2126 * f32::from(c.r()) + 0.7152 * f32::from(c.g()) + 0.0722 * f32::from(c.b());
    let step = (image.pixels().len() / 20_000).max(1);
    let mut all: Vec<Color32> = image.pixels().iter().step_by(step).copied().collect();
    all.sort_by(|a, b| light(b).total_cmp(&light(a)));
    let at = |share: f32| all.get(((all.len() as f32 * share) as usize).min(all.len().saturating_sub(1))).copied().unwrap_or_default();
    if pattern { [at(0.0), at(1.0)] } else { [at(0.02), at(0.98)] }
}

/// What is read of a file: its picture, whether its colours are its own, and its [`extremes`].
type Made = Result<(Arc<ColorImage>, bool, [Color32; 2]), String>;

fn make(file: &str, px: u32, most: u32) -> Made {
    let from = path(file);
    if std::fs::metadata(&from).map_err(|e| e.to_string())?.len() > MOST_BYTES {
        return Err("it is too large".to_string());
    }
    let (image, own_colours) = decode(file, &std::fs::read(&from).map_err(|e| e.to_string())?, px as f32, most)?;
    let extremes = extremes(&image, GroundLook::is_pattern(file));
    Ok((Arc::new(image), own_colours, extremes))
}

/// A test draws its pages in a context of its own, and every page lies on a picture of 3.7 million pixels that a test
/// build takes seconds to read: here it is read once for the whole run.
#[cfg(test)]
fn make_for_tests(file: &str, px: u32, most: u32) -> Made {
    static MADE: Mutex<Option<HashMap<(PathBuf, u32, u32, u64), Made>>> = Mutex::new(None);
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    let key = (path(file), px, most, ready::version());
    made.get_or_insert_default().entry(key).or_insert_with(|| make(file, px, most)).clone()
}
#[cfg(test)]
use make_for_tests as made_of;
#[cfg(not(test))]
use make as made_of;

impl Files {
    fn of(ctx: &egui::Context) -> Files {
        ctx.data_mut(|d| d.get_temp_mut_or_default::<Files>(egui::Id::NULL).clone())
    }

    /// `file`, its tile at `size` of its own, or as a picture `most` pixels at the longest.
    fn ask(&self, ctx: &egui::Context, file: &str, size: f32, most: u32) -> Read {
        let pattern = GroundLook::is_pattern(file);
        let px = if pattern { (size * ctx.pixels_per_point() * 100.0).round().max(1.0) as u32 } else { most };
        let (version, reuse) = (ready::version(), reuse::enabled());
        let mut kept = self.0.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = kept.get(&(file.to_string(), px)).filter(|k| reuse::keeps(Some(k.version), version, reuse)) {
            return k.read.lock().unwrap_or_else(|e| e.into_inner()).clone();
        }
        // A size slider being dragged asks for a size a frame, and few are wanted again.
        if kept.len() > 64 {
            kept.clear();
        }
        let read = Arc::new(Mutex::new(Read::Reading));
        kept.insert((file.to_string(), px), Kept { version, read: read.clone() });
        drop(kept);
        let (ctx, file, put) = (ctx.clone(), file.to_string(), read.clone());
        let work = move || {
            let made = match made_of(&file, px, most) {
                Ok((image, own_colours, extremes)) => {
                    let size = Vec2::new(image.width() as f32, image.height() as f32);
                    let image = egui::ImageData::Color(image);
                    let how = if pattern { TextureOptions::LINEAR_REPEAT } else { TextureOptions::LINEAR };
                    Read::There(Ground { texture: ctx.load_texture(format!("ground:{file}"), image, how), size, own_colours, extremes })
                }
                Err(why) => {
                    log::warn!("Theme: the background {file:?} is not used: {why}");
                    Read::Missing
                }
            };
            *put.lock().unwrap_or_else(|e| e.into_inner()) = made;
            ctx.request_repaint();
        };
        // A pattern is made in a moment. A picture is read beside the frames, except where a test, or the
        // Dev page's "Turn off all reuse", needs it in this one.
        let beside = !pattern && reuse && !cfg!(test);
        if beside {
            if let Err(e) = std::thread::Builder::new().name("ground-picture".into()).spawn(work) {
                log::warn!("Theme: no thread to read a picture on: {e}");
            }
        } else {
            work();
        }
        let read = read.lock().unwrap_or_else(|e| e.into_inner()).clone();
        read
    }
}

/// `file` as the look has it.
pub fn read(ctx: &egui::Context, file: &str, size: f32) -> Read {
    // Never larger than a texture of this computer's graphics card may be.
    let most = ctx.input(|i| i.max_texture_side).min(MOST_PIXELS as usize) as u32;
    Files::of(ctx).ask(ctx, file, size, most)
}

/// A solid colour with `over`, as it is drawn, laid on it: how the screen mixes the two.
fn laid(under: Color32, over: Color32) -> Color32 {
    let left = 1.0 - f32::from(over.a()) / 255.0;
    let part = |a: u8, b: u8| (f32::from(a) * left + f32::from(b)).round().min(255.0) as u8;
    Color32::from_rgb(part(under.r(), over.r()), part(under.g(), over.g()), part(under.b(), over.b())) // theme-exempt: two of the theme's own colours, mixed
}

/// A colour of the theme's without how solid it is, and that.
fn solid(c: &super::C) -> (Color32, f32) {
    (Theme::c32(&(c.0, c.1, c.2, 1.0)), c.3)
}

impl Ground {
    /// The box `rect` of a window as large as `window`, filled with its piece.
    fn piece(&self, look: &GroundLook, rect: Rect, round: CornerRadius, window: Rect, px: f32) -> Shape {
        let share = look.strength;
        let (at, whole) = if GroundLook::is_pattern(&look.file) {
            (Pos2::ZERO, self.size * px)
        } else {
            // It covers the window, whichever way that is longer, its middle in the middle.
            let whole = self.size * (window.width() / self.size.x).max(window.height() / self.size.y);
            (window.center() - whole / 2.0, whole)
        };
        let uv = |p: Pos2| ((p - at) / whole).to_pos2();
        let fill = if self.own_colours { Color32::WHITE.gamma_multiply(share) } else { let (ink, solid) = solid(&look.color); ink.gamma_multiply(share * solid) };
        Shape::Rect(RectShape::filled(rect, round, fill).with_texture(self.texture.id(), Rect::from_min_max(uv(rect.min), uv(rect.max))))
    }

    /// The palest and the darkest of `ground` once this lies on it.
    fn seen(&self, look: &GroundLook, ground: Color32) -> [Color32; 2] {
        let (ink, solid) = solid(&look.color);
        self.extremes.map(|c| {
            let drawn = if self.own_colours { c } else { ink.gamma_multiply(solid * f32::from(c.a()) / 255.0) };
            laid(ground, drawn.gamma_multiply(look.strength))
        })
    }
}

/// What the plugin needs of the theme.
#[derive(Clone, PartialEq)]
struct Drawn {
    look: GroundLook,
    panels: [Color32; 4],
    card: Color32,
}

#[derive(Default)]
struct Under(Option<Drawn>);

/// Draw `ctx`'s pages on the theme's ground from now on.
pub fn set(ctx: &egui::Context, theme: &Theme) {
    let look = theme.ground.sane();
    let drawn = (!look.is_plain()).then(|| Drawn { look, panels: [theme.bg_panel(), theme.bg_sidebar(), theme.bg_sidebar_dark(), theme.bg_primary()], card: theme.bg_card() });
    let kept = ctx.with_plugin(|u: &mut Under| u.0.clone_from(&drawn));
    if kept.is_none() && drawn.is_some() {
        ctx.add_plugin(Under(drawn));
    }
}

/// Are the words on the pages hard to read on this ground: under WCAG's 4.5 to 1 where it is palest or darkest?
pub fn hard_to_read(ctx: &egui::Context, theme: &Theme) -> bool {
    let look = theme.ground.sane();
    if look.is_plain() {
        return false;
    }
    let ground = match (!look.file.is_empty()).then(|| read(ctx, &look.file, look.size)) {
        Some(Read::There(ground)) => Some(ground),
        _ => None,
    };
    let (tint, share) = solid(&look.tint);
    [theme.bg_panel(), theme.bg_sidebar()].iter().any(|on| {
        let seen = ground.as_ref().map_or([*on; 2], |g| g.seen(&look, *on)).map(|c| laid(c, tint.gamma_multiply(share)));
        seen.iter().any(|on| [theme.text_primary(), theme.text_secondary()].iter().any(|ink| Theme::contrast(*ink, *on) < 4.5))
    })
}

impl Drawn {
    /// What goes over a panel drawn as `rect`: the ground's piece, then the tint.
    fn over(&self, rect: &RectShape, ground: Option<&Ground>, window: Rect, px: f32) -> Vec<Shape> {
        let (tint, share) = solid(&self.look.tint);
        let piece = ground.map(|g| g.piece(&self.look, rect.rect, rect.corner_radius, window, px));
        let tint = (share > 0.0).then(|| Shape::Rect(RectShape::filled(rect.rect, rect.corner_radius, tint.gamma_multiply(share))));
        piece.into_iter().chain(tint).collect()
    }

    /// Put the ground on the panels in `shape`, and make the boxes on them as solid as the look says.
    /// `there` holds the panels met so far.
    fn lay(&self, shape: &mut Shape, there: &mut Vec<Rect>, ground: Option<&Ground>, window: Rect, px: f32) {
        match shape {
            Shape::Vec(inner) => inner.iter_mut().for_each(|s| self.lay(s, there, ground, window, px)),
            Shape::Rect(rect) if rect.brush.is_none() && rect.angle == 0.0 && rect.rect.is_finite() => {
                let at_least = |least: Vec2| rect.rect.width() >= least.x && rect.rect.height() >= least.y;
                let on_one = || there.iter().any(|p| p.expand(1.0).contains_rect(rect.rect));
                if rect.fill == self.card && at_least(LEAST_BOX) && on_one() {
                    rect.fill = rect.fill.gamma_multiply(self.look.boxes);
                } else if self.panels.contains(&rect.fill) && at_least(LEAST) {
                    there.push(rect.rect);
                    // Its line stays on top of what lies on it.
                    let line = RectShape { fill: Color32::TRANSPARENT, ..rect.clone() };
                    let has_line = line.stroke.width > 0.0;
                    let over = self.over(rect, ground, window, px);
                    let panel = std::mem::replace(shape, Shape::Noop);
                    *shape = Shape::Vec(std::iter::once(panel).chain(over).chain(has_line.then_some(Shape::Rect(line))).collect());
                }
            }
            _ => {}
        }
    }
}

impl egui::Plugin for Under {
    fn debug_name(&self) -> &'static str {
        "hos_theme_ground"
    }

    fn on_end_pass(&mut self, ui: &mut egui::Ui) {
        let Some(drawn) = &self.0 else { return };
        let ctx = ui.ctx().clone();
        let ground = match (!drawn.look.file.is_empty()).then(|| read(&ctx, &drawn.look.file, drawn.look.size)) {
            Some(Read::There(ground)) => Some(ground),
            _ => None,
        };
        let (layer, window, px) = (ui.layer_id(), ctx.viewport_rect(), 1.0 / ctx.pixels_per_point().max(0.1));
        ctx.graphics_mut(|g| {
            let Some(list) = g.get_mut(layer) else { return };
            let mut there = Vec::new();
            for at in 0..list.next_idx().0 {
                list.mutate_shape(ShapeIdx(at), |s| drawn.lay(&mut s.shape, &mut there, ground.as_ref(), window, px));
            }
        });
    }
}

/// `file` drawn in `rect` on `panel`'s colour as `look` has it, for its tile on the Theme page.
pub fn sample(painter: &egui::Painter, rect: Rect, round: CornerRadius, panel: Color32, look: &GroundLook, file: &str) {
    // A hair less solid than a panel, so the ground is not laid on the tile as well.
    painter.rect_filled(rect, round, panel.gamma_multiply(0.997));
    let ctx = painter.ctx();
    let px = 1.0 / ctx.pixels_per_point().max(0.1);
    if let Read::There(ground) = Files::of(ctx).ask(ctx, file, 1.0, 512) {
        let look = GroundLook { file: file.to_string(), ..look.clone() };
        painter.add(ground.piece(&look, rect, round, rect, px));
    }
}

#[cfg(test)]
#[path = "ground_tests.rs"]
mod tests;
