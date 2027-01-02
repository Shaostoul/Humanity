//! Hair as a recipe (docs/design/bodies-from-bones.md, "Hair"): `data/characters/hair.ron`, whose head explains
//! every number for whoever edits it. A style is a few lengths, a parting and how curly it is, from straight to
//! tight coils; six sliders change it for one person.
//!
//! Here in the core for the same three readers as `body_recipe`: the relay, which lets a look carry only known
//! styles and sliders; the character page; and the animation crate, which grows the hair (`humanity_animation::hair`).

use std::collections::BTreeMap;

use serde::Deserialize;

/// The sliders: a value's id in a look's details (-1 to 1, 0 the style as written) and the words of its two ends
/// (`characters.detail_end_<end>`).
pub const SLIDERS: [(&str, &str, &str); 6] =
    [("hair_length", "shorter", "longer"), ("hair_curl", "straighter", "curlier"), ("hair_volume", "flatter", "fuller"), ("hair_frizz", "smoother", "frizzier"), ("hair_part", "right", "left"), ("hair_line", "lower", "higher")];

/// The file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HairRecipe {
    pub sheet: Sheet,
    pub head: Head,
    pub single: Single,
    pub lashes: Lashes,
    pub brows: Brows,
    pub moves: HairMoves,
    pub sliders: Reach,
    pub curls: Vec<Curl>,
    pub styles: Vec<HairStyle>,
    pub far: Far,
    pub lies: Lies,
}

/// The picture of strands.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Sheet {
    pub file: String,
    /// A half's texels (the file holds the strands beside a flat relief).
    pub px: u32,
    pub columns: u32,
    pub luma: f32,
    pub roughness: f32,
    /// What it is drawn in until the picture is in, linear.
    pub colour: (f32, f32, f32),
}

/// Single hairs, for whoever stands close (docs/design/bodies-from-bones.md, "Single hairs up close"): the file says
/// what each number does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Single {
    pub near_m: f32,
    pub gone_m: f32,
    pub hair: Strand,
    pub lashes: Strand,
    pub brows: Strand,
    /// One for each column of the picture.
    pub full: Vec<f32>,
    /// (how full of hairs the strips at the hairline are, how far inside it they are as full as the rest, millimetres).
    pub edge: (f32, f32),
    pub springs: Springs,
    pub levels: Vec<SingleLevel>,
}

/// What the hairs drawn from a strip are like.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Strand {
    pub cover: f32,
    pub thick_mm: f32,
    pub locks: f32,
    pub gather: f32,
    pub deep_mm: f32,
    pub stray_mm: f32,
    /// (their share, how many times as much they stray).
    pub loose: (f32, f32),
    pub ends: f32,
    pub point: f32,
    /// How unlike one another its locks and hairs are, 0 all alike to 1.
    pub uneven: f32,
}

/// How hair that hangs past the jaw lies on the shoulders (docs/design/bodies-from-bones.md, "Hair from a recipe"): the file says
/// what each number does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lies {
    pub over_cm: f32,
    pub mm: (f32, f32),
    pub settles: f32,
    pub hat_mm: f32,
    pub lowest: f32,
}

/// Hair farther off than people have bodies of their own (docs/design/bodies-from-bones.md, "Hair from a recipe"): the
/// file says what each number does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Far {
    pub on: bool,
    pub share: f32,
    pub most: usize,
    pub spread: f32,
    pub pieces: usize,
    pub clothes_mm: f32,
}

impl Far {
    /// How many of a head's `strips` are kept, and how many times as wide each then is.
    pub fn keeps(&self, strips: usize) -> (usize, f32) {
        let kept = ((strips as f32 * self.share).ceil() as usize).min(self.most).min(strips);
        (kept, crate::det_math::powf(strips as f32 / kept.max(1) as f32, self.spread))
    }

    /// The most points and indices one head of it takes.
    pub fn size(&self) -> (usize, usize) {
        (self.most * (self.pieces + 1) * 2, self.most * self.pieces * 12)
    }
}

/// Hair that moves (docs/design/bodies-from-bones.md, "Hair that moves"): the file says what each number does.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HairMoves {
    pub on: bool,
    pub from_cm: f32,
    pub guides: u32,
    pub piece_mm: f32,
    pub most: u32,
    pub held: f32,
    pub grips: f32,
    pub stiff: f32,
    pub rub: f32,
    pub air: f32,
    pub stir: f32,
    pub coarse_m: f32,
    pub fades_m: (f32, f32),
}

