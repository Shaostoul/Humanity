//! DOWN FROM THE SHIP TO A PLACE ON EARTH (2026-12-26, film 4, docs/design/mothership-master-plan.md 1.33): the way `ToGround` of a
//! camera flight (`flights.rs`), and the hour at which the Sun stands as high as the flight wants it.
//!
//! IN THE TURNING EARTH'S OWN FRAME. The ship hangs over one longitude, so while the clock runs neither it nor the landing moves
//! there: only the Sun does. That frame's axes are the ground's (`latlon_to_dir_f64`): +Y the north pole, +X where the equator
//! meets longitude 0. Everything here is f64 metres from the Earth's middle; `Earth` puts it into the ship plan's metres.
//!
//! THE PATH is a fall and a golden spiral. The spiral lies over the ground and turns left, 1.618 times nearer to its middle each
//! quarter; its middle is off to the side, so that the landing is a place ON it, where the turns run out, and the last arc still
//! turns. The fall is the straight way from a point beside the ship to wherever the spiral is by then: at first so much farther
//! from the ship each second, at last so much nearer to the spiral, which is how both ends look calm.

use glam::{DQuat, DVec3};
use serde::{Deserialize, Serialize};

use crate::det_math;
use crate::flights::{along, soft, View};

/// From the way on a golden spiral to the way straight to its middle, degrees: atan of a quarter turn over the logarithm of 1.618.
const OFF_THE_MIDDLE_DEG: f64 = 72.967_612_9;
/// How far ahead of the eye the point lies that it looks at.
const AHEAD_M: f64 = 20_000.0;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ToGround {
    /// Where it ends, degrees north and east (west is minus), and which way it moves there: 0 north, 90 east.
    pub lands: (f64, f64),
    pub heading_deg: f64,
    /// How far the landing is from the middle of the spiral.
    pub last_m: f64,
    /// Second, and how many turns of the spiral are left: 0 is the landing.
    pub turns_left: Vec<(f64, f64)>,
    /// Second, and how high over the sea the spiral is.
    pub high_m: Vec<(f64, f64)>,
    /// Where the fall begins, beside the ship: along it from the front of its first drum, away from the Earth, and to the side of both (east,
    /// under a ship whose bow is south). Near the ship's noon and midnight the Earth stands ahead of or behind it, and "away" swings
    /// round quickly: a way down begins in its morning or evening.
    pub from: (f64, f64, f64),
    pub fall: Vec<(f64, Fall)>,
    /// Between these two seconds what is left of the fall goes to nothing.
    pub on_spiral_s: (f64, f64),
    pub looks: Vec<Look>,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub enum Fall {
    /// So far from where it began.
    Gone(f64),
    /// So far from the spiral still.
    Left(f64),
}

/// Where it looks. Between two rows it turns smoothly.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Look {
    pub s: f64,
    /// 0 north, 90 east. More than a whole turn is allowed, so that it can go round.
    pub toward_deg: f64,
    /// How high over the edge of the Earth the middle of the picture is; from the ship -8.7 is the Earth's middle.
    pub over_edge_deg: f64,
    /// From top to bottom of the picture.
    pub lens_deg: f64,
}

/// The Earth as the ship plan's metres have it now.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Earth {
    pub turn: DQuat,
    pub middle: DVec3,
    pub radius_m: f64,
}

impl Earth {
    /// A place of the plan in the Earth's own frame.
    pub fn own(&self, plan: DVec3) -> DVec3 {
        self.turn.inverse() * (plan - self.middle)
    }

    pub fn plan(&self, own: DVec3) -> DVec3 {
        self.middle + self.turn * own
    }
}

/// How high the Sun stands over a place in the morning, second by second; the clock follows from it.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Morning {
    pub at: (f64, f64),
    /// Over which latitude the Sun stands, degrees north: 0 at the equinoxes, -23.4 at Christmas. While the flight runs it stands there,
    /// whatever the world's date says (the Earth leans by its real tilt), so that it comes up where the flight was drawn for.
    pub sun_north_deg: f64,
    pub sun_deg: Vec<(f64, f64)>,
}

