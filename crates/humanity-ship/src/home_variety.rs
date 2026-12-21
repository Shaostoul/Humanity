//! HOME VARIETY: every home of a kind its own, picked per plot (2026-12-20; docs/design/home-grid.md
//! section 13, "Homes: copies now, every home its own later").
//!
//! WHY. The operator, 2026-12-20: "For now we can just copy the first homestead design to others
//! but, we eventually want to have them all look different instead of the same cookie cutter." A
//! kind's RECIPE (`data/homes/variety/<kind>.ron`, one file a home kind) lists CHOICES, each a list
//! of OPTIONS with a weight, and every plot of that kind gets one option of each choice
//! (`plot_looks`). The first choice is the garden (home-grid.md 13.6, rung 3); the hand, the glass,
//! the cladding, the roof, the fence and the tint follow at their rungs.
//!
//! HOW A PLOT GETS ITS PICK. For each choice, every plot of the kind on the ship is given a number
//! from a fixed hash of the ship's id, the plot's id and the choice (`seed_of`), the plots are put
//! in that number's order, and the options are dealt along it, each taking its weight's share of
//! the plots (to the nearest whole plot, the remainders going to the largest fractions). So:
//! - every computer, and every run, deals the same (the hash is fixed, not Rust's own, which may
//!   change between compiler versions);
//! - a ship shows each option as often as its weight says, even a ring of twelve. A pick from each
//!   plot's own number alone, the first way tried, left the steel ship's twelve homesteads with no
//!   orchard at all: each of their twelve numbers fell under 0.65 by chance (2026-12-20);
//! - which plot gets which is the hash's, not the plots' order in the ship's list.
//! As the ring gains plots the deal moves, so a plot may pick again; nothing is saved from it, so
//! nothing breaks (no player has a home yet, CLAUDE.md's no-backwards-compatibility rule).
//!
//! WHO READS IT. The engine's garden drawing (src/engine/plot_gardens.rs), and, one function for
//! all of them so a plot looks the same near and far, the ship generator's far-floor bake and the
//! neighbours' shells when they take the picks (home-grid.md 13.5). Read from disk each time it is
//! asked (no cache: CLAUDE.md, the no-caches rule); the engine asks when the plots change.

use std::collections::BTreeMap;
use std::path::Path;

use serde::Deserialize;

/// The recipes' folder, relative to the data dir: one `<kind>.ron` a home kind.
pub const VARIETY_DIR: &str = "homes/variety";

/// The choice whose pick is the plot's garden plan, a file of `gardens::GARDENS_DIR`.
pub const GARDEN_CHOICE: &str = "garden";

/// A home kind's recipe (`data/homes/variety/<kind>.ron`).
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Recipe {
    pub choices: Vec<Choice>,
}

/// One choice of a recipe: its name and its options.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Choice {
    pub choice: String,
    pub options: Vec<Pick>,
}

/// One option of a choice: what it picks and how often, against the choice's other options.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pick {
    pub pick: String,
    pub weight: f32,
}

/// One plot's picks: the option it was dealt of each choice, by choice.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct PlotLook {
    pub picks: BTreeMap<String, String>,
}

impl PlotLook {
    /// The option this plot was dealt of `choice`, if the recipe has that choice.
    pub fn pick(&self, choice: &str) -> Option<&str> {
        self.picks.get(choice).map(String::as_str)
    }
}

impl Recipe {
    /// Parse one recipe's text.
    pub fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    /// Home kind `kind`'s recipe from `data_dir`, None with no file. A recipe that does not parse is
    /// said in the log, and its kind's plots all take their kind's defaults.
    pub fn load(data_dir: &Path, kind: &str) -> Option<Self> {
        let path = data_dir.join(VARIETY_DIR).join(format!("{kind}.ron"));
        let text = std::fs::read_to_string(&path).ok()?;
        match Self::parse(&text) {
            Ok(r) => Some(r),
            Err(e) => {
                log::warn!("home variety: {} does not parse, so its plots take their defaults: {e}", path.display());
                None
            }
        }
    }
}

