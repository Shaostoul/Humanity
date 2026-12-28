//! THE WALL OF FACES (docs/design/bodies-from-bones.md, "A wall of faces"): `data/characters/faces.ron`, the made-up
//! people the Avatar page offers to start from, one or a few mixed like a family. Its head explains every value for
//! whoever edits it.
//!
//! What comes out is an ordinary `Appearance`, so nothing else knows about faces: the relay carries the same look
//! values as ever, and every slider goes on from there.

use std::collections::{BTreeMap, HashSet};

use serde::Deserialize;

use crate::det_math::{cbrt, ln};
use crate::ecs::components::Appearance;
use crate::hair_recipe::SLIDERS as HAIR_SLIDERS;

/// The file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Faces {
    /// The groups of the detail sliders that make a face.
    pub face: Vec<String>,
    /// The body sliders that belong to the face: the three blends' shares.
    pub blends: Vec<String>,
    /// How many may be mixed.
    pub most: usize,
    /// Nobody's two halves are the same: how far each slider of the group "asymmetry" goes at the most, one way or the other, in a face
    /// that does not name it.
    pub uneven: f32,
    pub places: Vec<String>,
    pub faces: Vec<Face>,
    /// Each detail slider's group, from details.ron.
    #[serde(skip)]
    group: BTreeMap<String, String>,
}

/// Somebody made up.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Face {
    pub id: String,
    pub place: String,
    pub body: String,
    pub age: String,
    pub hair_style: String,
    pub brows: String,
    pub skin: (f32, f32, f32),
    pub hair: (f32, f32, f32),
    pub eyes: (f32, f32, f32),
    pub shape: BTreeMap<String, f32>,
    pub detail: BTreeMap<String, f32>,
}

/// What is taken over from somebody on the wall: each on its own, so that no skin, hair or face belongs to another.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Take {
    /// The features, the eyes and the brows.
    pub face: bool,
    /// The tone and its age.
    pub skin: bool,
    /// The style, its sliders and its colour.
    pub hair: bool,
    /// Which body, and its build.
    pub body: bool,
}

impl Take {
    pub const ALL: Take = Take { face: true, skin: true, hair: true, body: true };
    pub const NONE: Take = Take { face: false, skin: false, hair: false, body: false };
}

