//! An icon's look over its drawing (gui/theme/icon_look.rs holds the values, docs/design/theme-page.md
//! step 3): thicker lines, sharp ends and filled shapes are the drawing itself changed (`styled`); the
//! border, the glow and the shadow are a second picture laid under it (`under`), so the icon keeps the
//! tint each place gives it and the border keeps its own colour.
//!
//! That second picture is made from how far each pixel is from the icon's lines (`distances`), so one
//! measure gives a hard edge, one that fades to nothing, a glow and a soft shadow, at any width. It is
//! made once for each size and look and kept with the drawing (pictures.rs), so it costs nothing while
//! nothing changes. The website draws the same look with an SVG filter (web/shared/icons.js).

use std::collections::BTreeMap;
use std::sync::Arc;

use egui::{Color32, ColorImage};

use super::pictures::{GRID, LINE, THINNEST_PX};
use crate::gui::theme::icon_look::IconLook;
use crate::gui::theme::ready::ReadyMade as _;

/// The looks a context draws its icons with (`Theme::apply_to_egui` hands them over).
#[derive(Default)]
pub struct Looks {
    all: IconLook,
    own: BTreeMap<String, IconLook>,
    /// Goes up with each change: a kept drawing carries it, so a changed look draws the icons again.
    pub version: u32,
}

impl Looks {
    /// The look `name` is drawn with: its own, or every icon's.
    pub fn of(&self, name: &str) -> &IconLook {
        self.own.get(name).unwrap_or(&self.all)
    }
}

/// Draw `ctx`'s icons with these from now on; the same again changes nothing.
pub fn set(ctx: &egui::Context, all: &IconLook, own: &BTreeMap<String, IconLook>) {
    let all = all.sane();
    let own: BTreeMap<String, IconLook> = own.iter().map(|(name, look)| (name.clone(), look.sane())).collect();
    let now = looks(ctx);
    if now.all != all || now.own != own {
        let version = now.version.wrapping_add(1);
        ctx.data_mut(|d| d.insert_temp(id(), Arc::new(Looks { all, own, version })));
    }
}

/// The looks `ctx` draws with; plain until a theme gave it others.
pub fn looks(ctx: &egui::Context) -> Arc<Looks> {
    ctx.data(|d| d.get_temp::<Arc<Looks>>(id())).unwrap_or_default()
}

fn id() -> egui::Id {
    egui::Id::unique("hos_icon_looks")
}

/// What an icon stands on now.
#[derive(Debug, Clone, Copy, Default)]
pub struct State {
    /// The pointer is on the control it is part of.
    pub pointed: bool,
    /// What it stands for is the one chosen.
    pub chosen: bool,
}

/// Is the icon in the middle of `rect` on the control under the pointer? Only a look that asks is looked up.
pub fn pointed(painter: &egui::Painter, rect: egui::Rect, look: &IconLook) -> bool {
    (look.hover_colored || look.hover_size != 1.0)
        && crate::gui::theme::pointed::control(painter.ctx()).is_some_and(|c| c.layer == painter.layer_id() && c.rect.contains(rect.center()))
}

/// The colour `look` gives an icon asked for in `color`: the chosen one's, the pointed-at one's, or its own
/// when every icon is one colour, as solid as it was asked for (a button that is off draws its icon fainter).
pub fn ink(look: &IconLook, color: Color32, state: State) -> Color32 {
    let own = if state.chosen && look.chosen_colored {
        look.chosen_color
    } else if state.pointed && look.hover_colored {
        look.hover_color
    } else if look.one_color {
        look.color
    } else {
        return color;
    };
    crate::gui::theme::Theme::c32(&own).gamma_multiply(color.a() as f32 / 255.0)
}

