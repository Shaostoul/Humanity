//! A LINE ON THE SIDEWALKS AS A TRACK (2026-12-26, docs/design/surface-marks.md, "Living lines"): the stretches of one line near
//! the eye, how many metres each has left to the door the line leads to, and where on the ground so far along one is.
//!
//! What moves on a line (engine/living_lines.rs) is told by the metres it has left and by the time, and by nothing else. So it is
//! never kept and never sent, everybody sees the same, it always goes toward the place, and where two ways meet, what comes on
//! one comes on the other at the same moment, and they go on as one.
//!
//! The shader draws the flat line by the same numbers (87-way-lines.wgsl; `way_turn` has the corners), and a test holds the two together.

use std::cell::Cell;
use std::collections::HashMap;
use std::f64::consts::FRAC_PI_2;

use glam::DVec3;
use humanity_ship::floor::Floor;
use humanity_ship::ship_gen::{RingGrid, PATH_DEPTH_M};

use super::path_stones::Street;
use super::street_grass::{streets_near, Flat, NearStreet};
use super::way_lines::{Net, Ways, DOORS};

/// How wide a line's bend round a corner is (`way_turn`).
const BEND_M: f64 = 0.35;
/// How much farther off than asked is looked for what is near: the eye's metres along a street are measured on the round, and the floor is
/// made of flat plates.
const NEAR_M: f64 = 1.0;
/// How far past its door a line goes on, for whatever is longer than nothing and has arrived.
const PAST_M: f64 = 1.0;

/// The way a line takes over a crossing, from one arm of it to another: 0 and 1 the street along the ring before and after it, 2 and 3
/// the one round the ring.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Turn {
    /// How wide the street along the ring is and how long the crossing is along it, metres.
    pub size: [f64; 2],
    /// How far across the street along the ring the line lies, and across the other.
    pub lane: [f64; 2],
    pub from: usize,
    pub to: usize,
}

impl Turn {
    /// How long it is to the bend from the arm along the ring, and from the bend to the other arm.
    fn legs(&self) -> (f64, f64) {
        let (along, round) = (self.from.min(self.to), self.from.max(self.to));
        let first = if along == 0 { self.lane[1] } else { self.size[1] - self.lane[1] };
        let last = if round == 2 { self.lane[0] } else { self.size[0] - self.lane[0] };
        (first - BEND_M, last - BEND_M)
    }

    fn bends(&self) -> bool {
        (self.from < 2) != (self.to < 2)
    }

    pub fn long(&self) -> f64 {
        if self.bends() {
            let (first, last) = self.legs();
            return first + last + BEND_M * FRAC_PI_2;
        }
        self.size[usize::from(self.from < 2)]
    }

    /// So far along it: metres along the ring and round it from the crossing's corner, and the way it goes there.
    pub fn at(&self, s: f64) -> ([f64; 2], [f64; 2]) {
        let straight = |back: bool, long: f64| if back { (long - s, -1.0) } else { (s, 1.0) };
        if !self.bends() {
            return if self.from < 2 {
                let (x, way) = straight(self.from == 1, self.size[1]);
                ([x, self.lane[0]], [way, 0.0])
            } else {
                let (y, way) = straight(self.from == 3, self.size[0]);
                ([self.lane[1], y], [0.0, way])
            };
        }
        let (first, _) = self.legs();
        let bend = BEND_M * FRAC_PI_2;
        // Counted from the arm along the ring; `q` is how far off the corner of the two lanes it is, out along each arm.
        let back = self.from > 1;
        let s = if back { self.long() - s } else { s };
        let (q, way) = if s < first {
            ([first + BEND_M - s, 0.0], [-1.0, 0.0])
        } else if s < first + bend {
            let (sin, cos) = ((s - first) / BEND_M).sin_cos();
            ([BEND_M * (1.0 - sin), BEND_M * (1.0 - cos)], [-cos, sin])
        } else {
            ([0.0, s - first - bend + BEND_M], [0.0, 1.0])
        };
        let (x, y) = (if self.from.min(self.to) == 0 { -1.0 } else { 1.0 }, if self.from.max(self.to) == 2 { -1.0 } else { 1.0 });
        let turned = if back { -1.0 } else { 1.0 };
        ([self.lane[1] + x * q[0], self.lane[0] + y * q[1]], [x * way[0] * turned, y * way[1] * turned])
    }
}

/// What a line does at one end of a piece, seen from the crossing there: 1 it leads away along the piece, -1 it comes from it, 0 it is
/// not there. (`way_leads` in the shader.)
fn leads(code: u8, by_its_start: bool) -> i8 {
    match (code, by_its_start) {
        (0, _) => 0,
        (1, true) | (2, false) => 1,
        (1, false) | (2, true) => -1,
        // To a door from the start alone, from the end alone, or from both.
        _ => i8::from((u32::from(code) - 3) / DOORS != u32::from(by_its_start)),
    }
}

