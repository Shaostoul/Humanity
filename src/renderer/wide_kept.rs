//! THE WIDE VIEW, DRAWN EVERY FOURTH PICTURE (2027-01-01, docs/design/ship-generator.md section 9, 3f).
//!
//! On a ring's deck one of the Sun's views looks down on 128 m either side of you at 25 cm a texel: it says how open every shaded
//! place is, and carries the sunline's shadows on past the nearer views, which end 64 m off. Every home, tree and street that far
//! was drawn into it for every picture, 1.2 to 1.9 ms of the card's time, and hardly any of it had moved by a texel. So it has a
//! place of its own in the atlas's second layer, which nothing else empties, and is drawn again every fourth picture; until then it is
//! looked up from where it was drawn. What moves through it past 64 m off is at most three pictures behind, under a shadow that the sunline's strip
//! blurs over a metre.

use glam::{Mat4, Quat, Vec3};

/// Pictures to one drawing.
pub const EVERY: u32 = 4;
/// Nor is it kept when you are so far from where it was drawn, metres: you were set down somewhere else.
const AWAY_M: f32 = 6.0;
/// Nor when the light comes from so far elsewhere (the cosine of half a degree).
const SAME_WAY: f32 = 0.99996;

#[derive(Debug, Clone, Copy)]
struct Drawn {
    /// From the home's own space, which goes on with the ship, as the frame's space does not.
    view: Mat4,
    toward: Vec3,
    under: Vec3,
    /// The atlas's side, the view's, and how far it looks: another level's view is another view.
    size: (u32, u32, f32),
    /// Pictures since.
    since: u32,
}

/// What this picture looks it up by.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    pub view: Mat4,
    pub toward: Vec3,
    /// Whether it is drawn in this picture.
    pub draw: bool,
}

/// reuse: site: the wide view of an earlier picture, for three more at the most; with reuse off it is drawn for every one.
#[derive(Debug, Default)]
pub struct WideKept {
    drawn: Option<Drawn>,
    /// Showcase pin `wide_every` "1": drawn for every picture, as before 2027-01-01 (the red twin).
    pub off: bool,
}

/// Where it lies: its first texel across and down the atlas's second layer. The small maps of the lamps leave that
/// corner free (`kept_lamps::corner`).
pub fn corner(atlas: u32, side: u32) -> (u32, u32) {
    (atlas - side, atlas - side)
}

/// Whether a view of this side has a place in the second layer of an atlas this wide.
pub fn has_room(atlas: u32, side: u32) -> bool {
    side > 0 && side <= atlas / 4
}

impl WideKept {
    /// The atlas is another one.
    pub fn forget(&mut self) {
        self.drawn = None;
    }

    /// This picture's view: `fresh` is the one it would be drawn with now, `under` the place on the deck it is centred on, both in the
    /// frame's space, where the home stands at `home` (its turn, its place).
    pub fn choose(&mut self, fresh: Mat4, toward: Vec3, under: Vec3, size: (u32, u32, f32), home: (Quat, Vec3), reuse: bool) -> Shown {
        let out = Mat4::from_rotation_translation(home.0, home.1);
        let back = out.inverse();
        let (way, at) = (back.transform_vector3(toward), back.transform_point3(under));
        let still = |d: &Drawn| d.since + 1 < EVERY && d.size == size && d.under.distance(at) < AWAY_M && d.toward.dot(way) > SAME_WAY;
        if let Some(d) = self.drawn.as_mut().filter(|d| reuse && !self.off && still(d)) {
            d.since += 1;
            return Shown { view: d.view * back, toward: out.transform_vector3(d.toward), draw: false };
        }
        self.drawn = Some(Drawn { view: fresh * out, toward: way, under: at, size, since: 0 });
        Shown { view: fresh, toward, draw: true }
    }
}

#[cfg(test)]
#[path = "wide_kept_tests.rs"]
mod tests;
