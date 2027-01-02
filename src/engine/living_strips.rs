//! WHAT LIVES ALONG THE OTHER LINES (2026-12-26, docs/design/surface-marks.md, "Living lines"): a vine with leaves and butterflies to
//! the park, a stream with fish to the town hall, lightning from coil to coil to the reactors, little lit houses to your own home.
//!
//! Each is a strip of data/marks/living.ron: a piece of ground laid over and over (stems, water), things that stand by it in a row, each
//! dealt its own look, and things that go along it to the door. The metres left to the door number them, so everybody aboard sees the
//! same leaf in the same place, and where two ways meet the rows go on into one.

use std::collections::BTreeMap;

use glam::{DQuat, Vec3};
use serde::Deserialize;

use super::living_lines::{Lively, Piece, Uses};
use super::miniatures::{Axis, Part};
use super::street_grass::dice;
use super::way_lines::Look;
use super::way_tracks::{Spot, Tracks};

/// Something small, in centimeters: x to its left, y up, z ahead.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Thing {
    pub parts: Vec<Part>,
    /// Parts that move by themselves: wings, tails, legs.
    #[serde(default)]
    pub moving: Vec<Moving>,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Moving {
    /// Counted from `at`, the place it turns about.
    pub parts: Vec<Part>,
    pub at: (f32, f32, f32),
    pub how: How,
}

#[derive(Debug, Clone, Copy, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum How {
    /// To and fro, so many degrees to each side: once in so many seconds, or once in so many centimeters of its way.
    /// `after`: how much later than its others, as a share of once.
    Swings {
        about: Axis,
        deg: f32,
        #[serde(default)]
        seconds: f32,
        #[serde(default)]
        cm: f32,
        #[serde(default)]
        after: f32,
    },
    /// Round and round, once in so many seconds; less than nothing is the other way.
    Turns { about: Axis, seconds: f32 },
}

/// Things that stand along a line, one every so many centimeters.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stands {
    /// Which: each place is dealt one of these.
    pub what: Vec<String>,
    pub every_cm: f32,
    #[serde(default)]
    pub shift_cm: f32,
    /// From this one to the next: it is as long as the way between them.
    #[serde(default)]
    pub spans: bool,
    /// Another on the right.
    #[serde(default)]
    pub both: bool,
    /// How far to the left of the line, how high, how it is turned (degrees to its left) and how large: somewhere between two numbers.
    #[serde(default)]
    pub aside_cm: (f32, f32),
    #[serde(default)]
    pub up_cm: (f32, f32),
    #[serde(default)]
    pub turned: (f32, f32),
    #[serde(default = "whole")]
    pub size: (f32, f32),
    /// Only near you: this many metres from your eyes. Such as a stone that lights up as you come.
    #[serde(default)]
    pub near_m: Option<f64>,
}

fn whole() -> (f32, f32) {
    (1.0, 1.0)
}

/// Things that go along a line to the door.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Goes {
    pub what: Vec<String>,
    pub real: Lively,
    pub show: Lively,
    #[serde(default)]
    pub aside_cm: (f32, f32),
    #[serde(default)]
    pub up_cm: (f32, f32),
    #[serde(default = "whole")]
    pub size: (f32, f32),
    /// Only near you, as with what stands.
    #[serde(default)]
    pub near_m: Option<f64>,
    /// Its way weaves: so far to each side and up and down, once in so many centimeters.
    #[serde(default)]
    pub weaves: Option<(f32, f32, f32)>,
}

/// A line that lives.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Strip {
    pub on: Look,
    /// How far off what lives there is seen, and what is laid: beyond that is the flat line.
    pub seen_m: f64,
    pub laid_m: f64,
    /// What is laid over and over, and a shorter piece for bends; in centimeters.
    #[serde(default)]
    pub laid: Option<(Piece, Piece)>,
    #[serde(default)]
    pub stands: Vec<Stands>,
    #[serde(default)]
    pub goes: Vec<Goes>,
}

/// What a strip counts in, metres.
pub const CM: f32 = 0.01;

impl Thing {
    pub(super) fn all_parts(&self) -> impl Iterator<Item = &Part> {
        self.parts.iter().chain(self.moving.iter().flat_map(|m| &m.parts))
    }

