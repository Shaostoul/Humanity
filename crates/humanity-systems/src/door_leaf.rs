//! WHAT A DOOR'S LEAF IS MADE OF (the operator's doors plan, 2026-12-29: "Rooms in a home: wooden"): its colour, the fields sunk between
//! its stiles and rails, a shutter's slats and its handle, a row of data/blueprints/opening_styles.ron (`leaf`). Near, a leaf is
//! drawn of these pieces; from farther off it is one slab in its colour, which looks the same there and costs one box.
//!
//! A PRESSURE DOOR (docs/design/ship-life-support.md 13.5) has more: a steel frame it shuts on, clamps down both long sides that its
//! handwheel draws back, and a strip of rubber. Its clamps are on the side it opens to, where the air it holds presses it shut; the wheel
//! is on both, so that anybody can open it from either side.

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
    /// What makes it a pressure door (None: it is none).
    #[serde(default)]
    pub clamped: Option<Clamped>,
}

/// A pressure door's own parts, metres.
#[derive(Debug, Clone, PartialEq, serde::Deserialize)]
pub struct Clamped {
    /// How many clamps hold each of its long sides.
    pub clamps: u32,
    /// How far they go back before the leaf is free.
    pub drawn_m: f32,
    /// Its handwheel: how far its rim is from its middle, how high that sits, and its paint (linear red, green, blue).
    pub wheel_m: f32,
    pub wheel_up_m: f32,
    pub wheel_color: (f32, f32, f32),
    /// The steel frame round it: how broad on the wall's faces, and how deep from one face to the other (a little more than the wall).
    pub frame_m: f32,
    pub frame_deep_m: f32,
}

/// What a box of a leaf is made of.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Of {
    /// The leaf's own colour.
    Leaf,
    /// A handle's bare metal.
    Metal,
    /// A seal's rubber.
    Rubber,
}

/// One box of a leaf: the middle of its foot and its size, metres, in the leaf's own frame (x along the wall from its middle, y up
/// from its sill, z through it), and what it is made of.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Piece {
    pub foot: Vec3,
    pub size: Vec3,
    pub of: Of,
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
    let piece = |x: f32, y: f32, z: f32, s: (f32, f32, f32), of: Of| Piece { foot: Vec3::new(x, y, z), size: Vec3::new(s.0, s.1, s.2), of, tilt: 0.0 };
    let mut out = Vec::new();
    if leaf.slat_m > 0.0 {
        // Every slat rounds out a little over the seam below it.
        let n = (h / leaf.slat_m).round().max(1.0);
        let slat = h / n;
        out.push(piece(0.0, 0.0, 0.0, (w, h, d * 0.5), Of::Leaf));
        out.extend((0..n as usize).map(|i| piece(0.0, (i as f32 + 0.15) * slat, 0.0, (w, slat * 0.7, d), Of::Leaf)));
    } else if let Some((board, gap)) = leaf.boards {
        // The boards on one face; on the other the ledges, and the brace from the hinge's foot up to the free side, which carries it.
        let n = ((w + gap) / (board + gap)).round().max(1.0);
        let step = (w + gap) / n;
        out.extend((0..n as usize).map(|i| piece((i as f32 + 0.5) * step - (w + gap) * 0.5, 0.0, -d * 0.25, (step - gap, h, d * 0.5), Of::Leaf)));
        out.extend([LEDGES.0, LEDGES.1].map(|up| piece(0.0, up * h, d * 0.25, (w, LEDGE_M, d * 0.5), Of::Leaf)));
        let from = Vec2::new(LEDGE_M - w * 0.5, LEDGES.0 * h + LEDGE_M * 0.5);
        let way = Vec2::new(w * 0.5 - LEDGE_M, LEDGES.1 * h + LEDGE_M * 0.5) - from;
        out.push(Piece { tilt: -crate::det_math::atan2(way.x, way.y), ..piece(from.x, from.y, d * 0.21, (LEDGE_M, way.length(), d * 0.42), Of::Leaf) });
    } else if leaf.fields.is_empty() || w < 3.0 * STILE_M {
        out.push(piece(0.0, 0.0, 0.0, (w, h, d), Of::Leaf));
    } else {
        let inner = w - 2.0 * STILE_M;
        out.extend([-1.0, 1.0].map(|side: f32| piece(side * (w - STILE_M) * 0.5, 0.0, 0.0, (STILE_M, h, d), Of::Leaf)));
        // A rail under, between and over the fields.
        let ends = std::iter::once(0.0).chain(leaf.fields.iter().map(|f| f.1));
        let starts = leaf.fields.iter().map(|f| f.0).chain(std::iter::once(1.0));
        out.extend(ends.zip(starts).filter(|(from, to)| to > from).map(|(from, to)| piece(0.0, from * h, 0.0, (inner, (to - from) * h, d), Of::Leaf)));
        out.extend(leaf.fields.iter().map(|(from, to)| piece(0.0, from * h, 0.0, (inner, (to - from) * h, d * 0.5), Of::Leaf)));
    }
    if let Some(up) = leaf.handle_m.filter(|up| *up + 0.1 < h) {
        let x = w * 0.5 - HANDLE_IN_M;
        // A plate on both faces, and a lever on each that points to the hinge.
        out.push(piece(x, up - 0.08, 0.0, (0.035, 0.16, d + 0.008), Of::Metal));
        for face in [-1.0, 1.0] {
            let out_by = face * (d * 0.5 + 0.045);
            out.push(piece(x, up, face * (d * 0.5 + 0.025), (0.018, 0.018, 0.05), Of::Metal));
            out.push(piece(x - 0.05, up, out_by, (0.12, 0.018, 0.016), Of::Metal));
        }
    }
    out
}

