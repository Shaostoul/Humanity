//! Cosmetic outfit catalog (v0.442): craftable/tradeable clothing items that tint the
//! avatar's body slots. Pure data; loaded from `data/cosmetics/cosmetics.csv`. Slots are
//! the ids in data/inventory/equipment_slots.json (head/chest/legs/feet/hands/back).
//!
//! A cosmetic is structurally an ITEM (it has an id, flows through inventory/market), so
//! there is no store code path; the wardrobe is an inventory FILTER on slot-tagged items.
//! For now a cosmetic just carries a tint color (the blockman avatar is untextured); when a
//! skinned mesh lands, a `model` column gets added and the slot renders the gltf instead.

use std::path::Path;

/// One cosmetic clothing item.
#[derive(Debug, Clone)]
pub struct Cosmetic {
    pub id: String,
    pub name: String,
    /// Equipment slot id (head/chest/legs/feet/hands/back).
    pub slot: String,
    /// Linear RGB tint applied to the avatar's slot part.
    pub color: [f32; 3],
    pub description: String,
    /// The garment drawn for it (2026-11-09, "the look": an id of `data/characters/garments.ron`,
    /// a MakeHuman garment fitted to each person's own shaped body; `<id>:top` or `<id>:legs` for that
    /// half of an outfit, dyed in `color`; one for each body with a `/` between), or None to tint the
    /// body's painted region as before.
    pub model: Option<String>,
    /// The body's cover regions it hides where its garment lies over them (the regions'
    /// names, `makehuman_base.bin`; docs/design/character-animation.md 2.4), so skin never pokes
    /// through. The garment's own row in garments.ron carries the same list; this column says it
    /// where the catalog is read.
    pub covers: Vec<String>,
}

/// Load the cosmetic catalog from `data/cosmetics/cosmetics.csv`. Returns empty on a
/// missing/invalid file (the wardrobe just shows nothing).
pub fn load_cosmetics(data_dir: &Path) -> Vec<Cosmetic> {
    let path = data_dir.join("cosmetics").join("cosmetics.csv");
    let text = match std::fs::read_to_string(&path) {
        Ok(t) => crate::data_words::text("cosmetics/cosmetics.csv", t),
        Err(_) => return Vec::new(),
    };
    let mut out = Vec::new();
    // A row at a time as the csv crate reads it: a name in another language stands in quotes.
    for f in csv::ReaderBuilder::new().flexible(true).from_reader(text.as_bytes()).records().flatten() {
        if f.len() < 7 {
            continue;
        }
        let parse = |s: &str| s.trim().parse::<f32>().unwrap_or(0.5);
        // `model` and `covers` (2026-11-09): optional trailing columns; `covers` is
        // semicolon-separated.
        let model = f.get(7).map(|s| s.trim()).filter(|s| !s.is_empty()).map(str::to_string);
        let covers = f.get(8).map_or_else(Vec::new, |s| s.split(';').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect());
        out.push(Cosmetic {
            id: f[0].trim().to_string(),
            name: f[1].trim().to_string(),
            slot: f[2].trim().to_string(),
            color: [parse(&f[3]), parse(&f[4]), parse(&f[5])],
            description: f[6].trim().to_string(),
            model,
            covers,
        });
    }
    out
}

/// The id that says NOTHING is worn in a place. A place no id is named for wears the default of its wearer's kind (a player's top
/// and shoes, data/characters/characters.ron), so a wardrobe's None names this. The operator, 2026-12-29, with None pressed for the
/// top, the legs and the feet and still in a T-shirt, shorts and shoes: "so the base outfit is the shorts, tshirt, and onepiece
/// suit underneath?"
pub const NOTHING: &str = "none";

/// Is `id` a look, which costs nothing and goes wherever its wearer goes? Anything else that is worn or held is a thing.
pub fn is_look(id: &str) -> bool {
    id == NOTHING || look_colour(id).is_some()
}

/// The slot of the space suit's colour under everything else (`data/cosmetics/cosmetics.csv`).
pub const UNDERSUIT: &str = "undersuit";

/// What a wardrobe offers, (id, name, slot): the looks with a shape to put on (`model`), and the
/// space suit's colours, which are colours. A piece of clothing with a colour and no shape only
/// paints the body: the operator, 2026-12-29, on bare brown feet: "work boots shows bare feet". Such
/// a row stays in the file until its shape is made, and is offered from then on.
pub fn offered(looks: &[Cosmetic]) -> Vec<(String, String, String)> {
    looks.iter().filter(|c| c.model.is_some() || c.slot == UNDERSUIT).map(|c| (c.id.clone(), c.name.clone(), c.slot.clone())).collect()
}

