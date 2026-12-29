//! WHAT AN EYE MAKES OF SOMETHING MUCH BRIGHTER THAN THE REST (2026-12-23, docs/design/lighting.md section 2.8b).
//!
//! From a dark street a lit room is two hundred times brighter than the ground in front of it. A camera set for the street
//! shows the window as a white hole; a person there sees the lamp, the wallpaper and who is home, because the few cells that look at the
//! window have closed down by themselves. The Sun's light on things was held to that already (`sun_shown`); this does
//! the same for everything else, once the picture is finished: what is up to [`Numbers::beyond`] times as bright as what
//! the eye is used to is shown as it is, and of every doubling past that a share is left ([`Numbers::keeps`]). Its colour
//! stays. How far it closes down goes by the bright things round a spot, so the room behind a window keeps its light and
//! dark; and only by the bright ones, so the window gets no rim and the wall beside it no halo.
//!
//! AND MUCH DARKER (2026-12-24). At noon on the town square the ground was right and the roof's dark steel over it, a tenth as bright as
//! what the eye is used to, a black shape: a screen shows a hundredth of its white as next to nothing, where a person there sees the ribs
//! and the bolts, because the cells that look at the roof have opened. So by day what is under [`Dark::below`] times what the eye is used to
//! is lifted by half of what it lacks, and by the dark things round it as above, so it keeps its own light and dark. In rooms and
//! under the stars nothing is: there the eye as a whole has opened already, and what is dark is meant to be.
//!
//! AND UNDER THE LAMPS OF A STREET OR A SQUARE ([`Dark::at_night`], 2026-12-26). There a pale face gets five times the light a very dark one
//! sends back, and the tone curve, which is steep near black, showed it twelve times as bright: a dark face three metres off had no eyes and no
//! mouth. The people there see both.
//!
//! `present.wgsl` `own_share` does both, on what [`Numbers::told`] and [`Dark::told`] send.

use serde::Deserialize;

use super::curve::LUX_PER_UNIT;

/// Where it begins and how much it does (`own` in data/lighting/exposure.ron).
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Numbers {
    /// How many times as bright as what the eye is used to a thing is before that part of the eye closes down: for what the eye is
    /// used to (nits, rising) and how many times that is. Even steps between, in doublings.
    pub beyond: [(f32, f32); 3],
    /// How much of each doubling past that is still seen: 1 is none held back, 0 all of it.
    pub keeps: f32,
    pub dark: Dark,
}

/// The same for what is much darker, by day.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Dark {
    /// Under what share of what the eye is used to that part of it opens.
    pub below: f32,
    /// How much of each halving under that is still seen.
    pub keeps: f32,
    /// The most it is lifted, times.
    pub most: f32,
    /// What the eye is used to, in nits, where it begins to do so and where it does so in full.
    pub by_day: (f32, f32),
    pub at_night: Lamps,
}

/// The same under the lamps of a street or a square. A dark face there is a fifth of what the eye is used to and a dark roof a tenth, so it begins
/// sooner and does less than by day.
#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lamps {
    pub below: f32,
    pub keeps: f32,
    pub most: f32,
    /// What the eye is used to, in nits: where it begins, where it is in full, until where, and where it has ended.
    pub nits: (f32, f32, f32, f32),
}