/// How far past the leaf's edge a clamp reaches when it holds, and how far off a face the wheel stands, metres.
const CLAMP_OVER_M: f32 = 0.045;
pub const WHEEL_OFF_M: f32 = 0.085;

/// What a pressure door's wheel moves, on the face the leaf opens to (its low z side: the way `panel_motion`'s hinge turns): on each side
/// of the wheel a rod, an upright and the clamps on it, one piece of steel that goes back toward the wheel. `back`: 0 they hold, 1 the leaf
/// is free.
pub fn clamp_pieces(size: Vec3, c: &Clamped, back: f32) -> Vec<Piece> {
    let (w, h) = (size.x, size.y);
    let z = -(size.z * 0.5 + 0.014);
    let metal = |x: f32, y: f32, s: (f32, f32, f32)| Piece { foot: Vec3::new(x, y, z), size: Vec3::new(s.0, s.1, s.2), of: Of::Metal, tilt: 0.0 };
    let mut out = Vec::new();
    // Nearest the sill and the head a hand's breadth in, the rest evenly between them.
    let n = c.clamps.max(2);
    let up = |i: u32| 0.16 + (h - 0.32) * i as f32 / (n - 1) as f32;
    for side in [-1.0f32, 1.0] {
        let edge = w * 0.5 + CLAMP_OVER_M - c.drawn_m * back.clamp(0.0, 1.0);
        let upright = edge - 0.15;
        out.push(metal(side * upright, up(0) - 0.03, (0.026, up(n - 1) - up(0) + 0.06, 0.018)));
        out.push(metal(side * upright * 0.5, c.wheel_up_m - 0.013, (upright, 0.026, 0.018)));
        out.extend((0..n).map(|i| metal(side * (edge - 0.07), up(i) - 0.024, (0.14, 0.048, 0.028))));
    }
    out
}

/// The steel frame a pressure door of `size` shuts on, which stays where it is when the leaf moves: a band round the opening on both
/// faces of the wall, and the edge on the far side of the leaf with its rubber. The head and the two sides; the floor
/// runs through, so that nobody trips and a wheelchair rolls in.
pub fn frame_pieces(size: Vec3, c: &Clamped) -> Vec<Piece> {
    let (w, h, f) = (size.x, size.y, c.frame_m);
    let mut out = Vec::new();
    let mut round = |over: f32, broad: f32, z: f32, deep: f32, of: Of| {
        // `over`: how far its inner edge lies over the leaf.
        let x = w * 0.5 - over + broad * 0.5;
        out.extend([-1.0, 1.0].map(|side: f32| Piece { foot: Vec3::new(side * x, 0.0, z), size: Vec3::new(broad, h - over + broad, deep), of, tilt: 0.0 }));
        out.push(Piece { foot: Vec3::new(0.0, h - over, z), size: Vec3::new(w - 2.0 * over, broad, deep), of, tilt: 0.0 });
    };
    for face in [-1.0f32, 1.0] {
        round(-0.02, f, face * (c.frame_deep_m * 0.5 - 0.01), 0.02, Of::Metal);
    }
    let (rubber, stop) = (0.008, 0.02);
    round(0.03, 0.05, size.z * 0.5 + rubber + stop * 0.5, stop, Of::Metal);
    round(0.022, 0.03, size.z * 0.5 + rubber * 0.5, rubber, Of::Rubber);
    out
}

