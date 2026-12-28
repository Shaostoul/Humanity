//! WHAT COLOURS CLOTHES COME IN (`data/characters/dyes.ron`, docs/design/bodies-from-bones.md).
//!
//! An outfit's picture shows one colour, and most of MakeHuman's show the same blue shirt over the same jeans. A dye gives the
//! cloth another colour and keeps what the picture says about its light and dark: seams, wear, the weave. Whoever has not chosen
//! their clothes is dealt a dye for the top and one for the legs, the same one every time they are seen.

use serde::Deserialize;

/// What is dyed how. Colours are linear, as light is counted.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Dye {
    /// The cloth's colour; with `stripes` the dark ones'.
    pub cloth: [f32; 3],
    /// The trim's, whatever the picture has in another colour than the cloth; with `stripes` the light ones'. None leaves it.
    pub trim: Option<[f32; 3]>,
    /// The picture's own colour that the cloth's replaces; None: the garment's mean (`garments.ron`).
    pub own: Option<[f32; 3]>,
    pub stripes: bool,
    /// All of it is cloth, whatever colour a spot has: the faded knees of jeans are no trim.
    pub whole: bool,
    /// Which of the file's dyes it is: set, legs or top, place in its list.
    pub place: [u8; 3],
}

/// A colour as web pages write it, "#rrggbb", in linear light; None for "as made"; or what is wrong with it.
fn colour(text: &str) -> Result<Option<[f32; 3]>, String> {
    if text == "as made" {
        return Ok(None);
    }
    let hex = text.strip_prefix('#').filter(|h| h.len() == 6).and_then(|h| u32::from_str_radix(h, 16).ok());
    let hex = hex.ok_or_else(|| format!("\"{text}\" is no colour: write \"#rrggbb\" or \"as made\""))?;
    let linear = |byte: u32| {
        let v = (byte & 255) as f32 / 255.0;
        if v <= 0.04045 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) }
    };
    Ok(Some([linear(hex >> 16), linear(hex >> 8), linear(hex)]))
}

fn as_made() -> String {
    "as made".into()
}

/// One entry of `tops`: the cloth, or the cloth and its trim.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(untagged)]
enum Top {
    Cloth(String),
    Trimmed(String, String),
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DyeSet {
    garments: Vec<String>,
    /// The picture has stripes, dark and light, and no trim.
    #[serde(default)]
    stripes: bool,
    /// The colour the top's cloth has in the picture, where the garment's mean is another (a white shirt under blue overalls).
    #[serde(default = "as_made")]
    own: String,
    #[serde(default)]
    tops: Vec<Top>,
    /// None: the legs go with the top, as a suit's do.
    #[serde(default)]
    legs: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct DyesFile {
    under: Under,
    sets: Vec<DyeSet>,
}

/// The space suit under clothes: dark, with a little of the colour of what is worn over it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
struct Under {
    /// How light it is, linear.
    light: f32,
    /// How much of the clothes' colour it takes: 0 is grey, 1 all of it.
    tint: f32,
}

/// A set, read. A dye that is None is the picture's own colour.
#[derive(Debug, Clone, Default, PartialEq)]
struct Set {
    garments: Vec<String>,
    tops: Vec<Option<Dye>>,
    legs: Vec<Option<Dye>>,
    /// The legs are dyed as the top is.
    alike: bool,
}

/// The file, read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dyes {
    under: Under,
    sets: Vec<Set>,
}

impl Dyes {
    pub fn read(text: &str) -> Result<Self, String> {
        let file: DyesFile = crate::parse_ron(text, "data/characters/dyes.ron")?;
        if !(0.0..=1.0).contains(&file.under.light) || !(0.0..=1.0).contains(&file.under.tint) {
            return Err(format!("data/characters/dyes.ron: {:?} is not from 0 to 1", file.under));
        }
        let mut sets = Vec::new();
        for (s, set) in file.sets.into_iter().enumerate() {
            let place = |legs: bool, i: usize| -> Result<[u8; 3], String> {
                let small = |n: usize| u8::try_from(n).map_err(|_| "dyes.ron: more than 256 in one list".to_string());
                Ok([small(s)?, u8::from(legs), small(i)?])
            };
            let own = colour(&set.own)?;
            let mut tops = Vec::new();
            for (i, top) in set.tops.iter().enumerate() {
                let (cloth, trim) = match top {
                    Top::Cloth(c) => (colour(c)?, None),
                    Top::Trimmed(c, t) => (colour(c)?, colour(t)?),
                };
                let place = place(false, i)?;
                tops.push(cloth.map(|cloth| Dye { cloth, trim, own, stripes: set.stripes && trim.is_some(), whole: false, place }));
            }
            let mut legs = Vec::new();
            for (i, c) in set.legs.iter().enumerate() {
                let place = place(true, i)?;
                legs.push(colour(c)?.map(|cloth| Dye { cloth, trim: None, own: None, stripes: false, whole: true, place }));
            }
            let alike = legs.is_empty();
            if alike {
                legs = tops.iter().map(|d| d.map(|d| Dye { trim: None, own: None, stripes: false, whole: true, place: [d.place[0], 1, d.place[2]], ..d })).collect();
            }
            sets.push(Set { garments: set.garments, tops, legs, alike });
        }
        Ok(Dyes { under: file.under, sets })
    }

