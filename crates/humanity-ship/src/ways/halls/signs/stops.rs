//! THE SIGNS OF A TRAM STOP (2027-01-01, docs/design/ship-network.md section 4): the line as a map on the wall, with where you are on it and
//! how many minutes it is to each other stop, and boards that lead to the trams, the lifts, the stair and the hall behind the door. Which,
//! where and how big is `stops` in data/ways/signs.ron; where the stops lie and how long a ride is comes from the line itself.
//!
//! Every stop is built from one file (data/ship/tram_stop.ron), so its signs are one list too.

use super::*;
use crate::tram::Track;

/// What the signs of a stop hang in, and from which corner their places are told.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Room {
    Hall,
    Platform,
    Foot,
}

/// Where those corners are, ship metres.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Corners {
    pub hall: Vec3,
    pub platform: Vec3,
    pub foot: Vec3,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum What {
    /// The whole line, so many metres long.
    Map(f32),
    /// Pictures in a row, each with the arrow after it. "hall" is the number of the hall behind the stop's door.
    Board(Vec<(String, Option<Arrow>)>),
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopSign {
    pub room: Room,
    /// The middle of its foot, at its back.
    pub at: (f32, f32, f32),
    /// Which way it is read from, degrees: 0 from z growing, 90 from x growing.
    pub faces: f32,
    /// How tall a map is, and a picture on a board.
    pub tall_m: f32,
    pub is: What,
    /// It hangs from so high.
    #[serde(default)]
    pub hung_to: Option<f32>,
}

/// `stops` in data/ways/signs.ron.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct StopSigns {
    /// The map's ground, its line, what is written on it, where you are, and the cars, which move on it.
    pub face: String,
    pub band: String,
    pub ink: String,
    pub here: String,
    pub cars: String,
    /// What is drawn over each stop, by its name without the town's.
    pub pictures: BTreeMap<String, Vec<String>>,
    pub signs: Vec<StopSign>,
}

/// A map on a wall: where the line's first stop is on it, and how far on a metre of the line is.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct OnMap {
    pub first: Vec3,
    pub per_m: Vec3,
    /// How the map is turned from facing +z, radians about y.
    pub turned: f32,
}

/// What of a map's height: the line's middle, and the foot of the pictures, the minutes and their sizes.
const LINE_UP: f32 = 0.42;
const PICTURE: (f32, f32) = (0.60, 0.30);
const MINUTES: (f32, f32) = (0.10, 0.15);
/// From a map's end to the line's, as a share of how tall the map is.
const MAP_EDGE: f32 = 0.55;
/// A car on the map, metres: long, tall, thick.
const CAR_M: Vec3 = Vec3::new(0.15, 0.07, 0.008);

impl StopSigns {
    pub(super) fn check(&self, halls: &Halls, pictures: &BTreeMap<String, Vec<Stroke>>) -> Result<(), String> {
        for id in [&self.face, &self.band, &self.ink, &self.here, &self.cars] {
            halls.made(id).ok_or_else(|| format!("data/{SIGNS_FILE}: halls.ron has no '{id}'"))?;
        }
        let on_boards = self.signs.iter().filter_map(|s| if let What::Board(row) = &s.is { Some(row) } else { None }).flatten().map(|(p, _)| p);
        for p in self.pictures.values().flatten().chain(on_boards).filter(|p| *p != "hall") {
            pictures.get(p).ok_or_else(|| format!("data/{SIGNS_FILE}: no picture '{p}'"))?;
        }
        if self.signs.iter().any(|s| s.tall_m <= 0.0 || matches!(s.is, What::Map(long) if long <= s.tall_m * MAP_EDGE * 2.0)) {
            return Err(format!("data/{SIGNS_FILE}: in `stops`, a size that is no size"));
        }
        Ok(())
    }
}

