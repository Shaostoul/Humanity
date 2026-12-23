//! THE LIGHT IN THE SHADE ON A RING'S OPEN DECK, the renderer's side (ship generator rung 3f,
//! 2026-12-22, docs/design/ship-generator.md section 9; the light itself:
//! `humanity_ship::ring_shade`).
//!
//! WHAT WAS WRONG. A surface the sunline does not reach had one fixed amount of light, 0.005, the
//! floor meant for a hull in space. So at noon, every wall and every underside on the deck was near
//! black but in a room holding its own light: the neighbours' house fronts, the garden walls, the
//! columns.
//!
//! WHAT DRAWS IT. Two lights, worked out each frame for the hour (`RingShade`), ride the camera
//! uniform: the sunlit ground's from below, and the ring's far side's from overhead. The shader
//! (80-fragment-shared.wgsl `ring_env`) gives a surface each by how far it faces it, the light of a
//! level edge between two bright halves (Lambert's own form factor, exact for a plane that wide),
//! times how much of each half it can see (`ring_visibility`). What it can see comes from ONE MORE
//! VIEW IN THE SHADOW ATLAS (renderer/local_shadows.rs): the deck from just under the roof, 256 m
//! across, which holds the height of whatever stands there. Eight spots of a 4 m disc over the point
//! say how open the air above it is, and eight more 3 m out from it say how much of the ground in
//! front of it the light falls on. So a wall under a deep eave, a passage and a porch are darker than
//! a wall in the open, and the inside of a closed shed is dark. The same view carries the sunline's
//! shadows on from where the near one ends, 16 m away, to 128 m.
//!
//! THE GROUND'S LIGHT IS THE GROUND'S OWN (`GroundSquares`): the average of the whole floor is a
//! garden's, and paving sends back over four times as much as grass, so beside a street the light from below is
//! the street's.
//!
//! A ROOM WITH A RECORD OF ITS OWN LIGHT keeps it alone (renderer/room_probes.rs), but one that
//! stands open to the deck's air (a garden, `RoomBox::open`): its lamps' light and this are both
//! there, so both are added.
//!
//! BUDGET (stated before it was built): at most 1.0 ms of graphics time a frame at Full and 0.2 at
//! Simplified, which has no wide view and takes one figure for how open the deck is
//! (`RING_FAR_SEEN`); no video memory of its own (a tile of the atlas); nothing sent, saved or kept
//! across frames.

use glam::Vec3;

/// THE GROUND ROUND THE EYE, square by square: what each sends up over the floor's average, for the
/// light from below (`RingShade::from_below`). They ride in the shadow table after its views; what is
/// in them is `humanity_ship::ring_ground`'s.
#[derive(Debug, Clone, PartialEq)]
pub struct GroundSquares {
    /// Where the eye is among them (round the ring, along it), a square's side in metres, and the
    /// largest ratio they hold.
    pub head: [f32; 4],
    /// That eye, in the render frame.
    pub eye: Vec3,
    /// Three ratios packed in each, a row along the ring at a time.
    pub squares: Vec<f32>,
}

impl GroundSquares {
    /// Put them after `rows`' views, `wide` being the first row of the wide view's, which says where
    /// they start (the shader's `ring_ground`).
    pub fn append(&self, rows: &mut Vec<[f32; 4]>, wide: usize) {
        rows[wide + 6][3] = rows.len() as f32;
        rows.push(self.head);
        rows.push(self.eye.extend(0.0).to_array());
        rows.extend(self.squares.chunks(4).map(|c| std::array::from_fn(|i| c.get(i).copied().unwrap_or(0.0))));
    }
}

/// The shade's light this frame, while the camera is inside a ring of the world ship.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingShade {
    /// Mean radiance (irradiance over pi) from overhead and from the ground.
    pub from_above: [f32; 3],
    pub from_below: [f32; 3],
    /// The deck's radius from the axis, and the ring's two ends along the axis from the point
    /// nearest the camera (`CameraUniforms::ring_light` row 0), metres.
    pub floor_radius_m: f32,
    pub ends_m: [f32; 2],
    /// How far the camera is over the deck, and the lowest of the roof over it.
    pub eye_m: f32,
    pub roof_m: f32,
}

impl RingShade {
    /// `CameraUniforms::ring_shade`: from above, with the deck's radius (0 while there is none);
    /// from below; the ring's ends.
    pub fn rows(&self) -> [[f32; 4]; 3] {
        let (a, b) = (self.from_above, self.from_below);
        [[a[0], a[1], a[2], self.floor_radius_m], [b[0], b[1], b[2], 0.0], [self.ends_m[0], self.ends_m[1], 0.0, 0.0]]
    }

    /// The point of the deck under `eye`, `up` its up.
    pub fn deck_under(&self, eye: Vec3, up: Vec3) -> Vec3 {
        eye - up * self.eye_m
    }

    /// How far over the deck the views of what stands on it look from: a little under the roof, whose
    /// ribs, gutters and glass have their share of the light taken out of the sunline already
    /// (data/ship/sunline.ron's 0.72), so a view from above them would take it out twice.
    pub fn view_top_m(&self) -> f32 {
        (self.roof_m - 2.0).max(4.0)
    }
}