impl Morning {
    /// The game's hour (the Sun's own, over longitude 0) at second `t`, the Sun standing `declination_deg` north of the equator.
    /// Where it never comes as high that day, the hour it is highest.
    pub fn hour(&self, t: f64, declination_deg: f64) -> f64 {
        let (sl, cl) = det_math::sin_cos(self.at.0.to_radians());
        let (sd, cd) = det_math::sin_cos(declination_deg.to_radians());
        let high = det_math::sin(along(&self.sun_deg, t).to_radians());
        let before_noon = det_math::acos(((high - sl * sd) / (cl * cd)).clamp(-1.0, 1.0)).to_degrees();
        (12.0 - (before_noon + self.at.1) / 15.0).rem_euclid(24.0)
    }

    /// The way to the Sun, the Earth's north being +Y (`cosmos::earth_equator`, not the world's up), as high in the sky as this morning has it: `sun` turned up or down to there.
    pub fn sun(&self, sun: DVec3) -> DVec3 {
        let ((up, flat), round) = (det_math::sin_cos(self.sun_north_deg.to_radians()), DVec3::new(sun.x, 0.0, sun.z).normalize_or_zero());
        (round * flat + DVec3::Y * up) * sun.length()
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        if self.sun_north_deg.is_nan() || self.sun_north_deg.abs() > 23.45 {
            return Err("sun_north_deg is from -23.45 to 23.45: the Sun never stands farther from the equator".into());
        }
        rows(&self.sun_deg, "sun_deg", |deg| deg.abs() < 90.0)?;
        place(self.at)
    }
}

fn place((north, east): (f64, f64)) -> Result<(), String> {
    if north.abs() < 85.0 && east.abs() <= 180.0 { Ok(()) } else { Err("a place on Earth is degrees north, less than 85, and degrees east, 180 at most (west and south are minus)".into()) }
}

fn rows(rows: &[(f64, f64)], what: &str, good: impl Fn(f64) -> bool) -> Result<(), String> {
    if rows.len() < 2 || rows.windows(2).any(|w| !(w[1].0 > w[0].0)) || rows.iter().any(|r| !good(r.1)) {
        return Err(format!("{what} needs two rows or more, each a later second than the one before, with numbers that can be"));
    }
    Ok(())
}

/// The way out of the Earth's middle to a place, degrees north and east.
pub fn toward(north_deg: f64, east_deg: f64) -> DVec3 {
    let ((sn, cn), (se, ce)) = (det_math::sin_cos(north_deg.to_radians()), det_math::sin_cos(east_deg.to_radians()));
    DVec3::new(cn * ce, sn, -cn * se)
}

/// Level ahead over the ground at `up`, `deg` from north by east.
fn level(up: DVec3, deg: f64) -> DVec3 {
    let east = DVec3::Y.cross(up).normalize_or(DVec3::X);
    let (s, c) = det_math::sin_cos(deg.to_radians());
    up.cross(east) * c + east * s
}

/// From a place so far over the ground (as an angle at the Earth's middle) in a direction.
fn go(up: DVec3, deg: f64, angle: f64) -> DVec3 {
    let (s, c) = det_math::sin_cos(angle);
    up * c + level(up, deg) * s
}

impl ToGround {
    /// Where the spiral is at second `t`, whether the fall has reached it or not.
    fn on_spiral(&self, t: f64, radius_m: f64) -> DVec3 {
        let lands = toward(self.lands.0, self.lands.1);
        // The middle lies so that a left turn at the landing goes the way it should.
        let middle = go(lands, self.heading_deg - OFF_THE_MIDDLE_DEG, self.last_m / radius_m);
        // Seen from there north is a little to one side of what it is at the landing: 0.2 degrees, 136 m at the end.
        let bearing = det_math::atan2(lands.dot(level(middle, 90.0)), lands.dot(level(middle, 0.0))).to_degrees();
        let turns = along(&self.turns_left, t);
        let far = self.last_m * det_math::powf(std::f64::consts::GOLDEN_RATIO, 4.0 * turns);
        let high = det_math::exp(along(&self.high_m.iter().map(|(s, m)| (*s, det_math::ln(*m))).collect::<Vec<_>>(), t));
        go(middle, bearing + 360.0 * turns, far / radius_m) * (radius_m + high)
    }

    /// Where the eye is, in the Earth's own frame; `from` is where the fall begins, there too.
    fn eye(&self, t: f64, radius_m: f64, from: DVec3) -> DVec3 {
        let on = self.on_spiral(t, radius_m);
        if t >= self.on_spiral_s.1 {
            return on;
        }
        let way = from.distance(on);
        // The logarithm of how much is behind over how much is ahead.
        let share: Vec<_> = self.fall.iter().map(|(s, f)| (*s, match f { Fall::Gone(m) => det_math::ln(m / (way - m)), Fall::Left(m) => det_math::ln((way - m) / m) })).collect();
        let left = 1.0 / (1.0 + det_math::exp(along(&share, t))) * (1.0 - soft((t - self.on_spiral_s.0) / (self.on_spiral_s.1 - self.on_spiral_s.0)));
        on + (from - on) * left
    }

