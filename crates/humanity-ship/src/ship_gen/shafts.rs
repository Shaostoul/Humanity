//! SHAFTS THROUGH A RING'S DECK (2026-12-22, docs/design/ship-geometry.md section 3): where a ring's
//! deck stands open because something goes down through it: the home's lift to its pod, and a public
//! stair or lift to the lower deck.
//!
//! THE RULE. Where walls that rise through the whole deck close off a piece of floor, the deck is open
//! inside them, to their middle lines. No file says it a second time: the hole is where the shaft is,
//! moves when somebody moves the shaft's walls, and the walls line it, so the deck needs none of its
//! own. Not the hole in the floor over it (the ways up a zone's floor leaves open): a stair that turns
//! back on itself has its lower flights inside the deck's 5 m, beside that hole.
//!
//! This file finds the pieces of floor; `Shell::open_shafts` cuts the deck there.

use crate::ship_structure::ShipStructure;

/// The least a wall rises to be looked at, metres: over a storey's 3 m, under any deck's depth.
const TALL_M: f32 = 3.5;
/// Two walls this near one another meet, metres: half a wall's thickness, for one drawn to the
/// other's face rather than to its middle line.
const MEET_M: f64 = 0.08;

/// A wall that may go through a deck, in the ship's frame, metres: its two ends (x, z) and the
/// heights it stands between.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct TallWall {
    pub a: (f64, f64),
    pub b: (f64, f64),
    pub y0: f64,
    pub y1: f64,
}

/// Every wall of the ship tall enough to go through a deck (not those of a home put away: nobody is
/// there). A handful, so they are compared with last time's to see whether a shaft has moved.
pub fn tall_walls(ship: &ShipStructure) -> Vec<TallWall> {
    let mut out = Vec::new();
    for (zi, zone) in ship.zones.iter().enumerate() {
        if ship.is_away_home(zi) {
            continue;
        }
        let o = (zone.origin.0 as f64, zone.origin.1 as f64, zone.origin.2 as f64);
        for w in &zone.body.walls {
            let (y0, y1) = w.y_range();
            if y1 - y0 < TALL_M {
                continue;
            }
            let at = |p: (f32, f32)| (o.0 + p.0 as f64, o.2 + p.1 as f64);
            out.push(TallWall { a: at(w.a), b: at(w.b), y0: o.1 + y0 as f64, y1: o.1 + y1 as f64 });
        }
    }
    out
}

