//! PATTERNS, `data/patterns/<name>.ron`: one form for what the whole ship is painted in (docs/design/ship-looks.md) and for what clothes are made of.
//! A pattern is what lies under all, and a list of layers, each of one kind with its own sizes in metres, colors and finish. No pattern is known
//! to the code by name: a file laid in that folder is one more. What draws it, on the ship or on cloth, says itself which kinds it can draw.

use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::cosmos::parse_hex_rgb;
use crate::embedded_data;

/// Their folder, under the data folder.
pub const PATTERNS: &str = "patterns";
/// As many layers as the shader has room for (assets/shaders/ship_paint.wgsl).
pub const MOST_LAYERS: usize = 20;
/// What everybody's swimwear is who has chosen nothing: one color and a hem.
pub const PLAIN: &str = "plain";
/// What everybody wears until they choose: the fleet's sports kit (operator, 2027-01-01).
pub const AT_FIRST: &str = "fleet_kit";
/// As many colors as a layer has room for, and a palette.
pub const MOST_COLORS: usize = 6;

/// What can wear a pattern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Suits {
    Ship,
    Cloth,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pattern {
    /// What people call it, and one line about it, as the app shows them. A pattern that comes with the game leaves both out: its words are
    /// `patterns.name.<file>` and `patterns.says.<file>` of data/i18n/en.json, in every language.
    #[serde(default)]
    pub name: Option<String>,
    #[serde(default)]
    pub says: Option<String>,
    /// In whose list it stands. Left out: in every one.
    #[serde(default)]
    pub suits: Vec<Suits>,
    /// Colors that somebody who wears it may choose others for. Everywhere in the file a color may be the number of one of these, "1" for the
    /// first ([`Pattern::dyed`]).
    #[serde(default)]
    pub palette: Vec<String>,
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
    /// Lines or stripes beside each other, straight or in waves, or a single one along a seam or a hem.
    Bands,
    /// Rows of round scales, each row over the one below.
    Scales,
    /// Leaves as they fell, each with its ribs.
    Leaves,
    /// Stars, and lines from one to the next as on a chart.
    Stars,
    /// Strokes of a wide, dry brush.
    Brush,
    /// Words, or a sign of data/art/signs.ron, at one place.
    Mark,
}

impl LayerKind {
    /// Can cloth be made of it (crates/humanity-art/src/cloth.rs)? A net of light moves, and cloth has no light of its own.
    pub fn on_cloth(self) -> bool {
        self != Self::LightNet
    }
}

/// Cloth: where a layer is measured from.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum From {
    /// The middle of the front, and the floor.
    #[default]
    Front,
    /// The side seam, and the floor: behind it is more than 0.
    Side,
    /// The nearest hem, inward.
    Hem,
}

