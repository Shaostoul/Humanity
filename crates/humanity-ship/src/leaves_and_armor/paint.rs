//! `data/ship/paint/<name>.ron`: a look the whole ship can be painted in (docs/design/ship-looks.md). A look is what lies under all, and a
//! list of layers, each of one of four kinds with its own sizes in metres, colors and finish. No look is known to the code by name: a file
//! laid in that folder is one more look.

use std::path::Path;

use humanity_core::cosmos::parse_hex_rgb;
use humanity_core::embedded_data;
use serde::{Deserialize, Serialize};

use super::Checked;

/// The folder of the looks, under the data folder.
pub const PAINTS: &str = "ship/paint";
/// As many layers as the shader has room for (assets/shaders/ship_paint.wgsl).
pub const MOST_LAYERS: usize = 20;
/// As many colors as a layer has room for.
pub const MOST_COLORS: usize = 6;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShipPaint {
    /// What people call it, and one line about it, as the Settings show them. A paint that comes with the game leaves both out: its words
    /// are `graphics.ship_paint_choice.<file>` and `graphics.ship_paint_says.<file>` of data/i18n/en.json, in every language.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub says: Option<String>,
    pub ground: Ground,
    pub layers: Vec<Layer>,
}

/// What lies under every layer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ground {
    pub color: String,
    pub rough: f32,
    /// How much clear coat lies over all: 0 none, 1 as on a wet stone.
    #[serde(default)]
    pub clear: f32,
    /// How much of it shines like mother of pearl.
    #[serde(default)]
    pub pearl: f32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LayerKind {
    /// A color that runs from one to the next.
    Wash,
    /// Pieces side by side: stones, heads of coral, tiles, cracks.
    Cells,
    /// The moving net of light on the ground under waves.
    LightNet,
    /// Here and there one: bubbles, drops, lights.
    Points,
}

/// What a layer is laid out over.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Over {
    /// Each petal by itself.
    #[default]
    Petal,
    /// All petals as one flower pressed flat, so that it runs on from petal to petal.
    Flower,
}

/// Which way a wash runs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Way {
    /// From a petal's foot to its tip.
    Along,
    /// From its middle to its edge.
    Across,
    /// From the ship outward, over all petals alike.
    Out,
    /// Round the ship.
    Round,
}

/// A layer's finish. What is left out stays as it is under it.
#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields, default)]
pub struct Finish {
    pub rough: Option<f32>,
    pub metal: Option<f32>,
    pub pearl: Option<f32>,
    /// How much it shines by itself, steadily.
    pub glow: f32,
}

/// The line between two pieces.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Between {
    pub color: String,
    pub wide_m: f32,
}

/// Rays round a piece's middle.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rays {
    pub color: String,
    pub count: u32,
    /// The color of the middle itself.
    pub middle: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub kind: LayerKind,
    /// How large its pieces are, metres. A layer is drawn until a pixel is half as large as one.
    pub size_m: f32,
    #[serde(default)]
    pub colors: Vec<String>,
    /// How much of it is laid on, 0 to 1.
    #[serde(default = "one")]
    pub amount: f32,
    /// What share of its pieces is there.
    #[serde(default = "one")]
    pub share: f32,
    #[serde(default)]
    pub over: Over,
    #[serde(default)]
    pub finish: Finish,
    /// Another number lays its pieces out another way.
    #[serde(default)]
    pub seed: u16,
    /// How far out it goes, metres from the ship's middle line on the flower pressed flat: whole as far as the first number, and gone at the
    /// second. With the larger number first it begins out there and is whole at the tips. Left out: everywhere.
    #[serde(default)]
    pub reach_m: Option<(f32, f32)>,
    /// A wash: which way it runs.
    #[serde(default)]
    pub way: Option<Way>,
    /// A wash and cells: how far its lines are bent, 0 for straight ones.
    #[serde(default)]
    pub bent: Option<f32>,
    /// Cells: how far their middles stand from a plain grid, 0 to 1.
    #[serde(default)]
    pub loose: Option<f32>,
    /// Cells and points: how round they stand out, for each metre of their size. A net of light: how high the waves over it are.
    #[serde(default)]
    pub high: Option<f32>,
    /// A net of light: how deep the water is, which makes its lines sharp.
    #[serde(default)]
    pub deep: Option<f32>,
    /// A net of light: how fast it moves, 1 as on a real pool.
    #[serde(default)]
    pub speed: Option<f32>,
    /// Points: how large the largest is in its square.
    #[serde(default)]
    pub radius: Option<f32>,
    /// Cells: how much one differs from the next, in tone and in the pearl's color.
    #[serde(default)]
    pub differs: Option<f32>,
    #[serde(default)]
    pub shifts: Option<f32>,
    #[serde(default)]
    pub line: Option<Between>,
    #[serde(default)]
    pub rays: Option<Rays>,
}

