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

/// A linear colour as the eye tells colours apart (CIE Lab, white as of daylight), its lightness halved: sun and shade change how light a
/// cloth and a skin are, and less which colour they are. The textile trade counts lightness so too (CMC 2:1).
fn to_the_eye([r, g, b]: [f32; 3]) -> [f32; 3] {
    let f = |t: f32| if t > 0.008_856 { t.cbrt() } else { 7.787 * t + 16.0 / 116.0 };
    let (x, y, z) = (f((0.4124 * r + 0.3576 * g + 0.1805 * b) / 0.9505), f(0.2126 * r + 0.7152 * g + 0.0722 * b), f((0.0193 * r + 0.1192 * g + 0.9505 * b) / 1.089));
    [(116.0 * y - 16.0) / 2.0, 500.0 * (x - y), 200.0 * (y - z)]
}

/// Is a cloth of this color, in light, clearly another thing than the skin of who wears it?
pub fn clear_of_skin(cloth: [f32; 3], skin: [f32; 3]) -> bool {
    apart(to_the_eye(cloth), to_the_eye(skin)) >= CLEAR
}

/// As the lists of dyes have it (data/characters/dyes.ron, `apart_from_skin`).
const CLEAR: f32 = 16.0;

fn apart(a: [f32; 3], b: [f32; 3]) -> f32 {
    glam::Vec3::from(a).distance(glam::Vec3::from(b))
}

/// What one entry of a list may be taken for skin by, as the eye tells colours apart: the cloth, and the whole of its stripes from afar or
/// the shirt under it (the cloth again where there is none). None: as made.
type Seen = Option<[[f32; 3]; 2]>;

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
    /// The trim is a whole shirt, under overalls: it is kept apart from its wearer's skin as the cloth is.
    #[serde(default)]
    trim_is_a_shirt: bool,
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
    apart_from_skin: f32,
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
    /// How each garment as made is seen, its top and its legs. None: a hat or a shoe, which nobody takes for skin.
    made: Vec<Option<[[f32; 3]; 2]>>,
    /// How the entries of `tops` and of `legs` are seen.
    seen: [Vec<Seen>; 2],
    tops: Vec<Option<Dye>>,
    legs: Vec<Option<Dye>>,
    /// The legs are dyed as the top is.
    alike: bool,
}

/// The file, read.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Dyes {
    under: Under,
    /// How far a cloth's colour is from its wearer's skin at least (`to_the_eye`).
    apart_from_skin: f32,
    sets: Vec<Set>,
}

impl Set {
    /// How far entry `i` is from a skin (`to_the_eye`), on garment `g`; where legs and top are alike, whichever of the two is nearer, so that
    /// both take the same.
    fn from_skin(&self, g: usize, legs: bool, i: usize, skin: [f32; 3]) -> f32 {
        let Some(made) = self.made[g] else { return f32::INFINITY };
        let part = |k: usize| self.seen[k][i].unwrap_or([made[k]; 2]).into_iter().map(|c| apart(c, skin)).fold(f32::INFINITY, f32::min);
        if self.alike { part(0).min(part(1)) } else { part(usize::from(legs)) }
    }
}

impl Dyes {
    /// `made`: the colour of a garment's top and of its legs in its own picture, for what covers chest or legs; None for a hat and for shoes.
    pub fn read(text: &str, made: &dyn Fn(&str) -> Option<[[f32; 3]; 2]>) -> Result<Self, String> {
        let file: DyesFile = crate::parse_ron(text, "data/characters/dyes.ron")?;
        if !(0.0..=1.0).contains(&file.under.light) || !(0.0..=1.0).contains(&file.under.tint) {
            return Err(format!("data/characters/dyes.ron: {:?} is not from 0 to 1", file.under));
        }
        if !(0.0..=30.0).contains(&file.apart_from_skin) {
            return Err(format!("data/characters/dyes.ron: apart_from_skin is {}, and goes from 0 to 30", file.apart_from_skin));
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
            let seen = [&tops, &legs].map(|list| {
                let of = |d: &Dye| {
                    let with = d.trim.map_or(d.cloth, |t| if d.stripes { ((glam::Vec3::from(d.cloth) + glam::Vec3::from(t)) / 2.0).into() } else if set.trim_is_a_shirt { t } else { d.cloth });
                    [d.cloth, with].map(to_the_eye)
                };
                list.iter().map(|d| d.as_ref().map(of)).collect()
            });
            let made = set.garments.iter().map(|g| made(g).map(|colours| colours.map(to_the_eye))).collect();
            sets.push(Set { garments: set.garments, made, seen, tops, legs, alike });
        }
        Ok(Dyes { under: file.under, apart_from_skin: file.apart_from_skin, sets })
    }