impl HairMoves {
    /// How much of its swing hair keeps that is seen from `off_m` metres away: all of it near, none where it goes with the head alone.
    pub fn swings(&self, off_m: f32) -> f32 {
        1.0 - ((off_m - self.fades_m.0) / (self.fades_m.1 - self.fades_m.0).max(1.0e-3)).clamp(0.0, 1.0)
    }
}

/// Lashes grown out of the lids' edges.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Lashes {
    pub tone: Tone,
    /// (a lashes garment, the longest upper ones, the longest lower ones).
    pub long_mm: Vec<(String, f32, f32)>,
    pub upper: LidLashes,
    pub lower: LidLashes,
}

/// One lid's row of them.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct LidLashes {
    pub strips: u32,
    pub from: f32,
    pub to: f32,
    pub in_lid: f32,
    pub turn: (f32, f32),
    pub short: f32,
    pub fan: f32,
}

impl Lashes {
    /// The most strips the lids of both eyes may have together.
    pub const MOST_STRIPS: u32 = 64;

    /// How long the longest upper and lower ones of `id` are, metres; one the file does not name is like the first.
    pub fn long(&self, id: &str) -> (f32, f32) {
        let (_, up, low) = self.long_mm.iter().find(|l| l.0 == id).unwrap_or(&self.long_mm[0]);
        (up * 0.001, low * 0.001)
    }
}

/// Brows grown out of the skin (the file says what each number does).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Brows {
    pub along: u32,
    pub rows: u32,
    pub wide_mm: f32,
    pub long_mm: (f32, f32),
    pub up_deg: f32,
    pub up_to: f32,
    pub meet_deg: f32,
    pub stray_deg: f32,
    pub lift_mm: f32,
    pub under: f32,
    pub tone: Tone,
    pub shapes: Vec<BrowShape>,
}

/// What brows and lashes are beside the hair of their head: how much of its light they have, and how much of that is grey.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Tone(pub f32, pub f32);

impl Tone {
    pub fn of(self, hair: [f32; 3]) -> [f32; 3] {
        let light = 0.2126 * hair[0] + 0.7152 * hair[1] + 0.0722 * hair[2];
        hair.map(|c| (c + (light - c) * self.1) * self.0)
    }
}

/// One brow's shape: its garment; where it begins and ends in the picture; the same of the other side's, and how much lower that lies;
/// and from the nose to the temple (its lower edge, its upper one, how full it is).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BrowShape(pub String, pub (f32, f32), pub (f32, f32, f32), pub Vec<(f32, f32, f32)>);

impl Brows {
    /// The most strips both brows may have together.
    pub const MOST_STRIPS: u32 = 64;
}

/// A choice in Settings; its words are `graphics.single_hairs_choice.<id>` and `graphics.single_hairs_level.<id>`.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct SingleLevel {
    pub id: String,
    /// The most hairs in a strip; 0: no single hairs.
    pub most: f32,
    /// The most triangles of all heads in view together, in thousands.
    pub thousand: u32,
}

/// What Settings starts with (a level of the file's; one it does not have is its last).
pub const DEFAULT_SINGLE: &str = "full";

impl Single {
    /// The level `id` names, or the last, which has the most.
    pub fn level(&self, id: &str) -> &SingleLevel {
        self.levels.iter().find(|l| l.id == id).unwrap_or(&self.levels[self.levels.len() - 1])
    }

    /// How much of somebody's hair is single hairs when their head is `m` metres from the eye, as far as a plain view
    /// shows it: all of it near, none far.
    pub fn share(&self, m: f32) -> f32 {
        let t = ((self.gone_m - m) / (self.gone_m - self.near_m).max(1.0e-3)).clamp(0.0, 1.0);
        t * t * (3.0 - 2.0 * t)
    }
}

impl Strand {
    /// How many hairs a strip `wide_m` metres wide gets where a pixel is `pixel_m` metres wide: as many as cover it when
    /// none is thinner than a pixel, up to `most` (a level's). Not a whole number: the last hair comes in by its width.
    pub fn hairs(&self, most: f32, wide_m: f32, pixel_m: f32) -> f32 {
        (self.cover * wide_m / (self.thick_mm * 0.001).max(pixel_m).max(1.0e-6)).min(most).max(1.0)
    }
}