fn one() -> f32 {
    1.0
}

/// A color as it is written ("#1fa6c9", as on a screen) as light: 0 to 1, in even steps of light.
pub fn light_of(color: &str) -> Option<[f32; 3]> {
    parse_hex_rgb(color).map(|c| {
        c.map(|v| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
        })
    })
}

impl Layer {
    /// Those of its fields that another kind has and this one does not: whoever wrote one expects something of it.
    fn strange(&self) -> Option<&'static str> {
        use LayerKind::{Cells, LightNet, Points, Wash};
        let has: [(&str, bool, &[LayerKind]); 10] = [
            ("way", self.way.is_some(), &[Wash]),
            ("bent", self.bent.is_some(), &[Wash, Cells]),
            ("loose", self.loose.is_some(), &[Cells]),
            ("high", self.high.is_some(), &[Cells, LightNet, Points]),
            ("deep", self.deep.is_some(), &[LightNet]),
            ("speed", self.speed.is_some(), &[LightNet]),
            ("radius", self.radius.is_some(), &[Points]),
            ("differs or shifts", self.differs.is_some() || self.shifts.is_some(), &[Cells]),
            ("line", self.line.is_some(), &[Cells]),
            ("rays", self.rays.is_some(), &[Cells]),
        ];
        has.into_iter().find(|(_, there, whose)| *there && !whose.contains(&self.kind)).map(|(name, ..)| name)
    }

    fn check(&self) -> Result<(), String> {
        let kind = self.kind;
        if let Some(name) = self.strange() {
            return Err(format!("{kind:?} has no `{name}`"));
        }
        // Smaller than a tenth of a millimetre nobody sees, and the shader counts in 65,536ths of a metre.
        if !(0.0001..=20_000.0).contains(&self.size_m) {
            return Err(format!("size_m is {} and has to be from 0.0001 to 20000", self.size_m));
        }
        let least = match kind {
            LayerKind::Wash => 2,
            LayerKind::Cells => 0,
            LayerKind::LightNet | LayerKind::Points => 1,
        };
        if self.colors.len() < least || self.colors.len() > MOST_COLORS {
            return Err(format!("{kind:?} has {} colors and takes {least} to {MOST_COLORS}", self.colors.len()));
        }
        let more = self.line.iter().map(|l| &l.color).chain(self.rays.iter().flat_map(|r| [&r.color, &r.middle]));
        if let Some(c) = self.colors.iter().chain(more).find(|c| light_of(c).is_none()) {
            return Err(format!("\"{c}\" is no color: write it as \"#1fa6c9\""));
        }
        if self.over == Over::Flower && self.size_m < 20.0 {
            // So far out from the middle line a 32-bit number goes in steps of a millimetre.
            return Err("over the whole flower pieces are 20 metres or larger; smaller ones are laid out over each petal".into());
        }
        let shares = [("amount", self.amount), ("share", self.share), ("loose", self.loose.unwrap_or(0.0)), ("finish.rough", self.finish.rough.unwrap_or(0.0)), ("finish.metal", self.finish.metal.unwrap_or(0.0)), ("finish.pearl", self.finish.pearl.unwrap_or(0.0))];
        if let Some((name, v)) = shares.into_iter().find(|(_, v)| !(0.0..=1.0).contains(v)) {
            return Err(format!("{name} is {v} and goes from 0 to 1"));
        }
        let small = [("bent", self.bent, 4.0), ("high", self.high, 2.0), ("deep", self.deep, 1.0), ("speed", self.speed, 4.0), ("radius", self.radius, 0.5), ("differs", self.differs, 2.0), ("shifts", self.shifts, 2.0)];
        if let Some((name, v, most)) = small.into_iter().find_map(|(name, v, most)| v.filter(|v| !(0.0..=most).contains(v)).map(|v| (name, v, most))) {
            return Err(format!("{name} is {v} and goes from 0 to {most}"));
        }
        if self.reach_m.is_some_and(|(a, b)| !(a.is_finite() && b.is_finite() && (a - b).abs() >= 1.0)) {
            return Err("reach_m takes two different numbers of metres: where it is whole, and where it is gone".into());
        }
        if self.line.as_ref().is_some_and(|l| !(l.wide_m > 0.0 && l.wide_m < self.size_m)) {
            return Err("its line has to be narrower than its pieces".into());
        }
        if !(0.0..=4.0).contains(&self.finish.glow) {
            return Err(format!("finish.glow is {} and goes from 0 to 4", self.finish.glow));
        }
        Ok(())
    }
}