/// Where a pressure door's two wheels stand in the leaf's own frame, and which way each one's shaft points.
pub fn wheels(size: Vec3, c: &Clamped) -> [(Vec3, f32); 2] {
    [-1.0, 1.0].map(|face: f32| (Vec3::new(0.0, c.wheel_up_m, face * (size.z * 0.5 + WHEEL_OFF_M)), face))
}

/// A handwheel `r` metres from its middle to its rim, as triangles: each corner's place and the way its surface faces there. Its shaft
/// runs along z toward the leaf at low z, its rim lies across it.
pub fn wheel_mesh(r: f32) -> (Vec<(Vec3, Vec3)>, Vec<u32>) {
    use crate::det_math::{cos, sin};
    const TAU: f32 = std::f32::consts::TAU;
    let (mut v, mut t): (Vec<(Vec3, Vec3)>, Vec<u32>) = Default::default();
    // A bent round bar: rings of 8 corners about `along`, each joined to the next.
    let mut bar = |along: &[(Vec3, Vec3, Vec3)], thick: f32| {
        const SIDES: u32 = 8;
        let first = v.len() as u32;
        for (mid, e1, e2) in along {
            for k in 0..=SIDES {
                let a = k as f32 / SIDES as f32 * TAU;
                let n = *e1 * cos(a) + *e2 * sin(a);
                v.push((*mid + n * thick, n));
            }
        }
        for i in 0..along.len() as u32 - 1 {
            for k in 0..SIDES {
                let (a, b) = (first + i * (SIDES + 1) + k, first + (i + 1) * (SIDES + 1) + k);
                t.extend([a, a + 1, b + 1, a, b + 1, b]);
            }
        }
    };
    const ROUND: u32 = 40;
    let out_at = |a: f32| Vec3::new(cos(a), sin(a), 0.0);
    let rim: Vec<_> = (0..=ROUND).map(|i| out_at(i as f32 / ROUND as f32 * TAU)).map(|o| (o * r, o, Vec3::NEG_Z)).collect();
    bar(&rim, 0.013);
    for i in 0..3 {
        let o = out_at((i as f32 / 3.0 + 0.25) * TAU);
        let across = Vec3::Z.cross(o);
        // Dished: the hub lies deeper than the rim, so that knuckles clear the leaf.
        bar(&[(o * 0.02 - Vec3::Z * 0.03, across, Vec3::Z), (o * r * 0.55 - Vec3::Z * 0.02, across, Vec3::Z), (o * r, across, Vec3::Z)], 0.009);
    }
    // The hub and its shaft down to the leaf, and the hub's round end.
    bar(&[(Vec3::Z * -WHEEL_OFF_M, Vec3::X, Vec3::Y), (Vec3::Z * -0.045, Vec3::X, Vec3::Y)], 0.016);
    bar(&[(Vec3::Z * -0.045, Vec3::X, Vec3::Y), (Vec3::Z * -0.012, Vec3::X, Vec3::Y)], 0.032);
    for z in [-0.045, -0.012] {
        let (n, mid) = (if z < -0.03 { Vec3::NEG_Z } else { Vec3::Z }, v.len() as u32);
        v.push((Vec3::Z * z, n));
        v.extend((0..=8).map(|k| (out_at(k as f32 / 8.0 * TAU) * 0.032 + Vec3::Z * z, n)));
        t.extend((0..8).flat_map(|k| if n.z > 0.0 { [mid, mid + 1 + k, mid + 2 + k] } else { [mid, mid + 2 + k, mid + 1 + k] }));
    }
    (v, t)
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
        for id in ["swing", "room", "gate", "shutter", "roll", "pressure"] {
            assert!(styles.iter().any(|(s, _)| *s == id), "{id} has no leaf of its own");
        }
        for (id, leaf) in styles {
            for size in [Vec3::new(0.75, 2.05, 0.06), Vec3::new(0.95, 1.85, 0.06), Vec3::new(2.95, 2.55, 0.06), Vec3::new(0.3, 2.0, 0.06)] {
                let all = pieces(size, leaf);
                let (wood, metal): (Vec<Piece>, Vec<Piece>) = all.iter().partition(|p| p.of == Of::Leaf);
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

    fn pressure() -> Clamped {
        opening_styles().iter().find(|s| s.id == "pressure").and_then(|s| s.leaf.as_ref()?.clamped.clone()).expect("a pressure door's clamps")
    }

    /// ITS CLAMPS HOLD THE LEAF UNTIL THE WHEEL HAS DRAWN THEM BACK: shut, every one reaches past the leaf's edge into the frame; drawn
    /// back, none does, so the leaf can swing. And they are on the side the leaf opens to, where nothing stops them.
    #[test]
    fn a_pressure_door_s_clamps_hold_it_until_they_are_drawn_back() {
        let (c, size) = (pressure(), Vec3::new(0.89, 1.99, 0.06));
        let reach = |p: &Piece| p.foot.x.abs() + p.size.x * 0.5;
        let (shut, free) = (clamp_pieces(size, &c, 0.0), clamp_pieces(size, &c, 1.0));
        assert_eq!(shut.iter().filter(|p| reach(p) > size.x * 0.5 + 0.02).count(), 2 * c.clamps as usize, "{shut:?}");
        assert!(free.iter().all(|p| reach(p) < size.x * 0.5), "{free:?}");
        // The way panel_motion's hinge turns: from its hinge on the low x side a leaf goes to low z.
        let open = glam::Quat::from_rotation_y(crate::door_anim::panel_motion("pressure", 1.0, size.x, size.y).hinge) * Vec3::X;
        assert!(open.z < -0.99 && shut.iter().all(|p| p.foot.z + p.size.z * 0.5 <= -size.z * 0.5 + 1e-4), "{open}");
    }

    /// THE FRAME LETS THE LEAF OUT AND A PERSON THROUGH: nothing of it lies over the leaf on the side it opens to, its stop and its rubber do on
    /// the other, and what is left open is as wide as a wheelchair needs (815 mm, 32 inches, the ADA's least) and as high as a tall person.
    #[test]
    fn a_pressure_door_s_frame_lets_the_leaf_out_and_a_person_through() {
        let (c, size) = (pressure(), Vec3::new(0.89, 1.99, 0.06));
        let all = frame_pieces(size, &c);
        let (mut wide, mut high, mut over) = (size.x, size.y, 0);
        for p in &all {
            let inner = if p.foot.x == 0.0 { size.y - p.foot.y } else { size.x * 0.5 - (p.foot.x.abs() - p.size.x * 0.5) };
            if inner <= 0.0 {
                continue;
            }
            over += 1;
            assert!(p.foot.z - p.size.z * 0.5 >= size.z * 0.5 - 1e-4, "in the leaf's way: {p:?}");
            if p.foot.x == 0.0 {
                high = high.min(p.foot.y);
            } else {
                wide = wide.min(size.x - 2.0 * inner);
            }
        }
        assert!(over == 6 && wide >= 0.815 && high >= 1.95, "{over} pieces over the leaf, {wide} m wide, {high} m high");
    }

    /// A WHEEL IS ROUND AND SOLID: every triangle faces the way its corners do, its rim is where the data says, and it stands clear of the
    /// leaf far enough for a hand.
    #[test]
    fn a_wheel_is_round_and_clear_of_the_leaf() {
        let r = pressure().wheel_m;
        let (v, t) = wheel_mesh(r);
        for c in t.chunks(3) {
            let [a, b, d] = [v[c[0] as usize], v[c[1] as usize], v[c[2] as usize]];
            let out = (b.0 - a.0).cross(d.0 - a.0);
            assert!(out.dot(a.1 + b.1 + d.1) >= 0.0, "a triangle faces in: {a:?} {b:?} {d:?}");
        }
        let rim = v.iter().map(|(p, _)| p.truncate().length()).fold(0.0, f32::max);
        assert!((rim - r - 0.013).abs() < 1e-3, "{rim}");
        let behind = v.iter().filter(|(p, _)| p.truncate().length() > r * 0.8).map(|(p, _)| p.z).fold(f32::MAX, f32::min);
        assert!(WHEEL_OFF_M + behind > 0.05, "a hand's room behind the rim: {behind}");
    }
}