    /// The dye somebody (`seed`, theirs for good) wears `garment` in, its top or its legs. None: as made.
    ///
    /// No cloth is so near to the colour of its wearer's `skin` (linear) that it could be taken for it (2027-01-01: a woman in a tan skirt
    /// looked undressed from behind). A dye that is too near is drawn again, so whoever's dye is well apart keeps it, and the others
    /// are spread over all that are.
    pub fn dealt(&self, garment: &str, legs: bool, seed: u64, skin: [f32; 3]) -> Option<Dye> {
        let (set, g) = self.sets.iter().find_map(|s| Some((s, s.garments.iter().position(|g| g == garment)?)))?;
        let list = if legs { &set.legs } else { &set.tops };
        let last = list.len().checked_sub(1)?;
        let (what, skin) = (if legs && !set.alike { "dye of the legs" } else { "dye of the top" }, to_the_eye(skin));
        let mut best = (f32::NEG_INFINITY, 0);
        // (Two of eight are apart in the shortest list: after 24 draws one of a thousand people has none, and takes the furthest they drew.)
        for again in 0..24 {
            let i = ((crate::library::stable_unit(seed.wrapping_add(again * 0x5bd1_e995), what) * list.len() as f32) as usize).min(last);
            let far = set.from_skin(g, legs, i, skin);
            if far > best.0 {
                best = (far, i);
            }
            if far >= self.apart_from_skin {
                break;
            }
        }
        list[best.1]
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
        let defs = garments();
        let made = |id: &str| defs.iter().find(|d| d.id == id).and_then(crate::look::GarmentDef::colours_over_skin);
        Dyes::read(&text("dyes.ron").expect("is there"), &made).expect("reads")
    }

    fn text(file: &str) -> Result<String, String> {
        std::fs::read_to_string(format!("{}/data/characters/{file}", env!("HUMANITY_REPO_ROOT"))).map_err(|e| e.to_string())
    }

    fn garments() -> Vec<crate::look::GarmentDef> {
        let cuts = crate::cuts::Cuts::read(&text("cuts.ron").expect("is there")).expect("reads");
        crate::look::read_garment_defs(&text, &cuts).expect("reads")
    }

    /// A skin in the middle of those people have.
    const SKIN: [f32; 3] = [0.358, 0.200, 0.140];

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
        let of = |seed: u64, legs: bool| dyes.dealt("male_casualsuit02", legs, seed, SKIN);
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