/// `svg` as `look` draws it `px` pixels square: its lines as thick as asked (never so thin that they turn
/// grey), its ends and corners, and, when `filled`, its closed shapes filled.
pub fn styled(svg: &str, look: &IconLook, px: u32, filled: bool) -> String {
    let line = look.line.max(THINNEST_PX * GRID / px as f32);
    // The first line width in a file is the whole drawing's (scripts/gen-icons.js holds each to it).
    let mut out = svg.replacen(&format!("stroke-width=\"{LINE}\""), &format!("stroke-width=\"{line}\""), 1);
    if look.sharp {
        out = out.replacen("stroke-linecap=\"round\"", "stroke-linecap=\"square\"", 1).replacen("stroke-linejoin=\"round\"", "stroke-linejoin=\"miter\"", 1);
    }
    let fill = if filled { look.fill } else { 0.0 };
    out.split_inclusive('>')
        .map(|piece| match piece.find('<') {
            Some(at) => format!("{}{}", &piece[..at], shape(&piece[at..], look.sharp, fill)),
            None => piece.to_string(),
        })
        .collect()
}

/// The largest rounding of a rectangle that is only a softened corner, on the grid; a rounder one is the
/// shape itself (the same in scripts/gen-icons.js).
const SOFT_CORNER: f32 = 4.5;

/// One element of a drawing with square corners when `sharp`, and filled that solid when it is closed and
/// has no fill of its own.
fn shape(element: &str, sharp: bool, fill: f32) -> String {
    let value = |name: &str| {
        let from = element.find(&format!(" {name}=\""))? + name.len() + 3;
        element[from..].split('"').next()
    };
    let kind: &str = element.trim_start_matches('<').split(|c: char| !c.is_ascii_alphabetic()).next().unwrap_or("");
    let mut out = element.to_string();
    if sharp && kind == "rect" {
        if let Some(rx) = value("rx").filter(|v| v.parse::<f32>().is_ok_and(|r| r <= SOFT_CORNER)) {
            out = out.replacen(&format!(" rx=\"{rx}\""), "", 1);
        }
    }
    let closed = matches!(kind, "rect" | "circle" | "ellipse" | "polygon") || (kind == "path" && value("d").is_some_and(|d| d.contains(['z', 'Z'])));
    if fill > 0.0 && closed && value("fill").is_none_or(|f| f == "none") {
        let at = kind.len() + 1;
        out = out.replacen(" fill=\"none\"", "", 1);
        out.insert_str(at, &format!(" fill=\"white\" fill-opacity=\"{fill}\""));
    }
    out
}

/// What lies under `svg`'s icon, drawn `px` pixels square on a screen of `scale` pixels a point: its
/// shadow, its glow and its border, and how many pixels that reaches past the icon's square on each side.
/// None when the look has none of them.
pub fn under(svg: &str, px: u32, look: &IconLook, scale: f32) -> Result<Option<(ColorImage, u32)>, String> {
    if !(look.has_border() || look.has_glow() || look.has_shadow()) {
        return Ok(None);
    }
    let on = |has: bool, width: f32| if has { width * scale } else { 0.0 };
    let border = on(look.has_border(), look.border);
    let glow = on(look.has_glow(), look.glow);
    let [right, down, blur] = [look.shadow_x, look.shadow_y, look.shadow_blur].map(|v| on(look.has_shadow(), v));
    // The glow and the shadow start where the solid part of the border ends.
    let edge = border * (1.0 - look.border_fade);
    let farthest = border.max(edge + glow).max(edge + blur);
    let reach = (farthest + right.abs().max(down.abs())).ceil() as usize + 1;

    // The lines alone: a shape filled half through still shows its border inside.
    let lines = crate::gui::widgets::emoji::pack::rasterise(styled(&svg.replace("currentColor", "white"), look, px, look.fill >= 1.0).as_bytes(), px, crate::gui::widgets::emoji::outline::Outline::NONE)?;
    let (px, wide) = (px as usize, px as usize + 2 * reach);
    let mut ink = vec![0.0_f32; wide * wide];
    for y in 0..px {
        for x in 0..px {
            ink[(y + reach) * wide + x + reach] = lines[(x, y)].a() as f32 / 255.0;
        }
    }
    let far = distances(&ink, wide, farthest.ceil() as usize + 1);

    let (dx, dy) = (right.round() as isize, down.round() as isize);
    let mut out = Vec::with_capacity(wide * wide * 4);
    for y in 0..wide {
        for x in 0..wide {
            let at = y * wide + x;
            let mut pixel = [0.0_f32; 4];
            if look.has_shadow() {
                let (from_x, from_y) = (x as isize - dx, y as isize - dy);
                if (0..wide as isize).contains(&from_x) && (0..wide as isize).contains(&from_y) {
                    let from = from_y as usize * wide + from_x as usize;
                    // With no soft edge it is the lines themselves.
                    over(&mut pixel, look.shadow_color, covered(far[from] - edge, blur, 1.0).max(ink[from]));
                }
            }
            if look.has_glow() {
                over(&mut pixel, look.glow_color, covered(far[at] - edge, glow, 1.0));
            }
            if look.has_border() {
                over(&mut pixel, look.border_color, covered(far[at], border, look.border_fade));
            }
            out.extend(pixel.map(|v| (v * 255.0).round() as u8));
        }
    }
    Ok(Some((ColorImage::from_rgba_premultiplied([wide, wide], &out), reach as u32)))
}