/// The levels Settings offers, as `data/characters/hair.ron` has them, read once a run; none when it cannot be read.
pub fn single_levels() -> &'static [SingleLevel] {
    static LEVELS: std::sync::OnceLock<Vec<SingleLevel>> = std::sync::OnceLock::new();
    LEVELS.get_or_init(|| {
        let text = std::fs::read_to_string(crate::storage::data_dir().join("characters/hair.ron")).ok();
        text.and_then(|t| HairRecipe::parse(&t).ok()).map(|r| r.single.levels).unwrap_or_default()
    })
}

/// Where hair grows on the base body, metres.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Head {
    /// Degrees round the head from the middle of the forehead, and the hairline's height there.
    pub line: Vec<(f32, f32)>,
    pub axis_z: f32,
    pub crown: f32,
    pub nape: f32,
    pub front: f32,
    pub back: f32,
    pub whorl: u32,
}

/// What the sliders do at their ends.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Reach {
    pub shorter: f32,
    pub longer: f32,
    pub curl: f32,
    pub fuller: f32,
    pub frizzier: f32,
    pub line_cm: f32,
    pub part_cm: f32,
}

/// Tight coils: springs too small for a strip's own line, in the picture and in the single hairs (the file says what each
/// number does).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Springs {
    pub from: u32,
    pub tall_mm: f32,
    pub turns: f32,
    pub round: f32,
    pub side: Vec<u32>,
    pub each: u32,
    pub thick_mm: f32,
    pub tip_mm: f32,
}

impl Springs {
    /// How many springs lie side by side in a strip that shows `column` of the picture; 0: that column has none.
    pub fn side(&self, column: u32) -> u32 {
        column.checked_sub(self.from).and_then(|k| self.side.get(k as usize)).copied().unwrap_or(0)
    }

    /// The most hairs any strip of them has.
    pub fn hairs(&self) -> f32 {
        (self.side.iter().copied().max().unwrap_or(1) * self.each) as f32
    }
}

/// How hair of one curl behaves; millimetres, but for `soft` in metres.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Curl {
    pub at: f32,
    pub coil: f32,
    pub pitch: f32,
    pub wave: f32,
    pub stand: f32,
    pub lift: f32,
    pub frizz: f32,
    pub soft: f32,
    pub rise: f32,
    pub width: f32,
    pub turn: f32,
    pub per: f32,
    pub columns: Vec<u32>,
    pub coat: u32,
    pub fine: u32,
    #[serde(default = "one")]
    pub wound: f32,
}

fn one() -> f32 {
    1.0
}

impl Curl {
    fn mix(&self, o: &Curl, t: f32) -> Curl {
        let m = |a: f32, b: f32| a + (b - a) * t;
        // The picture's columns are one row's or the other's.
        let near = if t < 0.5 { self } else { o };
        Curl {
            at: m(self.at, o.at),
            coil: m(self.coil, o.coil),
            pitch: m(self.pitch, o.pitch),
            wave: m(self.wave, o.wave),
            stand: m(self.stand, o.stand),
            lift: m(self.lift, o.lift),
            frizz: m(self.frizz, o.frizz),
            soft: m(self.soft, o.soft),
            rise: m(self.rise, o.rise),
            width: m(self.width, o.width),
            turn: m(self.turn, o.turn),
            per: m(self.per, o.per),
            columns: near.columns.clone(),
            coat: near.coat,
            fine: near.fine,
            wound: m(self.wound, o.wound),
        }
    }
}

fn coat() -> u32 {
    170
}

/// How long hair parts into locks.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
pub struct Locks {
    /// How wide one is where it grows.
    pub wide_cm: f32,
    /// How far its hairs come together toward the tips, 0 to 1.
    pub gather: f32,
    /// How much shorter than the longest the shortest is, as a share.
    pub uneven: f32,
    /// How many of the locks that grow in the front half fall behind the shoulder, and of those behind it before it: shares.
    pub behind: f32,
    pub before: f32,
}

