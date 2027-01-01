//! CAMERA FLIGHTS ROUND THE SHIP (2026-12-26, master plan 1.33 rung 1): `data/cinema/`, one file a flight, for a text editor.
//! The Dev page plays and films them (`src/engine/flights.rs`), and one of them becomes the way every player comes in.
//!
//! A FLIGHT IS LEGS. Each leg is a way for the camera to go; the next one takes over little by little, so there is never a cut.
//! Four kinds of way (`Way`):
//!   Points        round a point that may itself move: rows of second, degrees round, degrees up, how far, and the lens. The line
//!                 through them never jumps in its speed nor in how its speed changes, and stands still at both ends.
//!   GoldenSpiral  a turn round the ship that comes 1.618 times nearer each quarter and 6.85 times each whole one. The angle
//!                 between the way and the look is the same all along, so the ship stays at one place while it grows.
//!   ToHome        down to a point of a home, each second the same share nearer.
//!   ToGround      from beside the ship down to a place on Earth (flights_ground.rs).
//!
//! THE AXES are the ship plan's (`ship_gen::ShipPlan`): x along the ship's middle line, aft; the first home straight down, at
//! -y. "Round the ship" is counted from straight over the first home (0) toward the way the numbers of the streets' plots
//! grow (90). They stand still while the rings turn (`ring_turns`), and so does the camera outside; a way into a home turns with
//! that home's ring, a little at first and wholly at its door. Worked out in f64: a flight begins 150 km away and ends on a pillow.

use std::path::Path;

use glam::{DMat3, DQuat, DVec3, Vec3};
use serde::{Deserialize, Serialize};

use crate::det_math;
use crate::flights_ground::{Earth, Morning, ToGround};
use crate::floor::Floor;
use crate::ring_turns::turned;

/// Their folder under the data folder.
pub const DIR: &str = "cinema";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Flight {
    /// The file's name without its ending.
    #[serde(skip)]
    pub id: String,
    /// A key of the word files, or the words themselves.
    pub name: String,
    pub about: String,
    pub seconds: f64,
    /// How far round the home's ring is when the flight begins, degrees: 0 with the first home straight down. The rings turn on
    /// from there, so a flight looks the same every time.
    #[serde(default)]
    pub ring_deg: f64,
    /// How the big leaves open along the way. Without it they stand as they do every day.
    #[serde(default)]
    pub leaves: Option<Opens>,
    /// The clock of a flight down to the Earth. Without it the clock goes on as it does.
    #[serde(default)]
    pub morning: Option<Morning>,
    /// The ghost that flies it (engine/ghost.rs): you, out of your body. Without it nobody is seen.
    #[serde(default)]
    pub ghost: Option<Ghost>,
    pub legs: Vec<Leg>,
}

/// Who flies, seen from outside or by its own hands.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Ghost {
    /// Second, and where its eyes are from the camera: to the right, up and ahead, meters. All 0: the camera looks out of them.
    pub from_camera: Vec<(f64, (f64, f64, f64))>,
    /// Second, and how fast the flight feels, 0 to 1 (never the true speed): its smoke and sparks go by it.
    pub pace: Vec<(f64, f64)>,
    /// Second, and what its hands do from then on: a name out of `marks` in data/characters/ghost.ron.
    pub marks: Vec<(f64, String)>,
}

impl Ghost {
    /// Where its eyes are from the camera at second `t`, to the right, up and ahead, and its pace.
    pub fn at(&self, t: f64) -> (DVec3, f64) {
        let one = |of: fn(&(f64, f64, f64)) -> f64| along(&self.from_camera.iter().map(|(s, p)| (*s, of(p))).collect::<Vec<_>>(), t);
        (DVec3::new(one(|p| p.0), one(|p| p.1), one(|p| p.2)), along(&self.pace, t).clamp(0.0, 1.0))
    }