/// What a layer is laid out over. The ship lays `Cloth` out over each petal, and cloth lays the ship's two out over itself, so a file need not know
/// who wears it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Over {
    /// Each petal by itself.
    #[default]
    Petal,
    /// All petals as one flower pressed flat, so that it runs on from petal to petal.
    Flower,
    /// A garment as it was made: metres round the body from the middle of its front, and metres of height. It runs on over the side seams; its one
    /// joint is at the middle of the back.
    Cloth,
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
    /// A wash and cells: how far its lines are bent, 0 for straight ones. A net of light: how far the next larger net bends it.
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
    /// Cells: round pieces that stand apart, as heads of coral or pebbles do: how large they are, 0 to 1. At 1 the large ones touch. Left out:
    /// pieces with straight edges that fill the whole ground.
    #[serde(default)]
    pub round: Option<f32>,
    /// Round cells: how much light there is in the crack beside one, 0 for none and 1 for as much as on its top.
    #[serde(default)]
    pub crack: Option<f32>,
    /// Round cells: all its pieces together are ground number 1, 2, 3 or 4, on which another layer may lie.
    #[serde(default)]
    pub makes: Option<u8>,
    /// Only on that ground, which a layer before this one makes: coral in its beds. With a minus only where that ground is not.
    #[serde(default)]
    pub only_on: Option<i8>,
    /// Cells: how much one differs from the next, in tone and in the pearl's color. A net of light: how much it gathers where the next larger
    /// net is bright, 0 for the same everywhere.
    #[serde(default)]
    pub differs: Option<f32>,
    #[serde(default)]
    pub shifts: Option<f32>,
    #[serde(default)]
    pub line: Option<Between>,
    #[serde(default)]
    pub rays: Option<Rays>,
    /// Cloth: only on these garments, by their ids ("swimsuit"). Left out: on every one.
    #[serde(default)]
    pub on: Vec<String>,
    /// Cloth: turned so many degrees to the left.
    #[serde(default)]
    pub turn: Option<f32>,
    /// Bands and a mark: what they are measured from.
    #[serde(default)]
    pub from: Option<From>,
    /// Bands: how far from one's middle to the next. Or the places of single ones, metres from where they are measured. One of the two.
    #[serde(default)]
    pub every_m: Option<f32>,
    #[serde(default)]
    pub at_m: Vec<f32>,
    /// Bands that repeat begin this much further on, so that a second layer fits between the first's.
    #[serde(default)]
    pub shift_m: Option<f32>,
    /// Bands: how far from crest to crest, and how high a crest is.
    #[serde(default)]
    pub wave_m: Option<(f32, f32)>,
    /// Bands: the left side is the right one's mirror image, so that two of them make a point.
    #[serde(default)]
    pub both: bool,
    /// Bands and a mark: only lower than this over the floor, and only so far to either side of where they are measured from.
    #[serde(default)]
    pub below_m: Option<f32>,
    #[serde(default)]
    pub within_m: Option<f32>,
    /// A brush: how long its strokes are, in widths of it.
    #[serde(default)]
    pub long: Option<f32>,
    /// A mark: what it says, or which sign of data/art/signs.ron it is; `size_m` is how tall its letters are, or the sign.
    #[serde(default)]
    pub words: Option<String>,
    #[serde(default)]
    pub sign: Option<String>,
    /// A mark: the place of its middle, metres to the left (or behind the side seam) and over the floor.
    #[serde(default)]
    pub place_m: Option<(f32, f32)>,
}

fn one() -> f32 {
    1.0
}

/// A linear color as the eye tells colors apart (CIE Lab, white as of daylight), its lightness halved: sun and shade change how light a
/// cloth and a skin are, and less which color they are. The textile trade counts lightness so too (CMC 2:1).
pub fn to_the_eye([r, g, b]: [f32; 3]) -> [f32; 3] {
    let f = |t: f32| if t > 0.008_856 { crate::det_math::cbrt(t) } else { 7.787 * t + 16.0 / 116.0 };
    let (x, y, z) = (f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505), f(0.2126 * r + 0.7152 * g + 0.0722 * b), f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089));
    [(116.0 * y - 16.0) / 2.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// Is a cloth of this color, in light, clearly another thing than the skin of who wears it?
pub fn clear_of_skin(cloth: [f32; 3], skin: [f32; 3]) -> bool {
    apart(to_the_eye(cloth), to_the_eye(skin)) >= CLEAR
}

/// As the lists of dyes have it (data/characters/dyes.ron, `apart_from_skin`).
const CLEAR: f32 = 16.0;

/// How far apart two colors are, as the eye has them (`to_the_eye`).
pub fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    glam::Vec3::from(a).distance(glam::Vec3::from(b))
}

/// A color as it is written ("#1fa6c9", as on a screen) as light: 0 to 1, in even steps of light.
pub fn light_of(color: &str) -> Option<[f32; 3]> {
    parse_hex_rgb(color).map(|c| {
        c.map(|v| {
            let v = f32::from(v) / 255.0;
            if v <= 0.04045 { v / 12.92 } else { crate::det_math::powf((v + 0.055) / 1.055, 2.4) }
        })
    })
}

/// A color of the palette by its number, counted from 0: "1" is the first.
fn number(color: &str) -> Option<usize> {
    color.parse::<usize>().ok().filter(|n| (1..=MOST_COLORS).contains(n)).map(|n| n - 1)
}