/// The pieces of floor these walls close off, as rectangles (min x, min z, max x, max z) that never
/// overlap: everything that cannot be reached from outside without crossing one. Walls that run
/// neither along x nor along z close nothing here (every shaft stands square to its zone).
///
/// The walls' own lines part the floor into cells, and the outside floods in from the edge through
/// every cell side no wall covers whole; what stays dry is closed off.
pub fn closed_off(walls: &[TallWall]) -> Vec<(f64, f64, f64, f64)> {
    let lines = |of: fn(&TallWall) -> [f64; 2]| {
        let mut v: Vec<f64> = walls.iter().flat_map(of).collect();
        v.sort_by(f64::total_cmp);
        v.dedup_by(|next, kept| *next - *kept < MEET_M);
        v
    };
    let (xs, zs) = (lines(|w| [w.a.0, w.b.0]), lines(|w| [w.a.1, w.b.1]));
    if xs.len() < 2 || zs.len() < 2 {
        return Vec::new();
    }
    let (nx, nz) = (xs.len() - 1, zs.len() - 1);
    // Whether one wall covers the line at `line` from `from` to `to`, `across` and `along` picking its
    // ends' coordinate across the line and along it.
    let covers = |across: fn(&(f64, f64)) -> f64, along: fn(&(f64, f64)) -> f64, line: f64, from: f64, to: f64| {
        walls.iter().any(|w| {
            let (s, e) = (along(&w.a).min(along(&w.b)), along(&w.a).max(along(&w.b)));
            (across(&w.a) - line).abs() < MEET_M && (across(&w.b) - line).abs() < MEET_M && s < from + MEET_M && e > to - MEET_M
        })
    };
    let wall_at_x = |i: usize, j: usize| covers(|p| p.0, |p| p.1, xs[i], zs[j], zs[j + 1]);
    let wall_at_z = |i: usize, j: usize| covers(|p| p.1, |p| p.0, zs[j], xs[i], xs[i + 1]);
    let mut wet = vec![false; nx * nz];
    let mut next: Vec<(usize, usize)> = Vec::new();
    for j in 0..nz {
        next.extend([0, nx].into_iter().filter(|&i| !wall_at_x(i, j)).map(|i| (i.min(nx - 1), j)));
    }
    for i in 0..nx {
        next.extend([0, nz].into_iter().filter(|&j| !wall_at_z(i, j)).map(|j| (i, j.min(nz - 1))));
    }
    while let Some((i, j)) = next.pop() {
        if std::mem::replace(&mut wet[j * nx + i], true) {
            continue;
        }
        if i > 0 && !wall_at_x(i, j) {
            next.push((i - 1, j));
        }
        if i + 1 < nx && !wall_at_x(i + 1, j) {
            next.push((i + 1, j));
        }
        if j > 0 && !wall_at_z(i, j) {
            next.push((i, j - 1));
        }
        if j + 1 < nz && !wall_at_z(i, j + 1) {
            next.push((i, j + 1));
        }
    }
    // The dry cells as few rectangles: each row's runs, one under another of the same width joined.
    let mut out: Vec<(f64, f64, f64, f64)> = Vec::new();
    for j in 0..nz {
        let mut i = 0;
        while i < nx {
            if wet[j * nx + i] {
                i += 1;
                continue;
            }
            let from = i;
            while i < nx && !wet[j * nx + i] {
                i += 1;
            }
            match out.iter_mut().find(|r| r.0 == xs[from] && r.2 == xs[i] && r.3 == zs[j]) {
                Some(r) => r.3 = zs[j + 1],
                None => out.push((xs[from], zs[j], xs[i], zs[j + 1])),
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wall(a: (f64, f64), b: (f64, f64)) -> TallWall {
        TallWall { a, b, y0: -18.0, y1: 0.0 }
    }

    /// Walls round a piece of floor close it, whichever way each is drawn and with a side in two
    /// lengths; three shafts side by side (a station's two lifts and its stair) close as one piece;
    /// and a side left open, or open over a part of its length, lets the outside in to all it reaches.
    #[test]
    fn shafts_are_the_floor_that_walls_close_off() {
        let station = [
            wall((5.4, 8.1), (5.4, 21.4)),
            wall((8.5, 21.4), (8.5, 8.1)),
            wall((5.4, 8.1), (8.5, 8.1)),
            wall((5.4, 21.4), (8.5, 21.4)),
            wall((5.4, 10.65), (8.5, 10.65)),
            wall((5.4, 13.2), (8.5, 13.2)),
            // The wall between the stair's flights, standing free.
            wall((6.95, 14.95), (6.95, 19.65)),
        ];
        assert_eq!(area(&closed_off(&station)), 41.23, "{:?}", closed_off(&station));
        // Without the stair's end wall, the two lifts stay closed and the stair does not.
        let open: Vec<TallWall> = station.iter().copied().filter(|w| w.a.1 != 21.4 || w.b.1 != 21.4).collect();
        assert_eq!(closed_off(&open), vec![(5.4, 8.1, 8.5, 13.2)]);
        // A side in two lengths that meet closes; with a gap a person could see through it does not.
        let two = |gap: f64| [wall((0.0, 0.0), (3.0, 0.0)), wall((3.0, 0.0), (3.0, 1.0)), wall((3.0, 1.0 + gap), (3.0, 2.0)), wall((3.0, 2.0), (0.0, 2.0)), wall((0.0, 2.0), (0.0, 0.0))];
        assert_eq!(area(&closed_off(&two(0.0))), 6.0);
        assert!(closed_off(&two(0.5)).is_empty());
        assert!(closed_off(&[]).is_empty() && closed_off(&station[..1]).is_empty());
    }

    fn area(rects: &[(f64, f64, f64, f64)]) -> f64 {
        (rects.iter().map(|r| (r.2 - r.0) * (r.3 - r.1)).sum::<f64>() * 1e6).round() / 1e6
    }
}