    pub(super) fn check(&self) -> Result<(), String> {
        self.all_parts().try_for_each(Part::check)?;
        for m in &self.moving {
            let ok = match m.how {
                // Nothing trembles so fast that it would flicker.
                How::Swings { seconds, cm, deg, .. } => (seconds == 0.0) != (cm == 0.0) && (seconds == 0.0 || seconds >= 0.2) && cm >= 0.0 && deg.abs() <= 180.0,
                How::Turns { seconds, .. } => seconds.abs() >= 0.5,
            };
            if !ok {
                return Err("what Swings has seconds (0.2 or more) or cm, and up to 180 degrees; what Turns has 0.5 seconds or more".into());
            }
        }
        Ok(())
    }
}

impl Strip {
    pub(super) fn check(&self, things: &BTreeMap<String, Thing>) -> Result<(), String> {
        let ok = |what: String, is: bool| if is { Ok(()) } else { Err(format!("{:?}: {what}", self.on)) };
        ok("seen_m and laid_m go from 0 to 40".into(), [self.seen_m, self.laid_m].iter().all(|m| (0.0..=40.0).contains(m)))?;
        for p in self.laid.iter().flat_map(|(a, b)| [a, b]) {
            ok("a piece is 2 to 200 cm long".into(), (2.0..=200.0).contains(&p.long))?;
            p.parts.iter().try_for_each(Part::check)?;
        }
        for what in self.stands.iter().flat_map(|s| &s.what).chain(self.goes.iter().flat_map(|g| &g.what)) {
            ok(format!("no thing is called {what}"), things.contains_key(what))?;
        }
        for (what, size) in self.stands.iter().map(|s| (&s.what, s.size)).chain(self.goes.iter().map(|g| (&g.what, g.size))) {
            ok("what stands or goes there is one thing or more, 0.1 to 2.5 times as large".into(), !what.is_empty() && [size.0, size.1].iter().all(|s| (0.1..=2.5).contains(s)))?;
        }
        ok("every_cm is 1 or more".into(), self.stands.iter().all(|s| s.every_cm >= 1.0))?;
        let lively = self.goes.iter().flat_map(|g| [g.real, g.show]);
        ok("apart_m is 0.05 or more, and speed goes from 0 to 3".into(), lively.into_iter().all(|l| l.apart_m >= 0.05 && (0.0..=3.0).contains(&l.speed)))?;
        ok("what weaves does it once in 5 cm or more".into(), self.goes.iter().filter_map(|g| g.weaves).all(|w| w.2 >= 5.0))
    }
}

/// One thing, this moment.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(super) struct Put {
    /// Its place among the names in `Built`.
    pub thing: usize,
    pub on: Spot,
    /// How large, and how much longer than wide.
    pub size: f32,
    pub long: f32,
    pub there: f32,
    /// Its own share of a turn, so that no two swing together.
    pub off: f32,
    /// How far it has gone, metres.
    pub went_m: f64,
    pub near_m: Option<f64>,
}

fn between((a, b): (f32, f32), t: f32) -> f64 {
    f64::from(a + (b - a) * t)
}

/// A place beside a spot: so far to its left and up, and turned so many degrees to the left.
fn beside(on: Spot, aside_m: f64, up_m: f64, turned: f64) -> Spot {
    let left = on.up.cross(on.ahead);
    Spot { at: on.at + left * aside_m + on.up * up_m, up: on.up, ahead: DQuat::from_axis_angle(on.up, turned.to_radians()) * on.ahead }
}

/// How much of what stands so far before the door, and so far after its line begins, is there.
fn there(tracks: &Tracks, i: usize, s: f64, left: f64) -> f32 {
    super::living_lines::comes_up(left, 0.25) * if tracks.stretches[i].begins { super::living_lines::comes_up(s, 0.4) } else { 1.0 }
}

