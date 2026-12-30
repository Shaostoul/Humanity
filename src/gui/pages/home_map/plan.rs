//! The sums behind the map of the ship's homes (pages/home_map.rs, 2026-12-23): the ring laid flat,
//! what a plot's address is, which homes are free, and how a place on the ring and a place in the
//! map's box answer each other. No drawing here, so the tests run without a window.
//!
//! THE WEBSITE'S TWIN is web/shared/home-map.js, sum for sum; `scripts/tests/fixtures/home-map.json`
//! holds the answers both must give (this file's tests and scripts/tests/home-map.test.js).
//!
//! The ring is flat here: `s` metres round the floor from Main Street, `x` metres along the ship
//! from the glass front. Both in f64: a ring is 14 km round (CLAUDE.md, the planet-scale rule).

use humanity_ship::home_cells::{self, PlotKey};
use serde::Deserialize;

/// A person's walking pace, metres a second (data/ship/space_program.toml, `walk_m_per_s`).
pub const WALK_M_S: f64 = 1.4;
/// The map's three stops: the whole ring, the streets round a place, one home.
pub const WHOLE: f64 = 0.0;
pub const STREETS: f64 = 1.0;
pub const ONE: f64 = 2.0;

/// What a plot is to the person looking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Standing {
    /// A park, stairs, a shaft: a place of everybody's.
    Shared,
    Free,
    Taken,
    Mine,
    /// A home nobody can live in yet.
    Shut,
    /// A home the server's owner keeps aside, to give away.
    Prize,
    /// A home nobody is ever given: the hens'.
    Never,
}

/// A plot's address: its street, and its number on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub struct Address {
    pub street: usize,
    pub number: usize,
}

/// What the server says of a ring: its rows along and plots round, their metres, and what stands on
/// each plot. Nothing in it says who lives anywhere.
#[derive(Clone, Debug, Deserialize)]
pub struct Ring {
    /// The ring's number, as in a plot's id ("r0-32-0").
    pub ring: u32,
    pub rows: usize,
    pub cols: usize,
    /// Plots side by side between two cross paths.
    pub block: usize,
    pub along_m: f64,
    pub around_m: f64,
    pub path_m: f64,
    pub cross_m: f64,
    pub margin_m: f64,
    /// A tram line runs along every so many blocks' cross path.
    pub line_every: usize,
    /// The row and column of each town square: the first at Main Street, the rest evenly round the ring.
    pub squares: Vec<(usize, usize)>,
    /// The middle of the first town hall, metres round and along: home number 1 is the nearest to it.
    pub hall_m: (f64, f64),
    /// One letter a plot, row by row: h a free home, t one somebody lives in, x one nobody can live
    /// in yet, g one kept for a prize, n one nobody is given; c a shared place, p a park, s stairs, r a ramp, l a shaft, a pasture.
    pub kinds: String,
    /// The homes' numbers never change again.
    #[serde(default)]
    pub fixed: bool,
    /// The numbers as the server wrote them down, plot by plot, when the ship counts them otherwise (`RingMap::written`).
    #[serde(default)]
    pub written: Vec<u32>,
}

/// What the ship says of its barracks and its emergency transport list, and this person's place on
/// either. Numbers only: nobody's name is sent (rule P7).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Room {
    pub bunks: usize,
    pub bunks_free: usize,
    /// How many people are on the list.
    pub waiting: usize,
    /// This person has a bunk.
    pub bunk: bool,
    /// This person's number on the list, or 0.
    pub number: usize,
}

/// What was taken in the last seven days, for the whole ship.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct New7Days {
    pub homes: usize,
    pub bunks: usize,
    /// People who joined the transport list.
    pub waiting: usize,
}

/// What the ship says beside the ring itself: this person's own place aboard, and how fast it fills.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told {
    /// Whether homes can be chosen: not before Flood Day (the operator, 2026-12-24). None where the answer does not
    /// say (starts.rs `HomeAnswer::open`), which changes nothing.
    pub open: Option<bool>,
    /// With `open`: homes may be reset later, which is said where one is picked.
    pub may_reset: bool,
    /// The row and column of the person's own home.
    pub mine: Option<(usize, usize)>,
    /// The same of a home held for them, which they do not live in.
    pub held: Option<(usize, usize)>,
    /// The barracks and the transport list; None on a server with neither.
    pub room: Option<Room>,
    /// Seconds until they may move again.
    pub wait_s: u64,
    pub new_7_days: New7Days,
}

