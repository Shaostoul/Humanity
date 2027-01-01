//! WHAT A DOOR'S LEAF IS MADE OF (the operator's doors plan, 2026-12-29: "Rooms in a home: wooden"): its colour, the fields sunk between
//! its stiles and rails, a shutter's slats and its handle, a row of data/blueprints/opening_styles.ron (`leaf`). Near, a leaf is
//! drawn of these pieces; from farther off it is one slab in its colour, which looks the same there and costs one box.

use glam::{Vec2, Vec3};

/// A leaf's look. Every length across its height is a part of that height, so one row fits a door of any size.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Leaf {
    /// Linear red, green and blue.
    pub color: (f32, f32, f32),
    pub metallic: f32,
    pub roughness: f32,
    /// The fields between its stiles, each from and to, lowest first: as thick as half the leaf, so they lie back on both faces.
    #[serde(default)]
    pub fields: Vec<(f32, f32)>,
    /// A shutter's slats, metres high each (0: none).
    #[serde(default)]
    pub slat_m: f32,
    /// A garden gate's upright boards: how wide each is and the gap beside it, metres, held by two ledges and a brace (None: it is no gate).
    #[serde(default)]
    pub boards: Option<(f32, f32)>,
    /// How high its handle sits, metres (None: it has none).
    #[serde(default)]
    pub handle_m: Option<f32>,
}

/// One box of a leaf: the middle of its foot and its size, metres, in the leaf's own frame (x along the wall from its middle, y up
/// from its sill, z through it), and whether it is the handle's metal.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub foot: Vec3,
    pub size: Vec3,
    pub metal: bool,
    /// How far it leans over toward the hinge, in the leaf's plane, radians about the middle of its foot: a gate's brace.
    pub tilt: f32,
}

impl Piece {
    /// Its four corners in the leaf's plane, metres.
    pub fn corners(&self) -> [Vec2; 4] {
        let (foot, along, up) = (self.foot.truncate(), Vec2::from_angle(self.tilt) * self.size.x * 0.5, Vec2::from_angle(self.tilt).perp() * self.size.y);
        [foot - along, foot + along, foot + along + up, foot - along + up]
    }
}

/// How wide a stile is, metres, and the handle's place in from the free edge.
const STILE_M: f32 = 0.11;
const HANDLE_IN_M: f32 = 0.06;
/// A gate's ledges and its brace: how wide, metres, and how high the two ledges lie, parts of the gate's height.
const LEDGE_M: f32 = 0.10;
const LEDGES: (f32, f32) = (0.12, 0.80);

/// The boxes of a leaf `size` big that looks as `leaf` says. Its hinge is on its low x side.
pub fn pieces(size: Vec3, leaf: &Leaf) -> Vec<Piece> {
    let (w, h, d) = (size.x, size.y, size.z);
    let piece = |x: f32, y: f32, z: f32, s: (f32, f32, f32), metal: bool| Piece { foot: Vec3::new(x, y, z), size: Vec3::new(s.0, s.1, s.2), metal, tilt: 0.0 };
    let mut out = Vec::new();
    if leaf.slat_m > 0.0 {
        // Every slat rounds out a little over the seam below it.
        let n = (h / leaf.slat_m).round().max(1.0);
        let slat = h / n;
        out.push(piece(0.0, 0.0, 0.0, (w, h, d * 0.5), false));
        out.extend((0..n as usize).map(|i| piece(0.0, (i as f32 + 0.15) * slat, 0.0, (w, slat * 0.7, d), false)));
    } else if let Some((board, gap)) = leaf.boards {
        // The boards on one face; on the other the ledges, and the brace from the hinge's foot up to the free side, which carries it.
        let n = ((w + gap) / (board + gap)).round().max(1.0);
        let step = (w + gap) / n;
        out.extend((0..n as usize).map(|i| piece((i as f32 + 0.5) * step - (w + gap) * 0.5, 0.0, -d * 0.25, (step - gap, h, d * 0.5), false)));
        out.extend([LEDGES.0, LEDGES.1].map(|up| piece(0.0, up * h, d * 0.25, (w, LEDGE_M, d * 0.5), false)));
        let from = Vec2::new(LEDGE_M - w * 0.5, LEDGES.0 * h + LEDGE_M * 0.5);
        let way = Vec2::new(w * 0.5 - LEDGE_M, LEDGES.1 * h + LEDGE_M * 0.5) - from;
        out.push(Piece { tilt: -crate::det_math::atan2(way.x, way.y), ..piece(from.x, from.y, d * 0.21, (LEDGE_M, way.length(), d * 0.42), false) });
    } else if leaf.fields.is_empty() || w < 3.0 * STILE_M {
        out.push(piece(0.0, 0.0, 0.0, (w, h, d), false));
    } else {
        let inner = w - 2.0 * STILE_M;
        out.extend([-1.0, 1.0].map(|side: f32| piece(side * (w - STILE_M) * 0.5, 0.0, 0.0, (STILE_M, h, d), false)));
        // A rail under, between and over the fields.
        let ends = std::iter::once(0.0).chain(leaf.fields.iter().map(|f| f.1));
        let starts = leaf.fields.iter().map(|f| f.0).chain(std::iter::once(1.0));
        out.extend(ends.zip(starts).filter(|(from, to)| to > from).map(|(from, to)| piece(0.0, from * h, 0.0, (inner, (to - from) * h, d), false)));
        out.extend(leaf.fields.iter().map(|(from, to)| piece(0.0, from * h, 0.0, (inner, (to - from) * h, d * 0.5), false)));
    }
    if let Some(up) = leaf.handle_m.filter(|up| *up + 0.1 < h) {
        let x = w * 0.5 - HANDLE_IN_M;
        // A plate on both faces, and a lever on each that points to the hinge.
        out.push(piece(x, up - 0.08, 0.0, (0.035, 0.16, d + 0.008), true));
        for face in [-1.0, 1.0] {
            let out_by = face * (d * 0.5 + 0.045);
            out.push(piece(x, up, face * (d * 0.5 + 0.025), (0.018, 0.018, 0.05), true));
            out.push(piece(x - 0.05, up, out_by, (0.12, 0.018, 0.016), true));
        }
    }
    out
}

