//! A link's mark on one tile (2026-11-29): a site's REAL LOGO, or a neutral icon, always the same
//! size (docs/reference/findings/2026-11-29-brand-logos-for-profile-links.md, the per-brand rules
//! and the spec this follows).
//!
//! The operator, 2026-11-29: "Let's use their real icons. It'll be better for the users that they
//! see the real icons." and "Let's make sure they're all the same size pixel wise." So every mark on
//! a link's row is drawn on the sites file's ONE tile (`logo_tile` in data/social/sites.json, read by
//! both apps): `tile_px` points square, the mark `glyph_px` square in its middle, the same padding
//! on every side. A logo is its Simple Icons shape (assets/icons/brands/<slug>.svg, release 16.39.0,
//! assets/icons/brands/SOURCE.md) filled with the one colour its owner's rules name, on a tile of
//! the sites file's colour (white: it puts back the second colour Simple Icons leaves out, YouTube's
//! triangle and Facebook's "f"). A neutral icon (`icons::social`) is drawn the same size on a tile
//! of the theme's own colours. Which mark a link gets is
//! `humanity_protocol::profile_links::mark`, shared with the website.
//!
//! THE BRAND COLOURS ARE NOT THEME TOKENS, deliberately: each brand's rules forbid recolouring its
//! logo ("Don't modify or alter Twitch Brand Assets in any way, such as changing the color", and the
//! like for every brand in the finding), so the colours are data beside each logo in the sites file,
//! never in data/gui/theme.ron, and the Settings theme editor cannot touch them
//! (docs/design/ui-system.md, Tokens). `theme_token_lint` sees no literal here: every colour comes
//! from the file.
//!
//! The website's twin: `HosProfileLinks.tileHtml` (web/shared/profile-links.js) with
//! web/shared/logo-tile.css, the same tile from the same file.
//!
//! DRAWN BY resvg, through the emoji pack's rasteriser (`emoji::pack::rasterise`, no new crate), at
//! the screen's pixel size.
//!
//! REUSE (CLAUDE.md, the no-caches rule): each drawn logo is kept in memory only, in the egui
//! context's own store, keyed by slug, colour and pixel size and tagged with the brands folder's
//! version, which a watcher of assets/icons/brands/ bumps on any change there; with the Dev page's
//! "Turn off all reuse" every frame reads and draws the file again. Nothing is written to disk.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};

use egui::{Color32, ColorImage, CornerRadius, Id, Pos2, Rect, Response, Sense, Stroke, TextureHandle, TextureId, TextureOptions, Ui, Vec2};
use humanity_core::hot_reload::watcher::FileWatcher;
use humanity_protocol::profile_links::{self, Logo, LogoTile, Mark};

use crate::gui::theme::Theme;

/// The logos' folder under assets/ (the website serves it at /assets/icons/brands/).
pub const BRANDS_DIR: &str = "icons/brands";

/// The logos' folder beside the exe.
pub fn brands_dir() -> PathBuf {
    humanity_core::storage::assets_dir().join(BRANDS_DIR)
}

/// The SVG with its shape filled with `color`: a `fill` on the root element, which every Simple
/// Icons shape (one path with no colour of its own) takes. None when the text has no `<svg`.
pub fn filled(svg: &str, color: &str) -> Option<String> {
    let at = svg.find("<svg")? + "<svg".len();
    Some(format!("{} fill=\"{color}\"{}", &svg[..at], &svg[at..]))
}

/// The logo `slug` from `dir`, its shape in `color`, drawn `px` pixels square (premultiplied RGBA,
/// as egui wants it), scaled to fit and centred as a browser draws it in a square box.
pub fn draw_logo(dir: &Path, slug: &str, color: &str, px: u32) -> Result<ColorImage, String> {
    let path = dir.join(format!("{slug}.svg"));
    let text = std::fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
    let svg = filled(&text, color).ok_or_else(|| format!("{}: not an SVG", path.display()))?;
    super::emoji::pack::rasterise(svg.as_bytes(), px, super::emoji::outline::Outline::NONE)
}

/// How many times the brands folder changed this run: the version every kept logo carries.
static VERSION: AtomicU64 = AtomicU64::new(0);
/// reuse: the watcher that bumps `VERSION` on any change in assets/icons/brands/, started once a
/// run; it keeps nothing it worked out.
static WATCHER: OnceLock<Option<Mutex<FileWatcher>>> = OnceLock::new();