impl StopSign {
    fn normal(&self) -> Vec3 {
        // (By quarters, so that a wall's sign lies on its wall to the last digit.)
        [Vec3::Z, Vec3::X, Vec3::NEG_Z, Vec3::NEG_X][(self.faces / 90.0).round().rem_euclid(4.0) as usize]
    }

    /// Its back's middle, told from the hall's corner.
    fn back(&self, c: &Corners) -> Vec3 {
        let corner = match self.room {
            Room::Hall => c.hall,
            Room::Platform => c.platform,
            Room::Foot => c.foot,
        };
        corner - c.hall + Vec3::from(self.at)
    }

    /// Where the line's stops and cars are on it, if it is a map: aft is where it is for who looks at the trams, or at the map itself on
    /// the wall behind them.
    fn on_map(&self, track: &Track<'_>, c: &Corners) -> Option<OnMap> {
        let What::Map(long) = self.is else { return None };
        let (right, edge) = (Vec3::Y.cross(self.normal()), self.tall_m * MAP_EDGE);
        let aft = if right.x < -0.5 { -right } else { right };
        let whole = track.stops_m.last().copied().unwrap_or(0.0).max(1.0) as f32;
        let face = self.back(c) + self.normal() * THICK_M + Vec3::Y * (self.tall_m * LINE_UP);
        Some(OnMap { first: face - aft * (long * 0.5 - edge), per_m: aft * ((long - edge * 2.0) / whole), turned: self.faces.to_radians() })
    }
}

impl Signs {
    /// The signs of the line's stop `stop`, as shapes told from its hall's corner; `hall`: the one its door on the lowest floor opens into.
    pub fn of_stop(&self, halls: &Halls, low: &Lowest, track: &Track<'_>, stop: usize, c: &Corners, hall: Option<usize>) -> Shapes {
        let mut b = Builder::loose(halls, low);
        for s in &self.stops.signs {
            match &s.is {
                What::Map(long) => self.map(&mut b, s, track, stop, c, *long),
                What::Board(row) => self.board(&mut b, s, row, c, hall),
            }
        }
        b.out
    }

    /// Every map of a stop, for the cars that go along on it, told from its hall's corner.
    pub fn maps(&self, track: &Track<'_>, c: &Corners) -> Vec<OnMap> {
        self.stops.signs.iter().filter_map(|s| s.on_map(track, c)).collect()
    }

    /// A car on a map that faces +z, its back's middle at zero.
    pub fn car_on_a_map(&self, halls: &Halls, low: &Lowest) -> Shapes {
        let mut b = Builder::loose(halls, low);
        let half = Vec3::new(CAR_M.x, CAR_M.y, 0.0) * 0.5;
        slab(&mut b, &self.stops.cars, -half + Vec3::Z * (PROUD_M * 4.0), half + Vec3::Z * (PROUD_M * 4.0 + CAR_M.z));
        b.out
    }

    /// A plate with its back's foot at `back`, `wide` and `tall`, and what it hangs from.
    fn plate(&self, b: &mut Builder, s: &StopSign, of: &str, back: Vec3, wide: f32, tall: f32) {
        let (normal, right) = (s.normal(), Vec3::Y.cross(s.normal()).abs());
        let (lo, hi) = (back - right * (wide * 0.5), back + right * (wide * 0.5) + Vec3::Y * tall + normal * THICK_M);
        slab(b, of, lo.min(hi), lo.max(hi));
        let Some(top) = s.hung_to.map(|to| to - s.at.1).filter(|t| *t > tall) else { return };
        let thin = Vec3::new(0.012, 0.0, 0.012);
        for side in [-1.0, 1.0] {
            let at = back + normal * (THICK_M * 0.5) + right * (side * (wide * 0.5 - 0.15));
            slab(b, &self.boards.rod.0, at - thin + Vec3::Y * tall, at + thin + Vec3::Y * top);
        }
    }