/// A style.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct HairStyle {
    pub id: String,
    pub top_cm: f32,
    pub sides_cm: f32,
    pub nape_cm: f32,
    #[serde(default)]
    pub fringe_cm: Option<f32>,
    #[serde(default)]
    pub part_cm: Option<f32>,
    pub curl: f32,
    #[serde(default)]
    pub flat: f32,
    #[serde(default)]
    pub round_cm: Option<(f32, f32, f32)>,
    #[serde(default)]
    pub level_m: Option<f32>,
    /// How far past the hairline it is trimmed; None: it is not.
    #[serde(default)]
    pub past_mm: Option<f32>,
    /// Long hair falls in locks; None: each strip by itself.
    #[serde(default)]
    pub locks: Option<Locks>,
    pub strips: u32,
    #[serde(default = "coat")]
    pub coat: u32,
}

/// What a look's sliders say, each -1 to 1.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct HairValues {
    pub length: f32,
    pub curl: f32,
    pub volume: f32,
    pub frizz: f32,
    pub part: f32,
    pub line: f32,
}

impl HairValues {
    pub fn of(detail: &BTreeMap<String, f32>) -> Self {
        let [length, curl, volume, frizz, part, line] = SLIDERS.map(|(id, _, _)| detail.get(id).copied().filter(|v| v.is_finite()).unwrap_or(0.0).clamp(-1.0, 1.0));
        HairValues { length, curl, volume, frizz, part, line }
    }
}