/// What is still to see of a shutter's `piece` with the shutter rolled up by `up` metres into the box over its opening, `height` high: a
/// slat goes up as it is and is gone once it is in the box. None: it is.
pub fn rolled_up(piece: Piece, up: f32, height: f32) -> Option<Piece> {
    let foot = piece.foot + Vec3::Y * up;
    let left = (height - foot.y).min(piece.size.y);
    (left > 0.002).then_some(Piece { foot, size: piece.size.with_y(left), ..piece })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::door_anim::opening_styles;

    /// A SHUTTER ROLLS UP: half way, its lower half hangs in the opening's upper half, every slat as high as it was; all the way, it is gone.
    #[test]
    fn a_shutter_rolls_up_into_its_box() {
        let leaf = opening_styles().iter().find(|s| s.id == "shutter").and_then(|s| s.leaf.clone()).expect("a shutter's leaf");
        let size = Vec3::new(3.0, 2.6, 0.06);
        let all = pieces(size, &leaf);
        let half: Vec<_> = all.iter().filter_map(|p| rolled_up(*p, 1.3, size.y)).collect();
        assert!(half.iter().all(|p| p.foot.y >= 1.3 - 1e-4 && p.foot.y + p.size.y <= size.y + 1e-4), "{half:?}");
        assert!(half.len() * 2 <= all.len() + 3 && half[1].size == all[1].size, "{} of {} slats", half.len(), all.len());
        assert!(all.iter().all(|p| rolled_up(*p, size.y, size.y).is_none()));
    }

    /// EVERY LEAF IS WHOLE: the boxes of each kind of door stay within its leaf (its handle stands out of it, as a handle does), and
    /// seen from the front they cover it, with no gap to look through but the narrow ones between a gate's boards.
    #[test]
    fn every_leaf_is_whole() {
        let styles: Vec<_> = opening_styles().iter().filter_map(|s| Some((s.id.as_str(), s.leaf.as_ref()?))).collect();
        for id in ["swing", "room", "gate", "shutter", "roll"] {
            assert!(styles.iter().any(|(s, _)| *s == id), "{id} has no leaf of its own");
        }
        for (id, leaf) in styles {
            for size in [Vec3::new(0.75, 2.05, 0.06), Vec3::new(0.95, 1.85, 0.06), Vec3::new(2.95, 2.55, 0.06), Vec3::new(0.3, 2.0, 0.06)] {
                let all = pieces(size, leaf);
                let (wood, metal): (Vec<Piece>, Vec<Piece>) = all.iter().partition(|p| !p.metal);
                for p in &wood {
                    let over = p.corners().iter().any(|c| c.x.abs() > size.x * 0.5 + 1e-4 || c.y < -1e-4 || c.y > size.y + 1e-4) || p.foot.z.abs() + p.size.z * 0.5 > size.z * 0.5 + 1e-4;
                    assert!(!over && p.size.min_element() > 0.0, "{id} {size}: {p:?}");
                }
                let gap = leaf.boards.map_or(0.0, |(_, gap)| gap);
                assert!(gap <= 0.02, "{id}: no hen's head goes through its gaps");
                for (i, j) in (0..20).flat_map(|i| (0..40).map(move |j| (i, j))) {
                    let at = ((i as f32 + 0.5) / 20.0 - 0.5, (j as f32 + 0.5) / 40.0);
                    let (x, y) = (at.0 * size.x, at.1 * size.y);
                    assert!(wood.iter().any(|p| (x - p.foot.x).abs() <= (p.size.x + gap) * 0.5 + 1e-4 && y >= p.foot.y - 1e-4 && y <= p.foot.y + p.size.y + 1e-4), "{id} {size}: a gap at {x:.2}, {y:.2}");
                }
                assert!(metal.iter().all(|p| p.foot.x > 0.0 && p.size.max_element() < 0.2), "{id} {size}: its handle is on its free side");
            }
        }
    }
}