    fn board(&self, b: &mut Builder, s: &StopSign, row: &[(String, Option<Arrow>)], c: &Corners, hall: Option<usize>) {
        let (size, edge) = (s.tall_m, s.tall_m * 0.18);
        // An arrow stands close by its picture, and further from the next.
        let widths: Vec<f32> = row.iter().map(|(_, arrow)| if arrow.is_some() { size * 1.85 } else { size }).collect();
        let wide = widths.iter().sum::<f32>() + edge * (row.len() + 1) as f32;
        let back = s.back(c);
        self.plate(b, s, &self.boards.face, back, wide, size + edge * 2.0);
        let (normal, right) = (s.normal(), Vec3::Y.cross(s.normal()));
        let mut from = back + normal * (THICK_M + PROUD_M) - right * (wide * 0.5 - edge) + Vec3::Y * edge;
        for ((what, arrow), w) in row.iter().zip(widths) {
            match (self.pictures.get(what), hall) {
                (Some(strokes), _) => self.picture(b, &self.boards.ink, strokes, from, normal, size),
                (None, Some(hall)) => self.write(b, &self.boards.ink, &(hall + 1).to_string(), from + right * (size * 0.5), normal, size),
                (None, None) => {}
            }
            if let Some(arrow) = arrow {
                let turned: Vec<Stroke> = self.pictures["arrow"].iter().map(|s| turn(s, *arrow)).collect();
                self.picture(b, &self.boards.ink, &turned, from + right * (size * 0.95) + Vec3::Y * (size * 0.05), normal, size * 0.9);
            }
            from += right * (w + edge);
        }
    }

    fn map(&self, b: &mut Builder, s: &StopSign, track: &Track<'_>, stop: usize, c: &Corners, long: f32) {
        let (Some(on), Some(d)) = (s.on_map(track, c), &self.digits) else { return };
        let (k, tall, normal) = (&self.stops, s.tall_m, s.normal());
        let right = Vec3::Y.cross(normal);
        self.plate(b, s, &k.face, s.back(c), long, tall);
        // A stroke's numbers are metres here: one metre tall.
        let mut line = |ink: &str, stroke: Stroke, wide: f32, from: Vec3, layer: f32| paint(b, ink, &d.drawn(&[stroke], wide), from + normal * (PROUD_M * layer), normal, 1.0);
        let at = |n: usize| on.first + on.per_m * track.stops_m[n] as f32;
        let last = track.stops_m.len() - 1;
        line(&k.band, Stroke::Line(vec![(0.0, 0.0), ((at(last) - at(0)).dot(right), 0.0)]), tall * 0.07, at(0), 1.0);
        for n in 0..=last {
            let dot = |wide: f32| (Stroke::Line(vec![(-0.0005, 0.0), (0.0005, 0.0)]), wide);
            let here = n == stop;
            for (ink, (stroke, wide), layer) in [(if here { &k.here } else { &k.ink }, dot(tall * if here { 0.21 } else { 0.15 }), 2.0), (&k.face, dot(tall * if here { 0.09 } else { 0.08 }), 3.0)] {
                line(ink, stroke, wide, at(n), layer);
            }
        }
        for n in 0..=last {
            let foot = |up: f32| at(n) + Vec3::Y * (tall * (up - LINE_UP)) + normal * PROUD_M;
            let size = tall * PICTURE.1;
            let id = crate::ring_plots::centre_of(&track.line.calls_at[n]).0;
            let pictures = k.pictures.get(id).map(Vec::as_slice).unwrap_or_default();
            for (i, p) in pictures.iter().enumerate() {
                let from = foot(PICTURE.0) + right * (size * 1.15 * (i as f32 - pictures.len() as f32 * 0.5) + size * 0.075);
                self.picture(b, &k.ink, &self.pictures[p], from, normal, size);
            }
            if n != stop {
                let minutes = (track.ride_s(stop, n) / 60.0).ceil().max(1.0);
                self.write(b, &k.ink, &format!("{minutes:.0} min"), foot(MINUTES.0), normal, tall * MINUTES.1);
            }
        }
    }
}

#[cfg(test)]
#[path = "stops_tests.rs"]
mod tests;