impl HairRecipe {
    /// Read the file, refusing what could not be grown, with words that name the row.
    pub fn parse(text: &str) -> Result<Self, String> {
        let r: HairRecipe = ron::from_str(text).map_err(|e| e.to_string())?;
        let within = |what: &str, v: f32, lo: f32, hi: f32| if (lo..=hi).contains(&v) { Ok(()) } else { Err(format!("{what} is {v}; it goes from {lo} to {hi}")) };
        if r.sheet.columns == 0 || !r.sheet.px.is_power_of_two() {
            return Err("sheet: it has at least one column, and px is a power of two".into());
        }
        within("sheet: luma", r.sheet.luma, 0.02, 1.0)?;
        let h = &r.single;
        within("single: near_m", h.near_m, 0.2, 10.0)?;
        within("single: gone_m", h.gone_m, h.near_m + 0.1, 20.0)?;
        within("single: edge, how full", h.edge.0, 0.0, 1.0)?;
        within("single: edge, how far in", h.edge.1, 0.1, 100.0)?;
        for (whose, s) in [("hair", &h.hair), ("lashes", &h.lashes), ("brows", &h.brows)] {
            for (what, v, lo, hi) in [
                ("cover", s.cover, 0.1, 3.0),
                ("thick_mm", s.thick_mm, 0.02, 1.0),
                ("locks", s.locks, 1.0, 16.0),
                ("gather", s.gather, 0.0, 1.0),
                ("deep_mm", s.deep_mm, 0.0, 20.0),
                ("stray_mm", s.stray_mm, 0.0, 20.0),
                ("loose: their share", s.loose.0, 0.0, 1.0),
                ("loose: how much more", s.loose.1, 1.0, 20.0),
                ("ends", s.ends, 0.0, 0.9),
                ("point", s.point, 0.01, 1.0),
                ("uneven", s.uneven, 0.0, 1.0),
            ] {
                within(&format!("single: {whose}: {what}"), v, lo, hi)?;
            }
        }
        let f = &r.far;
        for (what, v, lo, hi) in [
            ("share", f.share, 0.02, 1.0),
            ("most", f.most as f32, 10.0, 1000.0),
            ("spread", f.spread, 0.0, 1.0),
            ("pieces", f.pieces as f32, 2.0, 30.0),
            ("clothes_mm", f.clothes_mm, 0.0, 50.0),
        ] {
            within(&format!("far: {what}"), v, lo, hi)?;
        }
        for (what, v, lo, hi) in [("over_cm", r.lies.over_cm, 0.1, 100.0), ("mm, the lowest", r.lies.mm.0, 0.0, 100.0), ("mm, the highest", r.lies.mm.1, 0.0, 100.0), ("settles", r.lies.settles, 0.0, 1.0), ("hat_mm", r.lies.hat_mm, 0.5, 20.0), ("lowest", r.lies.lowest, 0.0, 1.0)] {
            within(&format!("lies: {what}"), v, lo, hi)?;
        }
        let s = &h.springs;
        for (what, v, lo, hi) in [
            ("tall_mm", s.tall_mm, 20.0, 1000.0),
            ("turns", s.turns, 1.0, 100.0),
            ("round", s.round, 0.0, 0.5),
            ("each", s.each as f32, 1.0, 16.0),
            ("thick_mm", s.thick_mm, 0.02, 1.0),
            ("tip_mm", s.tip_mm, 1.0, s.tall_mm),
        ] {
            within(&format!("single: springs: {what}"), v, lo, hi)?;
        }
        if s.from + s.side.len() as u32 != r.sheet.columns || s.side.iter().any(|n| !(1..=15).contains(n)) {
            return Err("single: springs: side has a number from 1 to 15 for each of the sheet's columns from `from` on".into());
        }
        for (id, up, low) in &r.lashes.long_mm {
            within(&format!("lashes: long_mm of {id}"), up.min(*low), 0.5, 30.0)?;
            within(&format!("lashes: long_mm of {id}"), up.max(*low), 0.5, 30.0)?;
        }
        for (lid, l) in [("upper", &r.lashes.upper), ("lower", &r.lashes.lower)] {
            for (what, v, lo, hi) in [
                ("strips", l.strips as f32, 1.0, 64.0),
                ("from", l.from, 0.1, 1.0),
                ("to", l.to, 0.1, 1.0),
                ("in_lid", l.in_lid, 0.0, 0.3),
                ("turn at the root", l.turn.0, -80.0, 80.0),
                ("turn at the tip", l.turn.1, -80.0, 80.0),
                ("short", l.short, 0.0, 0.95),
                ("fan", l.fan, 0.0, 2.0),
            ] {
                within(&format!("lashes: {lid}: {what}"), v, lo, hi)?;
            }
        }
        let b = &r.brows;
        for (what, v, lo, hi) in [
            ("along", b.along as f32, 1.0, 64.0),
            ("rows", b.rows as f32, 1.0, 16.0),
            ("wide_mm", b.wide_mm, 0.2, 10.0),
            ("long_mm by the nose", b.long_mm.0, 0.5, 40.0),
            ("long_mm further out", b.long_mm.1, 0.5, 40.0),
            ("up_deg", b.up_deg, 0.0, 90.0),
            ("up_to", b.up_to, 0.01, 1.0),
            ("meet_deg", b.meet_deg, 0.0, 90.0),
            ("stray_deg", b.stray_deg, 0.0, 90.0),
            ("lift_mm", b.lift_mm, 0.0, 10.0),
            ("under", b.under, 0.0, 1.0),
            ("tone: light", b.tone.0, 0.0, 2.0),
            ("tone: grey", b.tone.1, 0.0, 1.0),
            ("tone: light, lashes", r.lashes.tone.0, 0.0, 2.0),
            ("tone: grey, lashes", r.lashes.tone.1, 0.0, 1.0),
        ] {
            within(&format!("brows: {what}"), v, lo, hi)?;
        }
        if 2 * b.along * b.rows > Brows::MOST_STRIPS {
            return Err(format!("brows: both together have no more than {} strips (2 times along times rows)", Brows::MOST_STRIPS));
        }
        for BrowShape(id, ends, other, cells) in &b.shapes {
            let shares = [ends.0, ends.1, other.0, other.1].into_iter().chain(cells.iter().flat_map(|c| [c.0, c.1, c.2]));
            if cells.is_empty() || !shares.into_iter().all(|v| (0.0..=1.0).contains(&v)) || !(-1.0..=1.0).contains(&other.2) {
                return Err(format!("brows: the shape of {id} has a place at least, and all its numbers are shares of the picture, 0 to 1"));
            }
        }
        for (what, v, lo, hi) in [
            ("from_cm", r.moves.from_cm, 1.0, 100.0),
            ("guides", r.moves.guides as f32, 0.0, 400.0),
            ("piece_mm", r.moves.piece_mm, 5.0, 200.0),
            ("most", r.moves.most as f32, 2.0, 30.0),
            ("held", r.moves.held, 1.0, 200.0),
            ("grips", r.moves.grips, 0.0, 200.0),
            ("stiff", r.moves.stiff, 0.0, 100.0),
            ("rub", r.moves.rub, 0.0, 3.0),
            ("air", r.moves.air, 0.0, 20.0),
            ("stir", r.moves.stir, 0.0, 5.0),
        ] {
            within(&format!("moves: {what}"), v, lo, hi)?;
        }
        if r.lashes.long_mm.is_empty() || 2 * (r.lashes.upper.strips + r.lashes.lower.strips) > Lashes::MOST_STRIPS {
            return Err(format!("lashes: long_mm names a kind, and the lids of both eyes have no more than {} strips together", Lashes::MOST_STRIPS));
        }
        if h.full.len() != r.sheet.columns as usize || h.full.iter().any(|f| !(0.0..=1.0).contains(f)) {
            return Err(format!("single: full has a number from 0 to 1 for each of the sheet's {} columns", r.sheet.columns));
        }
        if h.levels.is_empty() || h.levels.iter().any(|l| !(0.0..=128.0).contains(&l.most)) {
            return Err("single: there is a level, and none has more than 128 hairs in a strip".into());
        }
        if r.head.line.len() < 2 || r.head.line[0].0 != 0.0 || r.head.line[r.head.line.len() - 1].0 != 180.0 || r.head.line.windows(2).any(|w| w[1].0 <= w[0].0) {
            return Err("head: line goes from 0 degrees to 180, each further round than the one before".into());
        }
        if r.head.crown <= r.head.nape || r.head.front <= r.head.back {
            return Err("head: crown is above nape, front before back".into());
        }
        let s = &r.sliders;
        for (what, v, lo, hi) in [("shorter", s.shorter, 0.02, 1.0), ("longer", s.longer, 1.0, 5.0), ("curl", s.curl, 0.0, 1.0), ("fuller", s.fuller, 1.0, 5.0), ("frizzier", s.frizzier, 1.0, 10.0), ("line_cm", s.line_cm, 0.0, 3.0), ("part_cm", s.part_cm, 0.0, 8.0)] {
            within(&format!("sliders: {what}"), v, lo, hi)?;
        }
        if r.curls.len() < 2 || r.curls[0].at != 0.0 || r.curls[r.curls.len() - 1].at != 1.0 || r.curls.windows(2).any(|w| w[1].at <= w[0].at) {
            return Err("curls go from at: 0 to at: 1, each further than the one before".into());
        }
        for c in &r.curls {
            let of = |what: &str| format!("curl {}: {what}", c.at);
            for (what, v, lo, hi) in [
                ("coil", c.coil, 0.0, 40.0),
                ("pitch", c.pitch, 4.0, 500.0),
                ("wave", c.wave, 0.0, 1.0),
                ("stand", c.stand, 0.0, 1.0),
                ("lift", c.lift, 0.0, 1.0),
                ("frizz", c.frizz, 0.0, 2.0),
                ("soft", c.soft, 0.005, 1.0),
                ("rise", c.rise, 0.0, 200.0),
                ("width", c.width, 1.0, 100.0),
                ("turn", c.turn, 0.0, 1.0),
                ("per", c.per, 2.0, 16.0),
                ("wound", c.wound, 1.0, 10.0),
            ] {
                within(&of(what), v, lo, hi)?;
            }
            if c.columns.is_empty() || c.columns.iter().chain([&c.coat, &c.fine]).any(|&k| k >= r.sheet.columns) {
                return Err(of("its columns are 0 to one less than the sheet has"));
            }
        }
        let mut seen = std::collections::HashSet::new();
        for h in &r.styles {
            if crate::player_look::clean_shape_id(&h.id) != h.id || h.id == "none" || !seen.insert(h.id.as_str()) {
                return Err(format!("style {:?}: its id is small letters, digits, _ and -, at most {} of them, and no other style's", h.id, crate::player_look::SHAPE_ID_MAX));
            }
            let of = |what: &str| format!("style {}: {what}", h.id);
            for (what, v, lo, hi) in [
                ("top_cm", h.top_cm, 0.2, 150.0),
                ("sides_cm", h.sides_cm, 0.2, 150.0),
                ("nape_cm", h.nape_cm, 0.2, 150.0),
                ("fringe_cm", h.fringe_cm.unwrap_or(1.0), 0.2, 40.0),
                ("part_cm", h.part_cm.unwrap_or(0.0), -8.0, 8.0),
                ("curl", h.curl, 0.0, 1.0),
                ("flat", h.flat, 0.0, 1.0),
                ("round_cm", h.round_cm.map_or(10.0, |b| b.0), 5.0, 60.0),
                ("level_m", h.level_m.unwrap_or(1.0), 0.3, 1.7),
                ("past_mm", h.past_mm.unwrap_or(0.0), 0.0, 100.0),
                ("locks: wide_cm", h.locks.map_or(1.0, |l| l.wide_cm), 0.5, 10.0),
                ("locks: gather", h.locks.map_or(0.0, |l| l.gather), 0.0, 1.0),
                ("locks: uneven", h.locks.map_or(0.0, |l| l.uneven), 0.0, 0.9),
                ("locks: behind", h.locks.map_or(0.0, |l| l.behind), 0.0, 1.0),
                ("locks: before", h.locks.map_or(0.0, |l| l.before), 0.0, 1.0),
                ("strips", h.strips as f32, 1.0, 1000.0),
                ("coat", h.coat as f32, 0.0, 600.0),
            ] {
                within(&of(what), v, lo, hi)?;
            }
        }
        Ok(r)
    }

