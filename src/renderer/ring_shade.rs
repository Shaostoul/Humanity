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
        rows[wide + 6][2] = rows.len() as f32;
        rows.push(self.head);
        rows.push(self.eye.extend(0.0).to_array());
        rows.extend(self.squares.chunks(4).map(|c| std::array::from_fn(|i| c.get(i).copied().unwrap_or(0.0))));
    }
}

/// WHERE THE SHIP'S OWN LIGHT IS (2026-12-23, BUG-726): its rings from the first one's fore end to the
/// disc at the stern, over their floor, from the axis outward. `engine::zone_view::ring_light` works
/// it out each frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingPlace {
    /// The point of the axis nearest the camera, and the axis's direction, in the render frame.
    pub axis: Vec3,
    pub along: Vec3,
    pub floor_radius_m: f32,
    pub hull_radius_m: f32,
    /// From where to where along the axis from `axis`, metres.
    pub ends_m: [f32; 2],
    /// Whether the camera is in one of the rings.
    pub inside: bool,
    /// Whether the shadow views look along the ring's light: from in it, and from a little before its glass.
    pub viewed: bool,
}

/// A key light: the way to it, its colour, how strong.
pub type KeyLight = ([f32; 3], [f32; 3], f32);

/// WHOSE LIGHT EACH PLACE HAS (`Renderer::ring_light`). Near the world ship two key lights are there at
/// once, the ship's own in its rings and the Sun or the Moon outside, and a surface takes the one of the
/// place it stands in (80-fragment-shared.wgsl `stand_at`), so a ring looks the same from both sides of its glass.
/// `Renderer::cur_sun` is the light where the camera is.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct RingLights {
    /// `CameraUniforms::ring_light` and `CameraUniforms::ring_key`; zeros far from the world ship.
    pub rows: [[[f32; 4]; 2]; 2],
    /// The ring's light while the shadow views look along it.
    pub near: Option<KeyLight>,
}

impl RingLights {
    /// `own` is the ring's light at the camera, `outside` the one outside.
    pub fn new(place: &RingPlace, own: KeyLight, outside: KeyLight) -> Self {
        let (_, c, i) = if place.inside { outside } else { own };
        let flag = |b: bool| if b { 1.0 } else { 0.0 };
        let [from, to] = place.ends_m;
        Self {
            rows: [
                [place.axis.extend(flag(place.inside)).to_array(), place.along.extend(flag(place.viewed)).to_array()],
                [[c[0], c[1], c[2], i], [place.floor_radius_m, from, to, place.hull_radius_m]],
            ],
            near: place.viewed.then_some(own),
        }
    }
}

impl super::Renderer {
    /// The key light round the eye, which the shadow views look along and the rooms' windows let in.
    pub(super) fn near_light(&self) -> KeyLight {
        self.ring_light.near.unwrap_or(self.cur_sun)
    }
}

/// The shade's light this frame, while the camera is inside a ring of the world ship.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RingShade {
    /// Mean radiance (irradiance over pi) from overhead and from the ground.
    pub from_above: [f32; 3],
    pub from_below: [f32; 3],
    /// How much of `from_above` the roof's own panes send, a sky by day (data/ship/sunline.ron `sky`).
    pub panes: [f32; 3],
    /// How strong the light straight down is, which the shader may hold back (`rows`).
    pub key: f32,
    /// The deck's radius from the axis, and the two ends of the rings along the axis from the point
    /// nearest the camera (`RingPlace::ends_m`), metres.
    pub floor_radius_m: f32,
    pub ends_m: [f32; 2],
    /// How much of the strip's light goes out along the ship, 0 to 1, and half its width in metres
    /// (`humanity_ship::sunline::Sunline`): what lights a wall that faces fore or aft.
    pub along: f32,
    pub strip_half_m: f32,
    /// How far the camera is over the deck, and the lowest of the roof over it.
    pub eye_m: f32,
    pub roof_m: f32,
    /// The lamps' even light in the halls under the deck (engine/ways_look.rs `even_light`): mean radiance on a floor, and how
    /// far from the axis the halls begin, metres. Zeros: none.
    pub hall: [f32; 4],
}

impl RingShade {
    /// `CameraUniforms::ring_shade`: from above, with the deck's radius (0 while there is none);
    /// from below, with the panes' part of the first, 8 bits a colour in one whole number; the ring's ends, and the strip's
    /// share along the ship and half width; the halls' light and where they begin.
    ///
    /// `exposure` is the view's (`CameraUniforms::exposure`). From a dim room the light straight down is held back so that the garden
    /// is no white hole (80-fragment-shared.wgsl `sun_shown`), and all that comes of it is held back as much (2026-12-25): when it was
    /// not, the shade outside a window was brighter than the sunlit ground, and all of it one pale sheet.
    pub fn rows(&self, exposure: [f32; 4]) -> [[f32; 4]; 4] {
        let white = self.key * std::f32::consts::FRAC_1_PI * exposure[0];
        let held = if exposure[3] <= 0.0 || white <= exposure[3] { 1.0 } else { exposure[3] / white };
        let (a, b) = (self.from_above.map(|v| v * held), self.from_below.map(|v| v * held));
        let part = |i: usize| (self.panes[i] / self.from_above[i].max(1.0e-20) * 255.0).round().clamp(0.0, 255.0);
        let panes = part(0) * 65536.0 + part(1) * 256.0 + part(2);
        [[a[0], a[1], a[2], self.floor_radius_m], [b[0], b[1], b[2], panes], [self.ends_m[0], self.ends_m[1], self.along, self.strip_half_m], self.hall]
    }

    /// The point of the deck under `eye`, `up` its up.
    pub fn deck_under(&self, eye: Vec3, up: Vec3) -> Vec3 {
        eye - up * self.eye_m
    }

    /// How far the edge of the strip of light is from its middle, seen from the deck, as a slope: what its shadows blur by for
    /// each metre between a thing and what its shadow falls on.
    pub fn strip_slope(&self) -> f32 {
        self.strip_half_m / self.floor_radius_m.max(1.0)
    }

    /// How far over the deck the views of what stands on it look from: a little under the roof, whose
    /// ribs, gutters and glass have their share of the light taken out of the sunline already
    /// (data/ship/sunline.ron's 0.72), so a view from above them would take it out twice.
    pub fn view_top_m(&self) -> f32 {
        (self.roof_m - 2.0).max(4.0)
    }
}

#[cfg(all(test, feature = "native"))]
#[path = "ring_shade_tests.rs"]
mod tests;
