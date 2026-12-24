//! What a skin's file says (`data/species/skins/<id>.ron`; the lines are explained in the files themselves).

use serde::Deserialize;

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SkinPlan {
    pub id: String,
    /// Its back and its belly, as shares of its species' colour.
    pub back: [f32; 3],
    pub belly: [f32; 3],
    /// How much darker its feet and lower legs are, 0 to 1.
    #[serde(default)]
    pub feet: f32,
    /// How rough it is on what stands out, and in the lines between: 0 shines like wet glass, 1 not at all.
    pub rough: (f32, f32),
    pub layers: Vec<Layer>,
    #[serde(default)]
    pub plates: Option<Plates>,
    #[serde(default)]
    pub fur: Option<Fur>,
    /// What is on the plating of a machine (its blocks `of: "shell"`). The rest here is then its frame.
    #[serde(default)]
    pub shell: Option<Shell>,
}

/// Paint on steel, or tiles. Lengths are in body sizes, shares from 0 to 1.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Shell {
    /// How light it is against its species' colour, and how rough where it is clean.
    pub light: f32,
    pub rough: f32,
    /// How wide each of its tiles is; 0 where there are none.
    #[serde(default)]
    pub tiles: f32,
    /// The share of it the paint has come off, how much of it is grimy, and how scratched it is.
    pub chips: f32,
    pub grime: f32,
    pub scratches: f32,
    /// How cloudy it is inside, how strong the fine lines across each face are, and how much it shines like a metal: what stone has.
    #[serde(default)]
    pub veils: f32,
    #[serde(default)]
    pub lines: f32,
    #[serde(default)]
    pub metal: f32,
}

/// One pattern. Lengths are in body sizes; `dark` is how much of the light it takes, `vary` how much its pieces differ.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Layer {
    /// Fine lines that part the skin into cells.
    Cells { size: f32, deep: f32, dark: f32, vary: f32 },
    /// Folds across the way the skin runs, one to `every`, about so `long`, deeper and darker `at_joints`.
    Folds { every: f32, long: f32, deep: f32, dark: f32, at_joints: (f32, f32) },
    /// Scales in rows, each over the next: `tilt` is how far each rises to its rear edge, `keel` the ridge along it, both in scales.
    Scales { size: f32, tilt: f32, keel: f32, dark: f32, vary: f32 },
    /// Round warts on a `share` of the places there are for one.
    Warts { size: f32, share: f32, high: f32, light: f32 },
    /// Broad soft swellings, drawn out downward by `hangs` (1 not at all).
    Lumps { size: f32, high: f32, vary: f32, #[serde(default = "one")] hangs: f32, #[serde(default)] dark: f32 },
    /// Darker patches with an edge.
    Blotches { size: f32, share: f32, dark: f32 },
    /// Short hair lying close.
    Hairs { fine: f32, long: f32, deep: f32, vary: f32 },
}

fn one() -> f32 {
    1.0
}

/// The plates of horn that lie where the body's plan has rows for them (`BodyPlan::plates`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plates {
    /// Their colour: how much of the species' own is left in it, the rest grey, and how light it is.
    pub own: f32,
    pub light: f32,
    pub rough: f32,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Fur {
    /// How far apart the tufts stand, and how long the hair is on its back and where it is shortest, in body sizes.
    pub apart: f32,
    pub long: (f32, f32),
    /// How far it stands off the skin, 0 to 1, and how light it is against the coat under it.
    pub stands: f32,
    pub light: f32,
    pub rough: f32,
}

impl SkinPlan {
    /// One file, or what is wrong with it.
    pub fn from_ron(text: &str) -> Result<SkinPlan, String> {
        let plan = crate::parse_ron::<SkinPlan>(text, "a skin")?;
        match plan.wrong() {
            Some(wrong) => Err(format!("skin `{}`: {wrong}", plan.id)),
            None => Ok(plan),
        }
    }

    fn wrong(&self) -> Option<String> {
        // Smaller than this and a picture cannot show it, however large.
        let least = 0.004;
        let small = self.layers.iter().find(|l| {
            let size = match l {
                Layer::Cells { size, .. } | Layer::Scales { size, .. } | Layer::Warts { size, .. } | Layer::Lumps { size, .. } | Layer::Blotches { size, .. } => *size,
                Layer::Folds { every, long, .. } => every.min(*long),
                Layer::Hairs { fine, long, .. } => fine.min(*long),
            };
            size.is_nan() || size < least
        });
        if let Some(l) = small {
            return Some(format!("a pattern of less than {least} of a body's size: {l:?}"));
        }
        if self.fur.as_ref().is_some_and(|f| f.apart < 0.05 || f.long.1 <= 0.0) {
            return Some("its tufts of fur stand closer than 0.05, or have no length".into());
        }
        if let Some(s) = self.shell.as_ref().filter(|s| s.tiles != 0.0 && s.tiles < 0.02 || !(0.0..=0.5).contains(&s.chips)) {
            return Some(format!("tiles of less than 0.02 of a body's size, or more than half its paint gone: {s:?}"));
        }
        let shares = [self.rough.0, self.rough.1, self.feet].into_iter().chain(self.shell.iter().map(|s| s.rough)).chain(self.fur.iter().map(|f| f.rough)).chain(self.plates.iter().map(|p| p.rough));
        if let Some(r) = shares.into_iter().find(|r| !(0.0..=1.0).contains(r)) {
            return Some(format!("`rough` and `feet` are from 0 to 1, not {r}"));
        }
        None
    }
}