/// The brands folder's version now, after taking in any change the watcher saw (never waits).
fn folder_version() -> u64 {
    let watcher = WATCHER.get_or_init(|| match FileWatcher::new(brands_dir()) {
        Ok(w) => Some(Mutex::new(w)),
        Err(e) => {
            log::warn!("Logos: cannot watch {} ({e}); a logo changed there shows after a restart, or at once with Dev > Turn off all reuse", brands_dir().display());
            None
        }
    });
    if let Some(Ok(w)) = watcher.as_ref().map(Mutex::try_lock) {
        if !w.poll_changes().is_empty() {
            VERSION.fetch_add(1, Ordering::Relaxed);
        }
    }
    VERSION.load(Ordering::Relaxed)
}

/// The logos drawn for one egui context, in its own store.
#[derive(Clone, Default)]
struct Drawn {
    // reuse: site: each drawn logo (None when its file could not be drawn, so it is not read again
    // every frame), keyed by slug, colour and pixel size and tagged with the brands folder's
    // version; with the switch off it is read and drawn again every frame (`texture`).
    kept: HashMap<(String, String, u32), (u64, Option<TextureHandle>)>,
}

/// The texture of `logo` drawn `px` pixels square for `ctx`: kept while the brands folder has not
/// changed and reuse is on, else drawn again.
fn texture(ctx: &egui::Context, logo: &Logo, px: u32) -> Option<TextureId> {
    let id = Id::new("logo_tile_drawn");
    let version = folder_version();
    let reuse = humanity_core::reuse::enabled();
    let key = (logo.slug.clone(), logo.color.clone(), px);
    let kept = ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Drawn>(id)
            .kept
            .get(&key)
            .filter(|(v, _)| humanity_core::reuse::keeps(Some(*v), version, reuse))
            .map(|(_, t)| t.as_ref().map(TextureHandle::id))
    });
    if let Some(kept) = kept {
        return kept;
    }
    let drawn = match draw_logo(&brands_dir(), &logo.slug, &logo.color, px) {
        Ok(image) => Some(ctx.load_texture(format!("logo {} {px}px", logo.slug), image, TextureOptions::LINEAR)),
        Err(e) => {
            log::warn!("Logos: {e}; the tile shows empty");
            None
        }
    };
    let out = drawn.as_ref().map(TextureHandle::id);
    ctx.data_mut(|d| {
        d.get_temp_mut_or_default::<Drawn>(id).kept.insert(key, (version, drawn));
    });
    out
}

/// The mark's box inside a tile drawn at `rect`: `glyph_px` square in its middle.
pub fn glyph_rect(rect: Rect, tile: &LogoTile) -> Rect {
    Rect::from_center_size(rect.center(), Vec2::splat(tile.glyph_px as f32))
}

/// Draw `mark` on one tile at the cursor, `tile.tile_px` points square, with `sense` (hover for a
/// row's mark, click where the tile opens the link). `name` is the tile's accessible name and its
/// hover (the site's name, or why there is no logo).
pub fn show(ui: &mut Ui, theme: &Theme, tile: &LogoTile, mark: &Mark, name: &str, sense: Sense) -> Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::splat(tile.tile_px as f32), sense);
    let glyph = glyph_rect(rect, tile);
    // A corner no rounder than twice the padding, so the mark's own corners stay on the tile
    // whatever the theme's radius.
    let radius = CornerRadius::same(theme.border_radius.min(2.0 * tile.padding() as f32).max(0.0) as u8);
    let painter = ui.painter();
    match mark {
        Mark::Logo(logo) => {
            let [r, g, b] = profile_links::rgb(&tile.color);
            painter.rect_filled(rect, radius, Color32::from_rgb(r, g, b));
            let px = (tile.glyph_px as f32 * ui.ctx().pixels_per_point()).round().max(1.0) as u32;
            if let Some(id) = texture(ui.ctx(), logo, px) {
                painter.image(id, glyph, Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)), Color32::WHITE);
            }
        }
        Mark::Icon { icon, .. } => {
            painter.rect_filled(rect, radius, theme.bg_tertiary());
            painter.rect_stroke(rect, radius, Stroke::new(1.0_f32, theme.border()), egui::StrokeKind::Inside);
            let paint = super::icons::social(icon).unwrap_or(super::icons::paint_link);
            paint(painter, glyph, theme.text_secondary());
        }
    }
    let label = name.to_string();
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Image, true, label.clone()));
    if name.is_empty() {
        response
    } else {
        response.on_hover_text(name)
    }
}
