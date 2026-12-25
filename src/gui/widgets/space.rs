//! SPACE BEHIND A PAGE, and the worlds in it (2026-12-25; the Roadmap, docs/design/roadmap-flight.md):
//! gas and stars, a star's light, and a planet that is alive, half finished or not begun. Which there are
//! is `data/gui/worlds.json`; their pictures are files of `data/gui/pictures/`, drawn once by
//! scripts/gen-space-pictures.js, so nothing is worked out while a page is open. The website's twin is
//! web/shared/space.js.

use egui::epaint::{Mesh, Vertex};
use egui::{pos2, vec2, Color32, Pos2, Rect, Shape, Ui, Vec2};
use serde::Deserialize;
use std::sync::Arc;

use super::drawing;
use crate::gui::kept_json::KeptJson;
use crate::gui::theme::Theme;

/// One planet's picture; the rest of its row is the recipe it was drawn from.
#[derive(Debug, Default, Deserialize)]
pub struct Planet {
    pub picture: String,
    /// It also has a picture half finished, `<picture>_half`.
    #[serde(default)]
    pub half: bool,
}

#[derive(Debug, Default, Deserialize)]
pub struct Sky {
    pub picture: String,
}

/// `data/gui/worlds.json`.
#[derive(Debug, Default, Deserialize)]
pub struct Worlds {
    /// A picture's side and a planet's radius in it, pixels.
    pub size: f32,
    pub radius: f32,
    pub worlds: Vec<Planet>,
    pub cage: String,
    pub sky: Sky,
    /// A star's light, from its middle outwards.
    pub star: Vec<String>,
    pub ship: String,
}

/// How far a world has come.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Far {
    Alive,
    Half,
    /// Only its lines, in this colour.
    Lines(Color32),
}

/// The worlds, or None without the file.
pub fn worlds() -> Option<Arc<Worlds>> {
    // reuse: site: the parsed list, kept while the file's modified time matches (gui/kept_json.rs);
    // with the switch off it is read again every time.
    static WORLDS: KeptJson<Worlds> = KeptJson::new("gui/worlds.json");
    WORLDS.get()
}

const WHOLE: Rect = Rect { min: Pos2::ZERO, max: Pos2::new(1.0, 1.0) };

/// A number from 0 to 1 that is always the same for the same two.
fn pick(n: u32, salt: u32) -> f32 {
    let mut h = n.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0xC2B2_AE35);
    h = (h ^ (h >> 13)).wrapping_mul(0x27D4_EB2F);
    (h ^ (h >> 16)) as f32 / u32::MAX as f32
}

/// The gas and the stars over all of `rect`. One picture and one mesh.
pub fn sky(ui: &Ui, theme: &Theme, rect: Rect) {
    let p = ui.painter();
    p.rect_filled(rect, 0.0, theme.map_space());
    if let Some(gas) = worlds().and_then(|w| drawing::texture(ui.ctx(), &w.sky.picture)) {
        // It covers the page: cut at the sides or at the top and the bottom, never stretched.
        let (have, want) = (gas.resolution_vec2(), rect.size());
        let k = (want.x / have.x).max(want.y / have.y).max(1e-3);
        p.image(gas.id(), rect, Rect::from_center_size(pos2(0.5, 0.5), want / (have * k)), Color32::WHITE);
    }
    let light = theme.map_label();
    let mut mesh = Mesh::default();
    for n in 0..((rect.area() / 1800.0) as u32).min(1500) {
        let at = rect.min + rect.size() * vec2(pick(n, 1), pick(n, 2));
        let (big, bright) = (pick(n, 3), 0.25 + 0.65 * pick(n, 4));
        let half = if big > 0.985 { 1.3 } else if big > 0.9 { 0.85 } else { 0.5 };
        mesh.add_colored_rect(Rect::from_center_size(at, Vec2::splat(2.0 * half)), light.gamma_multiply(bright));
        if big > 0.992 {
            for arm in [vec2(14.0, 0.8), vec2(0.8, 14.0)] {
                mesh.add_colored_rect(Rect::from_center_size(at, arm), light.gamma_multiply(0.3));
            }
        }
    }
    p.add(mesh);
}