/// How far along a piece the door is that a code leads to, as a share.
fn door(code: u8) -> Option<f64> {
    let place = u32::from(code).checked_sub(3)? % DOORS;
    Some((f64::from(place) + 0.5) / f64::from(DOORS))
}

/// The streets of a ring as pieces and crossings, numbered as `Net` numbers them, and where one line lies on them.
struct Lay<'a> {
    net: &'a Net,
    grid: &'a RingGrid,
    line: usize,
    pairs: usize,
    blocks: usize,
    /// Across a town's own street, any other avenue, and a street round the ring.
    lanes: [f64; 3],
}

impl<'a> Lay<'a> {
    fn new(net: &'a Net, ways: &Ways, grid: &'a RingGrid, line: usize) -> Self {
        let lane = |m: &[f32]| f64::from(m.get(line).copied().unwrap_or(0.0));
        Self { net, grid, line, pairs: grid.pairs as usize, blocks: grid.blocks as usize, lanes: [lane(&ways.main_m), lane(&ways.avenue_m), lane(&ways.round_m)] }
    }

    fn code(&self, piece: usize) -> u8 {
        self.net.pieces.get(piece).map_or(0, |p| p[self.line])
    }

    /// The piece at an arm of the crossing of street `m` with the street `k` round the ring, and whether it starts there.
    fn arm(&self, (m, k): (usize, usize), arm: usize) -> Option<(usize, bool)> {
        let round = |m: usize| self.blocks * self.pairs + m * (self.pairs + 1) + k;
        match arm {
            0 => k.checked_sub(1).map(|k| (m * self.pairs + k, false)),
            1 => (k < self.pairs).then(|| (m * self.pairs + k, true)),
            2 => Some((round((m + self.blocks - 1) % self.blocks), false)),
            _ => Some((round(m), true)),
        }
    }

    /// The crossing at the end of a piece, or at its start, and which arm of it the piece is.
    fn crossing(&self, piece: usize, start: bool) -> ((usize, usize), usize) {
        match piece.checked_sub(self.blocks * self.pairs) {
            None => ((piece / self.pairs, piece % self.pairs + usize::from(!start)), usize::from(start)),
            Some(at) => (((at / (self.pairs + 1) + usize::from(!start)) % self.blocks, at % (self.pairs + 1)), 2 + usize::from(start)),
        }
    }

    fn is_town(&self, m: usize) -> bool {
        Street::Main.starts(self.grid, 0, m as i64).is_some()
    }

    fn long(&self, piece: usize) -> f64 {
        let kind = if piece >= self.blocks * self.pairs { Street::Round } else { Street::Main };
        kind.long(self.grid)
    }

    /// Whether the line leads away from a crossing at an arm, comes from there, or is not there.
    fn leads(&self, crossing: (usize, usize), arm: usize) -> i8 {
        self.arm(crossing, arm).map_or(0, |(piece, start)| leads(self.code(piece), start))
    }

    /// The arm it leaves a crossing by.
    fn leaves(&self, crossing: (usize, usize)) -> Option<usize> {
        (0..4).find(|a| self.leads(crossing, *a) > 0)
    }

    fn turn(&self, crossing: (usize, usize), from: usize, to: usize) -> Turn {
        let (kind, lane) = if self.is_town(crossing.0) { (Street::MainCrossing, self.lanes[0]) } else { (Street::Crossing, self.lanes[1]) };
        Turn { size: [kind.wide(self.grid), kind.long(self.grid)], lane: [lane, self.lanes[2]], from, to }
    }
}

/// How many metres of a line are left from where it leaves each piece of a ring's streets to its door.
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Left {
    line: usize,
    by_piece: Vec<f64>,
}

impl Left {
    pub(crate) fn of(net: &Net, ways: &Ways, grid: &RingGrid, line: usize) -> Self {
        let lay = Lay::new(net, ways, grid, line);
        let mut by_piece = vec![f64::NAN; net.pieces.len()];
        for piece in 0..by_piece.len() {
            // On along the line to where it is known, and back again.
            let (mut here, mut on) = (piece, Vec::new());
            let mut left = loop {
                if !matches!(lay.code(here), 1 | 2) {
                    break 0.0;
                }
                if !by_piece[here].is_nan() {
                    // What is told of a piece is told of its end: the last one gone over adds its own length below.
                    break by_piece[here] + lay.long(here);
                }
                let (crossing, from) = lay.crossing(here, lay.code(here) == 2);
                let Some(to) = lay.leaves(crossing).filter(|_| on.len() < by_piece.len()) else {
                    on.push((here, 0.0));
                    break 0.0;
                };
                on.push((here, lay.turn(crossing, from, to).long()));
                let (next, start) = lay.arm(crossing, to).expect("a line leaves by an arm that is there");
                if let Some(at) = door(lay.code(next)) {
                    break lay.long(next) * if start { at } else { 1.0 - at };
                }
                here = next;
            };
            while let Some((piece, turn)) = on.pop() {
                by_piece[piece] = left + turn;
                left = by_piece[piece] + lay.long(piece);
            }
        }
        Self { line, by_piece }
    }
}

