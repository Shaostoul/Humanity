//! What a person wears as a list of layers from the skin out (docs/design/bodies-from-bones.md, "Layers"):
//! `data/characters/layers.ron`, whose head explains every number for whoever edits it. A layer has a place
//! in the order (`data/characters/body_layers.csv`), a cut and a stack of materials with their thicknesses.
//! The space suit's cloth is one; a hard plate on one of the suit's mounts is another.
//!
//! Here in the core because three readers need the same names, as with `body_recipe`: the relay, which lets
//! a look carry only a known slider; the character page; and the animation crate, which makes the shapes
//! (`humanity_animation::layers`).

use std::collections::BTreeMap;

use serde::Deserialize;

use crate::body_recipe::Place;

/// The file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WornLayers {
    /// How high the head joint stands on the person the places below were measured on
    /// (`BodyRecipe::head_m`): the places and a plate's size are scaled by the wearer's.
    pub head_m: f32,
    pub fit: Fit,
    pub looks: BTreeMap<String, MaterialLook>,
    pub mounts: Vec<Mount>,
    pub layers: Vec<WornLayer>,
}

/// The suit's one slider, from skin-tight to standing across the body's hollows.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Fit {
    /// Its value's id in a look's details: -1 is skin-tight, 0 the usual fit, 1 the loosest.
    pub id: String,
    /// How wide a hollow the cloth stands across, metres, at the usual fit and at the loosest.
    pub usual_m: f32,
    pub loose_m: f32,
    /// How much further it stands off everywhere at the loosest, millimetres.
    pub ease_mm: f32,
}

/// What a material looks like in a layer.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MaterialLook {
    /// Linear.
    pub colour: (f32, f32, f32),
    pub roughness: f32,
    /// A finish of `data/materials/surface_finishes.ron`, or "" for none.
    pub finish: String,
}

/// A place on the suit that takes a plate, written for the left side.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Mount {
    pub id: String,
    /// The kind of mount (`data/mount_kinds.csv`): a plate fits where its item does (`data/attachments.csv`).
    pub kind: String,
    /// One on each side, the right the left's mirror image.
    pub paired: bool,
    /// The cover regions it lies over: no other part of the body lifts the plate.
    pub over: Vec<String>,
    /// The bone it is fixed to and moves with.
    pub bone: String,
    pub at: Place,
    /// Which way it looks: to the person's left, up, to the front.
    pub faces: (f32, f32, f32),
    /// Two bones when it bends round a limb: it runs along the line from the first to the second. None lies
    /// on the trunk, upright.
    pub round: Option<(String, String)>,
}

/// One layer.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct WornLayer {
    pub id: String,
    /// Its place from the skin out: a row of `data/characters/body_layers.csv`.
    pub order: String,
    pub cut: Cut,
    /// What it is made of, from the inside out.
    pub stack: Vec<Ply>,
}

/// How a layer is shaped.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Cut {
    /// The body's own surface moved outward.
    Close,
    /// A stiff plate, bent once to lie over what is under it.
    Rigid {
        /// The mounts it goes on.
        mounts: Vec<String>,
        w_m: f32,
        h_m: f32,
        /// Its outline seen from outside, counter-clockwise from the top left, in halves of its size.
        outline: Vec<(f32, f32)>,
        /// How far its corners are rounded, metres.
        corner_m: f32,
    },
}

/// One material of a layer.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Ply {
    /// A row of `data/materials.csv`, with a look above.
    pub material: String,
    pub mm: f32,
    /// How far its edge stands back from the layer's outline, millimetres.
    #[serde(default)]
    pub back_mm: f32,
}