/// A fixed 64-bit hash of `parts`: FNV-1a over their bytes with a zero byte between them, then
/// MurmurHash3's 64-bit finalizer so that ids differing in one letter ("p1", "p2") spread over the
/// whole range. Not a security hash; the same on every computer and every compiler.
pub fn seed_of(parts: &[&str]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: u8| {
        h ^= b as u64;
        h = h.wrapping_mul(0x0000_0100_0000_01b3);
    };
    for (i, p) in parts.iter().enumerate() {
        if i > 0 {
            eat(0);
        }
        p.bytes().for_each(&mut eat);
    }
    h ^= h >> 33;
    h = h.wrapping_mul(0xff51_afd7_ed55_8ccd);
    h ^= h >> 33;
    h = h.wrapping_mul(0xc4ce_b9fe_1a85_ec53);
    h ^= h >> 33;
    h
}

/// How many of `n` plots each option of `options` is dealt: its weight's share, rounded down, the
/// plots left over going one each to the largest remainders (the first option winning a tie). An
/// option of weight 0 or less, or not a number, is dealt none; with no positive weight, none is.
pub fn shares(options: &[Pick], n: usize) -> Vec<usize> {
    let w: Vec<f64> = options.iter().map(|o| if o.weight.is_finite() && o.weight > 0.0 { o.weight as f64 } else { 0.0 }).collect();
    let total: f64 = w.iter().sum();
    if total <= 0.0 {
        return vec![0; options.len()];
    }
    let exact: Vec<f64> = w.iter().map(|x| x / total * n as f64).collect();
    let mut out: Vec<usize> = exact.iter().map(|x| x.floor() as usize).collect();
    let mut order: Vec<usize> = (0..options.len()).filter(|&i| w[i] > 0.0).collect();
    order.sort_by(|&a, &b| (exact[b] - exact[b].floor()).total_cmp(&(exact[a] - exact[a].floor())).then(a.cmp(&b)));
    let mut left = n.saturating_sub(out.iter().sum::<usize>());
    for i in order.into_iter().cycle() {
        if left == 0 {
            break;
        }
        out[i] += 1;
        left -= 1;
    }
    out
}