/// Is it one, where the palette has so many?
fn is_color(color: &str, palette: usize) -> bool {
    light_of(color).is_some() || number(color).is_some_and(|n| n < palette)
}

impl Layer {
    /// Does it go on over the whole cloth, and not lie at places of its own?
    pub fn repeats(&self) -> bool {
        self.kind != LayerKind::Mark && self.at_m.is_empty() && !matches!(self.from, Some(From::Side | From::Hem))
    }

    /// Those of its fields that another kind has and this one does not: whoever wrote one expects something of it.
    fn strange(&self) -> Option<&'static str> {
        use LayerKind::{Bands, Brush, Cells, Leaves, LightNet, Mark, Points, Scales, Stars, Wash};
        let has: [(&str, bool, &[LayerKind]); 20] = [
            ("way", self.way.is_some(), &[Wash]),
            ("bent", self.bent.is_some(), &[Wash, Cells, LightNet, Bands]),
            ("loose", self.loose.is_some(), &[Cells, Leaves]),
            ("high", self.high.is_some(), &[Cells, LightNet, Points]),
            ("deep", self.deep.is_some(), &[LightNet]),
            ("speed", self.speed.is_some(), &[LightNet]),
            ("radius", self.radius.is_some(), &[Points]),
            ("round, crack or makes", self.round.is_some() || self.crack.is_some() || self.makes.is_some(), &[Cells]),
            ("differs", self.differs.is_some(), &[Cells, LightNet, Bands, Scales]),
            ("shifts", self.shifts.is_some(), &[Cells]),
            ("line", self.line.is_some(), &[Cells, Scales, Leaves, Stars]),
            ("rays", self.rays.is_some(), &[Cells]),
            ("from", self.from.is_some(), &[Bands, Mark]),
            ("every_m, at_m or shift_m", self.every_m.is_some() || !self.at_m.is_empty() || self.shift_m.is_some(), &[Bands]),
            ("wave_m", self.wave_m.is_some(), &[Bands]),
            ("both", self.both, &[Bands]),
            ("below_m or within_m", self.below_m.is_some() || self.within_m.is_some(), &[Bands, Mark]),
            ("long", self.long.is_some(), &[Brush]),
            ("words, sign or place_m", self.words.is_some() || self.sign.is_some() || self.place_m.is_some(), &[Mark]),
            ("turn", self.turn.is_some(), &[Wash, Cells, Points, Bands, Scales, Leaves, Stars, Brush, Mark]),
        ];
        has.into_iter().find(|(_, there, whose)| *there && !whose.contains(&self.kind)).map(|(name, ..)| name)
    }

    /// `palette`: how many colors the pattern's has.
    fn check(&self, palette: usize) -> Result<(), String> {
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
            _ => 1,
        };
        self.check_cloth()?;
        if self.colors.len() < least || self.colors.len() > MOST_COLORS {
            return Err(format!("{kind:?} has {} colors and takes {least} to {MOST_COLORS}", self.colors.len()));
        }
        let more = self.line.iter().map(|l| &l.color).chain(self.rays.iter().flat_map(|r| [&r.color, &r.middle]));
        if let Some(c) = self.colors.iter().chain(more).find(|c| !is_color(c, palette)) {
            return Err(no_color(c));
        }
        if self.over == Over::Flower && self.size_m < 20.0 {
            // So far out from the middle line a 32-bit number goes in steps of a millimetre.
            return Err("over the whole flower pieces are 20 metres or larger; smaller ones are laid out over each petal".into());
        }
        let shares = [("amount", self.amount), ("share", self.share), ("loose", self.loose.unwrap_or(0.0)), ("finish.rough", self.finish.rough.unwrap_or(0.0)), ("finish.metal", self.finish.metal.unwrap_or(0.0)), ("finish.pearl", self.finish.pearl.unwrap_or(0.0))];
        if let Some((name, v)) = shares.into_iter().find(|(_, v)| !(0.0..=1.0).contains(v)) {
            return Err(format!("{name} is {v} and goes from 0 to 1"));
        }
        let small = [("bent", self.bent, 4.0), ("high", self.high, 2.0), ("deep", self.deep, 1.0), ("speed", self.speed, 4.0), ("radius", self.radius, 0.5), ("differs", self.differs, 2.0), ("shifts", self.shifts, 2.0), ("round", self.round, 1.0), ("crack", self.crack, 1.0)];
        if let Some((name, v, most)) = small.into_iter().find_map(|(name, v, most)| v.filter(|v| !(0.0..=most).contains(v)).map(|v| (name, v, most))) {
            return Err(format!("{name} is {v} and goes from 0 to {most}"));
        }
        if self.reach_m.is_some_and(|(a, b)| !(a.is_finite() && b.is_finite() && (a - b).abs() >= 1.0)) {
            return Err("reach_m takes two different numbers of metres: where it is whole, and where it is gone".into());
        }
        if (self.crack.is_some() || self.makes.is_some()) && self.round.is_none_or(|r| r == 0.0) {
            return Err("only round pieces have a crack beside them or make a ground: give it `round`".into());
        }
        if self.makes.is_some_and(|g| !(1..=4).contains(&g)) || self.only_on.is_some_and(|g| g == 0 || !(-4..=4).contains(&g)) {
            return Err("a ground is 1, 2, 3 or 4; in `only_on` with a minus for where it is not".into());
        }
        if self.line.as_ref().is_some_and(|l| !(l.wide_m > 0.0 && l.wide_m < self.size_m)) {
            return Err("its line has to be narrower than its pieces".into());
        }
        if !(0.0..=4.0).contains(&self.finish.glow) {
            return Err(format!("finish.glow is {} and goes from 0 to 4", self.finish.glow));
        }
        Ok(())
    }

    /// What only the kinds for cloth have.
    fn check_cloth(&self) -> Result<(), String> {
        if self.kind == LayerKind::Bands && (self.every_m.is_some() == !self.at_m.is_empty() || self.at_m.len() > MOST_BANDS) {
            return Err(format!("bands take `every_m`, how far from one to the next, or `at_m`, the places of up to {MOST_BANDS} single ones"));
        }
        if self.every_m.is_some_and(|e| !(e >= self.size_m && e <= 20_000.0)) {
            return Err("every_m has to be as large as size_m, which is how wide a band is, or larger".into());
        }
        if self.wave_m.is_some_and(|(long, high)| !(long > 0.001 && long <= 20_000.0 && (0.0..=long).contains(&high))) {
            return Err("wave_m takes two lengths: from crest to crest, and how high a crest is, which is less".into());
        }
        if self.long.is_some_and(|l| !(1.0..=40.0).contains(&l)) {
            return Err("long goes from 1 to 40 widths of the brush".into());
        }
        if self.kind == LayerKind::Mark && (self.words.is_some() == self.sign.is_some() || self.place_m.is_none()) {
            return Err("a mark takes `words` or `sign`, and its place, `place_m`".into());
        }
        if self.words.as_ref().is_some_and(|w| w.is_empty() || w.chars().count() > 40) {
            return Err("words are 1 to 40 letters".into());
        }
        let far = [self.turn, self.shift_m, self.below_m, self.within_m, self.place_m.map(|p| p.0), self.place_m.map(|p| p.1)];
        if far.into_iter().flatten().chain(self.at_m.iter().copied()).any(|x| !(x.abs() <= 20_000.0)) {
            return Err("a turn or a place in it is no usable number".into());
        }
        Ok(())
    }
}

