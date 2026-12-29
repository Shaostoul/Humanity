//! WHAT AN EYE TAKES FOR WHITE (2026-12-23, docs/design/lighting.md section 2.9).
//!
//! A sheet of paper looks white by the Sun and nearly white under a lamp whose light holds a third as
//! much blue, because each of the three kinds of cone in an eye turns itself down to the light it gets.
//! Without that a picture of a lamp-lit street is orange all over, which is how a camera set for daylight shows
//! it and how nobody standing there does.
//!
//! Von Kries' rule, but only part of the way, since real eyes never get all the way there: the white settled on lies
//! between the light's and the screen's own, on the geometric mean weighted by [`Numbers::share`] (Shen and Fairchild,
//! 2023; how far, CIECAM02 says: 0.83 to 0.87 from a lamp-lit street to a room). More than half of it is there at once
//! and the rest comes with a half-life of about 20 seconds (Rinner and Gegenfurtner, 2000).
//!
//! Red, green and blue each by itself, and not the cones of CAT16 as until 2026-12-25: the renderer lights a paint channel by
//! channel, so only this gives every paint its own colour back. The cones' answers overlap, and what they give a strong
//! colour too much of is blue: under a deep amber lamp a yellow wall came out grey and a red one purple.
//!
//! The light is the light that falls round the eye and on the ground before it (`exposure.rs` `Falls`), not the colour of what
//! is in view: a forest stays green and a desert stays red. And it is white only for what it lights ([`White::shown`]): before that a
//! lit window across an amber street was bright blue.

use glam::{Mat3, Vec3};
use serde::Deserialize;

/// How far and how fast (`white` in data/lighting/exposure.ron).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// How far an eye goes from the screen's white (0) to the light's (1).
    pub share: f32,
    /// How much of that is there at once, 0 to 1.
    pub at_once: f32,
    /// Seconds in which half of the rest comes.
    pub half_life_s: f32,
    /// Degrees the Sun stands over the horizon: from the first down to the second, less and less of an evening's colour is taken for
    /// white, until the third none, and from there to the fourth it comes back ([`Numbers::evening_at`]).
    pub evening: (f32, f32, f32, f32),
}

impl Numbers {
    /// What is wrong with them.
    pub fn check(&self) -> Result<(), String> {
        let share = |v: f32| (0.0..=1.0).contains(&v);
        let (a, b, c, d) = self.evening;
        if !(a > b && b > c && c > d && a <= 90.0 && d >= -90.0) {
            return Err("white: evening is four falling numbers of degrees".into());
        }
        if share(self.share) && share(self.at_once) && self.half_life_s >= 0.0 { Ok(()) } else { Err("white: share and at_once are 0 to 1, and half_life_s is not negative".into()) }
    }
}

impl Numbers {
    /// NOBODY TAKES A SUNSET FOR WHITE (2026-12-26). How much of the Sun's and the sky's light counts as plain white with the Sun `high` (the
    /// sine of its height), 0 to 1. An eye gets used to a lamp's yellow in a room it stays in; an evening's colours change faster than that
    /// and fill the sky, and a camera is set for daylight there. Whitened, violet clouds over the sea were a brown gray.
    pub fn evening_at(&self, high: f32) -> f32 {
        let (a, b, c, d) = self.evening;
        let h = high.clamp(-1.0, 1.0).asin().to_degrees();
        ((a - h) / (a - b)).min((h - d) / (c - d)).clamp(0.0, 1.0)
    }
}

/// "At once" is a half-life of 40 to 70 thousandths of a second.
const AT_ONCE_S: f32 = 0.06;
/// Where next to nothing falls an eye goes back to the screen's white: a tenth of a starry sky's light, in the scene's units.
const HARDLY_ANY: f32 = 4.0e-10;

/// The least of a colour a light is taken to hold, of its brightness: a pure red lamp has no blue at all.
const LEAST: f32 = 0.01;

fn luminance(c: Vec3) -> f32 {
    c.dot(Vec3::new(0.212_672_9, 0.715_152_2, 0.072_175))
}

/// A light of this colour and a brightness of one, as powers of e.
fn answers(light: Vec3) -> Vec3 {
    let c = (light / luminance(light)).max(Vec3::splat(LEAST));
    Vec3::new(c.x.ln(), c.y.ln(), c.z.ln())
}