    pub(crate) fn view(&self, t: f64, earth: &Earth, bow_x: f64) -> View {
        // Away from the Earth, whichever way the ship lies: with the disc at the Sun the Earth goes round it once a day.
        let away = (-earth.middle).with_x(0.0).normalize_or(DVec3::Y);
        let from = earth.own(DVec3::X * (bow_x + self.from.0) + away * self.from.1 + DVec3::X.cross(away) * self.from.2);
        let eye = self.eye(t, earth.radius_m, from);
        let on = |f: &dyn Fn(&Look) -> f64| along(&self.looks.iter().map(|l| (l.s, f(l))).collect::<Vec<_>>(), t);
        let up = eye.normalize_or(DVec3::Y);
        let dip = det_math::acos((earth.radius_m / eye.length()).min(1.0));
        let (s, c) = det_math::sin_cos(on(&|l| l.over_edge_deg).to_radians() - dip);
        let level = level(up, on(&|l| l.toward_deg));
        // Up in the picture is square to the look, so it holds straight down as well.
        View {
            eye: earth.plan(eye),
            aim: earth.plan(eye + (level * c + up * s) * AHEAD_M),
            up: earth.turn * (up * c - level * s),
            lens_deg: det_math::exp(on(&|l| det_math::ln(l.lens_deg))),
        }
    }