/// As many single bands as one layer has.
const MOST_BANDS: usize = 12;

/// HOW SOMEBODY WEARS A PATTERN: which one, and what makes theirs another than the next one's. Only this is kept and sent; each computer paints
/// the cloth itself.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Worn {
    pub pattern: String,
    /// How large its pieces are beside the file's.
    pub size: f32,
    /// Degrees to the left.
    pub turn: f32,
    /// Another number lays its pieces out another way.
    pub number: u16,
    /// Colors in place of the palette's, as a file writes them, "#1fa6c9". Fewer than it has: the rest are the file's own.
    pub colors: Vec<String>,
}

impl Default for Worn {
    fn default() -> Self {
        Self { pattern: AT_FIRST.into(), size: 1.0, turn: 0.0, number: 0, colors: Vec::new() }
    }
}

impl Worn {
    /// How far a wearer may go from the file's own size, and turn it.
    pub const SIZES: (f32, f32) = (0.4, 2.5);
    pub const TURNS: (f32, f32) = (-90.0, 90.0);

    /// As it may be kept and sent: every number in its bounds, in steps a message can hold. None: `known` has no such pattern.
    pub fn clean(&self, known: impl Fn(&str) -> bool) -> Option<Self> {
        let held = |x: f32, (least, most): (f32, f32), step: f32, own: f32| if x.is_finite() { (x.clamp(least, most) / step).round() * step } else { own };
        known(&self.pattern).then(|| Self {
            pattern: self.pattern.clone(),
            size: held(self.size, Self::SIZES, 0.01, 1.0),
            turn: held(self.turn, Self::TURNS, 1.0, 0.0),
            number: self.number,
            colors: self.colors.iter().take(MOST_COLORS).take_while(|c| light_of(c).is_some()).cloned().collect(),
        })
    }