/// One eye's white. It starts at the screen's own.
/// reuse: not a reuse: getting used to a light takes time, as it does for an eye; with the reuse switch off
/// `exposure.rs` takes every step whole.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct White {
    quick: Vec3,
    slow: Vec3,
    /// How much light it is, over pi.
    bright: f32,
}

/// How a picture is shown to it (`present.wgsl` `as_used_to`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shown {
    /// What the picture's light is multiplied by.
    pub to: Mat3,
    /// One over the light of a white page there, as the picture holds it; last, one over how far its colour is from the
    /// screen's white (in doublings, squared), 0 where it is that white.
    pub page: [f32; 4],
}

impl Shown {
    /// As a camera set for daylight takes it.
    pub const PLAIN: Self = Self { to: Mat3::IDENTITY, page: [0.0; 4] };
}

impl Default for White {
    fn default() -> Self {
        let screen = answers(Vec3::ONE);
        Self { quick: screen, slow: screen, bright: 0.0 }
    }
}

impl White {
    /// `dt` seconds under `light` (red, green, blue, in the scene's units); `whole` gets there now.
    pub fn step(&mut self, light: Vec3, dt: f32, n: &Numbers, whole: bool) {
        if !light.is_finite() {
            return;
        }
        let to = answers(light.max(Vec3::ZERO) + HARDLY_ANY);
        let gone = |half: f32| if whole || half <= 0.0 { 1.0 } else { 1.0 - (-dt.max(0.0) / half).exp2() };
        self.quick += (to - self.quick) * gone(AT_ONCE_S);
        self.slow += (to - self.slow) * gone(n.half_life_s);
        self.bright += (luminance(light.max(Vec3::ZERO)) - self.bright) * gone(AT_ONCE_S);
    }

    /// What the picture's light is multiplied by, so that this eye's white is shown as the screen's. A white thing keeps
    /// its brightness.
    pub fn matrix(&self, n: &Numbers) -> Mat3 {
        let white = self.slow.lerp(self.quick, n.at_once);
        let turned = (answers(Vec3::ONE) - white) * n.share;
        let m = Mat3::from_diagonal(turned.exp());
        m * (1.0 / luminance(m * white.exp()))
    }
}

