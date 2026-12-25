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
    pub sliders: Reach,
    pub curls: Vec<Curl>,
    pub styles: Vec<HairStyle>,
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
    pub ears: Ears,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Ears {
    pub out: f32,
    pub below: f32,
    pub from: f32,
    pub to: f32,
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
        }
    }
}

fn coat() -> u32 {
    170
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
        }
    }

    /// A FILE THAT COULD NOT BE GROWN IS REFUSED, IN WORDS THAT NAME THE ROW.
    /// Seen red 2026-12-25 with any number allowed: the row "top_cm: 0" was read.
    #[test]
    fn a_bad_hair_file_is_refused_by_name() {
        for (from, to, want) in [
            ("id: \"hair_afro\", top_cm: 32", "id: \"hair_afro\", top_cm: 0", "style hair_afro: top_cm"),
            ("id: \"hair_wavy\"", "id: \"hair_afro\"", "style \"hair_afro\""),
            ("columns: [6, 6, 7], coat: 6", "columns: [6, 6, 8], coat: 6", "curl 1: its columns"),
            ("(at: 0.15,", "(at: 0.95,", "curls go from"),
            ("line: [(0, ", "line: [(9, ", "head: line"),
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
}