/// A star's light round `at`, `reach` points out, as strong at each point as `seen` says. A mesh of rings,
/// each its own colour.
pub fn star(ui: &Ui, at: Pos2, reach: f32, seen: &dyn Fn(Pos2) -> f32) {
    let Some(w) = worlds() else { return };
    let colours: Vec<Color32> = w.star.iter().filter_map(|c| Color32::from_hex(c).ok()).collect();
    let [white, core, glow, edge] = colours[..] else { return };
    let rings = [(0.0, white), (0.14, core), (0.24, glow.gamma_multiply(0.75)), (0.5, edge.gamma_multiply(0.22)), (1.0, Color32::TRANSPARENT)];
    const SIDES: u32 = 48;
    let mut mesh = Mesh::default();
    for (far, colour) in rings {
        for n in 0..SIDES {
            let turn = n as f32 / SIDES as f32 * std::f32::consts::TAU;
            let p = at + Vec2::angled(turn) * far * reach;
            mesh.colored_vertex(p, colour.gamma_multiply(seen(p)));
        }
    }
    for ring in 0..rings.len() as u32 - 1 {
        for n in 0..SIDES {
            let (a, b) = (ring * SIDES + n, ring * SIDES + (n + 1) % SIDES);
            mesh.add_triangle(a, b, a + SIDES);
            mesh.add_triangle(b, b + SIDES, a + SIDES);
        }
    }
    ui.painter().add(mesh);
}

/// World number `n` of whatever is drawn, its middle at `at` and its edge `radius` points away. `solid` from
/// 0 to 1 is how much of it shows.
pub fn world(ui: &Ui, n: usize, far: Far, at: Pos2, radius: f32, solid: f32) {
    let Some(w) = worlds() else { return };
    let half: Vec<&Planet> = w.worlds.iter().filter(|p| p.half).collect();
    let (picture, tint) = match far {
        Far::Alive if !w.worlds.is_empty() => (w.worlds[n % w.worlds.len()].picture.clone(), Color32::WHITE),
        Far::Half if !half.is_empty() => (format!("{}_half", half[n % half.len()].picture), Color32::WHITE),
        Far::Lines(colour) => (w.cage.clone(), colour),
        _ => return,
    };
    let Some(texture) = drawing::texture(ui.ctx(), &picture) else { return };
    let side = w.size / w.radius.max(1.0) * radius;
    ui.painter().image(texture.id(), Rect::from_center_size(at, Vec2::splat(side)), WHOLE, tint.gamma_multiply(solid));
}

/// A picture of the folder, `size` points large and turned so that its right-hand side points along `way`.
pub fn turned(ui: &Ui, name: &str, at: Pos2, size: Vec2, way: Vec2) {
    let Some(texture) = drawing::drawn(ui.ctx(), name, size) else { return };
    let along = way.normalized();
    let across = along.rot90();
    let corner = |x: f32, y: f32| Vertex { pos: at + along * (x - 0.5) * size.x + across * (y - 0.5) * size.y, uv: pos2(x, y), color: Color32::WHITE };
    let mut mesh = Mesh::with_texture(texture.id());
    mesh.vertices = vec![corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0)];
    mesh.indices = vec![0, 1, 2, 0, 2, 3];
    ui.painter().add(Shape::mesh(mesh));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every world, the half finished ones, the lines, the gas and the ship are pictures that are there.
    ///
    /// Seen red 2026-12-25 with one of them taken out of the folder: "no such picture:
    /// [\"world_moss_half.webp\"]".
    #[test]
    fn every_world_has_its_picture() {
        let w = worlds().expect("data/gui/worlds.json reads");
        let folder = humanity_core::storage::data_dir().join(drawing::FOLDER);
        let mut files: Vec<String> = vec![format!("{}.webp", w.cage), format!("{}.webp", w.sky.picture), format!("{}.svg", w.ship)];
        for p in &w.worlds {
            files.push(format!("{}.webp", p.picture));
            files.extend(p.half.then(|| format!("{}_half.webp", p.picture)));
        }
        let missing: Vec<&String> = files.iter().filter(|f| !folder.join(f).exists()).collect();
        assert!(missing.is_empty(), "no such picture: {missing:?}");
        assert!(w.worlds.iter().any(|p| p.half) && w.star.len() == 4 && w.radius * 2.0 < w.size, "{w:?}");
    }
}