    pub(crate) fn check(&self) -> Result<(), String> {
        place(self.lands)?;
        rows(&self.turns_left, "turns_left", |n| (0.0..=3.0).contains(&n))?;
        rows(&self.high_m, "high_m", |m| m > 0.0 && m < 2e6)?;
        let fall: Vec<_> = self.fall.iter().map(|(s, f)| (*s, match f { Fall::Gone(m) | Fall::Left(m) => *m })).collect();
        rows(&fall, "fall", |m| m > 0.0 && m < 3e7)?;
        rows(&self.looks.iter().map(|l| (l.s, l.lens_deg)).collect::<Vec<_>>(), "looks", |deg| (5.0..=120.0).contains(&deg))?;
        if self.looks.iter().any(|l| !l.toward_deg.is_finite() || l.over_edge_deg.abs() > 60.0) {
            return Err("over_edge_deg is 60 at most, up or down".into());
        }
        if !(self.last_m > 0.0) || !(self.on_spiral_s.1 > self.on_spiral_s.0) || !self.heading_deg.is_finite() {
            return Err("last_m must be more than 0, and on_spiral_s a second and a later one".into());
        }
        Ok(())
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::flights::{Flight, Way};
    use glam::DMat3;

    /// The Earth under a ship that hangs over 122.3 W: the plan's x north, its y away from the Earth, its z east.
    pub(crate) fn under_the_ship() -> Earth {
        let up = toward(0.0, -122.3);
        let turn = DQuat::from_mat3(&DMat3::from_cols(level(up, 0.0), up, level(up, 90.0))).inverse();
        Earth { turn, middle: DVec3::NEG_Y * 42_164_000.0, radius_m: 6_371_000.0 }
    }

    fn silverdale() -> (Flight, ToGround) {
        let dir = std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"));
        let f = Flight::load_all(dir).0.into_iter().find(|f| f.id == "silverdale").expect("data/cinema/silverdale.ron");
        let Way::ToGround(way) = f.legs[0].way.clone() else { panic!("not a way to the ground") };
        (f, way)
    }

    /// Seen from `eye`: how high something stands over the edge of the Earth, and in which direction, degrees.
    fn seen(eye: DVec3, dir: DVec3) -> (f64, f64) {
        let up = eye.normalize();
        let dip = (6_371_000.0 / eye.length()).min(1.0).acos();
        let (n, e) = (level(up, 0.0), level(up, 90.0));
        ((dir.normalize().dot(up).asin() + dip).to_degrees(), dir.dot(e).atan2(dir.dot(n)).to_degrees().rem_euclid(360.0))
    }

    /// It begins beside the ship and ends at the water's edge, coming in the way the file says; and between, each quarter turn is
    /// 1.618 times nearer to the spiral's middle.
    #[test]
    fn a_way_down_ends_where_it_says() {
        let (f, way) = silverdale();
        let earth = under_the_ship();
        let start = earth.own(way.view(0.0, &earth, 0.0).eye);
        let from = earth.own(DVec3::new(way.from.0, way.from.1, way.from.2));
        assert!((start.distance(from) - 400.0).abs() < 1.0, "{} m from where the fall begins", start.distance(from));
        let own = |t: f64| earth.own(way.view(t, &earth, 0.0).eye);
        let lands = toward(way.lands.0, way.lands.1);
        assert!(own(f.seconds).distance(lands * (6_371_000.0 + 2.2)) < 0.5, "{} m off", own(f.seconds).distance(lands * 6_371_002.2));
        // As it comes over the last shore, three seconds before its end.
        let last = f.seconds - 3.0;
        let (_, heading) = seen(own(last), own(last + 0.2) - own(last));
        assert!((heading - way.heading_deg).abs() < 3.0, "it comes in toward {heading:.1}");
        let mut still = way.clone();
        let far = |turns: f64, still: &mut ToGround| {
            still.turns_left = vec![(0.0, turns), (1.0, turns)];
            still.on_spiral(0.5, 6_371_000.0).normalize()
        };
        // The middle, where endless turns lead.
        let middle = go(lands, way.heading_deg - OFF_THE_MIDDLE_DEG, way.last_m / 6_371_000.0);
        let (a, b) = (far(0.5, &mut still).angle_between(middle), far(0.75, &mut still).angle_between(middle));
        assert!((b / a - std::f64::consts::GOLDEN_RATIO).abs() < 1e-6, "{} times farther", b / a);
    }

    /// THE SHIP'S DISC AT THE SUN, as it flies: the way down begins as far from the Earth and as far ahead of the bow as under a ship
    /// whose floor is at the Earth, and goes past the open flower ahead of it, not through it.
    #[test]
    fn a_way_down_passes_the_flower_whichever_way_the_ship_lies() {
        let (f, way) = silverdale();
        let morning = f.morning.clone().expect("a morning");
        let ship = toward(0.0, -122.3) * 42_164_000.0;
        let earth = |t: f64| {
            let sun = toward(morning.sun_north_deg, (12.0 - morning.hour(t, morning.sun_north_deg)) * 15.0);
            let up = (DVec3::Y - sun * sun.y).normalize();
            let turn = DQuat::from_mat3(&DMat3::from_cols(sun, up, sun.cross(up))).inverse();
            Earth { turn, middle: turn * -ship, radius_m: 6_371_000.0 }
        };
        let start = way.view(0.0, &earth(0.0), 0.0).eye;
        assert!((start.x + 12_000.0).abs() < 500.0 && (start.with_x(0.0).length() - 40_050.0).abs() < 500.0, "{start:.0}");
        assert!(earth(0.0).own(start).length() > ship.length() + 39_000.0, "on the far side from the Earth");
        for t in (0..90).map(|t| f64::from(t) * 0.1) {
            let eye = way.view(t, &earth(t), 0.0).eye;
            assert!(eye.length() > 200_000.0 || eye.x < -6_000.0, "ahead of the leaves at {t:.1} s: {eye:.0}");
        }
    }

    /// THE THREE SUNRISES of film 4, with the Sun of 26 December 2026: high up, and back under the edge; to the right of Mount
    /// Rainier; behind its summit; and on its left, for good. Which mountain hides it when is the ground's to say in the game.
    #[test]
    fn the_sun_comes_up_three_times_on_the_way_to_silverdale() {
        let (f, way) = silverdale();
        let (earth, morning, north) = (under_the_ship(), f.morning.clone().expect("a morning"), f.morning.as_ref().map_or(0.0, |m| m.sun_north_deg));
        assert!((north + 23.33).abs() < 0.01, "the Sun of 26 December");
        let rainier = toward(46.852, -121.760) * (6_371_000.0 + 4_392.0);
        let at = |t: f64| {
            let eye = earth.own(way.view(t, &earth, 0.0).eye);
            let sun = seen(eye, toward(north, (12.0 - morning.hour(t, north)) * 15.0));
            let top = seen(eye, rainier - eye);
            (sun.0, sun.1 - top.1, sun.0 - top.0)
        };
        assert!(at(12.0).0 > 8.0 && at(12.0).0 < 16.0, "first up at 12 s: {:.1} degrees over the edge", at(12.0).0);
        // Farther down than 6 degrees an eye is used to the dark and sees the lights; at 2 the dawn outshone them (seen in the game).
        assert!((15..=20).all(|t| (-11.5..-6.5).contains(&at(f64::from(t)).0)), "then well under it, so that the lights have the sky and the dawn a line");
        assert!((21..=35).all(|t| at(f64::from(t)).0 < 0.4), "and not up again before 36 s");
        assert!((39..=44).all(|t| at(f64::from(t)).1 > 2.0), "then right of Rainier");
        // Behind the summit: no more than half a degree to its side, and lower than it by the Sun's own width at least.
        assert!(at(47.0).1.abs() < 0.5 && at(47.0).2 < -0.53, "behind it at 47 s: {:.2} beside, {:.2} over", at(47.0).1, at(47.0).2);
        assert!((50..=61).all(|t| at(f64::from(t)).1 < -3.0), "and left of it to the end");
    }

    /// It goes through the northern lights: while it is as high as their curtains (95 to 325 km) it is where a storm's ring is round
    /// the magnetic pole (data/environment/region_kinds.ron), 34.5 to 39.5 degrees from it.
    #[test]
    fn the_way_to_silverdale_goes_through_the_northern_lights() {
        let (_, way) = silverdale();
        let (earth, pole) = (under_the_ship(), toward(80.8, -72.7));
        let among: Vec<f64> = (0..610).map(|i| earth.own(way.view(f64::from(i) * 0.1, &earth, 0.0).eye)).filter(|eye| (95_000.0..325_000.0).contains(&(eye.length() - 6_371_000.0))).map(|eye| eye.normalize().dot(pole).acos().to_degrees()).collect();
        assert!(among.len() >= 40, "four seconds of them at least: {}", among.len());
        assert!(among.iter().all(|v| (34.5..39.5).contains(v)), "{among:.1?}");
    }

    /// The hour follows from how high the Sun stands: sunrise at the equator at an equinox is at 6, and Silverdale's on
    /// 26 December, without the bending of light, at 16.06 of the Sun's hours over longitude 0.
    #[test]
    fn the_clock_follows_the_sun() {
        let level = |at: (f64, f64)| Morning { at, sun_north_deg: 0.0, sun_deg: vec![(0.0, 0.0), (1.0, 0.0)] };
        assert!((level((0.0, 0.0)).hour(0.5, 0.0) - 6.0).abs() < 1e-9);
        assert!((level((47.645, -122.693)).hour(0.5, -23.332) - 16.06).abs() < 0.01, "{}", level((47.645, -122.693)).hour(0.5, -23.332));
        // Never as high: noon.
        let high = Morning { at: (47.645, 0.0), sun_north_deg: -23.332, sun_deg: vec![(0.0, 60.0), (1.0, 60.0)] };
        assert!((high.hour(0.5, -23.332) - 12.0).abs() < 1e-9);
        // And the Sun is put as far south as it says, as far away as it was and over the same longitude.
        let sun = high.sun(DVec3::new(-3.0, 0.4, 4.0));
        assert!((sun.normalize().y.asin().to_degrees() + 23.332).abs() < 1e-9 && (sun.length() - DVec3::new(-3.0, 0.4, 4.0).length()).abs() < 1e-9);
        assert!((sun.z / sun.x + 4.0 / 3.0).abs() < 1e-9 && sun.x < 0.0, "{sun}");
        assert!(Morning { sun_north_deg: 40.0, ..high }.check().expect_err("too far north").contains("sun_north_deg"));
    }

    /// A slip in the file is told in words.
    #[test]
    fn what_a_way_down_refuses() {
        let (_, way) = silverdale();
        let wrong = |change: &dyn Fn(&mut ToGround), word: &str| {
            let mut w = way.clone();
            change(&mut w);
            let e = w.check().expect_err(word);
            assert!(e.contains(word), "{e}");
        };
        way.check().expect("the shipped one is good");
        wrong(&|w| w.lands.0 = 95.0, "degrees north");
        wrong(&|w| w.high_m[1].1 = 0.0, "high_m");
        wrong(&|w| w.fall.truncate(1), "fall");
        wrong(&|w| w.looks[2].s = 0.0, "looks");
        wrong(&|w| w.last_m = 0.0, "last_m");
    }
}
