//! THE TREES ALONG THE TOWNS' STREETS (2026-12-25; docs/design/home-grid.md section 12.2): a garden plan
//! (data/homes/gardens/, `crate::gardens`) whose `place` is `TOWN_STREET` is planted along the eight streets with
//! a town centre, Main Street first, over and over from one street round the ring to the next.
//!
//! WHY. The operator, 2026-12-20: "Might as well make the greenery area actually have plants." The strips beside these streets
//! have grass and flowers (data/ship/lawns.ron), and nothing in them stood taller than a tulip.
//!
//! One plan is one stretch, `Stretch`: x from the fore edge of the street that crosses, 74 m to the next, z from the street's
//! edge that the way round begins at, 11.5 m to the other, the same metres as data/ship/streets.ron's bands and data/ship/street_lamps.ron's
//! rows. With more than one such plan the towns take them in turn, by the plans' ids, so that each town's street has trees of
//! its own. The engine draws a stretch as it draws any garden: near, far and as pictures (src/engine/plot_gardens.rs).

use crate::floor::Floor;
use crate::streets::Way;

/// What a plan's `place` says when it is planted along the towns' streets.
pub const TOWN_STREET: &str = "town-street";

/// One stretch of a street with a town centre, from the fore edge of one street round the ring to that of the next.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Stretch {
    /// The plate it lies on, and which stretch of it this is, counted from the ring's fore end.
    pub plate: i64,
    pub nth: i64,
    /// Its low corner on the plane, on the paving, and its size along the ring and round it, metres.
    pub corner: (f32, f32, f32),
    pub size: (f32, f32),
}

impl Stretch {
    /// Stretch `nth` of the street that is plate `plate`. None where no town's street lies, or past the ring's end.
    pub fn at(floor: &Floor, plate: i64, nth: i64) -> Option<Stretch> {
        floor.cross_path(plate).filter(|_| floor.way(plate) == Way::TownAvenue)?;
        let (first, pitch) = floor.streets_x();
        let (x, z) = (first + nth as f64 * pitch, floor.plate(plate).z);
        if nth < 0 || x + pitch > floor.ends_x[1] {
            return None;
        }
        let y = floor.ground_y(x + pitch * 0.5, (z[0] + z[1]) * 0.5)?;
        let corner = (x as f32, y as f32, z[0] as f32);
        Some(Stretch { plate, nth, corner, size: (pitch as f32, (z[1] - z[0]) as f32) })
    }

    /// The one that `name` is called by (`name`).
    pub fn of_name(floor: &Floor, name: &str) -> Option<Stretch> {
        let (plate, nth) = name.split_once(':')?;
        Self::at(floor, plate.parse().ok()?, nth.parse().ok()?)
    }

    pub fn name(&self) -> String {
        format!("{}:{}", self.plate, self.nth)
    }
}

/// Every stretch of every town's street, each with which town's it is: Main Street's first, then on round the ring.
pub fn stretches(floor: &Floor) -> Vec<(usize, Stretch)> {
    let towns = (0..floor.plates()).filter(|n| floor.cross_path(*n).is_some() && floor.way(*n) == Way::TownAvenue);
    // Each counted the way round that is nearest to r0-32-0, as everything that stands is.
    towns.enumerate().flat_map(|(town, n)| (0..).map_while(move |nth| Stretch::at(floor, floor.nearest(n), nth)).map(move |s| (town, s))).collect()
}