/// A thing to ask for when no home is free.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Step {
    TakeBunk,
    JoinList,
    LeaveList,
}

/// What the page says of a person's place aboard, words by key, and what it offers them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Offer {
    pub says: &'static str,
    /// Something better has come free.
    pub better: Option<&'static str>,
    pub note: Option<&'static str>,
    pub can: Vec<Step>,
}

/// A place for everybody: a home, then a bunk in the barracks, then the emergency transport list for
/// the next mothership (the operator's order and his name for it, 2026-12-23), so there is always a
/// next step. `room` is None on a server with neither; `home`: they have a home here; `free`: how
/// many homes are free; `held`: another is held for them. Until homes are open the page asks this only for
/// somebody with a home or one held for them.
pub fn offer(room: Option<&Room>, home: bool, free: usize, held: bool) -> Offer {
    if home {
        return Offer { says: "home_map.you_live", better: held.then_some("home_map.held_for_you"), note: None, can: Vec::new() };
    }
    if held {
        return Offer { says: "home_map.held_for_you", better: None, note: None, can: Vec::new() };
    }
    let home_free = free > 0;
    let Some(room) = room else {
        return Offer { says: if home_free { "home_map.no_home" } else { "home_map.none_free" }, better: None, note: None, can: Vec::new() };
    };
    let bunk_free = room.bunks_free > 0;
    let better_home = home_free.then_some("home_map.home_free_now");
    let bunk_note = (!home_free).then_some("home_map.bunk_note");
    if room.bunk {
        return Offer { says: "home_map.bunk_mine", better: better_home, note: bunk_note, can: Vec::new() };
    }
    let take_bunk = !home_free && bunk_free;
    if room.number > 0 {
        return Offer {
            says: "home_map.list_mine",
            better: better_home.or(bunk_free.then_some("home_map.bunk_free_now")),
            note: Some(if take_bunk { "home_map.bunk_note" } else { "home_map.list_note" }),
            can: if take_bunk { vec![Step::TakeBunk, Step::LeaveList] } else { vec![Step::LeaveList] },
        };
    }
    let (says, note, can) = match (home_free, bunk_free) {
        (true, _) => ("home_map.no_home", None, Vec::new()),
        (false, true) => ("home_map.bunk_offer", bunk_note, vec![Step::TakeBunk]),
        (false, false) if room.bunks > 0 => ("home_map.list_offer", Some("home_map.list_note"), vec![Step::JoinList]),
        (false, false) => ("home_map.list_offer_no_bunks", Some("home_map.list_note"), vec![Step::JoinList]),
    };
    Offer { says, better: None, note, can }
}

/// The ring's plan, worked out once from what it is said to be.
#[derive(Clone, Debug)]
pub struct Plan {
    pub said: Ring,
    pub blocks: usize,
    pub pairs: usize,
    pub streets: usize,
    pub numbers: usize,
    pub pitch_x: f64,
    pub pitch_s: f64,
    /// The floor's way round, metres, and its length along the ship.
    pub round_m: f64,
    pub long_m: f64,
    /// Each plot's number on the ring's list of homes, 0 for one that is no home.
    homes: Vec<u32>,
}

impl Plan {
    /// The plan of `ring`, or None when its letters do not cover its plots or it has no town square.
    pub fn new(ring: Ring) -> Option<Plan> {
        if ring.rows < 2 || ring.cols == 0 || ring.block == 0 || ring.kinds.len() != ring.rows * ring.cols || !ring.kinds.is_ascii() || ring.squares.is_empty() || ring.squares.iter().any(|(r, c)| *r >= ring.rows || *c >= ring.cols) {
            return None;
        }
        let (blocks, pairs) = (ring.cols / ring.block, ring.rows / 2);
        let pitch_x = 2.0 * ring.along_m + ring.path_m;
        let pitch_s = ring.block as f64 * ring.around_m + ring.cross_m;
        let mut plan = Plan {
            blocks,
            pairs,
            streets: pairs + 1,
            numbers: ring.cols * 2,
            pitch_x,
            pitch_s,
            round_m: blocks as f64 * pitch_s,
            long_m: 2.0 * ring.margin_m + pairs as f64 * pitch_x + ring.path_m,
            said: ring,
            homes: Vec::new(),
        };
        plan.homes = if plan.said.written.len() == plan.said.kinds.len() {
            plan.said.written.clone()
        } else {
            humanity_ship::home_cells::numbered(plan.said.kinds.as_bytes(), |i| plan.middle(i), plan.said.hall_m, plan.round_m)
        };
        Some(plan)
    }