/// How a stretch lies on its street.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Lies {
    /// So far across it, from so far along it, on or back.
    Straight { across: f64, from: f64, on: bool },
    Turn(Turn),
}

/// A stretch of a line: along one piece of street, or over one crossing.
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Stretch {
    street: usize,
    lies: Lies,
    pub long_m: f64,
    /// The metres left to the door from its end.
    pub left_m: f64,
    /// Nothing of the line comes in where it begins.
    pub begins: bool,
    /// How long the whole piece of street is on which it lies (None: it goes over a crossing).
    pub piece_m: Option<f64>,
    next: Option<usize>,
}

impl Stretch {
    /// Its straight parts and its bend: from and to, metres along it, and whether it is the bend.
    pub(crate) fn cuts(&self) -> Vec<(f64, f64, bool)> {
        match self.lies {
            Lies::Turn(t) if t.bends() => {
                let (first, last) = t.legs();
                let first = if t.from < 2 { first } else { last };
                vec![(0.0, first, false), (first, first + BEND_M * FRAC_PI_2, true), (first + BEND_M * FRAC_PI_2, self.long_m, false)]
            }
            _ => vec![(0.0, self.long_m, false)],
        }
    }
}

/// A place on a line, in the plan's metres: the ground there, up, and the way on.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Spot {
    pub at: DVec3,
    pub up: DVec3,
    pub ahead: DVec3,
}

/// The stretches of one line near the eye.
pub(crate) struct Tracks<'a> {
    streets: Vec<NearStreet<'a>>,
    pub stretches: Vec<Stretch>,
    /// The plate the last spot was on.
    last: Cell<Option<Flat>>,
}

impl<'a> Tracks<'a> {
    /// Those with a spot within `far_m` of `eye` (the plan's metres).
    pub(crate) fn near((grid, floor): (&'a RingGrid, &'a Floor), net: &Net, ways: &Ways, left: &Left, eye: DVec3, far_m: f64) -> Self {
        let mut out = Self { streets: Vec::new(), stretches: Vec::new(), last: Cell::new(None) };
        if net.pieces.is_empty() || left.by_piece.len() != net.pieces.len() {
            return out;
        }
        let lay = Lay::new(net, ways, grid, left.line);
        // By the piece and which way along it, or by the crossing and the arm it comes from.
        let mut by_piece = HashMap::new();
        let mut by_turn = HashMap::new();
        let mut on = Vec::new();
        for kind in [Street::Main, Street::Avenue, Street::Round, Street::MainCrossing, Street::Crossing] {
            for street in streets_near(grid, floor, kind, eye, far_m) {
                let (m, k) = (street.block as usize, street.row as usize);
                let n = out.streets.len();
                let before = out.stretches.len();
                if matches!(kind, Street::MainCrossing | Street::Crossing) {
                    if let Some(to) = lay.leaves((m, k)) {
                        let (piece, start) = lay.arm((m, k), to).expect("a line leaves by an arm that is there");
                        let after = door(lay.code(piece)).map_or_else(|| left.by_piece[piece] + lay.long(piece), |at| lay.long(piece) * if start { at } else { 1.0 - at });
                        for from in (0..4).filter(|a| lay.leads((m, k), *a) < 0) {
                            let turn = lay.turn((m, k), from, to);
                            by_turn.insert(((m, k), from), out.stretches.len());
                            on.push((out.stretches.len(), Err((piece, start))));
                            out.stretches.push(Stretch { street: n, lies: Lies::Turn(turn), long_m: turn.long(), left_m: after, begins: false, piece_m: None, next: None });
                        }
                    }
                } else {
                    let (piece, across) = match kind {
                        Street::Round => (lay.blocks * lay.pairs + m * (lay.pairs + 1) + k, lay.lanes[2]),
                        _ => (m * lay.pairs + k, lay.lanes[usize::from(kind == Street::Avenue)]),
                    };
                    let (code, long) = (lay.code(piece), street.long_m);
                    for start in [true, false].into_iter().filter(|s| leads(code, *s) > 0) {
                        let at = door(code);
                        let long_m = at.map_or(long, |at| long * if start { at } else { 1.0 - at });
                        let (comes_by, _) = lay.crossing(piece, start);
                        let begins = !(0..4).any(|a| lay.leads(comes_by, a) < 0);
                        by_piece.insert((piece, start), out.stretches.len());
                        if at.is_none() {
                            on.push((out.stretches.len(), Ok(lay.crossing(piece, !start))));
                        }
                        let left_m = if at.is_some() { 0.0 } else { left.by_piece[piece] };
                        let lies = Lies::Straight { across, from: if start { 0.0 } else { long }, on: start };
                        out.stretches.push(Stretch { street: n, lies, long_m, left_m, begins, piece_m: Some(long), next: None });
                    }
                }
                if out.stretches.len() > before {
                    out.streets.push(street);
                }
            }
        }
        for (from, to) in on {
            out.stretches[from].next = match to {
                Ok(turn) => by_turn.get(&turn).copied(),
                Err(piece) => by_piece.get(&piece).copied(),
            };
        }
        out
    }

