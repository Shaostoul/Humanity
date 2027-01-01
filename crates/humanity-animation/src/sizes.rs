//! A TAPE MEASURE FOR THE BODY (2026-12-31; docs/design/bodies-from-bones.md, "Sizes by number"; the operator's wish of 28 Dec: the
//! chest's size by number). Each slider of Edit look that stands for a length or a girth reads what a tape says on the body as it is
//! shaped: a plane through it, and the shortest way round what it cuts, as a tape pulled tight runs over the hollows. What is measured
//! where, the chest's size in letters, and which sliders are for adults only are data/characters/sizes.ron.

use std::collections::BTreeMap;

use glam::Vec3;
use serde::Deserialize;

/// `data/characters/sizes.ron`.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct SizesDef {
    pub tapes: Vec<TapeDef>,
    pub cup: CupDef,
    /// The sliders nobody has who looks younger than an adult.
    pub grown_ups: Vec<String>,
}

/// One measure, by the slider whose number it is.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct TapeDef {
    pub slider: String,
    pub how: Tape,
    /// Sliders it does not see: under the bust the ribs are measured, whatever hangs over them.
    #[serde(default)]
    pub without: Vec<String>,
}

/// How a measure is taken. Joints are named by their roles, regions as the body's own (`cover regions`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Tape {
    /// Level round the trunk at the height of these points of the base mesh.
    Level(Vec<u32>, Vec<String>),
    /// Across the way from one joint to another, where between these shares of it the girth is least or most.
    Around(String, String, (f32, f32), Take, Vec<String>),
    /// The same, level.
    LevelAround(String, String, (f32, f32), Take, Vec<String>),
    /// From one joint to another.
    Between(String, String),
    /// How much higher the second joint is than the first.
    Rise(String, String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Take {
    Least,
    Most,
}

/// The chest's size in letters.
#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
pub struct CupDef {
    pub slider: String,
    /// The slider that goes on where that one ends.
    pub beyond: String,
    /// The two measures it is the difference of.
    pub round: String,
    pub under: String,
    pub ways: Vec<CupWay>,
}

/// One way of counting it: where the first letter begins and how much each is, metres; what the number is counted in, and rounded to.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct CupWay {
    pub id: String,
    pub from_m: f32,
    pub step_m: f32,
    pub band: (f32, u32),
    pub letters: Vec<String>,
}

impl CupWay {
    /// "34DD", from what the tape reads round the bust and under it.
    pub fn of(&self, round: f32, under: f32) -> String {
        let k = ((round - under - self.from_m) / self.step_m).floor().clamp(0.0, self.letters.len().saturating_sub(1) as f32) as usize;
        let n = f32::from(self.band.1.clamp(1, 1000) as u16);
        format!("{}{}", (under / self.band.0 / n).round() * n, self.letters.get(k).map_or("", |l| l.as_str()))
    }

    /// What somebody typed: how far round it is under the bust (if they said), and how much more round it, both in the middle of what
    /// that size stands for. "34DD", "34 dd", "DD".
    pub fn typed(&self, text: &str) -> Option<(Option<f32>, f32)> {
        let text: String = text.chars().filter(|c| c.is_ascii_alphanumeric()).collect::<String>().to_uppercase();
        let at = text.find(|c: char| !c.is_ascii_digit())?;
        let (band, letter) = text.split_at(at);
        let k = self.letters.iter().position(|l| l == letter)?;
        let band = if band.is_empty() { None } else { Some(band.parse::<u16>().ok().filter(|b| (1..400).contains(b))?) };
        Some((band.map(|b| f32::from(b) * self.band.0), self.from_m + (k as f32 + 0.5) * self.step_m))
    }
}

