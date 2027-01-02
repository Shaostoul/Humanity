//! A body as bones and muscles (docs/design/bodies-from-bones.md): the text file that says where each
//! muscle lies on the bones and how the skin above it moves when it grows. People's is
//! `data/characters/recipes/person.ron`, whose head explains every number for whoever edits it.
//!
//! Here in the core because three readers need the same names: the relay, which lets a look carry only
//! known muscles (`player_look::LookIds`); the character page, which draws their sliders; and the
//! animation crate, which moves the skin (`humanity_animation::muscles`).

use serde::Deserialize;

/// A recipe file.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BodyRecipe {
    pub id: String,
    /// The bones: a skeleton of `data/characters/skeletons/`.
    pub skeleton: String,
    /// How high the head joint stands on the person the metres below were measured on: a body whose
    /// head stands elsewhere has them scaled by the ratio.
    pub head_m: f32,
    pub muscles: Vec<MuscleDef>,
    /// The bones that show through the skin where it is bare.
    #[serde(default)]
    pub bones: Vec<BoneLine>,
}

/// A bone close under the skin, written for the left side (the right mirrors it): skin stands out over a line.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct BoneLine {
    pub id: String,
    /// The places it runs through, just under the skin.
    pub along: Vec<Place>,
    /// Half the ridge's width, and how far it stands out, metres.
    pub wide: f32,
    pub out: f32,
    /// The hollow on its upper side: how deep, metres; and where along the bone it is deepest and how far it reaches (shares of the bone).
    pub above: f32,
    pub hollow: (f32, f32),
    /// The shallow one on its lower side, metres.
    pub below: f32,
    /// Over what share of the bone it comes up at its first end, and goes down at its last.
    pub ends: (f32, f32),
    /// How far behind the skin it may lie, metres: farther in it does not show.
    pub deep: f32,
    /// How much of it shows on the thinnest person and on the heaviest: 1 is as on everybody between.
    pub thin: f32,
    pub heavy: f32,
}

/// One muscle, written for the left side (the right mirrors it).
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct MuscleDef {
    pub id: String,
    /// The left and the right may differ, each with a value of its own (`<id>_left`, `<id>_right`);
    /// otherwise one value moves both (`<id>`).
    pub paired: bool,
    pub skin: SkinMove,
    pub strands: Vec<StrandDef>,
}

/// How the skin over a muscle moves.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum SkinMove {
    /// A hand-made shape of `makehuman_details.bin`, by its name without the side and the end:
    /// "upperarm-muscle" is `l-upperarm-muscle-incr` and its three fellows. Muscles naming the same
    /// shape divide it between them.
    Sculpt(String),
    /// Out along the skin, metres at the thickest point.
    Push { grow: f32, shrink: f32 },
}

/// A rounded shape along a line.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct StrandDef {
    pub from: Place,
    pub to: Place,
    pub radius: f32,
}

/// A place on the bones: `at` of the way from one joint to another, then `off` metres to the person's
/// left, up and to the front.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub struct Place {
    pub bone: String,
    pub toward: String,
    pub at: f32,
    pub off: (f32, f32, f32),
}

/// The two sides a paired muscle's value ids end in, left first.
pub const SIDES: [&str; 2] = ["_left", "_right"];

impl MuscleDef {
    /// The ids its values have in a look: one, or one for each side (left first).
    pub fn value_ids(&self) -> Vec<String> {
        if self.paired {
            SIDES.iter().map(|s| format!("{}{s}", self.id)).collect()
        } else {
            vec![self.id.clone()]
        }
    }
}