    /// The dye somebody (`seed`, theirs for good) wears `garment` in, its top or its legs. None: as made.
    pub fn dealt(&self, garment: &str, legs: bool, seed: u64) -> Option<Dye> {
        let set = self.sets.iter().find(|s| s.garments.iter().any(|g| g == garment))?;
        let list = if legs { &set.legs } else { &set.tops };
        let u = crate::library::stable_unit(seed, if legs && !set.alike { "dye of the legs" } else { "dye of the top" });
        list.get(((u * list.len() as f32) as usize).min(list.len().saturating_sub(1))).copied().flatten()
    }

    /// The space suit's colour under clothes of this one, for whoever has not chosen it.
    pub fn under(&self, clothes: [f32; 3]) -> [f32; 3] {
        let light = (clothes[0] * 0.2126 + clothes[1] * 0.7152 + clothes[2] * 0.0722).max(1.0e-4);
        clothes.map(|c| (self.under.light * (1.0 + (c / light - 1.0) * self.under.tint)).clamp(0.0, 1.0))
    }

    /// The garments the file names, to say which of them there are not.
    pub fn garments(&self) -> impl Iterator<Item = &str> {
        self.sets.iter().flat_map(|s| s.garments.iter().map(String::as_str))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Dyes {
        Dyes::read(&std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/dyes.ron")).expect("dyes.ron")).expect("reads")
    }

    #[test]
    fn a_colour_is_read_as_web_pages_write_it() {
        assert_eq!(colour("#ffffff"), Ok(Some([1.0; 3])));
        assert_eq!(colour("#000000"), Ok(Some([0.0; 3])));
        let [r, g, b] = colour("#bc0000").expect("a colour").expect("not as made");
        assert!((r - 0.503).abs() < 0.002 && g == 0.0 && b == 0.0, "{r}");
        assert_eq!(colour("as made"), Ok(None));
        for wrong in ["red", "#fff", "#gggggg", "ffffff", ""] {
            assert!(colour(wrong).is_err_and(|e| e.contains("#rrggbb")), "{wrong:?} is refused in plain words");
        }
    }

    /// The square does not look like a company outing: of a hundred people in the shirt that was always blue, no colour is worn by
    /// more than one in five, and warm ones, light ones and dark ones are all there. One person wears the same every time.
    #[test]
    fn people_are_dealt_many_colours_and_keep_theirs() {
        let dyes = shipped();
        let of = |seed: u64, legs: bool| dyes.dealt("male_casualsuit02", legs, seed);
        let mut worn: std::collections::HashMap<Option<[u8; 3]>, usize> = Default::default();
        let (mut warm, mut light, mut dark) = (0, 0, 0);
        for seed in 0..100 {
            let dye = of(seed, false);
            assert_eq!(dye, of(seed, false));
            *worn.entry(dye.map(|d| d.place)).or_default() += 1;
            let Some(d) = dye else { continue };
            let luma = 0.2126 * d.cloth[0] + 0.7152 * d.cloth[1] + 0.0722 * d.cloth[2];
            warm += usize::from(d.cloth[0] > 1.6 * d.cloth[2]);
            light += usize::from(luma > 0.4);
            dark += usize::from(luma < 0.05);
        }
        assert!(worn.len() >= 12 && worn.values().all(|n| *n <= 20), "{worn:?}");
        assert!(warm > 25 && light > 10 && dark > 4, "{warm} warm, {light} light, {dark} dark");
        assert!((0..100).filter(|s| of(*s, true).is_some()).count() > 40, "trousers too");
    }

    /// A suit's trousers are the colour of its jacket, on everybody.
    #[test]
    fn a_suit_is_one_colour() {
        let dyes = shipped();
        let mut dyed = 0;
        for seed in 0..60 {
            let [jacket, trousers] = [false, true].map(|legs| dyes.dealt("male_elegantsuit01", legs, seed).map(|d| d.cloth));
            assert_eq!(jacket, trousers);
            dyed += usize::from(jacket.is_some());
        }
        assert!(dyed > 30, "{dyed}");
    }

    /// The suit under clothes is dark whatever is worn over it, and has a little of its colour.
    #[test]
    fn the_suit_under_clothes_is_calm() {
        let dyes = shipped();
        for clothes in [[0.9, 0.9, 0.9], [0.7, 0.03, 0.03], [0.8, 0.6, 0.02], [0.02, 0.03, 0.2], [0.0, 0.0, 0.0]] {
            let c = dyes.under(clothes);
            assert!(c.iter().all(|x| (0.0..0.2).contains(x)), "under {clothes:?} it is {c:?}");
            let most = |of: [f32; 3]| (0..3).max_by(|&a, &b| of[a].total_cmp(&of[b])).unwrap();
            assert!(clothes[0] == clothes[2] || most(c) == most(clothes), "under {clothes:?} it is {c:?}, another colour");
        }
    }

    /// Each garment the file names is one the game has, once, and a garment the file does not name is as made.
    #[test]
    fn the_file_names_garments_there_are() {
        let text = |f: &str| std::fs::read_to_string(format!("{}/data/characters/{f}", env!("HUMANITY_REPO_ROOT"))).map_err(|e| e.to_string());
        let cuts = crate::cuts::Cuts::read(&text("cuts.ron").expect("is there")).expect("reads");
        let defs = crate::look::read_garment_defs(&text, &cuts).expect("reads");
        let dyes = shipped();
        let mut seen = std::collections::HashSet::new();
        for g in dyes.garments() {
            assert!(defs.iter().any(|d| d.id == g), "there is no garment {g}");
            assert!(seen.insert(g.to_string()), "{g} is in two sets");
        }
        assert_eq!(dyes.dealt("hair_afro", false, 3), None);
    }
}