/// A length as people type it, in metres: "67", "67 cm", "67,5", "26 in", "26\"", "0.67 m". A bare number is centimetres.
pub fn length_typed(text: &str) -> Option<f32> {
    let s = text.trim().to_lowercase().replace(',', ".").replace(['\u{201d}', '\u{2033}'], "\"");
    let end = s.find(|c: char| !(c.is_ascii_digit() || c == '.')).unwrap_or(s.len());
    let n: f32 = s[..end].parse().ok()?;
    let one = match s[end..].trim() {
        "" | "cm" => 0.01,
        "mm" => 0.001,
        "m" => 1.0,
        "in" | "inch" | "inches" | "\"" => 0.0254,
        _ => return None,
    };
    Some(n * one).filter(|m| m.is_finite())
}

/// A body as it stands shaped, to be measured.
pub struct Shaped<'a> {
    /// The base mesh's points, metres.
    pub at: &'a [Vec3],
    pub tris: &'a [[u32; 3]],
    /// Which region each point is in, and a region's number by its name.
    pub regions: &'a [u8],
    pub region: &'a dyn Fn(&str) -> Option<u8>,
    /// Where a joint stands, by its role.
    pub joint: &'a dyn Fn(&str) -> Option<Vec3>,
}

/// How many places between its two ends a tape is tried at.
const PLACES: usize = 9;

impl Shaped<'_> {
    /// What a tape says, metres. None where the body lacks what it names.
    pub fn measure(&self, how: &Tape) -> Option<f32> {
        match how {
            Tape::Level(points, on) => {
                let mut y = 0.0;
                for &p in points {
                    y += self.at.get(p as usize)?.y;
                }
                self.round(&self.inside(on, 0.0), Vec3::Y * (y / points.len().max(1) as f32), Vec3::Y)
            }
            Tape::Around(a, b, at, take, on) => self.along((self.joint)(a)?, (self.joint)(b)?, *at, *take, on, false),
            Tape::LevelAround(a, b, at, take, on) => self.along((self.joint)(a)?, (self.joint)(b)?, *at, *take, on, true),
            Tape::Between(a, b) => Some((self.joint)(a)?.distance((self.joint)(b)?)),
            Tape::Rise(a, b) => Some(((self.joint)(b)?.y - (self.joint)(a)?.y).abs()),
        }
    }

    fn along(&self, a: Vec3, b: Vec3, at: (f32, f32), take: Take, on: &[String], level: bool) -> Option<f32> {
        // (A limb's own side: the other leg is not in the tape.)
        let tris = self.inside(on, if level { 0.0 } else { a.x });
        let way = if level { Vec3::Y } else { (b - a).normalize_or(Vec3::Y) };
        let all = (0..PLACES).filter_map(|i| self.round(&tris, a.lerp(b, at.0 + (at.1 - at.0) * i as f32 / (PLACES - 1) as f32), way));
        match take {
            Take::Least => all.reduce(f32::min),
            Take::Most => all.reduce(f32::max),
        }
    }

    /// The triangles of these regions, on the side of the body that `x` is on (nearly 0: both).
    fn inside(&self, on: &[String], x: f32) -> Vec<[Vec3; 3]> {
        let on: Vec<u8> = on.iter().filter_map(|r| (self.region)(r)).collect();
        let all = self.tris.iter().filter(|t| t.iter().all(|&v| self.regions.get(v as usize).is_some_and(|r| on.contains(r))));
        all.map(|t| t.map(|v| self.at[v as usize])).filter(|t| x.abs() < 0.03 || (t[0].x + t[1].x + t[2].x) * x > 0.0).collect()
    }

    /// The shortest way round what a plane cuts of these triangles.
    fn round(&self, tris: &[[Vec3; 3]], at: Vec3, way: Vec3) -> Option<f32> {
        let side = way.any_orthonormal_vector();
        let other = way.cross(side);
        let mut cut: Vec<(f32, f32)> = Vec::new();
        for t in tris {
            let d = t.map(|p| (p - at).dot(way));
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                if (d[i] < 0.0) != (d[j] < 0.0) {
                    let p = t[i].lerp(t[j], d[i] / (d[i] - d[j])) - at;
                    cut.push((p.dot(side), p.dot(other)));
                }
            }
        }
        cut.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        cut.dedup();
        if cut.len() < 3 {
            return None;
        }
        // Its convex hull, one half from the left and one from the right.
        let half = |points: &mut dyn Iterator<Item = (f32, f32)>| {
            let mut h: Vec<(f32, f32)> = Vec::new();
            for p in points {
                while h.len() > 1 && {
                    let (a, b) = (h[h.len() - 2], h[h.len() - 1]);
                    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0) <= 0.0
                } {
                    h.pop();
                }
                h.push(p);
            }
            h.windows(2).map(|w| (w[1].0 - w[0].0).hypot(w[1].1 - w[0].1)).sum::<f32>()
        };
        Some(half(&mut cut.iter().copied()) + half(&mut cut.iter().rev().copied()))
    }
}