    /// How hair of this curl behaves (0 straight, 1 tight coils): a mix of the two rows it lies between.
    pub fn curl(&self, at: f32) -> Curl {
        let at = at.clamp(0.0, 1.0);
        let i = self.curls.iter().skip(1).position(|c| at <= c.at).unwrap_or(self.curls.len() - 2);
        let (a, b) = (&self.curls[i], &self.curls[i + 1]);
        a.mix(b, (at - a.at) / (b.at - a.at))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HAIR: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/hair.ron"));

    /// THE SHIPPED HAIR READS, FROM STRAIGHT TO COILS (2026-12-25): styles at both ends of the curl table, every one with
    /// its name in English and Chinese, every slider with its words; a curl between two rows is between them.
    /// Seen red 2026-12-25 with a curl between two rows taking the first: "80 38 38".
    #[test]
    fn the_shipped_hair_reads_and_has_its_words() {
        let r = HairRecipe::parse(HAIR).expect("hair.ron reads");
        assert!(r.styles.iter().any(|s| s.curl == 0.0) && r.styles.iter().any(|s| s.curl == 1.0), "a straight style and one of tight coils");
        let (a, b, c) = (r.curl(0.55), r.curl(0.625), r.curl(0.70));
        assert!(b.pitch < a.pitch && b.pitch > c.pitch, "{} {} {}", a.pitch, b.pitch, c.pitch);
        assert_eq!((r.curl(0.0), r.curl(1.0)), (r.curls[0].clone(), r.curls[r.curls.len() - 1].clone()), "its ends are the table's");
        for lang in ["en", "zh"] {
            let p = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(format!("data/i18n/{lang}.json"));
            let text = std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let words: serde_json::Value = serde_json::from_str(&text).unwrap();
            let has = |k: String| assert!(words["characters"][&k].as_str().is_some_and(|s| !s.is_empty()), "{lang}: characters.{k}");
            r.styles.iter().for_each(|s| has(format!("garment_{}", s.id)));
            for (id, low, high) in SLIDERS {
                [format!("detail_{id}"), format!("detail_end_{low}"), format!("detail_end_{high}")].into_iter().for_each(&has);
            }
            for l in &r.single.levels {
                for k in ["single_hairs_choice", "single_hairs_level"] {
                    assert!(words["graphics"][k][&l.id].as_str().is_some_and(|s| !s.is_empty()), "{lang}: graphics.{k}.{}", l.id);
                }
            }
        }
    }

    /// A FILE THAT COULD NOT BE GROWN IS REFUSED, IN WORDS THAT NAME THE ROW.
    /// Seen red 2026-12-25 with any number allowed: the row "top_cm: 0" was read.
    #[test]
    fn a_bad_hair_file_is_refused_by_name() {
        for (from, to, want) in [
            ("id: \"hair_afro\", top_cm: 32", "id: \"hair_afro\", top_cm: 0", "style hair_afro: top_cm"),
            ("side: [5, 3]", "side: [5]", "springs: side"),
            ("past_mm: Some(4)", "past_mm: Some(-4)", "style hair_side_part: past_mm"),
            ("tip_mm: 40", "tip_mm: 400", "springs: tip_mm"),
            ("id: \"hair_wavy\"", "id: \"hair_afro\"", "style \"hair_afro\""),
            ("columns: [6, 6, 7], coat: 6", "columns: [6, 6, 8], coat: 6", "curl 1: its columns"),
            ("(at: 0.15,", "(at: 0.95,", "curls go from"),
            ("line: [(0, ", "line: [(9, ", "head: line"),
            ("gone_m: 2.4", "gone_m: 1.2", "single: gone_m"),
            ("full: [1, 1, 0.6", "full: [1, 0.6", "single: full"),
            ("point: 0.65", "point: 0", "single: lashes: point"),
            ("(\"eyelashes03\", 10.0,", "(\"eyelashes03\", 100.0,", "long_mm of eyelashes03"),
            ("upper: (strips: 14", "upper: (strips: 40", "lashes: long_mm names a kind, and the lids"),
            ("along: 16, rows: 2", "along: 16, rows: 3", "brows: both together"),
            ("(\"eyebrow002\", (0.039", "(\"eyebrow002\", (3.9", "brows: the shape of eyebrow002"),
        ] {
            assert_eq!(HAIR.matches(from).count(), 1, "{from} is in the file once");
            let e = HairRecipe::parse(&HAIR.replace(from, to)).expect_err(to);
            assert!(e.contains(want), "{to}: {e}");
        }
    }

    /// A LOOK'S SLIDERS: what is not a number, or past an end, does no harm.
    /// Seen red 2026-12-25 with every number taken as it comes: "curl: NaN".
    #[test]
    fn a_looks_hair_values_stay_within_their_ends() {
        let v = HairValues::of(&BTreeMap::from([("hair_length".into(), 7.0), ("hair_curl".into(), f32::NAN), ("hair_line".into(), -0.25)]));
        assert_eq!(v, HairValues { length: 1.0, line: -0.25, ..Default::default() });
    }

    /// BROWS ARE DARKER THAN THE HAIR and lashes darker still, whatever its color, and less bright a red (the operator's picture of
    /// 2027-01-01: brows like scratches of red ink).
    #[test]
    fn brows_are_a_shade_darker_than_the_hair() {
        let r = HairRecipe::parse(HAIR).unwrap();
        let light = |c: [f32; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        for hair in [[0.45, 0.055, 0.012], [0.5, 0.36, 0.17], [0.012, 0.009, 0.008], [0.4, 0.4, 0.4]] {
            let (brow, lash) = (r.brows.tone.of(hair), r.lashes.tone.of(hair));
            assert!(light(brow) < 0.75 * light(hair) && light(lash) < 0.6 * light(brow), "{hair:?}: {brow:?}, {lash:?}");
            assert!(brow[0] / brow[1] <= hair[0] / hair[1] + 1.0e-4, "{hair:?}: redder, {brow:?}");
        }
    }

    /// NEAR ALL OF IT, FAR NONE, AND ALWAYS ENOUGH: walking up to somebody the share only grows, and the hairs of a
    /// strip cover what the file says at every distance until the most is reached.
    #[test]
    fn hairs_come_as_one_walks_up() {
        let def = HairRecipe::parse(HAIR).unwrap().single;
        assert!(def.levels.iter().any(|l| l.id == DEFAULT_SINGLE) && def.levels.iter().any(|l| l.most == 0.0), "a level to start with, and one without");
        assert_eq!((def.share(def.near_m), def.share(def.gone_m), def.share(50.0)), (1.0, 0.0, 0.0));
        let pixel = 2.0 * 32.5_f32.to_radians().tan() / 1440.0;
        let mut last = (2.0, f32::MAX);
        for k in 1..60 {
            let m = k as f32 * 0.05;
            let now = (def.share(m), def.hair.hairs(64.0, 0.025, pixel * m));
            assert!(now.0 <= last.0 && now.1 <= last.1, "{m} m: {now:?} after {last:?}");
            assert!(now.1 >= 64.0 || (now.1 * (pixel * m).max(def.hair.thick_mm * 0.001) / 0.025 - def.hair.cover).abs() < 1.0e-3, "{m} m: {} hairs", now.1);
            last = now;
        }
    }
}