impl Checked for ShipPaint {
    /// What may be left out is written as it is, `rough: 0.05` and not `rough: Some(0.05)`.
    fn from_ron(file: &str, text: &str) -> Result<Self, String> {
        let plain = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let it: Self = plain.from_str(text).map_err(|e| format!("{file}: {e}"))?;
        it.check().map_err(|e| format!("{file}: {e}"))?;
        Ok(it)
    }

    fn check(&self) -> Result<(), String> {
        if light_of(&self.ground.color).is_none() {
            return Err(format!("ground: \"{}\" is no color: write it as \"#1fa6c9\"", self.ground.color));
        }
        let g = &self.ground;
        if ![g.rough, g.clear, g.pearl].iter().all(|v| (0.0..=1.0).contains(v)) {
            return Err("ground: rough, clear and pearl go from 0 to 1".into());
        }
        if self.layers.len() > MOST_LAYERS {
            return Err(format!("it has {} layers, and there is room for {MOST_LAYERS}", self.layers.len()));
        }
        self.layers.iter().enumerate().try_for_each(|(n, l)| l.check().map_err(|e| format!("layer {} ({:?}): {e}", n + 1, l.kind)))
    }
}

impl ShipPaint {
    /// The look of this name: the file in the data folder, or else the one built in. Err says what is wrong with it.
    pub fn named(data_dir: &Path, name: &str) -> Result<Self, String> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(format!("\"{name}\" is no look's name: letters, figures, _ and -"));
        }
        let file = format!("{PAINTS}/{name}.ron");
        match std::fs::read_to_string(data_dir.join(&file)) {
            Ok(text) => Self::from_ron(&file, &text),
            Err(e) => embedded_data::get_embedded(&file).ok_or_else(|| format!("{file}: {e}")).and_then(|t| Self::from_ron(&file, t)),
        }
    }

    /// Every look there is, by its name, from A to Z.
    pub fn all(data_dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(data_dir.join(PAINTS))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".ron").map(String::from))
            .collect();
        names.sort();
        names
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAGOON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/ship/paint/lagoon.ron"));

    fn read(text: &str) -> Result<ShipPaint, String> {
        ShipPaint::from_ron("ship/paint/lagoon.ron", text)
    }

    #[test]
    fn every_look_that_ships_reads() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let names = ShipPaint::all(&data);
        assert!(names.iter().any(|n| n == "lagoon"), "{names:?}");
        for name in names {
            let look = ShipPaint::named(&data, &name).unwrap_or_else(|e| panic!("{e}"));
            assert!(look.layers.len() > 1, "{name} has hardly any layers");
        }
        assert!(ShipPaint::named(&data, "../outside_look").is_err() && ShipPaint::named(&data, "no-such-paint").is_err());
    }

    #[test]
    fn what_is_wrong_with_a_look_is_said_in_words() {
        let shipped = LAGOON.replace("\r\n", "\n");
        read(&shipped).expect("as it ships");
        for (from, to, says) in [
            ("\"#0d5f86\"", "\"blue\"", "no color"),
            ("way: Out", "radius: 0.2", "has no `radius`"),
            ("size_m: 0.0135", "size_m: 0.0", "size_m"),
            ("amount: 0.45", "amount: 4.5", "amount"),
        ] {
            assert!(shipped.contains(from), "{from} is not in the file");
            let e = read(&shipped.replacen(from, to, 1)).expect_err(to);
            assert!(e.starts_with("ship/paint/lagoon.ron") && e.contains(says), "{e}");
        }
    }
}