impl WornLayers {
    /// Read the file, refusing what the game could not draw, with words that name the row.
    pub fn parse(text: &str) -> Result<Self, String> {
        let w: WornLayers = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(w.head_m.is_finite() && w.head_m > 0.0) {
            return Err(format!("head_m is {}, not a height above 0", w.head_m));
        }
        if crate::player_look::clean_shape_id(&w.fit.id) != w.fit.id {
            return Err(format!("fit: {:?} is not an id a look can carry", w.fit.id));
        }
        if !(0.0..=1.0).contains(&w.fit.usual_m) || !(w.fit.usual_m..=5.0).contains(&w.fit.loose_m) || !(0.0..=30.0).contains(&w.fit.ease_mm) {
            return Err("fit: usual_m is 0 to 1, loose_m from there to 5, ease_mm 0 to 30".into());
        }
        let mut seen = std::collections::HashSet::new();
        for m in &w.mounts {
            if !seen.insert(m.id.as_str()) {
                return Err(format!("mount {} is listed twice", m.id));
            }
            let numbers = [m.at.at, m.at.off.0, m.at.off.1, m.at.off.2, m.faces.0, m.faces.1, m.faces.2];
            if numbers.iter().any(|x| !x.is_finite()) || [m.faces.0, m.faces.1, m.faces.2].iter().all(|x| x.abs() < 1.0e-3) {
                return Err(format!("mount {}: its place must be numbers, and it must face somewhere", m.id));
            }
            if m.over.is_empty() {
                return Err(format!("mount {} lies over no region", m.id));
            }
        }
        let mut seen = std::collections::HashSet::new();
        for l in &w.layers {
            if !seen.insert(l.id.as_str()) {
                return Err(format!("layer {} is listed twice", l.id));
            }
            if l.stack.is_empty() {
                return Err(format!("layer {} is made of nothing", l.id));
            }
            for p in &l.stack {
                if !w.looks.contains_key(&p.material) {
                    return Err(format!("layer {}: looks has no {:?}", l.id, p.material));
                }
                if !(p.mm > 0.0 && p.mm <= 100.0) || !(0.0..=200.0).contains(&p.back_mm) {
                    return Err(format!("layer {}: {} is {} mm thick and {} mm back; above 0 to 100, and 0 to 200", l.id, p.material, p.mm, p.back_mm));
                }
            }
            if let Cut::Rigid { mounts, w_m, h_m, outline, corner_m } = &l.cut {
                if let Some(m) = mounts.iter().find(|m| w.mount(m).is_none()) {
                    return Err(format!("layer {}: {m:?} is not one of the mounts", l.id));
                }
                if !(0.01..=1.0).contains(w_m) || !(0.01..=1.0).contains(h_m) || !(0.0..=0.5).contains(corner_m) {
                    return Err(format!("layer {}: w_m and h_m are 0.01 to 1 metre, corner_m 0 to 0.5", l.id));
                }
                // Twice the area: counter-clockwise is above 0.
                let area: f32 = (0..outline.len()).map(|i| (outline[i], outline[(i + 1) % outline.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
                if outline.len() < 3 || !(area > 0.1) {
                    return Err(format!("layer {}: its outline needs three corners or more, counter-clockwise", l.id));
                }
            }
        }
        Ok(w)
    }

    pub fn mount(&self, id: &str) -> Option<usize> {
        self.mounts.iter().position(|m| m.id == id)
    }

    /// A layer that is stiff and goes on this mount.
    pub fn plate(&self, mount: &str, id: &str) -> Option<usize> {
        self.layers.iter().position(|l| l.id == id && matches!(&l.cut, Cut::Rigid { mounts, .. } if mounts.iter().any(|m| m == mount)))
    }

    /// How thick a layer is, metres.
    pub fn thick_m(&self, id: &str) -> Option<f32> {
        self.layers.iter().find(|l| l.id == id).map(|l| l.stack.iter().map(|p| p.mm).sum::<f32>() / 1000.0)
    }

    /// The suit at a fit, -1 to 1: how wide a hollow it stands across and how much further it stands off, metres.
    pub fn fit_at(&self, v: f32) -> (f32, f32) {
        let v = if v.is_finite() { v.clamp(-1.0, 1.0) } else { 0.0 };
        if v <= 0.0 {
            (self.fit.usual_m * (1.0 + v), 0.0)
        } else {
            (self.fit.usual_m + (self.fit.loose_m - self.fit.usual_m) * v, self.fit.ease_mm / 1000.0 * v)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LAYERS: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/layers.ron"));

    fn rows(text: &str) -> Vec<Vec<String>> {
        csv::ReaderBuilder::new().comment(Some(b'#')).flexible(true).from_reader(text.as_bytes()).records().flatten().map(|r| r.iter().map(str::to_string).collect()).collect()
    }

    /// EVERY NAME IN THE SHIPPED LAYERS IS ONE THE OTHER FILES KNOW: the materials, the order, the mounts'
    /// kinds, and each plate an item that `attachments.csv` fits on a mount of that kind; and each has a
    /// piece of clothing to choose it by.
    /// Seen red 2026-12-25 with another kind of mount named: "mount collar: armor_ring_mount is not in
    /// mount_kinds.csv".
    #[test]
    fn the_shipped_layers_name_real_materials_mounts_and_items() {
        let w = WornLayers::parse(LAYERS).expect("layers.ron reads");
        let ids = |text: &str| rows(text).into_iter().map(|r| r[0].clone()).collect::<std::collections::HashSet<_>>();
        let materials = ids(crate::embedded_data::MATERIALS_CSV);
        let kinds = ids(crate::embedded_data::MOUNT_KINDS_CSV);
        let orders = ids(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/body_layers.csv")));
        let fits: BTreeMap<String, String> = rows(crate::embedded_data::ATTACHMENTS_CSV).into_iter().map(|r| (r[0].clone(), r[2].clone())).collect();
        let clothes = rows(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/cosmetics/cosmetics.csv")));
        for m in &w.mounts {
            assert!(kinds.contains(&m.kind), "mount {}: {} is not in mount_kinds.csv", m.id, m.kind);
        }
        let mut plates = 0;
        for l in &w.layers {
            assert!(orders.contains(&l.order), "layer {}: {} is not in body_layers.csv", l.id, l.order);
            for p in &l.stack {
                assert!(materials.contains(&p.material), "layer {}: {} is not in materials.csv", l.id, p.material);
            }
            if let Cut::Rigid { mounts, .. } = &l.cut {
                plates += 1;
                let of = fits.get(&l.id).unwrap_or_else(|| panic!("layer {} is not an item of attachments.csv", l.id));
                for m in mounts {
                    let kind = &w.mounts[w.mount(m).unwrap()].kind;
                    assert!(of.split('|').any(|f| f.split(':').next() == Some(kind)), "layer {} goes on {m}, a {kind}, but attachments.csv fits it on {of}", l.id);
                    assert!(clothes.iter().any(|c| c.get(2) == Some(m) && c.get(7) == Some(&l.id)), "cosmetics.csv has no way to wear {} on {m}", l.id);
                }
            }
        }
        assert!(plates >= 5, "a handful of plates, not {plates}");
    }

    /// A file the game could not draw is refused by the row's name.
    /// Seen red 2026-12-25 with a mount allowed twice: "mount front_plate is listed twice" was not said.
    #[test]
    fn a_bad_layer_is_refused_by_name() {
        for (from, to, says) in [
            ("head_m: 1.58", "head_m: 0.0", "head_m is 0"),
            ("id: \"back_plate\"", "id: \"front_plate\"", "mount front_plate is listed twice"),
            ("mm: 0.5", "mm: 0.0", "layer skinsuit: silk is 0 mm"),
            ("material: \"silk\"", "material: \"mithril\"", "looks has no \"mithril\""),
            ("corner_m: 0.03", "corner_m: 3.0", "corner_m 0 to 0.5"),
            ("mounts: [\"side_plates\"]", "mounts: [\"tail\"]", "\"tail\" is not one of the mounts"),
            ("usual_m: 0.35", "usual_m: 3.5", "fit: usual_m"),
        ] {
            assert!(LAYERS.contains(from), "{from} is in the file");
            let e = WornLayers::parse(&LAYERS.replace(from, to)).expect_err(says);
            assert!(e.contains(says), "{says:?} is not in {e:?}");
        }
        // An outline the wrong way round would be drawn inside out.
        let mut w: WornLayers = ron::from_str(LAYERS).unwrap();
        assert_eq!(w.fit_at(-1.0), (0.0, 0.0), "skin-tight stands across nothing");
        assert_eq!(w.fit_at(0.0), (w.fit.usual_m, 0.0));
        assert_eq!(w.fit_at(9.0), (w.fit.loose_m, w.fit.ease_mm / 1000.0));
        for l in &mut w.layers {
            if let Cut::Rigid { outline, .. } = &mut l.cut {
                let area: f32 = (0..outline.len()).map(|i| (outline[i], outline[(i + 1) % outline.len()])).map(|(a, b)| a.0 * b.1 - b.0 * a.1).sum();
                assert!(area > 0.0, "{} is counter-clockwise", l.id);
            }
        }
    }
}