    pub fn plots(&self) -> usize {
        self.said.rows * self.said.cols
    }
    pub fn index(&self, row: usize, col: usize) -> usize {
        row * self.said.cols + col
    }
    pub fn row_col(&self, i: usize) -> (usize, usize) {
        (i / self.said.cols, i % self.said.cols)
    }
    /// The letter of what stands on plot `i`.
    pub fn kind(&self, i: usize) -> u8 {
        self.said.kinds.as_bytes()[i]
    }
    /// A row's fore edge, metres along.
    pub fn row_x(&self, row: usize) -> f64 {
        self.said.margin_m + self.said.path_m + (row / 2) as f64 * self.pitch_x + (row % 2) as f64 * self.said.along_m
    }
    /// A column's first side, metres round.
    pub fn col_s(&self, col: usize) -> f64 {
        let b = self.said.block;
        (col / b) as f64 * self.pitch_s + self.said.cross_m / 2.0 + (col % b) as f64 * self.said.around_m
    }
    /// The middle of a street, metres along.
    pub fn street_x(&self, street: usize) -> f64 {
        self.said.margin_m + (street as f64 - 1.0) * self.pitch_x + self.said.path_m / 2.0
    }
    /// A plot's middle: metres round, metres along.
    pub fn middle(&self, i: usize) -> (f64, f64) {
        let (r, c) = self.row_col(i);
        (self.col_s(c) + self.said.around_m / 2.0, self.row_x(r) + self.said.along_m / 2.0)
    }
    /// The town squares' plots.
    pub fn squares(&self) -> impl Iterator<Item = usize> + '_ {
        self.said.squares.iter().map(|(row, col)| self.index(*row, *col))
    }

    /// The street a plot faces and its number on it, as the ship counts them (humanity_ship::home_cells): a pair's
    /// fore row faces the street before it, its aft row the one after, and the numbers go up outward from Main Street.
    pub fn address(&self, i: usize) -> Address {
        let (r, c) = self.row_col(i);
        let key = PlotKey::at(self.said.ring.into(), r as u64, c as u64, self.said.cols as u64);
        Address { street: key.street() as usize, number: key.house() as usize }
    }

    /// Plot `i`'s number on the ring's list of homes, 1 for the home nearest the first town hall; None for a plot that is no home.
    pub fn home_number(&self, i: usize) -> Option<u32> {
        self.homes.get(i).copied().filter(|n| *n > 0)
    }

    /// The home of that number; None where this ring has none.
    pub fn home_numbered(&self, n: u32) -> Option<usize> {
        self.homes.iter().position(|&m| m == n && n > 0)
    }

    /// The highest number a home of this ring has.
    pub fn last_home(&self) -> u32 {
        self.homes.iter().copied().max().unwrap_or(0)
    }

    /// The free home whose number is nearest to `n`, the lower of two as near.
    pub fn nearest_free_number(&self, st: &[Standing], n: u32) -> Option<usize> {
        (0..self.plots()).filter(|&i| st[i] == Standing::Free).min_by_key(|&i| (self.homes[i].abs_diff(n), self.homes[i]))
    }

    /// The plot at an address; None where the ring has none (the first and last street have one side).
    pub fn plot_at(&self, a: Address) -> Option<usize> {
        if !(1..=self.streets).contains(&a.street) || !(1..=self.numbers).contains(&a.number) {
            return None;
        }
        let key = PlotKey::at_address(self.said.ring.into(), a.street as u64, a.number as u64)?;
        let (row, col) = (key.row as usize, key.column(self.said.cols as u64)? as usize);
        (row < self.said.rows).then(|| self.index(row, col))
    }

    /// The shorter way round for `d` metres round, minus where it is against the count.
    pub fn round(&self, d: f64) -> f64 {
        let m = d.rem_euclid(self.round_m);
        if m > self.round_m / 2.0 {
            m - self.round_m
        } else {
            m
        }
    }

    /// Metres on foot from a plot to the nearest town square: along its street to the cross path the
    /// square stands on, then along that.
    pub fn walk_m(&self, i: usize) -> f64 {
        let (s, street, block) = (self.middle(i).0, self.address(i).street, self.said.block);
        let to = |square: usize| {
            let (sq_s, sq_x) = self.middle(square);
            if street == self.address(square).street {
                return self.round(s - sq_s).abs();
            }
            let way = ((self.row_col(square).1 + block / 2) / block) as f64 * self.pitch_s;
            self.round(s - way).abs() + (self.street_x(street) - sq_x).abs() + self.round(sq_s - way).abs()
        };
        self.squares().map(to).fold(f64::INFINITY, f64::min)
    }
    pub fn walk_minutes(&self, i: usize) -> i64 {
        ((self.walk_m(i) / WALK_M_S / 60.0).round() as i64).max(1)
    }

    /// What each plot is, from its letter and which one is the person's own.
    pub fn standings(&self, mine: Option<usize>) -> Vec<Standing> {
        (0..self.plots())
            .map(|i| match self.kind(i) {
                k if mine == Some(i) && home_cells::is_home(k) => Standing::Mine,
                home_cells::FREE => Standing::Free,
                home_cells::TAKEN => Standing::Taken,
                home_cells::SHUT => Standing::Shut,
                home_cells::PRIZE => Standing::Prize,
                home_cells::NEVER => Standing::Never,
                _ => Standing::Shared,
            })
            .collect()
    }

    /// The next free home on a street after house `from` (`dir` 1) or before it (-1), round and round.
    pub fn next_free(&self, st: &[Standing], from: Address, dir: i64) -> Option<usize> {
        let n = self.numbers as i64;
        (1..=n).map(|k| ((from.number as i64 - 1 + dir * k).rem_euclid(n) + 1) as usize).find_map(|number| self.plot_at(Address { street: from.street, number }).filter(|i| st[*i] == Standing::Free))
    }

    /// The next `most` free homes on a street from house `from` on, itself first when it is free.
    pub fn free_on_street(&self, st: &[Standing], from: Address, most: usize) -> Vec<usize> {
        (0..self.numbers)
            .filter_map(|k| self.plot_at(Address { street: from.street, number: (from.number - 1 + k) % self.numbers + 1 }))
            .filter(|i| st[*i] == Standing::Free)
            .take(most)
            .collect()
    }

    /// The free home fewest metres from a place on the ring.
    pub fn nearest_free(&self, st: &[Standing], s: f64, x: f64) -> Option<usize> {
        self.least(|i| st[i] == Standing::Free, |i| {
            let m = self.middle(i);
            self.round(m.0 - s).hypot(m.1 - x)
        })
    }
    /// The home the map starts at for someone without one: the free one with the shortest walk to a
    /// town square, or the nearest of all when none is free.
    pub fn nearest_square(&self, st: &[Standing]) -> Option<usize> {
        let none = !st.contains(&Standing::Free);
        self.least(|i| if none { st[i] != Standing::Shared } else { st[i] == Standing::Free }, |i| self.walk_m(i))
    }
    fn least(&self, among: impl Fn(usize) -> bool, far: impl Fn(usize) -> f64) -> Option<usize> {
        let mut best: Option<(usize, f64)> = None;
        for i in (0..self.plots()).filter(|i| among(*i)) {
            let d = far(i);
            if best.is_none_or(|(_, near)| d < near) {
                best = Some((i, d));
            }
        }
        best.map(|(i, _)| i)
    }

    /// The next home from plot `i`, `ds` plots round and `dx` rows along, passing over what is no
    /// home; `i` itself at the ring's end.
    pub fn step(&self, st: &[Standing], i: usize, ds: i64, dx: i64) -> usize {
        let (r, c) = self.row_col(i);
        let (mut r, mut c, cols) = (r as i64, c as i64, self.said.cols as i64);
        for _ in 0..cols {
            r += dx;
            c = (c + ds).rem_euclid(cols);
            if r < 0 || r >= self.said.rows as i64 {
                return i;
            }
            let at = self.index(r as usize, c as usize);
            if st[at] != Standing::Shared {
                return at;
            }
        }
        i
    }
}