/// The colour of a look, by its id.
pub fn look_colour(id: &str) -> Option<[f32; 3]> {
    static LOOKS: std::sync::LazyLock<std::collections::HashMap<String, [f32; 3]>> =
        std::sync::LazyLock::new(|| load_cosmetics(&crate::storage::data_dir()).into_iter().map(|c| (c.id, c.color)).collect());
    LOOKS.get(id).copied()
}

/// The colour its cloth is dyed for a look that is an outfit's top or trousers by themselves (`model` names one with a `:`): a red
/// T-shirt and a green one are one shape. None for what is worn as it was made.
pub fn piece_colour(id: &str) -> Option<[f32; 3]> {
    static PIECES: std::sync::LazyLock<std::collections::HashMap<String, [f32; 3]>> = std::sync::LazyLock::new(|| {
        load_cosmetics(&crate::storage::data_dir()).into_iter().filter(|c| c.model.as_ref().is_some_and(|m| m.contains(':'))).map(|c| (c.id, c.color)).collect()
    });
    PIECES.get(id).copied()
}

/// Put the looks of `other` on `outfit` in the place of its own. Every thing that is worn or held stays as it is, and none of
/// `other`'s comes: a look goes from one world into another, and a thing stays in the one it is in.
pub fn change_looks(outfit: &mut crate::ecs::components::Outfit, other: &crate::ecs::components::Outfit) {
    let old: Vec<String> = outfit.equipped.iter().filter(|(_, id)| is_look(id)).map(|(slot, _)| slot.clone()).collect();
    for slot in old {
        outfit.take_off(&slot);
    }
    for (slot, id) in other.equipped.iter().filter(|(_, id)| is_look(id)) {
        outfit.equipped.entry(slot.clone()).or_insert_with(|| id.clone());
    }
}

/// Looks that belong together, put on with one press: a row of `data/cosmetics/sets.csv`.
#[derive(Debug, Clone, PartialEq)]
pub struct LookSet {
    /// Its name is the words `characters.set_<id>`.
    pub id: String,
    /// The look in each slot it is about; an empty one leaves that slot bare.
    pub looks: Vec<(String, String)>,
}

/// The sets of `data/cosmetics/sets.csv`; none when the file is missing.
pub fn load_sets(data_dir: &Path) -> Vec<LookSet> {
    let Ok(text) = std::fs::read_to_string(data_dir.join("cosmetics").join("sets.csv")) else { return Vec::new() };
    let rows = csv::ReaderBuilder::new().flexible(true).from_reader(text.as_bytes()).records().flatten().collect::<Vec<_>>();
    rows.iter()
        .filter_map(|r| {
            let looks = r.get(1)?.split(';').filter_map(|s| s.split_once('=')).map(|(slot, id)| (slot.trim().to_string(), id.trim().to_string())).collect();
            Some(LookSet { id: r.get(0)?.trim().to_string(), looks })
        })
        .collect()
}

impl LookSet {
    /// Is all of it worn, and nothing where it says nothing is?
    pub fn is_on(&self, outfit: &crate::ecs::components::Outfit) -> bool {
        self.looks.iter().all(|(slot, id)| outfit.equipped.get(slot).map_or("", String::as_str) == if id.is_empty() { NOTHING } else { id.as_str() })
    }

    /// Put it on. A thing that is worn, no look, stays where it is.
    pub fn put_on(&self, outfit: &mut crate::ecs::components::Outfit) {
        for (slot, id) in &self.looks {
            if outfit.equipped.get(slot).is_some_and(|worn| !is_look(worn)) {
                continue;
            }
            let id = if id.is_empty() { NOTHING } else { id.as_str() };
            outfit.put_on(slot, id.to_string(), 0, 0);
        }
    }
}

/// Resolved per-slot tint colors for the avatar, from an equipped outfit. `None` = use the
/// default body color for that slot.
#[derive(Debug, Clone, Default)]
pub struct OutfitColors {
    pub head: Option<[f32; 3]>,
    pub chest: Option<[f32; 3]>,
    pub legs: Option<[f32; 3]>,
    pub feet: Option<[f32; 3]>,
    pub hands: Option<[f32; 3]>,
    pub back: Option<[f32; 3]>,
}

