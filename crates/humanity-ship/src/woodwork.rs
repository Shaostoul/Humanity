//! WHAT IS BUILT OF TIMBER IN A PARK OR A GARDEN (2027-01-01): a bench, a picnic table, a beam to balance along, posts to hop
//! over, a climbing frame. Found wanting on the walk through every place aboard: a park was a lawn with trees at its edges, and
//! there was nothing in it to sit on and nothing to do.
//!
//! Each piece is a few planks and posts in data/homes/woodwork.ron; a garden's plan says which stand in it and where
//! (`GardenPlan::woodwork`). They go with the garden's trained rows' posts (src/engine/plot_gardens.rs, `row_boxes`), so the one
//! mesh of a garden's boards holds them, near, far and on the picture from above: no draw and no material more.

use crate::gardens::Piece;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::Path;

/// The file of every piece, under the data folder.
pub const WOODWORK_FILE: &str = "homes/woodwork.ron";

/// Every piece there is, by its name.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Woodwork {
    pub pieces: BTreeMap<String, Vec<Plank>>,
}

/// One plank or post of a piece: `at` the middle of its foot from the piece's own middle, (x, height over the ground, z) metres;
/// `size` along its length, up and across; `turn` its own about the upright, degrees.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plank {
    pub at: (f32, f32, f32),
    pub size: (f32, f32, f32),
    #[serde(default)]
    pub turn: f32,
}

/// A piece that stands in a garden: `at` (x, z) metres of its room, `turn` degrees: 0 has its front toward +z, 90 toward +x.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stood {
    pub piece: String,
    pub at: (f32, f32),
    #[serde(default)]
    pub turn: f32,
}

impl Woodwork {
    fn parse(text: &str) -> Result<Self, String> {
        ron::from_str(text).map_err(|e| e.to_string())
    }

    pub fn load(data_dir: &Path) -> Result<Self, String> {
        humanity_core::embedded_data::load_text_or_embedded(data_dir, WOODWORK_FILE, Self::parse)
    }

    /// `stood`'s planks where they stand in its garden; none of a piece the file does not have.
    pub fn of(&self, stood: &Stood) -> Vec<Piece> {
        let (s, c) = crate::det_math::sin_cos(stood.turn.to_radians());
        let planks = self.pieces.get(&stood.piece).map(Vec::as_slice).unwrap_or_default();
        planks
            .iter()
            .map(|p| Piece {
                at: (stood.at.0 + c * p.at.0 + s * p.at.2, p.at.1, stood.at.1 - s * p.at.0 + c * p.at.2),
                size: p.size,
                rotation: stood.turn + p.turn,
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gardens::GardenPlan;
    use std::path::PathBuf;

    fn data() -> PathBuf {
        PathBuf::from(env!("HUMANITY_REPO_ROOT")).join("data")
    }

    /// A PIECE STANDS ON THE GROUND AND HANGS TOGETHER: none of its planks floats. Each rests on the ground or touches another
    /// (its box grown by 2 cm meets the other's), and none is under the ground.
    #[test]
    fn every_piece_of_woodwork_stands_on_the_ground_in_one_piece() {
        let all = Woodwork::load(&data()).expect("data/homes/woodwork.ron loads");
        assert!(all.pieces.contains_key("bench") && all.pieces.len() >= 5);
        for (name, planks) in &all.pieces {
            let boxes: Vec<([f32; 3], [f32; 3])> = planks.iter().map(reach).collect();
            let mut held: Vec<bool> = planks.iter().map(|p| p.at.1.abs() < 1e-3).collect();
            assert!(held.iter().any(|h| *h), "{name} has no foot on the ground");
            for _ in 0..planks.len() {
                for i in 0..planks.len() {
                    held[i] = held[i] || (0..planks.len()).any(|k| held[k] && meet(&boxes[i], &boxes[k]));
                }
            }
            for (i, p) in planks.iter().enumerate() {
                assert!(p.at.1 >= 0.0 && p.size.0 > 0.0 && p.size.1 > 0.0 && p.size.2 > 0.0, "{name}: plank {i} lies under the ground or has no size");
                assert!(held[i], "{name}: plank {i} at {:?} hangs in the air", p.at);
            }
        }
    }

    /// The box round a plank as it is turned, grown by 2 cm.
    fn reach(p: &Plank) -> ([f32; 3], [f32; 3]) {
        let (s, c) = p.turn.to_radians().sin_cos();
        let (w, d) = ((p.size.0 * c).abs() + (p.size.2 * s).abs(), (p.size.0 * s).abs() + (p.size.2 * c).abs());
        let (hx, hz) = (w * 0.5 + 0.02, d * 0.5 + 0.02);
        ([p.at.0 - hx, p.at.1 - 0.02, p.at.2 - hz], [p.at.0 + hx, p.at.1 + p.size.1 + 0.02, p.at.2 + hz])
    }

    fn meet(a: &([f32; 3], [f32; 3]), b: &([f32; 3], [f32; 3])) -> bool {
        (0..3).all(|k| a.0[k] <= b.1[k] && b.0[k] <= a.1[k])
    }

    /// WHAT A GARDEN ASKS FOR IS THERE, AND STANDS CLEAR of its trees; the park by Main Street has seats and something to
    /// play on.
    #[test]
    fn the_woodwork_of_every_garden_is_in_the_file_and_stands_clear() {
        let all = Woodwork::load(&data()).expect("data/homes/woodwork.ron loads");
        let mut stood = 0;
        for (id, plan) in GardenPlan::load_all(&data()) {
            for w in &plan.woodwork {
                let planks = all.of(w);
                assert!(!planks.is_empty(), "{id}: {} is no piece of data/homes/woodwork.ron", w.piece);
                stood += 1;
                for p in &planks {
                    for tree in &plan.plants {
                        let (dx, dz) = (tree.at.0 - p.at.0, tree.at.1 - p.at.2);
                        assert!(dx.hypot(dz) > 0.7 + p.size.0 * 0.5, "{id}: {} at {:?} stands in the {} at {:?}", w.piece, w.at, tree.plant, tree.at);
                    }
                }
            }
        }
        let park = GardenPlan::load(&data(), "park_orchard").expect("the park's plan loads");
        let has = |piece: &str| park.woodwork.iter().filter(|w| w.piece == piece).count();
        assert!(stood > 0 && has("bench") >= 2 && has("climbing_frame") + has("balance_beam") >= 1, "the park has no seat, or nothing to play on");
    }

    /// Turned by 90 degrees a bench looks toward +x: its back, which is behind it, is at the lesser x.
    #[test]
    fn a_turned_bench_looks_the_way_its_plan_says() {
        let all = Woodwork::load(&data()).expect("data/homes/woodwork.ron loads");
        let back = |turn: f32| all.of(&Stood { piece: "bench".into(), at: (10.0, 20.0), turn }).into_iter().max_by(|a, b| (a.at.1).total_cmp(&b.at.1)).unwrap().at;
        let (ahead, aside) = (back(0.0), back(90.0));
        assert!(ahead.2 < 20.0 - 0.1, "with no turn its back is at {ahead:?}");
        assert!(aside.0 < 10.0 - 0.1, "turned by 90 degrees its back is at {aside:?}");
    }
}
