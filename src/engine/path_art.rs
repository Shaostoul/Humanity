//! WHAT ELSE LIES IN A BED OF STONES, the graphics half (2026-12-26, docs/design/surface-marks.md, "Layers of the mosaic";
//! the operator: "could they each have special detail to themselves? We could even do metallic rocks" and "add another layer of
//! art to it. There's a lot of empty space"): what data/marks/paths.ron's `among` says, checked and packed for the shader
//! (assets/shaders/pbr/87-path-art.wgsl). Each layer can be left out (Settings > Graphics > Surface marks, data/marks/levels.ron),
//! and then has no rows, so that the shader does none of its work.

use serde::Deserialize;

use crate::engine::path_stones::Pattern;
use crate::renderer::light;
use crate::renderer::surface_marks::Layer;

/// The file's `among`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Among {
    pub looks: Vec<Look>,
    pub gold: Gold,
    pub tiles: Tiles,
    pub inlays: Vec<Inlay>,
}

/// What a stone is made of, by the number `stone_look` of the shader has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Made {
    Glass = 1,
    Agate,
    Gem,
    Metal,
    Pearl,
    Speckled,
    Cracked,
}

impl Made {
    #[cfg(test)]
    pub const ALL: [Self; 7] = [Self::Glass, Self::Agate, Self::Gem, Self::Metal, Self::Pearl, Self::Speckled, Self::Cracked];

    /// How much of its color's light it sends on average, with its drawing: a test adds it up.
    pub fn sends(self) -> f32 {
        [1.11, 0.93, 0.99, 0.05, 0.93, 0.95, 0.57][self as usize - 1]
    }
}

/// So many of the stones are made of this, a row of `looks`: `color` is the bands of an agate, a metal, the ground of a pearl or
/// the flecks of a speckled stone.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub made: Made,
    pub share: f32,
    #[serde(default)]
    pub color: [f32; 3],
}

/// The strips of gold round the patterns: how wide, their color, and how they shine by night.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Gold {
    pub wide_m: f32,
    pub by_day: [f32; 3],
    pub glow: [f32; 3],
    pub nits: f32,
}

/// The ground's small tiles: how large, how many of them are gold, and up to four colors.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tiles {
    pub size_m: f32,
    pub gold: f32,
    pub colors: Vec<Tile>,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tile {
    pub by_day: [f32; 3],
    pub share: f32,
}

/// A shape cut from glass, by the number `art_shape` of the shader has for it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Shape {
    Round,
    Leaf,
    Flower,
    Star,
    Fish,
    Butterfly,
}

impl Shape {
    /// How much of a square as wide as from its middle to its end one covers: a test adds it up.
    pub fn area(self) -> f32 {
        [std::f32::consts::PI, 1.28, 1.906, 1.168, 0.999, 1.75][self as usize]
    }
}

/// The pieces that lie among a pattern's stones, again and again along the bed, every other time mirrored.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inlay {
    pub pattern: Pattern,
    pub every: f32,
    pub starts: f32,
    pub pieces: Vec<Piece>,
}

/// One piece: where its middle is, across the bed (-1 to 1) and along it, how far it is turned, degrees, how large it is from its
/// middle to its end, and which of the town's four colors it has.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Piece(pub Shape, pub (f32, f32), pub f32, pub f32, pub u8);

/// The shader's rows from PATH_AMONG on.
pub const ROWS: usize = 8;
const PATTERNS: usize = 5;
const MOST_LOOKS: usize = 12;
const MOST_TILES: usize = 4;
const MOST_PIECES: usize = 32;

impl Among {
    pub fn check(&self) -> Result<(), String> {
        let share = |all: f32| (all - 1.0).abs() <= 0.01;
        let colors = self.looks.iter().map(|l| l.color).chain(self.tiles.colors.iter().map(|t| t.by_day)).chain([self.gold.by_day, self.gold.glow]);
        if colors.flatten().any(|v| !(0.0..=1.0).contains(&v)) {
            return Err("a color goes from 0 to 1".into());
        }
        if self.looks.is_empty() || self.looks.len() > MOST_LOOKS || self.looks.iter().any(|l| l.share < 0.0) || !share(self.looks.iter().map(|l| l.share).sum()) {
            return Err(format!("looks: 1 to {MOST_LOOKS} rows whose shares make 1"));
        }
        if !(0.002..=0.05).contains(&self.gold.wide_m) || !(0.0..=50.0).contains(&self.gold.nits) {
            return Err("gold: wide_m goes from 0.002 to 0.05, and nits from 0 to 50".into());
        }
        let t = &self.tiles;
        if !(0.005..=0.2).contains(&t.size_m) || !(0.0..=1.0).contains(&t.gold) || !(1..=MOST_TILES).contains(&t.colors.len()) || !share(t.colors.iter().map(|c| c.share).sum()) {
            return Err(format!("tiles: size_m goes from 0.005 to 0.2, gold from 0 to 1, and up to {MOST_TILES} colors have shares that make 1"));
        }
        for i in &self.inlays {
            let pattern = i.pattern;
            if self.inlays.iter().filter(|o| o.pattern == pattern).count() > 1 {
                return Err(format!("inlays: {pattern:?} is there twice"));
            }
            if !(1.0..=40.0).contains(&i.every) || !(0.0..=40.0).contains(&i.starts) || i.pieces.len() > MOST_PIECES {
                return Err(format!("inlays: {pattern:?}: every goes from 1 to 40, starts from 0 to 40, and there are up to {MOST_PIECES} pieces"));
            }
            // A piece that crossed from one round into the next would be cut there.
            let fits = |p: &Piece| (0.01..=1.0).contains(&p.3) && p.1 .0.abs() + p.3 <= 1.02 && p.1 .1 >= p.3 && p.1 .1 + p.3 <= i.every && p.4 < 4;
            if let Some(p) = i.pieces.iter().find(|p| !fits(p)) {
                return Err(format!("inlays: {pattern:?}: {p:?} does not lie wholly from -1 to 1 across and 0 to {} along, or has no color 0 to 3", i.every));
            }
        }
        Ok(())
    }