    fn check(&self) -> Result<(), String> {
        let later = |s: &[f64]| !s.is_empty() && s.windows(2).all(|w| w[1] > w[0]) && s.iter().all(|s| s.is_finite());
        let seconds = |rows: &[(f64, f64)]| rows.iter().map(|r| r.0).collect::<Vec<_>>();
        if !later(&self.from_camera.iter().map(|r| r.0).collect::<Vec<_>>()) || !later(&seconds(&self.pace)) || !later(&self.marks.iter().map(|m| m.0).collect::<Vec<_>>()) {
            return Err("from_camera, pace and marks need a row or more, each a later second than the one before".into());
        }
        if self.from_camera.iter().any(|(_, p)| ![p.0, p.1, p.2].iter().all(|v| v.abs() <= 200.0)) || self.pace.iter().any(|(_, p)| !(0.0..=1.0).contains(p)) {
            return Err("the ghost is 200 m from the camera at most, and its pace is 0 to 1".into());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Opens {
    /// The position they open to, one of data/ship/flower.ron `positions`.
    pub to: String,
    /// Second, and how far they are of the whole movement: 0 in their sleeves, 1 in that position.
    pub rows: Vec<(f64, f64)>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Leg {
    /// The flight's second it begins at.
    pub from_s: f64,
    /// It takes over from the leg before in so many seconds.
    pub takes_over_s: f64,
    pub way: Way,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum Way {
    Points {
        /// Which way is up in the picture, degrees round the ship.
        up_deg: f64,
        rows: Vec<Row>,
    },
    GoldenSpiral {
        up_deg: f64,
        /// The way it goes to first, degrees round the ship: its plane goes through the ship's middle line there.
        plane_deg: f64,
        /// Along the ship, from the front of its first drum.
        middle_m: f64,
        from_m: f64,
        to_m: f64,
        /// Minus: the other way round.
        turns: f64,
        /// The last seconds, in which the turn slows down to nothing and the camera goes straight in to `to_m`.
        ease_s: f64,
        lens_deg: f64,
        /// It begins with this lens, a longer one that shows the far ship larger, and has the other after so many seconds.
        #[serde(default)]
        first_lens: Option<(f64, f64)>,
    },
    ToHome {
        /// In the home's own metres, as its design has them.
        to: (f64, f64, f64),
        from_m: f64,
        to_m: f64,
        /// How steeply it looks down, far away and at the end.
        down_deg: (f64, f64),
        /// How far to the side of the straight way.
        side_m: f64,
        ease_s: f64,
        lens_deg: f64,
    },
    ToGround(ToGround),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Row {
    /// Seconds from the leg's beginning.
    pub s: f64,
    /// 0 ahead of the bow, 90 beside the ship, 180 behind it.
    pub round_deg: f64,
    pub up_deg: f64,
    pub far_m: f64,
    /// What it goes round and looks at: along the ship from the front of its first drum, up, and to the side.
    pub middle_m: (f64, f64, f64),
    /// From top to bottom of the picture.
    pub lens_deg: f64,
}

/// Where a flight is flown.
pub struct Around<'a> {
    pub floor: Floor,
    /// The front of the first drum, plan metres.
    pub bow_x: f64,
    /// A place in the home's own metres, in ship metres (`Plot::home_to_ship`).
    pub home: &'a dyn Fn(Vec3) -> Vec3,
    /// How far round the home's ring is now, radians.
    pub ring_turn: f64,
    /// The Earth, for a way down to it.
    pub earth: Option<Earth>,
}

/// Where the camera is, what it looks at and which way is up, plan metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct View {
    pub(crate) eye: DVec3,
    pub(crate) aim: DVec3,
    pub(crate) up: DVec3,
    pub(crate) lens_deg: f64,
}

/// One picture of a flight.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Shot {
    /// Plan metres.
    pub at: DVec3,
    /// How the camera is turned there: its own -Z ahead, its own +Y up.
    pub turn: DQuat,
    pub lens_deg: f64,
}

/// From 0 to 1, with neither its speed nor how its speed changes ever jumping.
pub(crate) fn soft(u: f64) -> f64 {
    let v = u.clamp(0.0, 1.0);
    v * v * v * (v * (6.0 * v - 15.0) + 10.0)
}

/// How far something still goes that slows down by `soft`: the sum of 1 - soft from 0 to `u`.
fn slowing(u: f64) -> f64 {
    let v = u.clamp(0.0, 1.0);
    let v4 = v * v * v * v;
    v - (v4 * v * v - 3.0 * v4 * v + 2.5 * v4)
}

/// How much of a way of `seconds` is behind you at `t`, from 0 to 1: the same speed until `ease` seconds before the end.
fn gone(t: f64, seconds: f64, ease: f64) -> f64 {
    let steady = seconds - ease;
    let eased = if ease > 0.0 { ease * slowing((t - steady) / ease) } else { 0.0 };
    (t.clamp(0.0, steady) + eased) / (steady + if ease > 0.0 { ease * slowing(1.0) } else { 0.0 })
}

/// The smooth line through `rows` of second and value at `t`: a cubic spline that stands still at both ends.
pub(crate) fn along(rows: &[(f64, f64)], t: f64) -> f64 {
    let n = rows.len();
    if t <= rows[0].0 {
        return rows[0].1;
    }
    if t >= rows[n - 1].0 {
        return rows[n - 1].1;
    }
    // How fast it goes at each row, from the condition that the change of its speed is the same on both sides.
    let (mut c, mut m) = (vec![0.0; n], vec![0.0; n]);
    for i in 1..n - 1 {
        let (l, r) = (rows[i].0 - rows[i - 1].0, rows[i + 1].0 - rows[i].0);
        let want = 3.0 * ((rows[i].1 - rows[i - 1].1) / (l * l) + (rows[i + 1].1 - rows[i].1) / (r * r));
        let b = 2.0 * (1.0 / l + 1.0 / r) - c[i - 1] / l;
        c[i] = 1.0 / r / b;
        m[i] = (want - m[i - 1] / l) / b;
    }
    for i in (1..n - 1).rev() {
        m[i] -= c[i] * m[i + 1];
    }
    let i = rows.windows(2).position(|w| t < w[1].0).unwrap_or(n - 2);
    let ((x0, y0), (x1, y1)) = (rows[i], rows[i + 1]);
    let (h, s) = (x1 - x0, (t - x0) / (x1 - x0));
    let q = 1.0 - s;
    y0 * (1.0 + 2.0 * s) * q * q + m[i] * h * s * q * q + y1 * s * s * (3.0 - 2.0 * s) + m[i + 1] * h * s * s * (s - 1.0)
}

/// The way out from the ship's middle line at `deg` degrees round it.
fn out(deg: f64) -> DVec3 {
    let (s, c) = det_math::sin_cos(deg.to_radians());
    DVec3::new(0.0, c, s)
}

impl Way {
    fn view(&self, t: f64, seconds: f64, at: &Around) -> View {
        match self {
            Way::Points { up_deg, rows } => {
                let on = |f: &dyn Fn(&Row) -> f64| along(&rows.iter().map(|r| (r.s, f(r))).collect::<Vec<_>>(), t);
                let (up, side) = (out(*up_deg), DVec3::X.cross(out(*up_deg)));
                let aim = DVec3::X * (at.bow_x + on(&|r| r.middle_m.0)) + up * on(&|r| r.middle_m.1) + side * on(&|r| r.middle_m.2);
                let far = det_math::exp(on(&|r| det_math::ln(r.far_m)));
                let (sa, ca) = det_math::sin_cos(on(&|r| r.round_deg).to_radians());
                let (su, cu) = det_math::sin_cos(on(&|r| r.up_deg).to_radians());
                View { eye: aim + (up * su - (DVec3::X * ca + side * sa) * cu) * far, aim, up, lens_deg: on(&|r| r.lens_deg) }
            }
            Way::GoldenSpiral { up_deg, plane_deg, middle_m, from_m, to_m, turns, ease_s, lens_deg, first_lens } => {
                let turned = turns.abs() * gone(t, seconds, *ease_s);
                let golden = |turns: f64| from_m * det_math::powf(std::f64::consts::GOLDEN_RATIO, -4.0 * turns);
                let push = if *ease_s > 0.0 { soft((t - seconds + ease_s) / ease_s) } else { 0.0 };
                let far = golden(turned) * (1.0 + (to_m / golden(turns.abs()) - 1.0) * push);
                let (s, c) = det_math::sin_cos(turned * turns.signum() * std::f64::consts::TAU);
                let aim = DVec3::X * (at.bow_x + middle_m);
                let lens_deg = first_lens.map_or(*lens_deg, |(first, s)| {
                    // As a zoom does it: the picture grows by the same share in each step.
                    let half = |deg: f64| det_math::ln(det_math::tan(deg.to_radians() / 2.0));
                    2.0 * det_math::atan2(det_math::exp(half(first) + (half(*lens_deg) - half(first)) * soft(t / s)), 1.0).to_degrees()
                });
                View { eye: aim + (out(*plane_deg) * s - DVec3::X * c) * far, aim, up: out(*up_deg), lens_deg }
            }
            Way::ToHome { to, from_m, to_m, down_deg, side_m, ease_s, lens_deg } => {
                let left = 1.0 - gone(t, seconds, *ease_s);
                let far = to_m * det_math::exp(det_math::ln(from_m / to_m) * left);
                let (sd, cd) = det_math::sin_cos((down_deg.1 + (down_deg.0 - down_deg.1) * soft(left)).to_radians());
                let flat = far * cd;
                let (sa, ca) = det_math::sin_cos(det_math::atan2(*side_m, flat));
                let aim = DVec3::from(*to);
                let eye = aim - DVec3::new(ca * cd, -sd, sa * cd) * far;
                // Both on the home's own plate, going on flat.
                let on_ship = |p: DVec3| {
                    let origin = (at.home)(Vec3::ZERO).as_dvec3();
                    // Turned half round or not, a step in the home is the same step in the ship.
                    let step = |axis: Vec3| (at.home)(axis).as_dvec3() - origin;
                    origin + DMat3::from_cols(step(Vec3::X), step(Vec3::Y), step(Vec3::Z)) * p
                };
                let (eye, aim) = (on_ship(eye), on_ship(aim));
                let plate = turned(at.ring_turn).after(&at.floor.pose(at.floor.plate_at(aim.z)));
                View { eye: plate.point(eye), aim: plate.point(aim), up: plate.turn * DVec3::Y, lens_deg: *lens_deg }
            }
            // The engine flies one only where there is an Earth (`Flight::to_ground`).
            Way::ToGround(way) => way.view(t, &at.earth.unwrap_or(Earth { turn: DQuat::IDENTITY, middle: DVec3::NEG_Y * 42_164_000.0, radius_m: 6_371_000.0 }), at.bow_x),
        }
    }

    fn check(&self, seconds: f64) -> Result<(), String> {
        let lens = |deg: f64| (5.0..=120.0).contains(&deg);
        let (from_m, to_m, ease_s, lens_deg) = match self {
            Way::Points { rows, .. } => {
                if rows.len() < 2 || rows[0].s != 0.0 || rows.windows(2).any(|w| !(w[1].s > w[0].s)) {
                    return Err("Points needs two rows or more, the first at second 0 and each one later than the last".into());
                }
                if rows.iter().any(|r| !(r.far_m > 0.0) || !lens(r.lens_deg) || r.up_deg.abs() > 85.0) {
                    return Err("each row's far_m must be more than 0, its lens_deg 5 to 120 and its up_deg 85 at most".into());
                }
                return Ok(());
            }
            Way::ToGround(way) => return way.check(),
            Way::GoldenSpiral { from_m, to_m, ease_s, lens_deg, .. } | Way::ToHome { from_m, to_m, ease_s, lens_deg, .. } => (from_m, to_m, ease_s, lens_deg),
        };
        if let Way::GoldenSpiral { first_lens: Some((first, s)), .. } = self {
            if !lens(*first) || !(*s > 0.0 && *s <= seconds) {
                return Err(format!("first_lens must be 5 to 120 degrees and end within the {seconds} seconds of the leg"));
            }
        }
        if !(*to_m > 0.0 && *from_m > 0.0) || !lens(*lens_deg) || !(0.0..seconds).contains(ease_s) {
            return Err(format!("from_m and to_m must be more than 0, lens_deg 5 to 120, and ease_s less than the {seconds} seconds of the leg"));
        }
        Ok(())
    }
}

impl Flight {
    /// What the clock of the rings says at second `t`, when the home's takes `round_s` to go round.
    pub fn ring_s(&self, t: f64, round_s: f64) -> f64 {
        t + self.ring_deg / 360.0 * round_s
    }

    /// Whether it goes down to the Earth, which only a ship over the Earth can.
    pub fn to_ground(&self) -> bool {
        self.legs.iter().any(|l| matches!(l.way, Way::ToGround(_)))
    }

    /// How far the big leaves have opened at second `t`; None when the file says nothing of them.
    pub fn leaves_at(&self, t: f64) -> Option<f64> {
        let rows = &self.leaves.as_ref()?.rows;
        let (first, last) = (rows.first()?, rows.last()?);
        let Some(w) = rows.windows(2).find(|w| t >= w[0].0 && t < w[1].0) else { return Some(if t < first.0 { first.1 } else { last.1 }) };
        Some(w[0].1 + (w[1].1 - w[0].1) * (t - w[0].0) / (w[1].0 - w[0].0))
    }

    /// The picture at second `t`.
    pub fn shot(&self, t: f64, at: &Around) -> Shot {
        let mut v: Option<View> = None;
        for (i, leg) in self.legs.iter().enumerate() {
            if i > 0 && t <= leg.from_s {
                break;
            }
            let own = leg.way.view(t - leg.from_s, self.seconds - leg.from_s, at);
            v = Some(match v {
                None => own,
                Some(was) => {
                    let k = if leg.takes_over_s > 0.0 { soft((t - leg.from_s) / leg.takes_over_s) } else { 1.0 };
                    View { eye: was.eye.lerp(own.eye, k), aim: was.aim.lerp(own.aim, k), up: was.up.lerp(own.up, k), lens_deg: was.lens_deg + (own.lens_deg - was.lens_deg) * k }
                }
            });
        }
        let v = v.expect("a flight has a leg (checked when it is read)");
        let back = (v.eye - v.aim).normalize_or(DVec3::X);
        let right = v.up.cross(back).normalize_or(DVec3::Z);
        Shot { at: v.eye, turn: DQuat::from_mat3(&DMat3::from_cols(right, back.cross(right), back)), lens_deg: v.lens_deg }
    }

    pub fn from_ron(id: &str, text: &str) -> Result<Self, String> {
        // What a flight may leave out, its leaves, is written without the word Some.
        let ron = ron::Options::default().with_default_extension(ron::extensions::Extensions::IMPLICIT_SOME);
        let mut f: Self = ron.from_str(text).map_err(|e| format!("{DIR}/{id}.ron: {e}"))?;
        f.id = id.to_string();
        f.check().map_err(|e| format!("{DIR}/{id}.ron: {e}"))?;
        Ok(f)
    }

    fn check(&self) -> Result<(), String> {
        if !(0.5..=600.0).contains(&self.seconds) {
            return Err("a flight takes half a second to 600".into());
        }
        if self.leaves.as_ref().is_some_and(|l| l.rows.is_empty() || l.rows.windows(2).any(|w| !(w[0].0 < w[1].0)) || l.rows.iter().any(|(t, p)| !t.is_finite() || !(0.0..=1.0).contains(p))) {
            return Err("leaves need rows of a second and of how far they are open, 0 to 1, each second later than the one before".into());
        }
        if let Some(m) = &self.morning {
            m.check().map_err(|e| format!("morning: {e}"))?;
        }
        if let Some(g) = &self.ghost {
            g.check().map_err(|e| format!("ghost: {e}"))?;
        }
        if !self.ring_deg.is_finite() {
            return Err("ring_deg is a number of degrees".into());
        }
        if self.legs.first().is_none_or(|l| l.from_s != 0.0) {
            return Err("legs needs one that begins at second 0".into());
        }
        for (i, leg) in self.legs.iter().enumerate() {
            let next = self.legs.get(i + 1).map_or(self.seconds, |n| n.from_s);
            if !(leg.takes_over_s >= 0.0) || !(leg.from_s + leg.takes_over_s <= next) || !(leg.from_s < next) {
                return Err(format!("leg {} must have taken over before the next one begins or the flight ends", i + 1));
            }
            leg.way.check(self.seconds - leg.from_s).map_err(|e| format!("leg {}: {e}", i + 1))?;
        }
        Ok(())
    }

    /// Every flight there is, by its file's name, and what is wrong with those that do not read.
    pub fn load_all(data_dir: &Path) -> (Vec<Flight>, Vec<String>) {
        let mut files: Vec<_> = std::fs::read_dir(data_dir.join(DIR)).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "ron")).collect();
        files.sort();
        let (mut out, mut wrong) = (Vec::new(), Vec::new());
        for path in files {
            let id = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            match std::fs::read_to_string(&path).map_err(|e| format!("{DIR}/{id}.ron: {e}")).and_then(|t| Self::from_ron(&id, &t)) {
                Ok(f) => out.push(f),
                Err(e) => wrong.push(e),
            }
        }
        (out, wrong)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data() -> &'static Path {
        Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))
    }

    fn shipped() -> Vec<Flight> {
        let (flights, wrong) = Flight::load_all(data());
        assert!(wrong.is_empty() && flights.len() >= 3, "{} flights, {wrong:?}", flights.len());
        flights
    }

    /// The world ship round a flight, at any second of it.
    fn around<T>(f: impl Fn(&dyn Fn(&Flight, f64) -> Around<'static>) -> T) -> T {
        let (plan, _, floor) = crate::ring_plots::world_plan(data()).expect("the world ship");
        let rings = crate::ring_turns::RingTurns::of(&plan);
        f(&|flight, t| Around { floor, bow_x: plan.rings[0].x0, home: &|p| p, ring_turn: rings.at(flight.ring_s(t, rings.round_s().unwrap())).turn(Some(0)), earth: Some(crate::flights_ground::tests::under_the_ship()) })
    }

    /// Nobody gets ill: the look never turns fast, and its turning never jumps from one picture to the next.
    #[test]
    fn every_flight_is_calm() {
        around(|at| {
            for f in shipped() {
                let step = 1.0 / 60.0;
                let turns: Vec<DVec3> = (0..(f.seconds / step) as usize)
                    .map(|i| {
                        let t = i as f64 * step;
                        let (a, b) = (f.shot(t, &at(&f, t)), f.shot(t + step, &at(&f, t + step)));
                        assert!(a.at.is_finite() && a.turn.is_finite() && a.lens_deg.is_finite(), "{} at {t}", f.id);
                        // The short way round: a turn and its opposite are the same.
                        let d = b.turn * a.turn.inverse();
                        let short = if d.w < 0.0 { -d } else { d };
                        short.to_scaled_axis() / step
                    })
                    .collect();
                let (most, when) = turns.iter().zip(0..).map(|(w, i)| (w.length().to_degrees(), f64::from(i) * step)).fold((0.0, 0.0), |a, b| if b.0 > a.0 { b } else { a });
                let jump = turns.windows(2).map(|w| (w[1] - w[0]).length().to_degrees()).fold(0.0, f64::max);
                assert!(most <= 40.0, "{}: the look turns {most:.1} degrees a second at {when:.1} s", f.id);
                assert!(jump <= 4.0, "{}: from one picture to the next its turning changes by {jump:.2} degrees a second", f.id);
            }
        });
    }

    /// THE CAMERA NEVER GOES THROUGH GLASS: from one picture to the next it is on the same side of every leaf, as the leaves stand
    /// at that second, and nowhere nearer than 30 m to one. Seen red 2026-12-26 on the arrival as it was drawn before they had their
    /// shape: three times through one.
    #[test]
    fn no_flight_goes_through_a_leaf() {
        use crate::leaves_and_armor::LeavesAndArmor;
        let flower = LeavesAndArmor::load(data()).0.flower;
        let (plan, ..) = crate::ring_plots::world_plan(data()).expect("the world ship");
        let ring_x = plan.rings.last().unwrap().x1 + LeavesAndArmor::load(data()).0.ring.gap_m / 2.0;
        around(|at| {
            for f in shipped() {
                let mut last = None;
                for i in 0..(f.seconds * 20.0) as usize {
                    let t = i as f64 / 20.0;
                    let eye = f.shot(t, &at(&f, t)).at;
                    let to = f.leaves.as_ref().map_or(&flower.every_day, |l| &l.to);
                    let stands = flower.opened(f.leaves_at(t).unwrap_or(1.0), flower.position(to).expect("a position there is"));
                    let mut near: Option<(f64, (usize, usize), f64, bool)> = None;
                    for crown in 0..flower.crowns.len() {
                        // The corners of one leaf, each with the way toward the bow there, and whether it is no edge.
                        let mut corners = Vec::new();
                        for (i, row) in flower.rows(crown, stands[crown], 48).enumerate() {
                            let (sl, cl) = det_math::sin_cos(row.on.lean);
                            corners.extend((-8..=8).map(|j: i32| (DVec3::from(row.place(f64::from(j) / 8.0)), DVec3::new(-cl, sl, 0.0), i > 0 && i < 48 && j.abs() < 8)));
                        }
                        for leaf in 0..flower.leaves as usize {
                            // The eye in the leaf's own half plane: aft, out, to the side.
                            let (s, c) = det_math::sin_cos(flower.theta(crown, leaf));
                            let p = DVec3::new(eye.x - ring_x, eye.y * c + eye.z * s, eye.z * c - eye.y * s);
                            for (q, bow, on_it) in &corners {
                                let d = q.distance(p);
                                if near.is_none_or(|n| d < n.0) {
                                    near = Some((d, (crown, leaf), (p - *q).dot(*bow), *on_it));
                                }
                            }
                        }
                    }
                    let (d, which, side, on_it) = near.expect("there are leaves");
                    assert!(d > 30.0, "{} is {d:.0} m from a leaf at {t} s", f.id);
                    // Beside its edge it may well change sides.
                    if let Some((_, _, was, _)) = last.filter(|l: &(f64, (usize, usize), f64, bool)| l.1 == which && on_it && l.3 && d < 900.0) {
                        assert!(was * side > 0.0, "{} goes through leaf {which:?} at {t} s, {d:.0} m from the nearest corner looked at", f.id);
                    }
                    last = Some((d, which, side, on_it));
                }
            }
        });
    }

    /// Nor through the armor round the bow, nor nearer than 30 m to it.
    #[test]
    fn no_flight_goes_through_a_petal_of_armor() {
        use crate::leaves_and_armor::LeavesAndArmor;
        let it = LeavesAndArmor::load(data()).0;
        let bow = DVec3::X * (crate::ring_plots::world_plan(data()).expect("the world ship").0.rings[0].x0 - it.ring.gap_m / 2.0);
        // The corners of every petal, each with the way out of its skin there, and whether it is no edge.
        let mut corners = Vec::new();
        for row in 0..it.armor.rows.len() {
            for petal in 0..it.armor.petals as usize {
                let skin = it.armor.skin(row, petal, 0.0, 0.0, 40, 16);
                corners.extend(skin.at.iter().zip(&skin.out).enumerate().map(|(k, (p, out))| (*p + bow, *out, (17..17 * 40).contains(&k) && !matches!(k % 17, 0 | 16), (row, petal))));
            }
        }
        let far = corners.iter().map(|c| c.0.distance(bow)).fold(0.0, f64::max) + 1000.0;
        around(|at| {
            for f in shipped() {
                let mut last: Option<(f64, bool, (usize, usize))> = None;
                for i in 0..(f.seconds * 20.0) as usize {
                    let t = i as f64 / 20.0;
                    let eye = f.shot(t, &at(&f, t)).at;
                    if eye.distance(bow) > far {
                        last = None;
                        continue;
                    }
                    let (d, c) = corners.iter().map(|c| (c.0.distance(eye), c)).min_by(|a, b| a.0.total_cmp(&b.0)).expect("there are petals");
                    assert!(d > 30.0, "{} is {d:.0} m from petal {:?} at {t} s", f.id, c.3);
                    let side = (eye - c.0).dot(c.1);
                    if let Some((was, ..)) = last.filter(|l| l.1 && c.2 && l.2 == c.3 && d < 400.0) {
                        assert!(was * side > 0.0, "{} goes through petal {:?} at {t} s", f.id, c.3);
                    }
                    last = Some((side, c.2, c.3));
                }
            }
        });
    }

    /// The golden turn as film 1 flew it (scripts, 2026-12-26): 6.85 times nearer in one turn, then straight in.
    #[test]
    fn a_golden_spiral_comes_nearer_by_the_golden_ratio_each_quarter() {
        let f = Flight::from_ron(
            "t",
            "(name: \"t\", about: \"\", seconds: 10.0, legs: [(from_s: 0.0, takes_over_s: 0.0, way: GoldenSpiral(up_deg: 90.0, plane_deg: 0.0, middle_m: 2757.0, from_m: 55000.0, to_m: 7300.0, turns: 1.0, ease_s: 0.0, lens_deg: 54.0))])",
        )
        .unwrap();
        around(|at| {
            let middle = DVec3::X * (at(&f, 0.0).bow_x + 2757.0);
            let far = |t: f64| f.shot(t, &at(&f, t)).at - middle;
            for (t, want) in [(0.0, 55000.0), (2.5, 33991.87), (5.0, 21008.13), (10.0, 8024.38)] {
                assert!((far(t).length() - want).abs() < 0.1, "at {t}: {} m", far(t).length());
            }
            // From ahead of the bow, over the far side of the ship, round behind it.
            assert!(far(0.0).x < -54999.0 && far(2.5).y > 33991.0 && far(5.0).x > 21008.0 && far(7.5).y < 0.0);
            // Up in the picture is where the file says, and the ship is in its middle.
            let s = f.shot(2.5, &at(&f, 2.5));
            assert!((s.turn * DVec3::Y).distance(DVec3::Z) < 1e-9 && (s.turn * DVec3::NEG_Z).distance(DVec3::NEG_Y) < 1e-9);
        });
    }

    /// The way in ends at the place in the home it names, wherever its ring has carried it, as near as it says and level with it.
    #[test]
    fn the_way_home_ends_in_the_home() {
        around(|at| {
            let f = shipped().into_iter().find(|f| f.id == "way_home").expect("data/cinema/way_home.ron");
            let Way::ToHome { to, to_m, down_deg, .. } = &f.legs[0].way else { panic!("not a way to a home") };
            let end = at(&f, f.seconds);
            assert!(end.ring_turn > 0.5, "the ring has gone on meanwhile");
            let plate = turned(end.ring_turn).after(&end.floor.pose(end.floor.plate_at(to.2)));
            let (s, aim) = (f.shot(f.seconds, &end), plate.point(DVec3::from(*to)));
            assert!((s.at.distance(aim) - to_m).abs() < 1e-6, "{} m from it", s.at.distance(aim));
            let (up, ahead) = (plate.turn * DVec3::Y, s.turn * DVec3::NEG_Z);
            assert!((ahead.dot(up) + down_deg.1.to_radians().sin()).abs() < 1e-6 && (s.turn * DVec3::X).dot(up).abs() < 1e-9);
            assert!(f.shot(0.0, &at(&f, 0.0)).at.distance(aim) > 1000.0);
        });
    }

    /// The line goes through every row, stands still at the ends, and one with a slip in it is refused with words.
    #[test]
    fn the_line_through_points_and_what_is_refused() {
        let rows = [(0.0, 1.0), (1.0, 4.0), (2.5, -2.0), (4.0, 0.5)];
        for (t, v) in rows {
            assert!((along(&rows, t) - v).abs() < 1e-12, "{t}");
        }
        let speed = |t: f64| (along(&rows, t + 1e-5) - along(&rows, t - 1e-5)) / 2e-5;
        let bend = |t: f64| (speed(t + 1e-3) - speed(t - 1e-3)) / 2e-3;
        assert!((along(&rows, 1e-4) - 1.0).abs() < 1e-6 && (along(&rows, 4.0 - 1e-4) - 0.5).abs() < 1e-6);
        assert!([1.0, 2.5].iter().all(|t| (bend(t - 0.01) - bend(t + 0.01)).abs() < 1.0), "how its speed changes jumps");
        let text = std::fs::read_to_string(data().join("cinema/arrival.ron")).unwrap();
        for (from, to, word) in [("seconds: ", "seconds: 9", "600"), ("from_s: 0.0", "from_s: 1.0", "second 0"), ("lens_deg: 50.0", "lens_deg: 0.0", "lens_deg")] {
            assert!(text.contains(from), "{from}");
            let e = Flight::from_ron("arrival", &text.replacen(from, to, 1)).expect_err(to);
            assert!(e.starts_with("cinema/arrival.ron") && e.contains(word), "{e}");
        }
    }
}