/// How many plots are `what`.
pub fn count(st: &[Standing], what: Standing) -> usize {
    st.iter().filter(|s| **s == what).count()
}

/// What the map shows of the ring: a box `w` by `h`, the place in its middle, and how close
/// ([`WHOLE`], [`STREETS`], [`ONE`] and between). In a narrow box the ring stands upright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub w: f64,
    pub h: f64,
    pub tall: bool,
    pub s: f64,
    pub x: f64,
    pub z: f64,
}

pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

impl View {
    pub fn new(p: &Plan, w: f64, h: f64) -> View {
        View { w, h, tall: w < h * 1.15, s: 0.0, x: p.long_m / 2.0, z: WHOLE }
    }

    /// Points a metre round and along: the whole ring fills the box, the closer stops are true to scale.
    pub fn scales(&self, p: &Plan) -> (f64, f64) {
        let (round, along) = if self.tall { (self.h, self.w) } else { (self.w, self.h) };
        let pad = 14.0;
        let s0 = (round - 2.0 * pad) / p.round_m;
        let x0 = (along - 2.0 * pad - if self.tall { 0.0 } else { 18.0 }) / p.long_m;
        let k1 = (along / (4.0 * p.pitch_x + p.said.path_m)).min(round / (1.5 * p.pitch_s));
        let k2 = (k1 * 1.6).max((along / (3.1 * p.said.along_m)).min(round / (1.6 * p.said.around_m)));
        let geo = |a: f64, b: f64, t: f64| a * (b / a).powf(t);
        let z = self.z.clamp(WHOLE, ONE);
        if z <= 1.0 {
            (geo(s0, k1, z), geo(x0, k1, z))
        } else {
            (geo(k1, k2, z - 1.0), geo(k1, k2, z - 1.0))
        }
    }