    /// The first rows, for `layers`, with `left` of the night's glow; `tables_at`: the row where [`Self::tables`] lie.
    pub fn head(&self, layers: &[Layer], left: f32, tables_at: usize) -> [[f32; 4]; ROWS] {
        let mut out = [[0.0; 4]; ROWS];
        let has = |l: Layer| layers.contains(&l);
        let (gold, t) = (&self.gold, &self.tiles);
        let with = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
        out[0] = [
            if has(Layer::Tiles) { t.size_m } else { 0.0 },
            t.gold,
            if has(Layer::Pieces) { tables_at as f32 } else { 0.0 },
            if has(Layer::Gold) { gold.wide_m } else { 0.0 },
        ];
        out[1] = with(gold.by_day, 0.0);
        let sends = light::units(gold.nits, gold.glow) * left;
        out[2] = with(gold.glow.map(|c| c * sends), f32::from(has(Layer::Detail)));
        // The joints between them are a third as light, and take a good fifth of the ground.
        let mean = |k: usize| t.colors.iter().map(|c| c.by_day[k] * c.share).sum::<f32>() * (1.0 - t.gold) + gold.by_day[k] * t.gold;
        out[3] = with([0, 1, 2].map(|k| mean(k) * 0.86), 0.0);
        let mut up_to = 0.0;
        for i in 0..MOST_TILES {
            let c = t.colors.get(i).or(t.colors.last()).copied().unwrap_or(Tile { by_day: [0.0; 3], share: 0.0 });
            up_to += if i < t.colors.len() { c.share } else { 0.0 };
            out[4 + i] = with(c.by_day, if i + 1 >= t.colors.len() { 1.0 } else { up_to });
        }
        out
    }

    /// What the stones are made of, two rows each: its number, up to which die it is taken, how much brighter it is so that all of
    /// them together send what plain ones do; its color, and whether it has its drawing.
    pub fn made(&self, layers: &[Layer]) -> Vec<[f32; 4]> {
        if !layers.contains(&Layer::Looks) {
            return Vec::new();
        }
        let gain = 1.0 / self.looks.iter().map(|l| l.share * l.made.sends()).sum::<f32>().max(0.1);
        let mut up_to = 0.0;
        self.looks.iter().enumerate().flat_map(|(i, l)| {
            up_to += l.share;
            let last = if i + 1 == self.looks.len() { 1.0 } else { up_to };
            [[l.made as u32 as f32, last, 0.0, gain], [l.color[0], l.color[1], l.color[2], f32::from(layers.contains(&Layer::Detail))]]
        }).collect()
    }

    /// The pieces, after a row for each pattern that says which are its own and one that says how much of each color they are; the first of these rows is row `at`.
    pub fn tables(&self, layers: &[Layer], at: usize) -> Vec<[f32; 4]> {
        if !layers.contains(&Layer::Pieces) {
            return Vec::new();
        }
        let mut out = vec![[0.0; 4]; 2 * PATTERNS];
        for i in &self.inlays {
            out[i.pattern as usize] = [(at + out.len()) as f32, i.pieces.len() as f32, i.every, i.starts];
            for Piece(shape, _, _, size, color) in &i.pieces {
                out[PATTERNS + i.pattern as usize][usize::from(*color)] += shape.area() * size * size / (2.0 * i.every);
            }
            out.extend(i.pieces.iter().map(|Piece(shape, (x, y), turn, size, color)| {
                [*x, *y, *size, (*shape as u32 * 8 + u32::from(*color)) as f32 + (turn / 360.0).rem_euclid(1.0) * 0.9999]
            }));
        }
        out
    }
}