/// Dice that fall the same for the same `seed` and `what`: 0 to 1.
fn dice(seed: u32, what: &str, n: usize) -> f32 {
    let mut h = 0xcbf2_9ce4_8422_2325_u64 ^ (seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (n as u64).wrapping_mul(0xD1B5_4A32_D192_ED03);
    for b in what.bytes() {
        h = (h ^ b as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h = (h ^ (h >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    h = (h ^ (h >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((h ^ (h >> 31)) >> 40) as f32 / (1u64 << 24) as f32
}

fn three(c: (f32, f32, f32)) -> [f32; 3] {
    [c.0, c.1, c.2]
}

impl Faces {
    /// Read the file, refusing what could not be worn, with words that name the row. `details`: every detail slider's
    /// id and its group.
    pub fn parse<'a>(text: &str, details: impl IntoIterator<Item = (&'a str, &'a str)>) -> Result<Self, String> {
        let mut f: Faces = ron::from_str(text).map_err(|e| e.to_string())?;
        f.group = details.into_iter().map(|(id, g)| (id.to_string(), g.to_string())).collect();
        if f.most == 0 || f.faces.is_empty() {
            return Err("it has at least one face, and most is at least 1".into());
        }
        if let Some(g) = f.face.iter().find(|g| !f.group.values().any(|x| x == *g)) {
            return Err(format!("face: {g:?} is no group of details.ron"));
        }
        if !(0.0..=1.0).contains(&f.uneven) {
            return Err(format!("uneven is {}; it goes from 0 to 1", f.uneven));
        }
        for p in &mut f.faces {
            for (id, _) in f.group.iter().filter(|(_, g)| *g == "asymmetry") {
                // (Two dice: most are near the middle. To a hundredth, as a look carries it.)
                let of = format!("{}/{id}", p.id);
                let v = ((dice(0, &of, 1) + dice(0, &of, 2) - 1.0) * f.uneven * 100.0).round() / 100.0;
                if v != 0.0 && f.face.iter().any(|g| g == "asymmetry") {
                    p.detail.entry(id.clone()).or_insert(v);
                }
            }
        }
        let mut seen = HashSet::new();
        for p in &f.faces {
            let bad = |why: String| Err(format!("face {:?}: {why}", p.id));
            // (Its picture's file is named after it.)
            if p.id.is_empty() || p.id.len() > 48 || !p.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_' || b == b'-') || !seen.insert(p.id.as_str()) {
                return bad("its id is small letters, digits, _ and -, at most 48 of them, and nobody else's".into());
            }
            if !f.places.contains(&p.place) {
                return bad(format!("place {:?} is not listed in places", p.place));
            }
            if [p.skin, p.hair, p.eyes].into_iter().flat_map(three).any(|c| !(0.0..=1.0).contains(&c)) {
                return bad("its colours go from 0 to 1".into());
            }
            // Everybody has the same body sliders, or a mix of two would not know one's value.
            if !p.shape.keys().eq(f.faces[0].shape.keys()) || f.blends.iter().any(|b| !p.shape.contains_key(b)) {
                return bad(format!("its shape names other sliders than {:?}'s, or not every one of blends", f.faces[0].id));
            }
            if let Some((k, v)) = p.shape.iter().find(|(_, v)| !(0.0..=1.0).contains(*v)) {
                return bad(format!("{k} is {v}; it goes from 0 to 1"));
            }
            for (k, v) in &p.detail {
                if !f.is_face(k) && !is_hair(k) {
                    return bad(format!("{k} is no slider of a face or of hair"));
                }
                if !(-1.0..=1.0).contains(v) {
                    return bad(format!("{k} is {v}; it goes from -1 to 1"));
                }
            }
        }
        Ok(f)
    }

    fn is_face(&self, detail: &str) -> bool {
        self.group.get(detail).is_some_and(|g| self.face.contains(g))
    }

    pub fn index(&self, id: &str) -> Option<usize> {
        self.faces.iter().position(|f| f.id == id)
    }

    /// The wall as it hangs this time: the places in a new order, and in each its faces in a new order. Nobody is first.
    pub fn shuffled(&self, seed: u32) -> Vec<(&str, Vec<usize>)> {
        let by_dice = |a: &str, b: &str| dice(seed, a, 0).total_cmp(&dice(seed, b, 0)).then(a.cmp(b));
        let mut places: Vec<&str> = self.places.iter().map(String::as_str).filter(|p| self.faces.iter().any(|f| f.place == *p)).collect();
        places.sort_by(|a, b| by_dice(a, b));
        places
            .into_iter()
            .map(|p| {
                let mut of: Vec<usize> = (0..self.faces.len()).filter(|&i| self.faces[i].place == p).collect();
                of.sort_by(|&a, &b| by_dice(&self.faces[a].id, &self.faces[b].id));
                (p, of)
            })
            .collect()
    }

    /// Anybody, for whoever has not chosen yet.
    pub fn anybody(&self, seed: u32) -> Option<Appearance> {
        self.mix(&[(dice(seed, "anybody", 0) * self.faces.len() as f32) as usize], 0)
    }

    /// Somebody of these, mixed like a family. The first child (`child` 0) has an even share of everybody in every
    /// feature, its hair and brows from the first and its eyes from the last; every further one takes more of one
    /// parent's nose and more of another's mouth, as brothers and sisters do. None without anybody.
    pub fn mix(&self, picked: &[usize], child: u32) -> Option<Appearance> {
        let of: Vec<&Face> = picked.iter().filter_map(|&i| self.faces.get(i)).collect();
        let first = *of.first()?;
        let n = of.len();
        // How much of each parent a feature has, adding up to one.
        let shares = |feature: &str| -> Vec<f32> {
            if child == 0 || n == 1 {
                return vec![1.0 / n as f32; n];
            }
            let w: Vec<f32> = (0..n).map(|k| -ln(dice(child, feature, k).max(1.0e-6))).collect();
            let sum = w.iter().sum::<f32>().max(1.0e-6);
            w.into_iter().map(|x| x / sum).collect()
        };
        let mostly = |feature: &str, even: usize| -> &Face {
            let w = shares(feature);
            of[if child == 0 { even } else { (0..n).max_by(|&a, &b| w[a].total_cmp(&w[b])).unwrap_or(0) }]
        };
        let skin = shares("skin");
        // (Mixed as the eye sees shades: halfway between a dark and a light skin is not most of the light one.)
        let skin_tone = std::array::from_fn(|c| {
            let root = of.iter().zip(&skin).map(|(f, w)| cbrt(three(f.skin)[c]) * w).sum::<f32>();
            root * root * root
        });
        let mut shape = BTreeMap::new();
        let (blend, build) = (shares("blend"), shares("build"));
        for k in first.shape.keys() {
            let w = if self.blends.contains(k) { &blend } else { &build };
            shape.insert(k.clone(), of.iter().zip(w).map(|(f, w)| f.shape.get(k).copied().unwrap_or(0.0) * w).sum::<f32>());
        }
        let hair = mostly("hair", 0);
        let mut detail: BTreeMap<String, f32> = hair.detail.iter().filter(|(k, _)| is_hair(k)).map(|(k, v)| (k.clone(), *v)).collect();
        let by_group: BTreeMap<&str, Vec<f32>> = self.face.iter().map(|g| (g.as_str(), shares(g))).collect();
        let named: HashSet<&String> = of.iter().flat_map(|f| f.detail.keys()).filter(|k| self.is_face(k)).collect();
        for k in named {
            let Some(w) = self.group.get(k).and_then(|g| by_group.get(g.as_str())) else { continue };
            let v = of.iter().zip(w).map(|(f, w)| f.detail.get(k).copied().unwrap_or(0.0) * w).sum::<f32>();
            // (To a hundredth, as a look carries it.)
            let v = (v * 100.0).round() / 100.0;
            if v != 0.0 {
                detail.insert(k.clone(), v);
            }
        }
        Some(Appearance {
            body_type: first.body.clone(),
            skin_tone,
            skin_age: mostly("skin", 0).age.clone(),
            hair_style: hair.hair_style.clone(),
            hair_color: three(hair.hair),
            eye_color: three(mostly("eyes", n - 1).eyes),
            brows: mostly("brows", 0).brows.clone(),
            shape,
            detail,
            ..Default::default()
        })
    }

    /// Put what is taken of one look onto another; the rest of it stays as it is.
    pub fn copy(&self, from: &Appearance, take: Take, to: &mut Appearance) {
        let details = |of: &dyn Fn(&str) -> bool, to: &mut BTreeMap<String, f32>| {
            to.retain(|k, _| !of(k));
            to.extend(from.detail.iter().filter(|(k, _)| of(k)).map(|(k, v)| (k.clone(), *v)));
        };
        let shapes = |of: &dyn Fn(&String) -> bool, to: &mut BTreeMap<String, f32>| {
            to.retain(|k, _| !of(k));
            to.extend(from.shape.iter().filter(|(k, _)| of(k)).map(|(k, v)| (k.clone(), *v)));
        };
        if take.face {
            to.eye_color = from.eye_color;
            to.brows.clone_from(&from.brows);
            details(&|k| self.is_face(k), &mut to.detail);
            shapes(&|k| self.blends.contains(k), &mut to.shape);
        }
        if take.skin {
            to.skin_tone = from.skin_tone;
            to.skin_age.clone_from(&from.skin_age);
        }
        if take.hair {
            to.hair_style.clone_from(&from.hair_style);
            to.hair_color = from.hair_color;
            details(&|k| is_hair(k), &mut to.detail);
        }
        if take.body {
            to.body_type.clone_from(&from.body_type);
            shapes(&|k| !self.blends.contains(k), &mut to.shape);
        }
    }
}

fn is_hair(detail: &str) -> bool {
    HAIR_SLIDERS.iter().any(|(id, _, _)| *id == detail)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped(file: &str) -> String {
        let p = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data").join(file);
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }

    /// The detail sliders of the shipped details.ron with their groups.
    fn details() -> Vec<(String, String)> {
        #[derive(Deserialize)]
        struct Slider {
            id: String,
            group: String,
        }
        #[derive(Deserialize)]
        struct Details {
            sliders: Vec<Slider>,
        }
        ron::from_str::<Details>(&shipped("characters/details.ron")).unwrap().sliders.into_iter().map(|s| (s.id, s.group)).collect()
    }

    fn read(text: &str) -> Result<Faces, String> {
        let d = details();
        Faces::parse(text, d.iter().map(|(a, b)| (a.as_str(), b.as_str())))
    }

    fn wall() -> Faces {
        read(&shipped("characters/faces.ron")).expect("faces.ron reads")
    }

    /// THE WALL IS EVERYBODY'S (2026-12-25; the operator: "I feel like if we do it right it'll feel incredibly
    /// inclusive to people"): about sixty faces, several for every place and both bodies and more than one age among
    /// them, no two alike, each place with its name in English and Chinese, every value one the look carries whole.
    /// Seen red 2026-12-25 with the brows dropped: "west_africa_1: and what they wear".
    #[test]
    fn the_shipped_wall_reads_and_every_place_has_several_faces() {
        let w = wall();
        assert!((50..=90).contains(&w.faces.len()), "{} faces", w.faces.len());
        let ids = crate::player_look::LookIds::shipped();
        for p in &w.places {
            let of: Vec<&Face> = w.faces.iter().filter(|f| f.place == *p).collect();
            let count = |g: &dyn Fn(&Face) -> &str| of.iter().map(|f| g(f)).collect::<HashSet<_>>().len();
            assert!(of.len() >= 3 && count(&|f| &f.body) == 2 && count(&|f| &f.age) >= 2, "{p}: {} faces, {} bodies, {} ages", of.len(), count(&|f| &f.body), count(&|f| &f.age));
            for lang in ["en", "zh"] {
                let words: serde_json::Value = serde_json::from_str(&shipped(&format!("i18n/{lang}.json"))).unwrap();
                assert!(words["characters"][format!("place_{p}")].as_str().is_some_and(|s| !s.is_empty()), "{lang}: characters.place_{p}");
            }
        }
        for (i, f) in w.faces.iter().enumerate() {
            let sum: f32 = w.blends.iter().map(|b| f.shape[b]).sum();
            assert!((sum - 1.0).abs() < 0.01, "{}: its blends add up to {sum}", f.id);
            assert!(w.faces[..i].iter().all(|o| o.detail != f.detail), "{} has somebody else's face", f.id);
            let a = w.mix(&[i], 0).unwrap();
            assert_eq!((&a.body_type, &a.skin_age, &a.hair_style, a.hair_color, a.eye_color), (&f.body, &f.age, &f.hair_style, three(f.hair), three(f.eyes)), "{}", f.id);
            let look = crate::player_look::PlayerLook::from_appearance(&a);
            assert_eq!(look.detail.len(), f.detail.len(), "{}: a look carries all its sliders", f.id);
            assert_eq!((&look.wear.hair, &look.wear.brows, &look.wear.skin), (&f.hair_style, &f.brows, &f.age), "{}: and what they wear", f.id);
            assert!(ids.skins.contains(&f.age), "{}: age {}", f.id, f.age);
        }
    }

    /// NOBODY IS THE DEFAULT: every face hangs on the wall once each time, and another one is first another time; who
    /// has not chosen is anybody.
    /// Seen red 2026-12-25 with the places in their own order: "3 first faces and 31 people of 39".
    #[test]
    fn the_wall_hangs_in_a_new_order_each_time() {
        let w = wall();
        let mut firsts = HashSet::new();
        let mut anybody = HashSet::new();
        for seed in 1..40 {
            let hung = w.shuffled(seed);
            let mut all: Vec<usize> = hung.iter().flat_map(|(_, f)| f.iter().copied()).collect();
            firsts.insert(all[0]);
            all.sort_unstable();
            assert!(all.into_iter().eq(0..w.faces.len()), "seed {seed}: everybody once");
            assert!(hung.iter().all(|(p, f)| f.iter().all(|&i| w.faces[i].place == *p)), "seed {seed}: under their own place");
            anybody.insert(format!("{:?}", w.anybody(seed).unwrap().detail));
        }
        assert!(firsts.len() > 15 && anybody.len() > 15, "{} first faces and {} people of 39", firsts.len(), anybody.len());
    }

    /// A MIX LIES BETWEEN ITS PARENTS, AND ITS BROTHERS AND SISTERS DIFFER: every slider, share and shade of a child is
    /// within its parents' own, the first an even half; further ones take more of one parent here and of the other there.
    /// Seen red 2026-12-25 with every child the even half: "no two alike", left: 2.
    #[test]
    fn a_mix_lies_between_its_parents_and_siblings_differ() {
        let w = wall();
        let (a, b) = (0, w.faces.len() - 1);
        let (fa, fb) = (&w.faces[a], &w.faces[b]);
        let within = |v: f32, x: f32, y: f32| v >= x.min(y) - 0.006 && v <= x.max(y) + 0.006;
        let mut seen = HashSet::new();
        for child in 0..12 {
            let m = w.mix(&[a, b], child).unwrap();
            for (k, v) in m.detail.iter().filter(|(k, _)| w.is_face(k)) {
                let of = |f: &Face| f.detail.get(k).copied().unwrap_or(0.0);
                assert!(within(*v, of(fa), of(fb)), "child {child}: {k} is {v}, beside {} and {}", of(fa), of(fb));
            }
            assert!((w.blends.iter().map(|k| m.shape[k]).sum::<f32>() - 1.0).abs() < 0.01, "child {child}: its blends add up to one");
            for c in 0..3 {
                assert!(within(m.skin_tone[c], three(fa.skin)[c], three(fb.skin)[c]), "child {child}: skin {:?}", m.skin_tone);
            }
            assert!([&fa.hair_style, &fb.hair_style].contains(&&m.hair_style) && [three(fa.eyes), three(fb.eyes)].contains(&m.eye_color), "child {child}");
            seen.insert(format!("{m:?}"));
        }
        assert_eq!(seen.len(), 12, "no two alike");
        let even = w.mix(&[a, b], 0).unwrap();
        for k in &w.blends {
            assert!((even.shape[k] - (fa.shape[k] + fb.shape[k]) / 2.0).abs() < 1.0e-4, "{k} is {}", even.shape[k]);
        }
        assert!(w.mix(&[], 3).is_none(), "nobody makes nobody");
    }

    /// SKIN, HAIR, FACE AND BODY COME EACH ON ITS OWN: what is not taken stays, to the last slider, a scar on the belly
    /// too; and one part after another makes the whole person.
    /// Seen red 2026-12-25 with the hair's colour taken with the skin: "only the skin".
    #[test]
    fn each_part_is_taken_on_its_own() {
        let w = wall();
        let mut me = w.mix(&[1], 0).unwrap();
        me.height_scale = 1.13;
        me.lashes = "none".into();
        me.detail.insert("suit_fit".into(), 0.4);
        let them = w.mix(&[w.faces.len() - 1], 0).unwrap();
        let mut to = me.clone();
        w.copy(&them, Take::NONE, &mut to);
        assert_eq!(format!("{to:?}"), format!("{me:?}"), "nothing taken, nothing changed");
        w.copy(&them, Take { skin: true, ..Take::NONE }, &mut to);
        assert_eq!((to.skin_tone, &to.skin_age), (them.skin_tone, &them.skin_age));
        assert_eq!((&to.detail, &to.shape, to.hair_color, &to.body_type), (&me.detail, &me.shape, me.hair_color, &me.body_type), "only the skin");
        w.copy(&them, Take { hair: true, ..Take::NONE }, &mut to);
        assert_eq!((&to.hair_style, to.hair_color, to.eye_color), (&them.hair_style, them.hair_color, me.eye_color));
        w.copy(&them, Take { face: true, ..Take::NONE }, &mut to);
        assert_eq!((to.eye_color, to.shape["muscle"]), (them.eye_color, me.shape["muscle"]), "the build is the body's");
        w.copy(&them, Take { body: true, ..Take::NONE }, &mut to);
        let mut whole = them.clone();
        whole.height_scale = 1.13;
        whole.lashes = "none".into();
        whole.detail.insert("suit_fit".into(), 0.4);
        assert_eq!(format!("{to:?}"), format!("{whole:?}"), "one part after another");
    }

    /// A FILE THAT COULD NOT BE WORN IS REFUSED, IN WORDS THAT NAME THE ROW.
    /// Seen red 2026-12-25 with any place allowed: the row "place: "there"" was read.
    #[test]
    fn a_bad_wall_is_refused_by_name() {
        const GOOD: &str = r#"(face: ["nose"], blends: ["x"], most: 4, uneven: 0.2, places: ["here"], faces: [
            (id: "a", place: "here", body: "female", age: "young", hair_style: "none", brows: "none", skin: (0.1, 0.1, 0.1), hair: (0.1, 0.1, 0.1), eyes: (0.1, 0.1, 0.1), shape: {"x": 1.0}, detail: {"nose_hump": 0.5}),
            (id: "b", place: "here", body: "male", age: "young", hair_style: "none", brows: "none", skin: (0.1, 0.1, 0.1), hair: (0.1, 0.1, 0.1), eyes: (0.1, 0.1, 0.1), shape: {"x": 0.5}, detail: {}),
        ])"#;
        read(GOOD).expect("a small wall reads");
        for (from, to, want) in [
            ("id: \"b\"", "id: \"a\"", "face \"a\""),
            ("id: \"b\"", "id: \"../b\"", "face \"../b\""),
            ("id: \"b\", place: \"here\"", "id: \"b\", place: \"there\"", "place \"there\""),
            ("{\"x\": 0.5}", "{\"y\": 0.5}", "face \"b\": its shape"),
            ("{\"x\": 0.5}", "{\"x\": 1.5}", "x is 1.5"),
            ("{\"nose_hump\": 0.5}", "{\"belly\": 0.5}", "belly is no slider"),
            ("{\"nose_hump\": 0.5}", "{\"nose_hump\": 3.0}", "nose_hump is 3"),
            ("face: [\"nose\"]", "face: [\"noses\"]", "\"noses\" is no group"),
        ] {
            assert_eq!(GOOD.matches(from).count(), 1, "{from} is in it once");
            let e = read(&GOOD.replace(from, to)).expect_err(to);
            assert!(e.contains(want), "{to}: {e}");
        }
    }
}