/// Every plot of `plots` (the ids of one kind's plots on ship `ship_id`) with its picks: for each
/// choice of `recipe`, the plots in the order of `seed_of(ship id, plot id, choice)` (ties by plot
/// id), dealt the options in turn by `shares`. The same plots in any order give the same picks.
pub fn plot_looks(recipe: &Recipe, ship_id: &str, plots: &[&str]) -> BTreeMap<String, PlotLook> {
    let mut out: BTreeMap<String, PlotLook> = plots.iter().map(|p| (p.to_string(), PlotLook::default())).collect();
    let ids: Vec<String> = out.keys().cloned().collect();
    for choice in &recipe.choices {
        let mut order: Vec<(u64, &str)> = ids.iter().map(|p| (seed_of(&[ship_id, p, &choice.choice]), p.as_str())).collect();
        order.sort();
        let counts = shares(&choice.options, order.len());
        let dealt = choice.options.iter().zip(counts).flat_map(|(o, k)| std::iter::repeat_n(&o.pick, k));
        for ((_, plot), pick) in order.iter().zip(dealt) {
            if let Some(look) = out.get_mut(*plot) {
                look.picks.insert(choice.choice.clone(), pick.clone());
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn recipe(weights: &[(&str, f32)]) -> Recipe {
        Recipe { choices: vec![Choice { choice: "garden".into(), options: weights.iter().map(|(p, w)| Pick { pick: p.to_string(), weight: *w }).collect() }] }
    }

    /// EVERY COMPUTER DEALS THE SAME, AND EACH OPTION ITS SHARE (2026-12-20, home-grid.md 13.1).
    /// The hash is pinned (two values worked out by hand from FNV-1a and MurmurHash3's finalizer,
    /// so a change of either, or of the byte order, fails here); a ship of n plots, for every n from
    /// 1 to 40, deals each option its weight's share to the nearest plot, the shares adding to n; the
    /// same plots in reverse order are dealt the same; and the steel ship's twelve homestead plots,
    /// under weights 2, 1, 1, are dealt six, three and three.
    ///
    /// Seen red 2026-12-21 with every plot dealt the first option: "2 plots: kitchen_garden dealt 2
    /// times, its share is 1".
    #[test]
    fn every_computer_deals_the_same_and_each_option_its_share() {
        assert_eq!(seed_of(&["a", "b"]), 0xab78_f5ec_a36d_0e2b, "the hash of (a, b) moved");
        assert_eq!(seed_of(&["steel_ship", "p1", "garden"]), 0x0ff5_f7f5_13da_8053, "the hash of (steel_ship, p1, garden) moved");
        let r = recipe(&[("kitchen_garden", 2.0), ("market_garden", 1.0), ("orchard", 1.0)]);
        for n in 1..=40usize {
            let ids: Vec<String> = (1..=n).map(|i| format!("p{i}")).collect();
            let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
            let looks = plot_looks(&r, "test_ship", &refs);
            assert_eq!(looks.len(), n);
            let count = |p: &str| looks.values().filter(|l| l.pick("garden") == Some(p)).count();
            let want = [n as f32 / 2.0, n as f32 / 4.0, n as f32 / 4.0];
            for (p, w) in ["kitchen_garden", "market_garden", "orchard"].iter().zip(want) {
                assert!((count(p) as f32 - w).abs() < 1.0, "{n} plots: {p} dealt {} times, its share is {w}", count(p));
            }
            let reversed: Vec<&str> = refs.iter().rev().copied().collect();
            assert_eq!(plot_looks(&r, "test_ship", &reversed), looks, "{n} plots in reverse are dealt otherwise");
        }
        let ids: Vec<String> = (1..=12).map(|i| format!("p{i}")).collect();
        let refs: Vec<&str> = ids.iter().map(String::as_str).collect();
        let looks = plot_looks(&r, "steel_ship", &refs);
        let count = |p: &str| looks.values().filter(|l| l.pick("garden") == Some(p)).count();
        assert_eq!((count("kitchen_garden"), count("market_garden"), count("orchard")), (6, 3, 3));
        assert_eq!(shares(&recipe(&[("a", 0.0), ("b", f32::NAN), ("c", -1.0)]).choices[0].options, 5), vec![0, 0, 0]);
        assert_eq!(shares(&recipe(&[("a", 1.0), ("b", 0.0)]).choices[0].options, 3), vec![3, 0]);
    }

    /// THE SHIPPED RECIPES PICK WHAT EXISTS (2026-12-20). Every recipe in data/homes/variety/ parses,
    /// is named after a shipped design kind, and every option of its garden choice is a garden plan
    /// that parses; a choice with no option of positive weight is an error.
    #[test]
    fn the_shipped_recipes_pick_what_exists() {
        let dir = data().join(VARIETY_DIR);
        let plans: Vec<String> = crate::gardens::GardenPlan::load_all(&data()).into_iter().map(|(id, _)| id).collect();
        let mut seen = 0;
        for e in std::fs::read_dir(&dir).expect("data/homes/variety exists").filter_map(Result::ok) {
            let path = e.path();
            if path.extension().is_none_or(|x| x != "ron") {
                continue;
            }
            let kind = path.file_stem().unwrap().to_string_lossy().into_owned();
            let r = Recipe::parse(&std::fs::read_to_string(&path).unwrap()).unwrap_or_else(|e| panic!("{kind}.ron: {e}"));
            assert!(crate::ship_structure::HomeDesign::built_in_ref(&kind).is_some(), "{kind}.ron names no shipped design");
            for c in &r.choices {
                assert!(c.options.iter().any(|o| o.weight > 0.0), "{kind}.ron's {} has no option to pick", c.choice);
                if c.choice == GARDEN_CHOICE {
                    for o in &c.options {
                        assert!(plans.contains(&o.pick), "{kind}.ron picks the garden {}, which is no plan of data/homes/gardens/", o.pick);
                    }
                }
            }
            seen += 1;
        }
        assert!(seen > 0, "no recipe in data/homes/variety/");
    }
}