    /// Room over the whole ring for Main Street's name.
    fn low(&self) -> f64 {
        if self.tall {
            0.0
        } else {
            9.0 * (1.0 - self.z.min(1.0))
        }
    }

    /// Where a place on the ring is in the box.
    pub fn to_box(&self, p: &Plan, k: (f64, f64), s: f64, x: f64) -> (f64, f64) {
        let (a, b) = (p.round(s - self.s) * k.0, (x - self.x) * k.1);
        if self.tall {
            (self.w / 2.0 + b, self.h / 2.0 + a)
        } else {
            (self.w / 2.0 + a, self.h / 2.0 + b + self.low())
        }
    }

    /// The place on the ring at a point of the box.
    pub fn to_ring(&self, p: &Plan, px: f64, py: f64) -> (f64, f64) {
        let k = self.scales(p);
        let (a, b) = if self.tall { (py - self.h / 2.0, px - self.w / 2.0) } else { (px - self.w / 2.0, py - self.h / 2.0 - self.low()) };
        ((self.s + a / k.0).rem_euclid(p.round_m), self.x + b / k.1)
    }

    /// The plot at a point of the box, or None on a street and past the ring's ends.
    pub fn plot_under(&self, p: &Plan, px: f64, py: f64) -> Option<usize> {
        let (s, x) = self.to_ring(p, px, py);
        let d = x - p.said.margin_m - p.said.path_m;
        let pair = (d / p.pitch_x).floor();
        let within = d - pair * p.pitch_x;
        if pair < 0.0 || pair >= p.pairs as f64 || within >= 2.0 * p.said.along_m {
            return None;
        }
        let b = (s / p.pitch_s).floor();
        let t = s - b * p.pitch_s - p.said.cross_m / 2.0;
        if t < 0.0 || t >= p.said.block as f64 * p.said.around_m {
            return None;
        }
        let row = pair as usize * 2 + usize::from(within >= p.said.along_m);
        Some(p.index(row, b as usize * p.said.block + (t / p.said.around_m) as usize))
    }

    /// Keep the view on the ring: never past its ends, and the whole ring always with Main Street in
    /// the middle.
    pub fn settle(&mut self, p: &Plan) {
        self.z = self.z.clamp(WHOLE, ONE);
        let half = (if self.tall { self.w } else { self.h }) / 2.0 / self.scales(p).1;
        self.x = if half * 2.0 >= p.long_m { p.long_m / 2.0 } else { self.x.max(half - 10.0).min(p.long_m - half + 10.0) };
        self.s = if self.z <= 0.001 { 0.0 } else { self.s.rem_euclid(p.round_m) };
    }