    /// What others are told of it: nothing while it is what everybody has at first. A pattern made at home stays at home: others see plain cloth
    /// in its first color, as they have no such file.
    pub fn sent(&self) -> Option<Self> {
        let it = self.clean(shipped).unwrap_or_else(|| Self { pattern: PLAIN.into(), colors: self.colors.iter().take(1).cloned().collect(), ..Self::default() });
        (it != Self::default()).then_some(it)
    }

    /// What somebody else's computer says they wear, held to what there is.
    pub fn received(told: &serde_json::Value) -> Option<Self> {
        serde_json::from_value::<Self>(told.clone()).ok()?.clean(shipped)
    }
}

/// Does everybody have this pattern?
fn shipped(name: &str) -> bool {
    embedded_data::get_embedded(&format!("{PATTERNS}/{name}.ron")).is_some()
}

/// A light as a color is written, "#1fa6c9".
pub fn written(light: [f32; 3]) -> String {
    let [r, g, b] = light.map(|v| {
        let v = v.clamp(0.0, 1.0);
        ((if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * crate::det_math::powf(v, 1.0 / 2.4) - 0.055 }) * 255.0).round() as u8
    });
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn no_color(c: &str) -> String {
    format!("\"{c}\" is no color: write it as \"#1fa6c9\", or as the number of one in `palette`")
}

impl Pattern {
    /// What may be left out is written as it is, `rough: 0.05` and not `rough: Some(0.05)`.
    pub fn from_ron(file: &str, text: &str) -> Result<Self, String> {
        let plain = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let it: Self = plain.from_str(text).map_err(|e| format!("{file}: {e}"))?;
        it.check().map_err(|e| format!("{file}: {e}"))?;
        Ok(it)
    }

    fn check(&self) -> Result<(), String> {
        if self.palette.len() > MOST_COLORS {
            return Err(format!("its palette has {} colors, and there is room for {MOST_COLORS}", self.palette.len()));
        }
        if let Some(c) = self.palette.iter().find(|c| light_of(c).is_none()) {
            return Err(format!("palette: \"{c}\" is no color: write it as \"#1fa6c9\""));
        }
        if !is_color(&self.ground.color, self.palette.len()) {
            return Err(format!("ground: {}", no_color(&self.ground.color)));
        }
        let g = &self.ground;
        if ![g.rough, g.clear, g.pearl].iter().all(|v| (0.0..=1.0).contains(v)) {
            return Err("ground: rough, clear and pearl go from 0 to 1".into());
        }
        if self.layers.len() > MOST_LAYERS {
            return Err(format!("it has {} layers, and there is room for {MOST_LAYERS}", self.layers.len()));
        }
        for (n, l) in self.layers.iter().enumerate() {
            if let Some(g) = l.only_on.filter(|g| !self.layers[..n].iter().any(|b| b.makes == Some(g.unsigned_abs()))) {
                return Err(format!("layer {} lies only on ground {}, which no layer before it makes", n + 1, g.unsigned_abs()));
            }
        }
        self.layers.iter().enumerate().try_for_each(|(n, l)| l.check(self.palette.len()).map_err(|e| format!("layer {} ({:?}): {e}", n + 1, l.kind)))
    }