    /// NOBODY'S CLOTHES LOOK LIKE THEIR OWN SKIN (2027-01-01: a woman in a tan skirt looked undressed from behind): every outfit that somebody
    /// is dealt, its top and its legs, on every skin there is among them, two hundred people of each. Dyed or as made the cloth is
    /// `apart_from_skin` from their skin, and so is what stripes are from afar and the shirt under overalls; and nobody is left with one
    /// colour: each skin has three tops or more of each outfit and two trousers. Without the rule one in six is nearer.
    #[test]
    fn nobody_wears_the_colour_of_their_skin() {
        let (defs, dyes) = (garments(), shipped());
        let free = Dyes { apart_from_skin: 0.0, ..dyes.clone() };
        let people = crate::CharactersDef::parse(&text("characters.ron").expect("is there")).expect("reads");
        let bytes = |c: [f32; 3]| c.map(f32::to_bits);
        let (mut outfits, mut skins) = (std::collections::BTreeSet::new(), std::collections::BTreeMap::new());
        for (_, w) in people.wearers.iter().filter(|(id, _)| *id != "player") {
            outfits.extend(w.dress.values().filter_map(|d| d.outfit.get("chest")).flatten().filter_map(|id| id.strip_prefix("mh_")));
            skins.extend(w.complexions.values().flatten().map(|c| c.skin).chain([w.skin]).map(|c| (bytes(c), c)));
        }
        assert!(outfits.len() >= 10 && skins.len() >= 14, "{outfits:?}, {} skins", skins.len());
        // How far what is seen of a dye is from a skin: the cloth, and what it is beside its trim.
        let far = |d: Option<Dye>, made: [f32; 3], shirt: bool, skin: [f32; 3]| {
            let Some(d) = d else { return apart(to_the_eye(made), to_the_eye(skin)) };
            let mut seen = vec![d.cloth];
            if let Some(t) = d.trim.filter(|_| d.stripes || shirt) {
                seen.push(if d.stripes { [0, 1, 2].map(|k| (d.cloth[k] + t[k]) / 2.0) } else { t });
            }
            seen.into_iter().map(|c| apart(to_the_eye(c), to_the_eye(skin))).fold(f32::INFINITY, f32::min)
        };
        let (mut asked, mut near, mut wrong) = (0, 0, Vec::new());
        for id in &outfits {
            let made = defs.iter().find(|d| d.id == **id).and_then(crate::look::GarmentDef::colours_over_skin).unwrap_or_else(|| panic!("{id} is clothes"));
            let in_a_set = dyes.garments().any(|g| g == *id);
            for skin in skins.values() {
                for legs in [false, true] {
                    let mut worn = std::collections::BTreeSet::new();
                    for seed in 0..200 {
                        let d = dyes.dealt(id, legs, seed, *skin);
                        let is = far(d, made[usize::from(legs)], *id == "male_worksuit01", *skin);
                        worn.insert(d.map(|d| d.place));
                        asked += 1;
                        near += usize::from(far(free.dealt(id, legs, seed, *skin), made[usize::from(legs)], *id == "male_worksuit01", *skin) < dyes.apart_from_skin);
                        if is < dyes.apart_from_skin {
                            wrong.push(format!("{id}, legs {legs}, {:?} on {skin:?}: {is:.1}", d.map(|d| d.place)));
                        }
                    }
                    assert!(!in_a_set || worn.len() >= if legs { 2 } else { 3 }, "{id}, legs {legs}, on {skin:?}: only {worn:?}");
                }
            }
        }
        wrong.sort();
        wrong.dedup();
        eprintln!("{near} of {asked} would be nearer than {} without the rule", dyes.apart_from_skin);
        assert!(wrong.is_empty(), "{} are too near the skin: {:#?}", wrong.len(), &wrong[..wrong.len().min(12)]);
        assert!(near * 10 > asked, "{near} of {asked}");
    }

    /// A suit's trousers are the colour of its jacket, on everybody.
    #[test]
    fn a_suit_is_one_colour() {
        let dyes = shipped();
        let mut dyed = 0;
        for seed in 0..60 {
            let [jacket, trousers] = [false, true].map(|legs| dyes.dealt("male_elegantsuit01", legs, seed, SKIN).map(|d| d.cloth));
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
        let (defs, dyes) = (garments(), shipped());
        let mut seen = std::collections::HashSet::new();
        for g in dyes.garments() {
            assert!(defs.iter().any(|d| d.id == g), "there is no garment {g}");
            assert!(seen.insert(g.to_string()), "{g} is in two sets");
        }
        assert_eq!(dyes.dealt("hair_afro", false, 3, SKIN), None);
    }
}