impl BodyRecipe {
    /// Read a recipe, refusing one the game could not draw, with words that name the muscle.
    pub fn parse(text: &str) -> Result<Self, String> {
        let r: BodyRecipe = ron::from_str(text).map_err(|e| e.to_string())?;
        if !(r.head_m.is_finite() && r.head_m > 0.0) {
            return Err(format!("head_m is {}, not a height above 0", r.head_m));
        }
        let mut seen = std::collections::HashSet::new();
        for m in &r.muscles {
            for id in m.value_ids() {
                if crate::player_look::clean_shape_id(&id) != id {
                    return Err(format!("muscle {:?}: {id:?} is not an id a look can carry (small letters, digits and _, at most {})", m.id, crate::player_look::SHAPE_ID_MAX));
                }
                if !seen.insert(id) {
                    return Err(format!("muscle {} is listed twice", m.id));
                }
            }
            if m.strands.is_empty() {
                return Err(format!("muscle {} has no strands", m.id));
            }
            for s in &m.strands {
                let numbers = [s.radius, s.from.at, s.to.at, s.from.off.0, s.from.off.1, s.from.off.2, s.to.off.0, s.to.off.1, s.to.off.2];
                if numbers.iter().any(|x| !x.is_finite()) || s.radius <= 0.0 {
                    return Err(format!("muscle {}: a strand's radius must be above 0 and its numbers must be numbers", m.id));
                }
            }
            if let SkinMove::Push { grow, shrink } = m.skin {
                if !(0.0..=0.1).contains(&grow) || !(0.0..=0.1).contains(&shrink) {
                    return Err(format!("muscle {}: it may push the skin by 0 to 0.1 metres, not {grow} and {shrink}", m.id));
                }
            }
        }
        for b in &r.bones {
            let places = b.along.iter().flat_map(|p| [p.at, p.off.0, p.off.1, p.off.2]);
            if b.along.len() < 2 || places.chain([b.hollow.0]).any(|x| !x.is_finite()) {
                return Err(format!("bone {}: it runs through two places or more, and its numbers must be numbers", b.id));
            }
            if [b.wide, b.hollow.1, b.ends.0, b.ends.1, b.deep].iter().any(|x| !(x.is_finite() && *x > 0.0)) || [b.out, b.above, b.below].iter().any(|x| !(0.0..=0.02).contains(x)) || [b.thin, b.heavy].iter().any(|x| !(0.0..=3.0).contains(x)) {
                return Err(format!("bone {}: wide, hollow, ends and deep are above 0; out, above and below 0 to 0.02 metres; thin and heavy 0 to 3", b.id));
            }
        }
        Ok(r)
    }

    /// Every value id of the recipe, in its order.
    pub fn value_ids(&self) -> Vec<String> {
        self.muscles.iter().flat_map(MuscleDef::value_ids).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PERSON: &str = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/characters/recipes/person.ron"));

    /// THE SHIPPED PERSON READS, WITH A SLIDER'S WORDS FOR EVERY MUSCLE, and a recipe the game could not
    /// draw is refused by the muscle's name.
    /// Seen red 2026-12-25 with a muscle allowed twice: "seat is listed twice" was not said.
    #[test]
    fn the_shipped_person_reads_and_a_bad_recipe_is_refused() {
        let r = BodyRecipe::parse(PERSON).expect("person.ron reads");
        assert!(r.muscles.len() >= 12, "a dozen muscle groups, not {}", r.muscles.len());
        let words: serde_json::Value = serde_json::from_str(include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/i18n/en.json"))).unwrap();
        for m in &r.muscles {
            for key in [format!("muscle_{}", m.id), format!("muscle_{}_hint", m.id)] {
                assert!(words["characters"][&key].as_str().is_some_and(|w| !w.is_empty()), "en.json has no characters.{key}");
            }
        }
        assert!(r.value_ids().contains(&"arm_front_left".to_string()) && r.value_ids().contains(&"neck".to_string()));
        for (from, to, says) in [
            ("id: \"calf\"", "id: \"seat\"", "seat is listed twice"),
            ("id: \"calf\"", "id: \"Calf muscle\"", "not an id"),
            ("radius: 0.04)", "radius: 0.0)", "muscle calf: a strand's radius"),
            ("grow: 0.026", "grow: 2.6", "muscle trapezius: it may push"),
            ("head_m: 1.58", "head_m: 0.0", "head_m is 0"),
        ] {
            assert!(PERSON.contains(from), "{from} is in the file");
            let e = BodyRecipe::parse(&PERSON.replace(from, to)).expect_err(says);
            assert!(e.contains(says), "{says:?} is not in {e:?}");
        }
    }
}