    /// So far along a stretch and on into what follows it. None where that is no longer near the eye.
    pub(crate) fn at(&self, stretch: usize, mut s: f64) -> Option<Spot> {
        let mut t = self.stretches.get(stretch)?;
        while s > t.long_m {
            let Some(next) = t.next else {
                if t.left_m > 0.0 || s > t.long_m + PAST_M {
                    return None;
                }
                break;
            };
            s -= t.long_m;
            t = self.stretches.get(next)?;
        }
        let street = &self.streets[t.street];
        let runs_along = street.runs_along;
        // Along the street and across it, and the way on along the ring and round it.
        let ((along, across), way) = match t.lies {
            Lies::Straight { across, from, on } => {
                let sign = if on { 1.0 } else { -1.0 };
                ((from + sign * s, across), if runs_along { [sign, 0.0] } else { [0.0, sign] })
            }
            Lies::Turn(turn) => {
                let ([x, y], way) = turn.at(s);
                ((x, y), way)
            }
        };
        let (at, plate) = street.on_plate(along, across, &self.last);
        let up = plate.up;
        // ON THE PAVING, which lies this thick on the ground: the trains and their track were sunk in it to the boiler, and the
        // stream and the little houses with them (operator, 2026-12-29: "Sunk into the ground maybe?"; BUG-891).
        Some(Spot { at: at + up * PATH_DEPTH_M, up, ahead: DVec3::X * way[0] + plate.round * way[1] })
    }

    /// From where to where along a stretch everything within `reach` metres of the eye is, and a little more; None: nothing of it is.
    pub(crate) fn near_part(&self, t: &Stretch, reach: f64) -> Option<(f64, f64)> {
        let street = &self.streets[t.street];
        let reach = reach + NEAR_M;
        match t.lies {
            Lies::Straight { across, from, on } => {
                let aside = street.eye_across_m - across;
                let half = (aside.abs() <= reach).then(|| (reach * reach - aside * aside).sqrt())?;
                let middle = if on { street.eye_m - from } else { from - street.eye_m };
                Some((middle - half, middle + half))
            }
            Lies::Turn(turn) => {
                let off = |eye: f64, size: f64| (-eye).max(eye - size).max(0.0);
                (off(street.eye_m, turn.size[1]).hypot(off(street.eye_across_m, turn.size[0])) <= reach).then_some((f64::NEG_INFINITY, f64::INFINITY))
            }
        }
    }

    /// Everything that stands on the line `apart` metres from the next of its kind, counted by the metres left: the stretch each
    /// is on, how far along, its number and its metres left. `shift`: how far along all of them are. `reach`: what is farther than
    /// that from the eye may be left out (most of a street is, and there is something every 5 cm of it).
    pub(crate) fn each(&self, apart: f64, shift: f64, reach: f64) -> impl Iterator<Item = (usize, f64, i64, f64)> + '_ {
        let near = move |(i, t)| Some((i, t, self.near_part(t, reach)?));
        self.stretches.iter().enumerate().filter_map(near).flat_map(move |(i, t, (from, to))| {
            let all = t.left_m + t.long_m;
            let count = |left: f64| ((left - shift) / apart).ceil();
            let first = count(t.left_m).max(count(all - to)) as i64;
            let last = count(all).min(count(all - from)) as i64;
            (first..last).map(move |n| {
                let left = n as f64 * apart + shift;
                (i, t.left_m + t.long_m - left, n, left)
            })
        })
    }
}

#[cfg(test)]
#[path = "way_tracks_tests.rs"]
pub(in crate::engine) mod tests;