/// What stands along these tracks. `names`: for each stretch, where the line's name is to be read.
pub(super) fn standing(strip: &Strip, things: &[&String], tracks: &Tracks, names: &[Vec<(f64, f64)>], eye: glam::DVec3) -> Vec<Put> {
    let mut out = Vec::new();
    let cm = f64::from(CM);
    for (row, st) in strip.stands.iter().enumerate() {
        let every = f64::from(st.every_cm) * cm;
        let reach = st.near_m.unwrap_or(strip.seen_m).min(strip.seen_m);
        for (i, s, number, left) in tracks.each(every, (f64::from(st.shift_cm) * cm).rem_euclid(every), reach) {
            let until = if st.spans { s + every } else { s };
            if names[i].iter().any(|(a, z)| until > *a && s < *z) {
                continue;
            }
            let Some(mut on) = tracks.at(i, s).filter(|on| on.at.distance_squared(eye) < reach * reach) else { continue };
            let mut long = 1.0;
            if st.spans {
                let Some(next) = tracks.at(i, until) else { continue };
                let way = next.at - on.at;
                (on.ahead, long) = (way.normalize(), (way.length() / every) as f32);
            }
            for side in if st.both { &[1.0, -1.0][..] } else { &[1.0] } {
                let d = |k: u32| dice([number, row as i64, *side as i64, 3], k);
                let on = beside(on, side * between(st.aside_cm, d(0)) * cm, between(st.up_cm, d(1)) * cm, side * between(st.turned, d(2)));
                let thing = &st.what[((d(3) * st.what.len() as f32) as usize).min(st.what.len() - 1)];
                let thing = things.iter().position(|t| *t == thing).expect("checked when it was read");
                out.push(Put { thing, on, size: between(st.size, d(4)) as f32, long, there: there(tracks, i, s, left), off: d(5), went_m: 0.0, near_m: st.near_m });
            }
        }
    }
    out
}

/// What goes along these tracks, `now_s` on the ship's clock.
pub(super) fn going(strip: &Strip, things: &[&String], tracks: &Tracks, uses: Uses, now_s: f64, eye: glam::DVec3) -> Vec<Put> {
    let mut out = Vec::new();
    let cm = f64::from(CM);
    let tau = std::f64::consts::TAU;
    for (row, g) in strip.goes.iter().enumerate() {
        let lively = if uses == Uses::Show { g.show } else { g.real };
        let went = now_s * lively.speed;
        // The place in the row where the first one stands moves toward the door, and each keeps its number.
        let whole = (-went / lively.apart_m).floor();
        let reach = g.near_m.unwrap_or(strip.seen_m).min(strip.seen_m);
        for (i, s, number, left) in tracks.each(lively.apart_m, -went - whole * lively.apart_m, reach) {
            let Some(mut on) = tracks.at(i, s).filter(|on| on.at.distance_squared(eye) < reach * reach) else { continue };
            let d = |k: u32| dice([number - whole as i64, row as i64, 0, 4], k);
            let (mut aside, mut up) = (between(g.aside_cm, d(0)) * cm, between(g.up_cm, d(1)) * cm);
            if let Some((wide, high, every)) = g.weaves {
                let every = f64::from(every) * cm;
                let a = tau * ((went / every).fract() + f64::from(d(2)));
                let b = tau * ((went / (1.7 * every)).fract() + f64::from(d(3)));
                aside += f64::from(wide) * cm * a.sin();
                up += f64::from(high) * cm * b.sin();
                // It looks where it goes.
                let left = on.up.cross(on.ahead);
                on.ahead = (on.ahead + left * (f64::from(wide) * cm * tau / every * a.cos())).normalize();
                on = Spot { at: on.at + left * aside + on.up * up, ..on };
            } else {
                on = beside(on, aside, up, 0.0);
            }
            let thing = &g.what[((d(4) * g.what.len() as f32) as usize).min(g.what.len() - 1)];
            let thing = things.iter().position(|t| *t == thing).expect("checked when it was read");
            out.push(Put { thing, on, size: between(g.size, d(5)) as f32, long: 1.0, there: there(tracks, i, s, left), off: d(6), went_m: went, near_m: g.near_m });
        }
    }
    out
}

/// Where a moving part stands when it is so far through its turn, 0 to 1.
pub(super) fn swung(how: How, turns: f32) -> glam::Quat {
    let (about, angle) = match how {
        How::Swings { about, deg, after, .. } => (about, deg.to_radians() * (std::f32::consts::TAU * (turns + after)).sin()),
        How::Turns { about, .. } => (about, std::f32::consts::TAU * turns),
    };
    glam::Quat::from_axis_angle(match about { Axis::X => Vec3::X, Axis::Y => Vec3::Y, Axis::Z => Vec3::Z }, angle)
}