    /// The pattern of this name: the file in the data folder, or else the one built in. Err says what is wrong with it.
    pub fn named(data_dir: &Path, name: &str) -> Result<Self, String> {
        if name.is_empty() || !name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-') {
            return Err(format!("\"{name}\" is no pattern's name: letters, figures, _ and -"));
        }
        let file = format!("{PATTERNS}/{name}.ron");
        let text = embedded_data::read_data_or_embedded(data_dir, &file).ok_or_else(|| format!("{file} is not there, or cannot be read"))?;
        Self::from_ron(&file, &text)
    }

    /// Every pattern there is, by its name, from A to Z.
    pub fn all(data_dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = std::fs::read_dir(data_dir.join(PATTERNS))
            .into_iter()
            .flatten()
            .flatten()
            .filter_map(|e| e.file_name().to_str()?.strip_suffix(".ron").map(String::from))
            .collect();
        names.sort();
        names
    }

    /// Does it stand in this one's list?
    pub fn is_for(&self, wearer: Suits) -> bool {
        self.suits.is_empty() || self.suits.contains(&wearer)
    }

    /// The patterns cloth can be made of, in the order the app shows them: plain, then the fleet's, then from A to Z.
    pub fn for_cloth(data_dir: &Path) -> Vec<String> {
        let mut names = Self::all(data_dir);
        names.retain(|n| Self::named(data_dir, n).is_ok_and(|p| p.suits_cloth()));
        names.sort_by_key(|n| (n != PLAIN, !n.starts_with("fleet"), n.clone()));
        names
    }

    /// Does any of it repeat, so that it can be larger, turned, and laid out another way?
    pub fn repeats(&self) -> bool {
        self.layers.iter().any(Layer::repeats)
    }

    /// Does it stand in cloth's list, and can cloth be made of all its layers? Round pieces and layers that lie on another one only the ship
    /// can paint so far.
    pub fn suits_cloth(&self) -> bool {
        self.is_for(Suits::Cloth) && self.layers.iter().all(|l| l.kind.on_cloth() && l.round.is_none() && l.only_on.is_none())
    }

    /// The pattern with every color that is a number put in: that one of `palette`, or the file's own where `palette` has none. Whoever draws a
    /// pattern dyes it first.
    pub fn dyed(&self, palette: &[String]) -> Self {
        let mut it = self.clone();
        let dye = |c: &mut String| {
            if let Some(color) = number(c).and_then(|n| palette.get(n).or_else(|| self.palette.get(n))) {
                *c = color.clone();
            }
        };
        dye(&mut it.ground.color);
        for l in &mut it.layers {
            l.colors.iter_mut().for_each(dye);
            l.line.iter_mut().for_each(|b| dye(&mut b.color));
            l.rays.iter_mut().for_each(|r| {
                dye(&mut r.color);
                dye(&mut r.middle);
            });
        }
        it
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAGOON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/patterns/lagoon.ron"));

    fn read(text: &str) -> Result<Pattern, String> {
        Pattern::from_ron("patterns/lagoon.ron", text)
    }

    #[test]
    fn every_pattern_that_ships_reads_and_has_its_words() {
        let data = Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let names = Pattern::all(&data);
        assert!(names.iter().any(|n| n == "lagoon"), "{names:?}");
        for name in names {
            Pattern::named(&data, &name).unwrap_or_else(|e| panic!("{e}"));
            // The server's half of the build has no words.
            #[cfg(feature = "native")]
            for key in [format!("patterns.name.{name}"), format!("patterns.says.{name}")] {
                assert!(crate::i18n::t_in("en", &key).is_some(), "data/i18n/en.json has no `{key}`");
            }
        }
        assert!(Pattern::named(&data, "../ship/outside_look").is_err() && Pattern::named(&data, "no-such-pattern").is_err());
    }

    /// A PALETTE IS DYED ANEW WITHOUT THE FILE: a color written as a number is the wearer's, or the file's own where they chose none; a number the
    /// palette does not have is refused.
    #[test]
    fn a_color_by_its_number_is_the_wearers() {
        let text = |ground: &str| format!("(suits: [Cloth], palette: [\"#101010\", \"#202020\"], ground: (color: \"{ground}\", rough: 0.5), layers: [(kind: Cells, over: Cloth, size_m: 0.02, colors: [\"2\", \"#ffffff\"], line: (color: \"1\", wide_m: 0.001), rays: (color: \"2\", count: 5, middle: \"1\"))])");
        let it = read(&text("1")).expect("it reads");
        assert!(it.is_for(Suits::Cloth) && !it.is_for(Suits::Ship));
        let colors = |p: &Pattern| {
            let (l, rays) = (&p.layers[0], p.layers[0].rays.as_ref().unwrap());
            [&p.ground.color, &l.colors[0], &l.colors[1], &l.line.as_ref().unwrap().color, &rays.color, &rays.middle].map(String::clone)
        };
        assert_eq!(colors(&it.dyed(&[])), ["#101010", "#202020", "#ffffff", "#101010", "#202020", "#101010"]);
        assert_eq!(colors(&it.dyed(&["#aa0000".into()])), ["#aa0000", "#202020", "#ffffff", "#aa0000", "#202020", "#aa0000"]);
        assert!(read(&text("3")).is_err_and(|e| e.contains("no color")));
    }

    #[test]
    fn what_is_wrong_with_a_pattern_is_said_in_words() {
        let shipped = LAGOON.replace("\r\n", "\n");
        read(&shipped).expect("as it ships");
        for (from, to, says) in [
            ("\"#0d5f86\"", "\"blue\"", "no color"),
            ("way: Out", "radius: 0.2", "has no `radius`"),
            ("size_m: 0.0135", "size_m: 0.0", "size_m"),
            ("amount: 0.45", "amount: 4.5", "amount"),
            ("round: 1.0", "round: 0.0", "only round pieces"),
            ("makes: 1", "makes: 5", "1, 2, 3 or 4"),
            ("only_on: -2", "only_on: -3", "no layer before it makes"),
        ] {
            assert!(shipped.contains(from), "{from} is not in the file");
            let e = read(&shipped.replacen(from, to, 1)).expect_err(to);
            assert!(e.starts_with("patterns/lagoon.ron") && e.contains(says), "{e}");
        }
    }

    /// WHAT OTHERS ARE TOLD: what somebody wears goes out and comes back the same, a pattern made at home goes as plain cloth, what everybody has at
    /// first is not sent, and a stranger's wild numbers are held in their bounds.
    #[test]
    fn what_is_worn_goes_out_and_comes_back() {
        let mine = Worn { pattern: "waves".into(), size: 1.25, turn: -15.0, number: 7, colors: vec!["#d04020".into(), "#f4e8d0".into()] };
        let sent = mine.sent().expect("it is not what everybody has");
        assert_eq!(Worn::received(&serde_json::to_value(&sent).unwrap()), Some(mine.clone()));
        assert_eq!(Worn::default().sent(), None);
        let home = Worn { pattern: "my_own_pattern".into(), ..mine.clone() };
        assert_eq!(home.sent(), Some(Worn { pattern: PLAIN.into(), colors: vec!["#d04020".into()], ..Worn::default() }));
        let wild = serde_json::json!({ "pattern": "stripes", "size": 1e9, "turn": -1e9, "number": 3, "colors": ["#102030", "red", "#405060"] });
        assert_eq!(Worn::received(&wild), Some(Worn { pattern: "stripes".into(), size: Worn::SIZES.1, turn: Worn::TURNS.0, number: 3, colors: vec!["#102030".into()] }));
        assert_eq!(Worn::received(&serde_json::json!({ "pattern": "../../secret" })), None);
        assert_eq!(Worn::received(&serde_json::json!("waves")), None);
    }
}