    /// Come closer or go further by `dz` with the point `px`,`py` of the box staying where it is.
    pub fn zoom_at(&mut self, p: &Plan, dz: f64, px: f64, py: f64) {
        let was = self.to_ring(p, px, py);
        self.z = (self.z + dz).clamp(WHOLE, ONE);
        let now = self.to_ring(p, px, py);
        self.s += p.round(was.0 - now.0);
        self.x += was.1 - now.1;
        self.settle(p);
    }
}

// ── The clouds, and what stands on a plot ────────────────────────────────────────────────────────

/// One number from two, 0 to 1: the clouds' grain, and how bright a free home shines.
pub fn grain(x: i32, y: i32) -> f64 {
    let mut h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263));
    h = (h ^ ((h as u32) >> 13) as i32).wrapping_mul(1_274_126_177);
    f64::from((h ^ ((h as u32) >> 16) as i32) as u32) / 4_294_967_296.0
}
fn noise(x: f64, y: f64) -> f64 {
    let (i, j) = (x.floor(), y.floor());
    let (u, w) = (x - i, y - j);
    let (a, b) = (u * u * (3.0 - 2.0 * u), w * w * (3.0 - 2.0 * w));
    let (i, j) = (i as i32, j as i32);
    lerp(lerp(grain(i, j), grain(i + 1, j), a), lerp(grain(i, j + 1), grain(i + 1, j + 1), a), b)
}
/// Cloud on cloud, each half the size of the last.
pub fn cloud(mut x: f64, mut y: f64) -> f64 {
    let (mut v, mut a) = (0.0, 0.5);
    for _ in 0..5 {
        v += a * noise(x, y);
        x = x * 2.03 + 17.1;
        y = y * 2.03 + 9.2;
        a *= 0.5;
    }
    v
}
/// How much of the two cloud colours lies at a point of the box, each 0 to 1.
pub fn clouds(v: &View, k: (f64, f64), px: f64, py: f64) -> (f64, f64) {
    let m = v.w.max(v.h);
    let (a, b) = (v.s * k.0 * 0.25 / m, v.x * k.1 * 0.25 / m);
    let (x, y) = if v.tall { (px / m * 5.4 + b, py / m * 5.4 + a) } else { (px / m * 5.4 + a, py / m * 5.4 + b) };
    let bend = cloud(x * 0.7 + 3.1, y * 0.7 + 1.7);
    let n = cloud(x + 2.6 * bend, y + 1.9 * bend + 4.0);
    (smooth(0.34, 0.72, n), smooth(0.42, 0.76, cloud(x * 1.3 + 8.0, y * 1.3 - 2.6 * bend)))
}

/// What stands on a home's plot: each box as metres from its own street, metres from its first side,
/// how deep and how wide; each tree as metres from its street, metres from its side, and how big.
pub struct HouseParts {
    pub house: [f64; 4],
    pub glass: [f64; 4],
    pub beds: [[f64; 4]; 5],
    pub trees: [[f64; 3]; 6],
}

/// One number a plot, for what differs from one to the next.
pub fn plot_hash(row: usize, col: usize) -> u32 {
    (row as u32).wrapping_mul(7919).wrapping_add((col as u32).wrapping_mul(104_729)).wrapping_add(13)
}

pub fn house_parts(row: usize, col: usize) -> HouseParts {
    let h = plot_hash(row, col);
    let v = (h % 5) as usize;
    let wide = [13.0, 12.0, 16.0, 11.0, 14.0][v];
    let deep = [10.0, 12.0, 9.0, 14.0, 11.0][v];
    let back = [6.0, 5.0, 7.0, 5.0, 6.0][v];
    let at = [23.0, 37.0, 20.0, 34.0, 21.0][v];
    let of = |n: u32| f64::from(n);
    HouseParts {
        house: [back, at, deep, wide],
        glass: [back + 1.0, if at > 28.0 { at - 11.0 } else { at + wide + 1.5 }, 8.0, 9.5],
        beds: std::array::from_fn(|i| [23.0 + i as f64 * 1.9, 5.0 + ((v * 3) % 9) as f64, 1.0, 20.0 + of((h >> 4) % 8)]),
        trees: std::array::from_fn(|i| [22.0 + of((h >> (i + 2)) % 9), 34.0 + of((h >> (i * 2 + 1)) % 17), 1.5 + of((h >> i) % 3) * 0.35]),
    }
}

#[cfg(test)]
#[path = "plan_tests.rs"]
pub(crate) mod tests;