/// 0 at `from` and 1 at `to`, in doublings and rounded off.
fn rises(v: f32, from: f32, to: f32) -> f32 {
    let t = ((v.max(1.0e-9) / from).log2() / (to / from).log2()).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl Dark {
    /// How far it is day out of doors for an eye used to `used_to` nits: 0 at night and in a room, 1 in full.
    pub fn day(&self, used_to: f32) -> f32 {
        rises(used_to, self.by_day.0, self.by_day.1)
    }

    /// How far such an eye is under the lamps of a street, 0 to 1.
    pub fn under_lamps(&self, used_to: f32) -> f32 {
        let (from, full, until, none) = self.at_night.nits;
        rises(used_to, from, full) * (1.0 - rises(used_to, until, none))
    }

    /// For the present pass, as [`Numbers::told`]: the light it begins under (0: never), what is left of a halving, the most it lifts.
    pub fn told(&self, exposure: f32, used_to: f32) -> [f32; 4] {
        // Never both: `at_night` ends before `by_day` begins (check).
        let (does, below, keeps, most) = match self.under_lamps(used_to) {
            lit if lit > 0.0 => (lit, self.at_night.below, self.at_night.keeps, self.at_night.most),
            _ => (self.day(used_to), self.below, self.keeps, self.most),
        };
        if !(does > 0.0) {
            return [0.0; 4];
        }
        [below * exposure * used_to / LUX_PER_UNIT, 1.0 - does * (1.0 - keeps), most, 0.0]
    }
}

impl Numbers {
    /// How many times as bright a thing is before an eye used to `used_to` nits closes down on it.
    pub fn times(&self, used_to: f32) -> f32 {
        let [a, b, c] = self.beyond;
        let (from, to) = if used_to < b.0 { (a, b) } else { (b, c) };
        from.1 + (to.1 - from.1) * ((used_to.max(1.0e-9) / from.0).log2() / (to.0 / from.0).log2()).clamp(0.0, 1.0)
    }

    /// What is wrong with them.
    pub fn check(&self) -> Result<(), String> {
        let [a, b, c] = self.beyond;
        if !(a.0 > 0.0 && b.0 > a.0 && c.0 > b.0 && c.0.is_finite() && self.beyond.iter().all(|p| p.1 >= 1.0 && p.1.is_finite()) && (0.0..=1.0).contains(&self.keeps)) {
            return Err("own: beyond is three rising numbers of nits, each with 1 or more times, and keeps is 0 to 1".into());
        }
        let d = &self.dark;
        let fine = (0.0..=1.0).contains(&d.below) && (0.0..=1.0).contains(&d.keeps) && d.most >= 1.0 && d.most.is_finite() && d.by_day.0 > 0.0 && d.by_day.1 > d.by_day.0 && d.by_day.1.is_finite();
        let (l, share) = (&d.at_night, |v: f32| (0.0..=1.0).contains(&v));
        let (from, full, until, none) = l.nits;
        let night = share(l.below) && share(l.keeps) && l.most >= 1.0 && l.most.is_finite() && from > 0.0 && full > from && until >= full && none > until && none <= d.by_day.0;
        if fine && night { Ok(()) } else { Err("own.dark: below and keeps are 0 to 1, most is 1 or more, by_day two rising numbers of nits, and at_night the same with four that end before by_day".into()) }
    }

    /// For the present pass, on light multiplied by `exposure`, to an eye used to `used_to` nits: the light it begins at (0:
    /// never), and what is left of a doubling.
    pub fn told(&self, exposure: f32, used_to: f32) -> [f32; 2] {
        [self.times(used_to) * exposure * used_to / LUX_PER_UNIT, self.keeps]
    }
}

#[cfg(test)]
mod tests {
    use super::super::curve::Look;
    use super::*;

    /// By day nothing on the ground is held back, white paper in full sun included; in a dark street a lit room is.
    /// Seen red 2026-12-23 with the exposure left out.
    #[test]
    fn by_day_nothing_is_held_back_and_at_night_a_lit_room_is() {
        let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
        let shown = |nits: f32, used_to: f32| {
            let e = look.exposure_for(used_to);
            (nits * e / LUX_PER_UNIT, look.own.told(e, used_to)[0])
        };
        for (nits, used_to, held, what) in [
            (36_000.0, 7300.0, false, "a white page at noon"),
            (36_000.0, 16_000.0, false, "the same on a beach"),
            (50.0, 30.0, false, "a lit wall from inside its room"),
            (1.7, 0.4, false, "the pool under a street lamp"),
            (40.0, 0.4, true, "a lit room from the street"),
            (4000.0, 0.4, true, "a lamp's own face"),
        ] {
            let (light, from) = shown(nits, used_to);
            assert_eq!(light > from, held, "{what}: {light} against {from}");
        }
        let [a, b, c] = look.own.beyond;
        assert!(Numbers { beyond: [a, (b.0, 0.5), c], ..look.own }.check().is_err() && Numbers { beyond: [b, a, c], ..look.own }.check().is_err() && Numbers { keeps: 1.5, ..look.own }.check().is_err());
        assert!(Numbers { dark: Dark { by_day: (900.0, 300.0), ..look.own.dark }, ..look.own }.check().is_err());
        assert!(Numbers { dark: Dark { at_night: Lamps { nits: (0.4, 1.0, 8.0, 900.0), ..look.own.dark.at_night }, ..look.own.dark }, ..look.own }.check().is_err());
    }

    /// From a lamp-lit street a lit room is shown little brighter than from inside it, so its brown wood is brown: at twice that brown
    /// has nowhere to go but pale pink. Under the stars the ship's far windows stay as bright as they were.
    /// Seen red 2026-12-24 with 8 for the street too: 0.77.
    #[test]
    fn a_room_seen_from_the_street_keeps_its_browns() {
        let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
        let shown = |nits: f32, used_to: f32| {
            let e = look.exposure_for(used_to);
            let [from, keeps] = look.own.told(e, used_to);
            from * (nits * e / LUX_PER_UNIT / from).powf(keeps)
        };
        let room = shown(200.0, 1.0);
        assert!((0.3..0.5).contains(&room), "a lit room is shown at {room}");
        assert!((look.own.times(0.001) - 8.0).abs() < 1.0e-4 && (look.own.times(5000.0) - 8.0).abs() < 1.0e-4, "by starlight and by day as before");
    }

    /// The dark steel over a sunlit square is lifted, and a dark face under a square's lamps; what the light itself falls on is not, and nothing is
    /// under the stars or in a lit room.
    #[test]
    fn the_dark_is_opened_for_by_day_and_under_lamps() {
        let look = Look::parse(humanity_core::embedded_data::LIGHTING_EXPOSURE_RON).expect("it reads");
        for (nits, used_to, lifted, what) in [
            (300.0, 4000.0, true, "the roof's steel over the square at noon"),
            (2500.0, 4000.0, false, "a lawn in the light"),
            (2.0, 120.0, false, "under a table in a room by day"),
            (0.01, 0.4, false, "a yard past the street lamps"),
            (0.12, 1.5, true, "a dark face in a lit square"),
            (1.2, 1.5, false, "the paving it stands on"),
            (2.0, 40.0, false, "under a table in a lit room"),
        ] {
            let e = look.exposure_for(used_to);
            let [under, keeps, most, _] = look.own.dark.told(e, used_to);
            assert_eq!(nits * e / LUX_PER_UNIT < under, lifted, "{what}");
            assert!(!lifted || (keeps < 1.0 && most > 1.0), "{what}: {keeps} left, {most} times at most");
        }
    }
}