/// What a person's tape reads: each slider's measure, metres, and the chest's size by each way of counting it (none for those who look
/// younger than an adult).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Sizes {
    pub metres: BTreeMap<String, f32>,
    pub cups: Vec<(String, String)>,
}

/// The value between `low` and `high` at which `reads` comes to `wanted`, or the end nearest to it. `reads` grows with the value.
pub fn value_for(wanted: f32, low: f32, high: f32, reads: impl Fn(f32) -> Option<f32>) -> Option<f32> {
    let (mut a, mut b) = (low, high);
    if reads(a)? >= wanted {
        return Some(a);
    }
    if reads(b)? <= wanted {
        return Some(b);
    }
    for _ in 0..9 {
        let middle = (a + b) * 0.5;
        if reads(middle)? < wanted { a = middle } else { b = middle }
    }
    Some((a + b) * 0.5)
}

impl SizesDef {
    /// Read the file; `known` says whether a slider is one of the body's.
    pub fn read(text: &str, known: impl Fn(&str) -> bool) -> Result<Self, String> {
        let file = "data/characters/sizes.ron";
        let def: Self = crate::parse_ron(text, file)?;
        let named = def.tapes.iter().map(|t| &t.slider).chain(def.tapes.iter().flat_map(|t| &t.without)).chain(&def.grown_ups).chain([&def.cup.slider, &def.cup.beyond]);
        if let Some(id) = named.into_iter().find(|id| !known(id)) {
            return Err(format!("{file}: there is no slider {id}"));
        }
        for id in [&def.cup.round, &def.cup.under] {
            if def.tape(id).is_none() {
                return Err(format!("{file}: the chest's size is taken from {id}, which nothing measures"));
            }
        }
        if let Some(w) = def.cup.ways.iter().find(|w| w.letters.is_empty() || !(w.step_m > 0.0) || !(w.band.0 > 0.0) || w.band.1 == 0) {
            return Err(format!("{file}: the way {} of counting needs letters, and steps above 0", w.id));
        }
        Ok(def)
    }

    pub fn tape(&self, slider: &str) -> Option<&TapeDef> {
        self.tapes.iter().find(|t| t.slider == slider)
    }