/// How much of a pixel `far` from the lines an edge `width` wide covers, the last `fade` of its width
/// (0 to 1) going smoothly to nothing. All in pixels.
fn covered(far: f32, width: f32, fade: f32) -> f32 {
    let solid = width * (1.0 - fade);
    if width - solid < 1.0 {
        return (width - far + 0.5).clamp(0.0, 1.0); // a hard edge: the pixel it runs through in part
    }
    let t = ((far - solid) / (width - solid)).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

/// Lay `share` of `color` over `pixel` (red, green, blue, alpha; premultiplied).
fn over(pixel: &mut [f32; 4], color: (f32, f32, f32, f32), share: f32) {
    let a = color.3 * share;
    for (p, c) in pixel.iter_mut().zip([color.0, color.1, color.2, 1.0]) {
        *p = c * a + *p * (1.0 - a);
    }
}

/// How far the middle of each pixel is from the ink's edge, in pixels: `ink` is how much of each pixel is
/// covered, `wide` pixels a side; 0 inside it; looked for up to `reach` pixels off, `NONE` past that.
///
/// A pixel's ink is taken to end `cover - 0.5` past its middle, so the edge is found to a part of a
/// pixel: down each column first (two sweeps), then along each row over those.
fn distances(ink: &[f32], wide: usize, reach: usize) -> Vec<f32> {
    const NONE: f32 = 1.0e6;
    // For each pixel, the nearest ink in its column: how far off its edge is, and how far past that
    // pixel's middle its ink goes.
    let mut column = vec![(NONE, 0.0_f32); wide * wide];
    for x in 0..wide {
        let mut sweep = |rows: &mut dyn Iterator<Item = usize>| {
            let mut best = (NONE, 0.0);
            for y in rows {
                best.0 += 1.0;
                let at = y * wide + x;
                let past = ink[at] - 0.5;
                if ink[at] > 0.0 && -past <= best.0 {
                    best = (-past, past);
                }
                if best.0 < column[at].0 {
                    column[at] = best;
                }
            }
        };
        sweep(&mut (0..wide));
        sweep(&mut (0..wide).rev());
    }
    let mut out = vec![NONE; wide * wide];
    for y in 0..wide {
        for x in 0..wide {
            let mut best = NONE * NONE;
            for other in x.saturating_sub(reach)..=(x + reach).min(wide - 1) {
                let (off, past) = column[y * wide + other];
                if off >= NONE {
                    continue;
                }
                let across = if other == x { 0.0 } else { (x.abs_diff(other) as f32 - past).max(0.0) };
                best = best.min(across * across + off.max(0.0) * off.max(0.0));
            }
            out[y * wide + x] = best.sqrt();
        }
    }
    out
}

#[cfg(test)]
#[path = "look_tests.rs"]
mod tests;