/// Resolve the equipped outfit's cosmetic ids into per-slot colors via the catalog.
pub fn resolve_outfit_colors(
    outfit: &crate::ecs::components::Outfit,
    cosmetics: &[Cosmetic],
) -> OutfitColors {
    let color_of = |slot: &str| -> Option<[f32; 3]> {
        let id = outfit.equipped.get(slot)?;
        cosmetics.iter().find(|c| &c.id == id).map(|c| c.color)
    };
    OutfitColors {
        head: color_of("head"),
        chest: color_of("chest"),
        legs: color_of("legs"),
        feet: color_of("feet"),
        hands: color_of("hands"),
        back: color_of("back"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outfit(all: &[(&str, &str)]) -> crate::ecs::components::Outfit {
        let mut o = crate::ecs::components::Outfit::default();
        all.iter().for_each(|(slot, id)| o.put_on(slot, id.to_string(), 5, 1));
        o
    }

    /// Seen red on 2026-12-29's file with every row offered: "work_boots is only a colour".
    #[test]
    fn the_wardrobe_offers_only_what_can_be_put_on() {
        let all = load_cosmetics(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"));
        let offered = offered(&all);
        for (id, _, slot) in &offered {
            let look = all.iter().find(|c| c.id == *id).unwrap();
            assert!(look.model.is_some() || slot == UNDERSUIT, "{id} is only a colour");
        }
        for slot in ["chest", "feet", "hands", "head", UNDERSUIT] {
            assert!(offered.iter().any(|(_, _, s)| s == slot), "the wardrobe still has something for the {slot}");
        }
        assert!(!offered.iter().any(|(id, _, _)| id == "work_boots") || all.iter().any(|c| c.id == "work_boots" && c.model.is_some()), "boots with no shape are not offered");
    }

    /// EVERY SET IS WHOLE (2026-12-28): each look in it is in the catalog, in that slot, and its name is written; put on, it is on, and a
    /// thing that is worn stays: a hammer in the hand, a real helmet on the head.
    #[test]
    fn a_set_goes_on_with_one_press_and_leaves_things_alone() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let (all, sets) = (load_cosmetics(&data), load_sets(&data));
        let words = std::fs::read_to_string(data.join("i18n/en.json")).expect("the words");
        let sealed = sets.iter().find(|s| s.id == "sealed_suit").expect("the sealed suit");
        for s in &sets {
            assert!(words.contains(&format!("\"set_{}\"", s.id)), "{} has no name", s.id);
            for (slot, id) in s.looks.iter().filter(|(_, id)| !id.is_empty()) {
                assert!(all.iter().any(|c| c.id == *id && c.slot == *slot), "{}: {id} is no look for {slot}", s.id);
            }
        }
        let mut worn = outfit(&[("grip_r", "hammer_0"), ("chest", "red_tee"), ("feet", "sneakers")]);
        assert!(!sealed.is_on(&worn));
        sealed.put_on(&mut worn);
        assert!(sealed.is_on(&worn), "{:?}", worn.equipped);
        assert_eq!(worn.equipped.get("grip_r").map(String::as_str), Some("hammer_0"));
        let mut thing = outfit(&[("head", "helmet_hard_0")]);
        sealed.put_on(&mut thing);
        assert_eq!(thing.equipped.get("head").map(String::as_str), Some("helmet_hard_0"));
    }

    /// A LOOK GOES ALONG AND A THING STAYS: what one wears or holds is not taken by the look of another world, and none of the
    /// things of that world come with it.
    #[test]
    fn a_look_goes_along_and_a_thing_stays() {
        assert!(is_look("work_jacket") && !is_look("hammer_0") && !is_look("no_such_thing"));
        let mut here = outfit(&[("grip_r", "hammer_0"), ("chest", "work_jacket"), ("head", "helmet_hard_0")]);
        change_looks(&mut here, &outfit(&[("grip_r", "chef_knife_0"), ("grip_l", "rope_0"), ("chest", "red_tee"), ("head", "red_tee")]));
        let mut worn: Vec<(&str, &str)> = here.equipped.iter().map(|(s, id)| (s.as_str(), id.as_str())).collect();
        worn.sort();
        assert_eq!(worn, [("chest", "red_tee"), ("grip_r", "hammer_0"), ("head", "helmet_hard_0")]);
        assert_eq!((here.worn.get("grip_r"), here.worn.get("chest")), (Some(&(5, 1)), None));
    }

    #[test]
    fn loads_and_resolves() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let cos = load_cosmetics(&dir);
        assert!(cos.len() >= 5, "cosmetics.csv parses, got {}", cos.len());
        assert!(cos.iter().any(|c| c.slot == "chest"), "has a chest cosmetic");
        let mut o = crate::ecs::components::Outfit::default();
        o.equipped.insert("chest".to_string(), "red_tee".to_string());
        let rc = resolve_outfit_colors(&o, &cos);
        assert!(rc.chest.is_some(), "red_tee resolves a chest color");
        assert!(rc.legs.is_none(), "no legs cosmetic equipped");
    }
}