    /// Take away what only adults have.
    pub fn as_a_child(&self, detail: &mut BTreeMap<String, f32>) {
        if !detail.is_empty() {
            detail.retain(|id, _| !self.grown_ups.contains(id));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn way(id: &str) -> CupWay {
        let text = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/sizes.ron")).unwrap();
        SizesDef::read(&text, |_| true).unwrap().cup.ways.into_iter().find(|w| w.id == id).unwrap()
    }

    /// SIZES AS SHOPS COUNT THEM (2026-12-31): an inch a letter in the US, 2 cm in EN 13402-3, whose own example is that 70B is 68 to 72 cm
    /// under the bust and 84 to 86 round it; and what one reads can be typed back.
    #[test]
    fn a_chest_has_the_size_shops_give_it() {
        let (us, eu) = (way("us"), way("eu"));
        let inches = |round: f32, under: f32| us.of(round * 0.0254, under * 0.0254);
        assert_eq!([inches(35.0, 34.0), inches(38.0, 34.0), inches(39.0, 34.0), inches(41.0, 34.0), inches(53.0, 34.0), inches(70.0, 34.0)], ["34A", "34D", "34DD", "34G", "34S", "34S"]);
        assert_eq!(inches(30.0, 30.9), "30AA", "never less than the first");
        assert_eq!([eu.of(0.85, 0.70), eu.of(0.83, 0.70), eu.of(0.90, 0.752)], ["70B", "70A", "75B"]);
        for w in [&us, &eu] {
            for l in &w.letters {
                let (under, more) = w.typed(&format!("{}{}", if w.id == "us" { 34 } else { 75 }, l.to_lowercase())).unwrap();
                let under = under.unwrap();
                assert!(w.of(under + more, under).ends_with(l.as_str()), "{l} typed in {} is {}", w.id, w.of(under + more, under));
                assert_eq!(w.typed(l), Some((None, more)));
            }
        }
        assert_eq!([us.typed("big"), us.typed("34"), us.typed("")], [None; 3]);
    }

    /// LENGTHS AS PEOPLE WRITE THEM.
    #[test]
    fn a_length_is_read_as_people_write_it() {
        for (text, metres) in [("67", 0.67), ("67 cm", 0.67), ("67,5cm", 0.675), ("26 in", 0.6604), ("26\"", 0.6604), ("0.67 m", 0.67), ("670 mm", 0.67)] {
            let got = length_typed(text).unwrap_or_else(|| panic!("{text:?} is a length"));
            assert!((got - metres).abs() < 1e-5, "{text:?} is {metres} m, not {got}");
        }
        assert_eq!([length_typed("wide"), length_typed("67 ft"), length_typed("")], [None; 3]);
    }

    /// THE TAPE RUNS OVER HOLLOWS (2026-12-31): round a star of 12 cm with dents to 6 it reads the way round its points, on a slanted limb
    /// as on an upright one, and the limb on the other side is not in it.
    #[test]
    fn a_tape_runs_over_hollows() {
        let (from, to) = (Vec3::new(0.3, 1.0, 0.0), Vec3::new(0.6, 0.6, 0.1));
        let (mut at, mut tris) = (Vec::new(), Vec::new());
        for side in [1.0, -1.0] {
            let (a, b) = (from * Vec3::new(side, 1.0, 1.0), to * Vec3::new(side, 1.0, 1.0));
            let way = (b - a).normalize();
            let (u, v) = (way.any_orthonormal_vector(), way.cross(way.any_orthonormal_vector()));
            let first = at.len() as u32;
            for end in [a, b] {
                at.extend((0..12).map(|i| {
                    let (s, c) = (i as f32 * std::f32::consts::TAU / 12.0).sin_cos();
                    end + (u * c + v * s) * if i % 2 == 0 { 0.12 } else { 0.06 }
                }));
            }
            for i in 0..12u32 {
                let j = (i + 1) % 12;
                tris.extend([[first + i, first + j, first + 12 + i], [first + j, first + 12 + j, first + 12 + i]]);
            }
        }
        let regions = vec![3u8; at.len()];
        let joint = |r: &str| Some(if r == "a" { from } else { to });
        let body = Shaped { at: &at, tris: &tris, regions: &regions, region: &|r| (r == "arm").then_some(3), joint: &joint };
        let tape = |take| body.measure(&Tape::Around("a".into(), "b".into(), (0.2, 0.8), take, vec!["arm".into()])).unwrap();
        let hexagon = 6.0 * 0.12;
        assert!((tape(Take::Least) - hexagon).abs() < 1e-4 && (tape(Take::Most) - hexagon).abs() < 1e-4, "{} and {}", tape(Take::Least), tape(Take::Most));
        assert!((body.measure(&Tape::Between("a".into(), "b".into())).unwrap() - from.distance(to)).abs() < 1e-6);
        assert!(body.measure(&Tape::Around("a".into(), "b".into(), (0.2, 0.8), Take::Most, vec!["leg".into()])).is_none());
        assert!((value_for(0.5, -1.0, 1.0, |v| Some(v * v * v)).unwrap() - 0.5f32.cbrt()).abs() < 0.005);
        assert_eq!([value_for(5.0, -1.0, 1.0, Some), value_for(-5.0, -1.0, 1.0, Some)], [Some(1.0), Some(-1.0)]);
    }
}
