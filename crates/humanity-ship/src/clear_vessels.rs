//! CLEAR TANKS AND PIPES (docs/design/clear-pipes-and-tanks.md): which tanks and pipes you can look into, how their
//! insides are shaped, what their liquids take of the light and what goes along in the pipes, read from
//! data/homes/clear_vessels.ron.

use std::path::Path;

use serde::Deserialize;

/// Its file under the data folder.
pub const FILE: &str = "homes/clear_vessels.ron";

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Liquid {
    pub id: String,
    /// What a metre of it takes of red, green and blue light.
    pub takes: (f32, f32, f32),
}

/// A round upright tank with a clear wall, metres.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tank {
    pub machine: String,
    pub model: String,
    pub liquid: String,
    pub radius_m: f32,
    pub from_m: f32,
    pub full_m: f32,
    pub to_m: f32,
    pub fades: f32,
}

impl Tank {
    /// How tall its clear inside is, metres.
    pub fn tall(&self) -> f32 {
        self.to_m - self.from_m
    }

    /// How much it holds, liters.
    pub fn holds_l(&self) -> f32 {
        std::f32::consts::PI * self.radius_m * self.radius_m * (self.full_m - self.from_m) * 1000.0
    }

    /// How high the liquid stands over its foot with `liters` of the `capacity_l` it holds, metres.
    pub fn level(&self, liters: f32, capacity_l: f32) -> f32 {
        if capacity_l > 0.0 { (self.full_m - self.from_m) * (liters / capacity_l).clamp(0.0, 1.0) } else { 0.0 }
    }
}

/// What is seen in a clear pipe.
#[derive(Debug, Clone, PartialEq, Deserialize)]
pub enum Shows {
    /// It stands full of a liquid, and one bubble in every so many metres goes along with it.
    Bubbles { liquid: String, every_m: f32 },
    /// It is empty but for the grains that go by: as many as there are, each weighing so many grams.
    Grains {
        wide_mm: f32,
        weighs_g: f32,
        speed_m_s: f32,
        /// How the names of the goods that go by pipe end (data/items.csv).
        goods: Vec<String>,
        /// The machines with a hopper: what goes into the pipe and is not drawn goes there, and what is drawn comes
        /// from there.
        hoppers: Vec<String>,
        /// What color the grains of a good are, linear; white for one that is not named.
        colors: Vec<(String, (f32, f32, f32))>,
    },
}

/// The pipes that carry one thing, by the `kind` of a home's connections.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClearPipe {
    pub kind: String,
    pub wall_mm: f32,
    pub shows: Shows,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClearVessels {
    pub liquids: Vec<Liquid>,
    pub tanks: Vec<Tank>,
    pub pipes: Vec<ClearPipe>,
}

impl ClearVessels {
    pub fn parse(text: &str) -> Result<Self, String> {
        let v: Self = ron::from_str(text).map_err(|e| e.to_string())?;
        if let Some(l) = v.liquids.iter().find(|l| [l.takes.0, l.takes.1, l.takes.2].iter().any(|t| !(0.0..=1000.0).contains(t))) {
            return Err(format!("{}: takes must be 0 to 1000", l.id));
        }
        for t in &v.tanks {
            if !v.liquids.iter().any(|l| l.id == t.liquid) {
                return Err(format!("{}: there is no liquid called {}", t.machine, t.liquid));
            }
            if !(0.02..=50.0).contains(&t.radius_m) || !(t.from_m >= 0.0 && t.full_m > t.from_m && t.to_m >= t.full_m && t.to_m <= 100.0) {
                return Err(format!("{}: radius_m must be 0.02 to 50, full_m over from_m, and to_m no lower than full_m", t.machine));
            }
            if !(0.001..=0.9).contains(&t.fades) {
                return Err(format!("{}: fades must be 0.001 to 0.9", t.machine));
            }
        }
        for p in &v.pipes {
            if !(0.0..=50.0).contains(&p.wall_mm) {
                return Err(format!("{} pipes: wall_mm must be 0 to 50", p.kind));
            }
            match &p.shows {
                Shows::Bubbles { liquid, every_m } => {
                    if !v.liquids.iter().any(|l| &l.id == liquid) {
                        return Err(format!("{} pipes: there is no liquid called {liquid}", p.kind));
                    }
                    if !(0.01..=100.0).contains(every_m) {
                        return Err(format!("{} pipes: every_m must be 0.01 to 100", p.kind));
                    }
                }
                Shows::Grains { wide_mm, weighs_g, speed_m_s, .. } => {
                    if !(1.0..=100.0).contains(wide_mm) || !(0.001..=1000.0).contains(weighs_g) || !(0.05..=20.0).contains(speed_m_s) {
                        return Err(format!("{} pipes: wide_mm must be 1 to 100, weighs_g 0.001 to 1000 and speed_m_s 0.05 to 20", p.kind));
                    }
                }
            }
        }
        Ok(v)
    }