impl White {
    /// How a picture multiplied by `exposure` is shown to it. Only what this light can light is seen by it: a thing with a
    /// lamp of its own keeps that lamp's colour, since each part of an eye gets used to what it looks at.
    pub fn shown(&self, n: &Numbers, exposure: f32) -> Shown {
        let colour = self.slow.lerp(self.quick, n.at_once).exp();
        let page = (colour.max(Vec3::splat(1.0e-3)) * (self.bright + HARDLY_ANY) * exposure.max(1.0e-9)).recip();
        let log = Vec3::new(page.x.log2(), page.y.log2(), page.z.log2());
        let far = (log - (log.x + log.y + log.z) / 3.0).length_squared();
        let near = if far > 1.0e-3 && page.is_finite() { page.extend(1.0 / far) } else { glam::Vec4::ZERO };
        Shown { to: self.matrix(n), page: near.to_array() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const N: Numbers = Numbers { share: 0.64, at_once: 0.6, half_life_s: 20.0, evening: (12.0, 4.0, -8.0, -14.0) };
    /// The light of a lamp of 2,700 K.
    const LAMP: Vec3 = Vec3::new(1.0, 0.54, 0.16);

    fn used_to(light: Vec3) -> White {
        let mut w = White::default();
        w.step(light, 0.0, &N, true);
        w
    }

    /// Paper by daylight is left alone, by lamplight it is nearly white and still warm, and as bright as it was.
    /// Seen red 2026-12-23 with the share left out (white, no warmth) and with the brightness not kept.
    #[test]
    fn paper_under_a_lamp_is_nearly_white() {
        let same = used_to(Vec3::splat(0.7)).matrix(&N) * Vec3::ONE;
        assert!((same - Vec3::ONE).abs().max_element() < 1e-4, "daylight: {same}");
        let paper = used_to(LAMP * 0.01).matrix(&N) * LAMP;
        assert!((luminance(paper) / luminance(LAMP) - 1.0).abs() < 1e-4, "as bright: {paper}");
        let (was, is) = (LAMP.x / LAMP.z, paper.x / paper.z);
        assert!((1.3..2.4).contains(&is), "red over blue {was}, then {is}");
        let all = used_to(LAMP).matrix(&Numbers { share: 1.0, ..N }) * LAMP;
        assert!((all / luminance(all) - Vec3::ONE).abs().max_element() < 1e-3, "a share of one goes all the way: {all}");
        let none = used_to(LAMP).matrix(&Numbers { share: 0.0, ..N }) * LAMP;
        assert!((none - LAMP).abs().max_element() < 1e-4, "a share of none leaves it as it is: {none}");
    }

    /// A PAINT KEEPS ITS OWN COLOUR UNDER A LAMP: beside a white page it sends back of each colour what it does by day.
    /// Seen red 2026-12-25 with CAT16's cones: the yellow was seen as (0.84, 0.43, 0.15), eleven times its blue.
    #[test]
    fn a_paint_is_its_own_colour_beside_the_page() {
        for light in [LAMP, Vec3::new(1.0, 0.312, 0.033)] {
            let m = used_to(light).matrix(&Numbers { share: 0.85, ..N });
            for paint in [Vec3::new(0.73, 0.40, 0.013), Vec3::new(0.61, 0.071, 0.026), Vec3::new(0.045, 0.133, 0.017)] {
                let beside = (m * (paint * light)) / (m * light);
                assert!((beside - paint).abs().max_element() < 1.0e-3, "{paint} is seen as {beside}");
            }
        }
    }

    /// A red alarm lamp still makes a red room, and no light gives a colour that is not one.
    #[test]
    fn a_strong_colour_stays_that_colour() {
        for (light, first) in [(Vec3::X, 0), (Vec3::Y, 1), (Vec3::Z, 2), (Vec3::new(1.0, 0.0, 1.0), 0)] {
            let seen = used_to(light).matrix(&N) * light;
            assert!(seen.is_finite() && seen[first] >= seen.max_element() * 0.999, "{light} is seen as {seen}");
        }
    }

    /// Over half at once, half of the rest in twenty seconds, all of it in two minutes; and in the dark back again.
    /// Seen red with one half-life for both parts.
    #[test]
    fn the_first_half_is_quick_and_the_rest_is_slow() {
        let (from, to) = (White::default().matrix(&N) * LAMP, used_to(LAMP).matrix(&N) * LAMP);
        let blue = |w: &White| { let c = w.matrix(&N) * LAMP; ((c.z / c.x).ln() - (from.z / from.x).ln()) / ((to.z / to.x).ln() - (from.z / from.x).ln()) };
        let mut w = White::default();
        for (seconds, least, most) in [(0.5, 0.55, 0.68), (19.5, 0.75, 0.85), (100.0, 0.97, 1.0)] {
            for _ in 0..(seconds * 60.0) as u32 {
                w.step(LAMP, 1.0 / 60.0, &N, false);
            }
            assert!((least..=most).contains(&blue(&w)), "{seconds} s more: {}", blue(&w));
        }
        w.step(Vec3::ZERO, 0.0, &N, true);
        assert!((w.matrix(&N) * Vec3::ONE - Vec3::ONE).abs().max_element() < 1e-4, "in the dark");
        let kept = w;
        w.step(Vec3::splat(f32::NAN), 1.0, &N, false);
        assert_eq!(w, kept, "a reading that is no number changes nothing");
    }

    /// The evening's colours stay, by day and at night an eye gets used to the light as ever, and between it goes gently.
    #[test]
    fn nobody_takes_a_sunset_for_white() {
        let at = |degrees: f32| (N.evening_at(degrees.to_radians().sin()) * 100.0).round();
        assert_eq!([90.0, 30.0, 12.0, 8.0, 4.0, 0.0, -8.0, -11.0, -14.0, -60.0].map(at), [0.0, 0.0, 0.0, 50.0, 100.0, 100.0, 100.0, 50.0, 0.0, 0.0]);
        assert!(N.check().is_ok());
        assert!(Numbers { evening: (4.0, 12.0, -8.0, -14.0), ..N }.check().is_err());
    }
}
