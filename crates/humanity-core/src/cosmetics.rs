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
    /// a MakeHuman garment fitted to each person's own shaped body), or None to tint the body's
    /// painted region as before.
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