    /// The file under `data_dir`, or the one built in when it does not read.
    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, FILE, Self::parse)
    }

    pub fn tank(&self, machine: &str) -> Option<&Tank> {
        self.tanks.iter().find(|t| t.machine == machine)
    }

    /// How the pipes that carry `kind` look when they are clear; None for those that stay solid.
    pub fn pipe(&self, kind: &str) -> Option<&ClearPipe> {
        self.pipes.iter().find(|p| p.kind == kind)
    }

    pub fn liquid(&self, id: &str) -> Option<&Liquid> {
        self.liquids.iter().find(|l| l.id == id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::machines::MachineHome;

    fn data() -> std::path::PathBuf {
        Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    fn shipped() -> String {
        std::fs::read_to_string(data().join(FILE)).expect("data/homes/clear_vessels.ron")
    }

    /// THE HOME'S TANK HOLDS WHAT ITS CARD SAYS: its inside, in liters, is the storage its row in home_cell.ron has.
    /// Until 2026-12-24 the card said 8,000 liters of a tank with room for less than half of that.
    #[test]
    fn the_homes_tank_holds_what_its_card_says() {
        let v = ClearVessels::parse(&shipped()).expect("the shipped file reads");
        let home = MachineHome::load(&data().join("machines/home_cell.ron")).expect("home_cell.ron");
        for t in &v.tanks {
            assert!(data().join("..").join(&t.model).is_file(), "no model {}", t.model);
            let says = home.catalog.get(&t.machine).unwrap_or_else(|| panic!("no machine {}", t.machine)).water_capacity_l();
            assert!((t.holds_l() - says).abs() < says * 0.01, "{}: room for {:.0} L, its card says {says}", t.machine, t.holds_l());
            let full = t.full_m - t.from_m;
            assert!((t.level(says * 0.5, says) - full * 0.5).abs() < 1e-4);
            assert_eq!((t.level(0.0, says), t.level(says * 2.0, says), t.level(10.0, 0.0)), (0.0, full, 0.0));
        }
    }

    /// EVERY CLEAR PIPE IS ONE THE HOME CAN HAVE, a toilet's stays solid, the hoppers are machines, and every kind of
    /// grain that has a color of its own goes by pipe.
    #[test]
    fn clear_pipes_carry_what_the_home_has() {
        let v = ClearVessels::parse(&shipped()).expect("the shipped file reads");
        let home = MachineHome::load(&data().join("machines/home_cell.ron")).expect("home_cell.ron");
        for p in &v.pipes {
            assert!(home.connections.iter().any(|c| c.kind == p.kind), "the shipped home has no {} pipe", p.kind);
            let r = crate::conduits::ConduitKind::for_resource(&p.kind).radius();
            assert!(p.wall_mm * 0.001 < r * 0.5, "{}: a wall of {} mm in a pipe {r} m from its middle to its outside", p.kind, p.wall_mm);
            if let Shows::Grains { hoppers, goods, colors, .. } = &p.shows {
                assert!(hoppers.iter().all(|h| home.catalog.contains_key(h)), "{hoppers:?}");
                assert!(colors.iter().all(|(item, _)| goods.iter().any(|g| item.ends_with(g.as_str()))), "{colors:?}");
            }
        }
        assert!(v.pipe("waste").is_none() && v.pipe("power").is_none());
    }

    #[test]
    fn a_file_that_cannot_be_is_refused_in_words() {
        let with = |a: &str, b: &str| {
            let text = shipped();
            assert!(text.contains(a), "the shipped file has no {a:?}");
            ClearVessels::parse(&text.replacen(a, b, 1)).unwrap_err()
        };
        assert!(with("liquid: \"water\"", "liquid: \"tea\"").contains("tea"));
        assert!(with(" to_m: 1.822", " to_m: 1.6").contains("to_m"));
        assert!(with("full_m: 1.69", "full_m: 0.05").contains("full_m"));
        assert!(with("radius_m: 0.85", "radius_m: 0.0").contains("radius_m"));
        assert!(with("fades: 0.02)", "fades: 0.0)").contains("fades"));
        assert!(with("takes: (0.340", "takes: (-1.0").contains("takes"));
        assert!(with("Bubbles(liquid: \"water\"", "Bubbles(liquid: \"tea\"").contains("tea"));
        assert!(with("every_m: 0.12", "every_m: 0.0").contains("every_m"));
        assert!(with("speed_m_s: 2.0", "speed_m_s: 0.0").contains("speed_m_s"));
    }
}
