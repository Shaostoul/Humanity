//! The ship generator's arithmetic, ported from the sizing research's scripts
//! (docs/reference/research/2026-12-15-ship-sizing/: ring-sizes.js, colony-module.js,
//! colony-any-size.js, colony-locomotive.js, hull-materials.js, glass-roof.js). The tests in
//! `tests.rs` pin the master plan's numbers (3.17 to 3.21) through these functions, so a rule
//! changed here changes the scripts and the design doc in the same change (ship-generator.md,
//! section 10).

use serde::Serialize;

use super::{BowPer, BowProgram, GenRules, GrassSection, Head, Order, Parking, Refusal, RowAt, SharedCell, Shield, Tail, VaultLayout, Vaults, VaultsRun};
use crate::det_math;
use crate::ways::{At, Laid, LANE, TRAM};

const PI: f64 = std::f64::consts::PI;

// ─────────────────────────────── The grid ───────────────────────────────

/// A ring's floor on the home grid (home-grid.md section 8): blocks of cells round the ring with a
/// cross path after each, row pairs along it with a round path before, between and after them.
///
/// Along the axis the floor runs from the ring's fore end: a margin (what is left after whole row
/// pairs, half at each end), then a round path, a pair of rows back to back, a round path, and so
/// on, ending with a round path and the other margin. Round the ring, from the plane the side view
/// cuts along: a block of cells, then a cross path, and so on; the cross paths share what is left
/// after whole blocks, so the circle closes exactly.
///
/// Some of the rows at the disc's end may be grass for the ring's herds (`GenRules::sections`): their homes, parks
/// and commons are grass, and the shared cells the section keeps stay where they are. And the ring's town centres stand on
/// some (`GenRules::centres`), whatever the spread dealt them. A few rows right round the ring are kept for something that
/// runs along it (`GenRules::kept_rows`): meadow, with no home on it.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RingGrid {
    pub radius_m: f64,
    pub length_m: f64,
    pub blocks: u64,
    pub cells_around: u64,
    /// Each cross path's width (the rule's minimum or a little more), but for the town centres'.
    pub path_around_m: f64,
    /// The width of a town centre's cross path (`TownCentres::path_m`), Main Street's among them, and how many blocks it is from one of
    /// them to the next. On a ring without them every path is as wide as the next, and each is its own group of one.
    pub town_path_m: f64,
    pub town_every: u64,
    /// A block and its cross path, round the floor.
    pub block_pitch_m: f64,
    pub pairs: u64,
    pub rows: u64,
    /// Two rows and a round path, along the axis.
    pub pair_pitch_m: f64,
    /// Each round path's width, along the axis.
    pub round_path_m: f64,
    /// What is left at each end of the ring after whole row pairs and their paths.
    pub margin_m: f64,
    /// Every cell: a home, a shared cell, a section's grass, a town centre's or a kept row's (`homes` + `shared` + `grass` +
    /// `centre` + `kept`).
    pub cells: u64,
    pub homes: u64,
    pub shared: u64,
    pub grass: u64,
    pub centre: u64,
    pub kept: u64,
    /// The rows kept free of homes: each one's number, and which of `GenRules::kept_rows` it is.
    pub kept_rows: Vec<(u64, usize)>,
    /// The cells the even spread leaves for homes, those that are a section's grass, a town centre's or a kept row's among them. What goes by the deck
    /// under a plot, home or none, counts these; the rest of `cells` are the shared cells it deals out.
    pub plots: u64,
}

/// What one cell of a ring's grid holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum CellKind {
    Home,
    /// A shared cell of the rules' `shared_cells[i]`.
    Shared(usize),
    /// Grass of the section `sections[i]`.
    Grass(usize),
    /// A town centre's: of its place `centres.places[i]`.
    Centre(usize),
    /// Meadow, kept for the rules' `kept_rows[i]`.
    Kept(usize),
}

impl CellKind {
    /// Which of the rules' shared cells it is, if it is one.
    pub fn shared(self) -> Option<usize> {
        match self {
            CellKind::Shared(k) => Some(k),
            CellKind::Home | CellKind::Grass(_) | CellKind::Centre(_) | CellKind::Kept(_) => None,
        }
    }

    /// Which section's grass it is, if it is grass.
    pub fn grass(self) -> Option<usize> {
        match self {
            CellKind::Grass(s) => Some(s),
            CellKind::Home | CellKind::Shared(_) | CellKind::Centre(_) | CellKind::Kept(_) => None,
        }
    }
}

impl RingGrid {
    /// The grid on a ring `radius_m` in radius and `length_m` long (the scripts' `homes(R, L)`).
    pub fn new(rules: &GenRules, radius_m: f64, length_m: f64) -> RingGrid {
        let mut grid = Self::without_sections(rules, radius_m, length_m);
        for s in 0..rules.sections.len() {
            let given = grid.gives_way(rules, s);
            grid.homes -= given.homes;
            grid.shared -= given.shared;
            grid.grass += given.homes + given.shared;
        }
        let (stops, columns) = (grid.stop_cells(rules), grid.centre_columns(rules));
        for (row, col) in (0..grid.rows).flat_map(|r| columns.iter().map(move |&c| (r, c))) {
            if matches!(grid.kind_with(rules, &stops, &columns, row, col), CellKind::Centre(_)) {
                let was = if grid.under_the_grass(rules, &stops, row, col).is_none() { &mut grid.homes } else { &mut grid.shared };
                *was -= 1;
                grid.centre += 1;
            }
        }
        // A kept row, and the other row of its pair, which may have taken a cell from it.
        let beside: std::collections::BTreeSet<u64> = grid.kept_rows.iter().flat_map(|&(row, _)| [row, row ^ 1]).collect();
        for (row, col) in beside.into_iter().flat_map(|r| (0..grid.cells_around).map(move |c| (r, c))) {
            let dealt = grid.under_the_grass(rules, &stops, row, col);
            match (dealt.is_some(), grid.kind_over(rules, &stops, &columns, row, col, dealt)) {
                (false, CellKind::Kept(_)) => (grid.homes, grid.kept) = (grid.homes - 1, grid.kept + 1),
                (true, CellKind::Kept(_)) => (grid.shared, grid.kept) = (grid.shared - 1, grid.kept + 1),
                (false, CellKind::Shared(_)) => (grid.homes, grid.shared) = (grid.homes - 1, grid.shared + 1),
                _ => {}
            }
        }
        grid
    }

    /// The same grid with a home wherever a section has grass, a town centre stands or a row is kept: more homes than `new`'s, and quick to make.
    fn without_sections(rules: &GenRules, radius_m: f64, length_m: f64) -> RingGrid {
        let g = &rules.grid;
        let circumference = 2.0 * PI * radius_m;
        let block_min = g.block_cells as f64 * g.cell_around_m + g.path_min_m;
        let blocks = (circumference / block_min).floor().max(0.0) as u64;
        let cells_around = blocks * g.block_cells as u64;
        let left = circumference - cells_around as f64 * g.cell_around_m;
        let even = if blocks > 0 { left / blocks as f64 } else { 0.0 };
        // The town centres' paths as wide as they ask, and the others share what is left, unless that is too little for them.
        let towns = rules.centres.round(radius_m, blocks);
        let wide = rules.centres.path_m;
        let narrow = if towns > 0 && blocks > towns { (left - towns as f64 * wide) / (blocks - towns) as f64 } else { even };
        let (path_around_m, town_path_m, town_every) =
            if wide > even && narrow < even && narrow >= g.path_min_m { (narrow, wide, blocks / towns) } else { (even, even, 1) };
        let pair_pitch_m = 2.0 * g.cell_along_m + g.path_min_m;
        let pairs = ((length_m - g.path_min_m) / pair_pitch_m).floor().max(0.0) as u64;
        let rows = pairs * 2;
        let used = pairs as f64 * pair_pitch_m + g.path_min_m;
        let margin_m = ((length_m - used) * 0.5).max(0.0);
        let cells = cells_around * rows;
        let homes = (cells as f64 * (1.0 - g.shared_fraction)).floor() as u64;
        let mut grid = RingGrid {
            radius_m,
            length_m,
            blocks,
            cells_around,
            path_around_m,
            town_path_m,
            town_every,
            block_pitch_m: g.block_cells as f64 * g.cell_around_m + path_around_m,
            pairs,
            rows,
            pair_pitch_m,
            round_path_m: g.path_min_m,
            margin_m,
            cells,
            homes,
            shared: cells - homes,
            grass: 0,
            centre: 0,
            kept: 0,
            kept_rows: Vec::new(),
            plots: homes,
        };
        grid.kept_rows = grid.rows_kept(rules);
        grid
    }

    /// The rows `GenRules::kept_rows` asks for on a ring of this size, each once: one a section has for its grass is the herds',
    /// and one past the ring's end is none.
    fn rows_kept(&self, rules: &GenRules) -> Vec<(u64, usize)> {
        let mut out: Vec<(u64, usize)> = Vec::new();
        for (i, k) in rules.kept_rows.iter().enumerate().filter(|(_, k)| self.radius_m >= k.from_radius_m) {
            let row = match k.row {
                RowAt::Fore(n) => Some(n),
                RowAt::Middle(n) => (self.mid_pair() * 2).checked_add_signed(n),
            };
            let free = |row: &u64| *row < self.rows && self.section_of(rules, *row).is_none() && out.iter().all(|(r, _)| r != row);
            if let Some(row) = row.filter(free) {
                out.push((row, i));
            }
        }
        out
    }

    /// Which of `GenRules::kept_rows` `row` is.
    fn kept_for(&self, row: u64) -> Option<usize> {
        self.kept_rows.iter().find(|(r, _)| *r == row).map(|&(_, i)| i)
    }

    /// The rows the spread of shared cells passes over: a kept row that lets none stand on it.
    fn passed_over<'a>(&'a self, rules: &'a GenRules) -> impl Iterator<Item = u64> + 'a {
        self.kept_rows.iter().filter(|&&(_, i)| rules.kept_rows[i].keeps.is_empty()).map(|&(row, _)| row)
    }

    /// The shared cells of the even spread, those in a section's rows among them.
    fn dealt(&self) -> u64 {
        self.cells - self.plots
    }

    /// The rows of section `s` (`GenRules::sections`): whole pairs from the ring's aft end, where the disc is, the
    /// first section last and each next one before it. None on a ring smaller than the section's `from_radius_m`.
    pub fn section_rows(&self, rules: &GenRules, s: usize) -> std::ops::Range<u64> {
        let rows = |s: &GrassSection| if self.radius_m < s.from_radius_m { 0 } else { s.row_pairs * 2 };
        let after: u64 = rules.sections.iter().take(s).map(rows).sum();
        let end = self.rows.saturating_sub(after);
        let own = rules.sections.get(s).map_or(0, rows);
        end.saturating_sub(own)..end
    }

    /// The section `row` is in.
    fn section_of(&self, rules: &GenRules, row: u64) -> Option<usize> {
        (0..rules.sections.len()).find(|&s| self.section_rows(rules, s).contains(&row))
    }

    /// What section `s` took for its grass: how many homes, and how many shared cells it does not keep.
    pub fn gives_way(&self, rules: &GenRules, s: usize) -> GivesWay {
        let mut out = GivesWay { homes: 0, shared: 0 };
        let rows = self.section_rows(rules, s);
        if rows.is_empty() {
            return out;
        }
        let stops = self.stop_cells(rules);
        for (row, col) in rows.flat_map(|r| (0..self.cells_around).map(move |c| (r, c))) {
            match self.under_the_grass(rules, &stops, row, col) {
                None => out.homes += 1,
                Some(k) if !rules.sections[s].keeps.contains(&rules.shared_cells[k].id) => out.shared += 1,
                Some(_) => {}
            }
        }
        out
    }

    /// The columns the ring's town centres stand in (`GenRules::centres`), each the first past a cross path and all as far from the next:
    /// Main Street's, then on round the ring.
    pub fn centre_columns(&self, rules: &GenRules) -> Vec<u64> {
        let n = rules.centres.round(self.radius_m, self.blocks);
        (0..n).map(|k| k * (self.cells_around / n)).collect()
    }

    /// The ways round the ring and the cells between them, on the circle: metres from cross path 0's first edge.
    pub fn ways_round(&self) -> WaysRound {
        let per = (self.cells_around / self.blocks.max(1)).max(1);
        WaysRound {
            town: self.town_path_m,
            path: self.path_around_m,
            cell: (self.block_pitch_m - self.path_around_m) / per as f64,
            per: per as i64,
            every: self.town_every.max(1) as i64,
        }
    }

    /// Cross path `k`: where its first edge is, metres round the floor from its lowest point, and how wide it is. Main Street's (0)
    /// middle is the lowest point.
    pub fn path_at(&self, k: u64) -> (f64, f64) {
        let (from, wide) = self.ways_round().path(k as i64);
        (from - self.town_path_m / 2.0, wide)
    }

    /// The width of a path of every kind taken together: what the paths share evenly.
    pub fn mean_path_m(&self) -> f64 {
        self.path_around_m + (self.town_path_m - self.path_around_m) / self.town_every.max(1) as f64
    }

    /// The fore edge of row `row` (0 is nearest the ring's fore end), metres from the ring's fore end.
    pub fn row_x(&self, rules: &GenRules, row: u64) -> f64 {
        let g = &rules.grid;
        let pair = row / 2;
        self.margin_m + g.path_min_m + pair as f64 * self.pair_pitch_m + (row % 2) as f64 * g.cell_along_m
    }

    /// Where column `col` starts round the floor, metres from the floor's lowest point. Cross path 0 is centred straight
    /// down, as the first spoke lift is (`Shape::BarsAround`: the first bar on the angle 0), and every block's first cell
    /// starts at its path's far edge (crates/humanity-ship/src/ring_plots.rs stands the homes on these).
    pub fn cell_s(&self, col: u64) -> f64 {
        let w = self.ways_round();
        w.start((col as i64 / w.per) * (w.per + 1) + 1 + col as i64 % w.per).0 - self.town_path_m / 2.0
    }

    /// The fore edge of round path `k` (0 to `pairs`), metres from the ring's fore end.
    pub fn round_path_x(&self, k: u64) -> f64 {
        self.margin_m + k as f64 * self.pair_pitch_m
    }

    /// The underside's bands along the ring, metres from its fore end (master plan 1.12). With
    /// `hangars`: a hangar `hangar_m` long centred under every round path, where a pair of homes
    /// face each other across it, the first and last cut off at the ring's ends (an end row's homes
    /// face the end wall, and have the end of the hall to themselves). Without: the strips between
    /// the hangars, under the backs of each row pair's homes. The two cover the ring once. A hangar
    /// of 0 m (or no row pairs) leaves one strip, the whole ring; one longer than a row pair is a
    /// row pair long, so the hangars meet and never overlap.
    pub fn underside_bands(&self, hangar_m: f64, hangars: bool) -> Vec<(f64, f64)> {
        let half = hangar_m.min(self.pair_pitch_m).max(0.0) / 2.0;
        let mut halls = Vec::new();
        if half > 0.0 && self.pairs > 0 {
            for k in 0..=self.pairs {
                let c = self.round_path_x(k) + self.round_path_m / 2.0;
                let (a, b) = ((c - half).max(0.0), (c + half).min(self.length_m));
                if b > a + 1e-9 {
                    halls.push((a, b));
                }
            }
        }
        if hangars {
            return halls;
        }
        let mut strips = Vec::new();
        let mut at = 0.0f64;
        for &(a, b) in &halls {
            if a > at + 1e-9 {
                strips.push((at, a));
            }
            at = at.max(b);
        }
        if self.length_m > at + 1e-9 {
            strips.push((at, self.length_m));
        }
        strips
    }

    /// The row pair nearest halfway along the ring, the fore one of the two on a tie: the shared
    /// places, the homes and the tram's stops count from it.
    pub fn mid_pair(&self) -> u64 {
        self.pairs.saturating_sub(1) / 2
    }

    /// How many cross paths apart the tram's lines run: data/ways/ring.ron's `EveryBlock`, or the largest
    /// number under it that divides the ring's blocks, so the lines stay evenly round.
    pub fn tram_every(&self, rules: &GenRules) -> u64 {
        let nth = match rules.ways.laid(TRAM) {
            Some((Laid { at: At::EveryBlock { nth }, .. }, _)) => *nth,
            _ => 1,
        };
        (1..=nth).rev().find(|e| self.blocks % e == 0).unwrap_or(1)
    }

    /// The tram's lines along the ring, each under a cross path, the first under the lowest (line l
    /// under cross path l x `tram_every`): 0 on a ring too small for
    /// them (`from_radius_m`).
    pub fn tram_lines(&self, rules: &GenRules) -> u64 {
        rules.ways.laid_on(TRAM, self.radius_m).map_or(0, |_| self.blocks / self.tram_every(rules))
    }

    /// The lanes along the ring on the underside's floor (home-grid.md 12.9): one under every cross
    /// path without a tram line, as (cross path, does it run aft). Each runs one way, the other way
    /// from the one before it (an odd number of lanes leaves the last and the first alike). None on
    /// a ring without trams.
    pub fn axis_lanes(&self, rules: &GenRules) -> Vec<(u64, bool)> {
        if self.tram_lines(rules) == 0 || rules.ways.laid_on(LANE, self.radius_m).is_none() {
            return Vec::new();
        }
        let every = self.tram_every(rules);
        (0..self.blocks).filter(|p| p % every != 0).enumerate().map(|(i, p)| (p, i % 2 == 0)).collect()
    }

    /// The row pairs a tram line stops under, the middle ones first (data/ways/ring.ron's
    /// `stop_every_pairs`).
    fn stop_pairs(&self, rules: &GenRules) -> Vec<u64> {
        let (mid, n) = (self.mid_pair(), rules.ways.laid(TRAM).map_or(0, |(l, _)| l.stop_every_pairs));
        if n == 0 {
            return Vec::new();
        }
        // Its stair stands in the pair's fore row.
        let kept = |p: u64| self.kept_for(p * 2).is_some_and(|i| !rules.shared_cells.iter().any(|c| c.at_tram_stops && rules.kept_rows[i].keeps.contains(&c.id)));
        let mut pairs: Vec<u64> = (0..self.pairs).filter(|&p| if p <= mid { (mid - p) % n == 0 } else { (p - mid - 1) % n == 0 }).filter(|&p| !kept(p)).collect();
        pairs.sort_by_key(|&p| (p.abs_diff(mid), p));
        pairs
    }

    /// The cells standing over the tram's stops, the middle stops of every line first (home-grid.md
    /// 12.6): in the fore row of the stop's pair, the last plot before the line's cross path, or where
    /// the even spread holds a shared cell of another kind there, the nearest before it that it does
    /// not, so nothing else the spread placed moves. At most as many as the stop kind's share of the
    /// cells: past that the stops nearest the ring's ends go without.
    pub fn stop_cells(&self, rules: &GenRules) -> Vec<(u64, u64)> {
        let Some(kind) = rules.shared_cells.iter().position(|c| c.at_tram_stops) else { return Vec::new() };
        let (lines, every) = (self.tram_lines(rules), self.tram_every(rules));
        let per = self.cells_around / self.blocks.max(1);
        let mut cells = Vec::new();
        for p in self.stop_pairs(rules) {
            for path in (0..lines).map(|l| l * every) {
                // The block before the path: the last one round for the path at the lowest point.
                let block = (path + self.blocks - 1) % self.blocks;
                let free = (0..per).rev().map(|c| (p * 2, block * per + c)).find(|&(row, col)| self.spread(rules, row, col).is_none_or(|(k, _)| k == kind));
                cells.extend(free);
            }
        }
        cells.truncate(self.of_kind(rules, kind, self.dealt()) as usize);
        cells
    }

    /// What cell (`row`, `col`) holds. The shared cells' kinds are dealt by weight and spread evenly
    /// (`spread`); but the kind that stands `at_tram_stops` takes the stops' cells first
    /// (`stop_cells`), and of its evenly spread cells only as many stay as its share has left. In a section's
    /// rows every cell is grass but the shared kinds it keeps, so no cell outside them moves for it. A town centre takes its
    /// cells, whatever was dealt them. And of a kept row every other cell is meadow but the shared kinds it keeps; one it does not
    /// keep stands in the other row of its pair, behind it, where a home would.
    pub fn cell_kind(&self, rules: &GenRules, row: u64, col: u64) -> CellKind {
        self.kind_with(rules, &self.stop_cells(rules), &self.centre_columns(rules), row, col)
    }

    /// Every cell of the grid and what it holds, row by row.
    pub fn cell_kinds(&self, rules: &GenRules) -> Vec<((u64, u64), CellKind)> {
        let (stops, centres) = (self.stop_cells(rules), self.centre_columns(rules));
        let cells = (0..self.rows).flat_map(|r| (0..self.cells_around).map(move |c| (r, c)));
        cells.map(|(r, c)| ((r, c), self.kind_with(rules, &stops, &centres, r, c))).collect()
    }

    /// `cell_kind`, with `stop_cells` and `centre_columns`, which a caller asking about many cells makes once.
    fn kind_with(&self, rules: &GenRules, stops: &[(u64, u64)], centres: &[u64], row: u64, col: u64) -> CellKind {
        self.kind_over(rules, stops, centres, row, col, self.under_the_grass(rules, stops, row, col))
    }

    /// `kind_with`, with what `under_the_grass` says of the cell.
    fn kind_over(&self, rules: &GenRules, stops: &[(u64, u64)], centres: &[u64], row: u64, col: u64, kind: Option<usize>) -> CellKind {
        let offset = (row / 2) as i64 - self.mid_pair() as i64;
        let place = centres.iter().position(|&c| c == col).and_then(|k| rules.centres.places.iter().position(|p| p.pair == offset && p.stands_in(k)));
        match (kind, self.section_of(rules, row)) {
            (Some(k), Some(s)) if rules.sections[s].keeps.contains(&rules.shared_cells[k].id) => CellKind::Shared(k),
            (_, Some(s)) => CellKind::Grass(s),
            (kind, None) => match (place, self.kept_for(row)) {
                (Some(place), _) => CellKind::Centre(place),
                (None, Some(i)) => kind.filter(|&k| self.keeps(rules, i, k)).map_or(CellKind::Kept(i), CellKind::Shared),
                (None, None) => kind.or_else(|| self.from_behind(rules, stops, row, col)).map_or(CellKind::Home, CellKind::Shared),
            },
        }
    }

    /// Whether shared cells of the kind `kind` may stand on `GenRules::kept_rows[i]`.
    fn keeps(&self, rules: &GenRules, i: usize, kind: usize) -> bool {
        rules.kept_rows[i].keeps.contains(&rules.shared_cells[kind].id)
    }

    /// The shared cell that comes to (`row`, `col`) from the kept row behind it, which does not keep its kind.
    fn from_behind(&self, rules: &GenRules, stops: &[(u64, u64)], row: u64, col: u64) -> Option<usize> {
        let i = self.kept_for(row ^ 1)?;
        self.under_the_grass(rules, stops, row ^ 1, col).filter(|&k| !self.keeps(rules, i, k))
    }

    /// What the cell holds before any section has its grass, any town centre stands and any row is kept: None for a home, Some(i) for a shared cell.
    /// `stops` is `stop_cells`, which a caller asking about many cells makes once.
    fn under_the_grass(&self, rules: &GenRules, stops: &[(u64, u64)], row: u64, col: u64) -> Option<usize> {
        let spread = self.spread(rules, row, col);
        let Some(stair) = rules.shared_cells.iter().position(|c| c.at_tram_stops) else { return spread.map(|(k, _)| k) };
        if spread.is_some_and(|(k, _)| k != stair) || (spread.is_none() && row % 2 == 1) {
            return spread.map(|(k, _)| k);
        }
        if stops.contains(&(row, col)) {
            return Some(stair);
        }
        // One of the spread's own, not over a stop: which of those it is, and how many stay.
        let (_, turn) = spread?;
        let nth = |turn: u64| self.of_kind(rules, stair, turn);
        let met: Vec<u64> = stops.iter().filter_map(|&(r, c)| self.spread(rules, r, c)).map(|(_, t)| nth(t)).collect();
        let total = nth(self.dealt());
        let (keep, free) = (total - stops.len() as u64, total - met.len() as u64);
        let i = nth(turn) - met.iter().filter(|&&m| m < nth(turn)).count() as u64;
        ((i + 1) * keep / free > i * keep / free).then_some(stair)
    }

    /// How many cells of the shared kind `kind` the ring has: its share of them all, less those in the rows of a
    /// section that does not keep them.
    pub fn how_many(&self, rules: &GenRules, kind: usize) -> u64 {
        self.cell_kinds(rules).iter().filter(|(_, k)| *k == CellKind::Shared(kind)).count() as u64
    }

    /// How many of the first `turns` shared cells of the even spread are of kind `kind`.
    fn of_kind(&self, rules: &GenRules, kind: usize, turns: u64) -> u64 {
        let weight = |c: &SharedCell| c.weight as u64;
        let total: u64 = rules.shared_cells.iter().map(weight).sum();
        if total == 0 {
            return 0;
        }
        let before: u64 = rules.shared_cells[..kind].iter().map(weight).sum();
        let own = weight(&rules.shared_cells[kind]);
        turns / total * own + (turns % total).saturating_sub(before).min(own)
    }

    /// The even spread, before the tram's stops: every cell in turn, a cell shared when the running
    /// count of shared cells steps up at it, the kinds taking turns by weight. The kind, and how many
    /// shared cells come before this one. A kept row where none may stand is passed over, and what would have been there is
    /// spread over the others.
    fn spread(&self, rules: &GenRules, row: u64, col: u64) -> Option<(usize, u64)> {
        if self.cells == 0 || self.dealt() == 0 || row >= self.rows || col >= self.cells_around {
            return None;
        }
        let (mut before_it, mut passed) = (0, 0);
        for r in self.passed_over(rules) {
            if r == row {
                return None;
            }
            (before_it, passed) = (before_it + u64::from(r < row), passed + 1);
        }
        let around = self.cells_around as u128;
        let i = (row - before_it) as u128 * around + col as u128;
        let (s, n) = (self.dealt() as u128, (self.rows - passed) as u128 * around);
        let before = i * s / n;
        let through = (i + 1) * s / n;
        if through == before {
            return None;
        }
        let total: u128 = rules.shared_cells.iter().map(|c| c.weight as u128).sum();
        if total == 0 {
            return None;
        }
        let mut turn = before % total;
        for (k, c) in rules.shared_cells.iter().enumerate() {
            if turn < c.weight as u128 {
                return Some((k, before as u64));
            }
            turn -= c.weight as u128;
        }
        None
    }
}

/// THE CROSS PATHS AND THE CELLS ROUND A RING, numbered as the floor's plates are (floor.rs): each block's path, then its
/// cells. All lengths in one measure, metres on the circle or on the plane, or radians, from cross path 0's first edge. Every
/// `every`th path is a town centre's, `town` wide; the others are `path` wide. The plot shader does the same steps
/// (`ring_evened`, assets/shaders/pbr/90-fragment-main.wgsl).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct WaysRound {
    pub town: f64,
    pub path: f64,
    pub cell: f64,
    pub per: i64,
    pub every: i64,
}

impl WaysRound {
    /// A block whose path is a plain one.
    pub fn block(&self) -> f64 {
        self.path + self.cell * self.per as f64
    }

    /// From one town centre's path to the next.
    pub fn group(&self) -> f64 {
        self.town - self.path + self.block() * self.every as f64
    }

    /// Whether cross path `k` is a town centre's, wider than the others: none on a ring whose paths are all alike.
    pub fn is_town(&self, k: i64) -> bool {
        self.town > self.path && k.rem_euclid(self.every) == 0
    }

    /// EVENED OUT: `s`, counted from the middle of cross path 0, with what a town centre's path is wider than the others
    /// taken out of its middle. So counted every block is as long as the next: cross path `k`'s middle is `k` blocks along.
    pub fn evened(&self, s: f64) -> f64 {
        let (group, half) = ((s / self.group()).round(), (self.town - self.path) / 2.0);
        let u = s - group * self.group();
        group * self.every as f64 * self.block() + u - u.clamp(-half, half)
    }

    /// The way back: where `v` of `evened` is, from the middle of cross path 0. The middle of a town centre's path for that.
    pub fn from_evened(&self, v: f64) -> f64 {
        let (long, half) = (self.every as f64 * self.block(), (self.town - self.path) / 2.0);
        let group = (v / long).round();
        let u = v - group * long;
        group * self.group() + u + if u == 0.0 { 0.0 } else { half.copysign(u) }
    }

    /// Cross path `k`: its first edge, and how wide it is.
    pub fn path(&self, k: i64) -> (f64, f64) {
        self.start(k * (self.per + 1))
    }

    /// Plate `n`: its first edge, and how wide it is.
    pub fn start(&self, n: i64) -> (f64, f64) {
        let (block, nth) = (n.div_euclid(self.per + 1), n.rem_euclid(self.per + 1));
        let (group, j) = (block.div_euclid(self.every), block.rem_euclid(self.every));
        let from = group as f64 * self.group();
        let (path, wide) = if j == 0 { (from, self.town) } else { (from + self.town - self.path + j as f64 * self.block(), self.path) };
        if nth == 0 { (path, wide) } else { (path + wide + (nth - 1) as f64 * self.cell, self.cell) }
    }

    /// The plate `into` lies on. A joint is the next plate's.
    pub fn plate_at(&self, into: f64) -> i64 {
        let group = (into / self.group()).floor();
        let past = into - group * self.group();
        // Counted from where the town's path would begin were it as wide as the others.
        let on = past - (self.town - self.path);
        let j = ((on / self.block()).floor() as i64).clamp(0, self.every - 1);
        let cells = on - j as f64 * self.block() - self.path;
        let nth = if cells < 0.0 { 0 } else { 1 + ((cells / self.cell) as i64).min(self.per - 1) };
        (group as i64 * self.every + j) * (self.per + 1) + nth
    }
}

/// What a section's grass took the place of (`RingGrid::gives_way`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GivesWay {
    pub homes: u64,
    pub shared: u64,
}

/// A ring's length for its radius: the whole row pairs that fit in `length_over_radius` radii, and
/// the round path after the last of them, so no floor is left over at its ends (master plan 1.13
/// and 1.14; material-rings.js: `rp = floor((1.2 R - lane) / 74)`, the ring `rp x 74 + lane`).
/// A ring too short for one pair is the steady-spin length itself, with no homes on it. `row_pairs`: the most the order wants
/// (`RingSize::row_pairs`).
pub fn ring_length(rules: &GenRules, radius_m: f64, row_pairs: Option<u64>) -> f64 {
    let g = &rules.grid;
    let pairs = row_pairs_that_fit(rules, radius_m).min(row_pairs.unwrap_or(u64::MAX).max(1));
    if pairs < 1 {
        return radius_m * rules.length_over_radius;
    }
    pairs as f64 * (2.0 * g.cell_along_m + g.path_min_m) + g.path_min_m
}

/// How many row pairs a ring of `radius_m` holds and still spins steadily.
pub fn row_pairs_that_fit(rules: &GenRules, radius_m: f64) -> u64 {
    let g = &rules.grid;
    // The small step up keeps a whole number of pairs that is exact in decimal (1.2 x 250 = 300,
    // a hair under in binary) from losing its last pair.
    ((radius_m * rules.length_over_radius - g.path_min_m) / (2.0 * g.cell_along_m + g.path_min_m) + 1e-9).floor().max(0.0) as u64
}

/// The smallest radius, in the rules' steps, whose grid holds `homes` homes on one ring
/// (colony-any-size.js's search). None when none up to `radius_max_m` does.
pub fn radius_for_homes(rules: &GenRules, homes: u64) -> Option<f64> {
    let step = rules.radius_step_m.max(0.001);
    let mut k: u64 = 1;
    loop {
        let r = step * k as f64;
        if r > rules.radius_max_m {
            return None;
        }
        // A section's grass only takes homes, so most sizes are told apart without counting it.
        let length = ring_length(rules, r, None);
        if RingGrid::without_sections(rules, r, length).homes >= homes && RingGrid::new(rules, r, length).homes >= homes {
            return Some(r);
        }
        k += 1;
    }
}

/// The spin, rad/s, that gives the floor at `radius_m` the order's gravity.
pub fn spin_rad_s(rules: &GenRules, radius_m: f64, gravity_g: f64) -> f64 {
    (rules.gravity_m_s2 * gravity_g / radius_m).sqrt()
}

// ─────────────────────────────── The hull ───────────────────────────────

/// The hull wall of one plan: its material, the wall's thickness and mass a square metre (None when
/// the material cannot hold itself there), its own spinning stress against its working stress,
/// and the widest drum it holds itself in.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct HullFigure {
    pub material: String,
    pub material_name_key: String,
    /// The load the wall carries, Pa: the air, the floor, the shield if on the ring, a band's roof.
    pub load_kpa: f64,
    pub wall_m: Option<f64>,
    pub wall_t_m2: Option<f64>,
    pub own_mpa: f64,
    pub working_mpa: f64,
    pub widest_m: f64,
}

/// The radius of the circle through a vault's two gutters and its crown, metres.
pub fn vault_radius(span_m: f64, rise_m: f64) -> f64 {
    (span_m * span_m / 4.0 + rise_m * rise_m) / (2.0 * rise_m.max(1e-6))
}

/// A band roof's arc over its span (an arc of a circle through the gutters and the crown): the
/// arc's length over the span, and the mean height of the air under it above the gutters.
pub fn vault_geometry(span_m: f64, rise_m: f64) -> (f64, f64) {
    if span_m <= 0.0 || rise_m <= 0.0 {
        return (1.0, 0.0);
    }
    let rr = vault_radius(span_m, rise_m);
    let half = det_math::asin((span_m / 2.0 / rr).min(1.0));
    let arc_over_span = 2.0 * rr * half / span_m;
    // The circular segment's area over the span (glass-roof.js: 25 m for 142.8 by 36 m).
    let segment = rr * rr * det_math::acos(((rr - rise_m) / rr).clamp(-1.0, 1.0))
        - (rr - rise_m) * (2.0 * rr * rise_m - rise_m * rise_m).max(0.0).sqrt();
    (arc_over_span, segment / span_m)
}

/// The roof's steel (`structure.roof_steel`), which `GenRules::from_ron` refuses unless it is
/// one of `hull_materials`.
fn roof_steel(rules: &GenRules) -> &super::HullMaterial {
    rules.material(&rules.structure.roof_steel).expect("GenRules::from_ron refuses a roof steel it does not list")
}

/// One pane's glass, kg a square metre: its pressure panes, each `roof_pane_thickness_of_span` as
/// thick as the width it spans between two bars, and its debris and scratch panes.
fn pane_kg_m2(rules: &GenRules) -> f64 {
    let s = &rules.structure;
    s.glass_density_kg_m3 * (s.roof_pressure_panes as f64 * s.roof_pane_thickness_of_span * s.roof_rib_every_m + s.roof_other_panes_m)
}

/// A band roof's own mass a square metre of ROOF, kg (master plan 3.21.3, question 39, 2026-12-20):
/// its glass, the pressure panes each `roof_pane_thickness_of_span` as thick as the width they span
/// between two ribs (`roof_rib_every_m`) and the debris and scratch panes; its round ribs; and its
/// deep arches, one every `roof_column_every_m`. The gutters and columns are not counted yet
/// (the structural rung sizes them).
pub fn roof_kg_m2(rules: &GenRules) -> f64 {
    let s = &rules.structure;
    let steel = roof_steel(rules).density_kg_m3;
    let glass = pane_kg_m2(rules);
    let ribs = steel * PI * s.roof_rib_diameter_m * s.roof_rib_diameter_m / 4.0 / s.roof_rib_every_m;
    let arches = steel * 2.0 * (s.roof_arch_width_m + s.roof_arch_depth_m) * s.roof_arch_wall_m / s.roof_column_every_m;
    glass + ribs + arches
}

/// The pull in each round rib of a band roof with its air in, MPa, and the diameter that would
/// carry it at the roof steel's working stress, metres. A round vault under pressure pulls evenly,
/// so each rib carries the air's push on its strip of glass, `roof_rib_every_m` wide, times the
/// vault's radius (master plan 3.21.3; the glass's own weight, a thirteenth of the push or less,
/// lightens it). `span_m`: the vault's span where the ribs spring (at the gutters' radius for
/// vaults that run along the axis, along it for vaults that run round).
pub fn roof_rib_stress(rules: &GenRules, span_m: f64, rise_m: f64) -> (f64, f64) {
    bar_stress(rules, span_m, rise_m, rules.structure.roof_rib_diameter_m)
}

/// `roof_rib_stress` for a bar `diameter_m` across.
fn bar_stress(rules: &GenRules, span_m: f64, rise_m: f64, diameter_m: f64) -> (f64, f64) {
    let pull_n = rules.loads.air_kpa * 1e3 * vault_radius(span_m, rise_m) * rules.structure.roof_rib_every_m;
    let d = diameter_m.max(1e-6);
    let mpa = pull_n / (PI * d * d / 4.0) / 1e6;
    let needs_m = (4.0 * pull_n / (roof_steel(rules).working_mpa * 1e6) / PI).sqrt();
    (mpa, needs_m)
}

/// The first ring's glass front wall (`Front::Glazed`, master plan 1.21), `height_m` from the grass
/// to its top.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FrontWall {
    pub height_m: f64,
    /// How far it bows out at its middle.
    pub bow_m: f64,
    /// Each upright bar's diameter: what the air's pull needs, to the next centimetre. One stands
    /// every `roof_rib_every_m`, as the roof's ribs do, so its panes are the roof's.
    pub bar_m: f64,
    /// The pull in each bar, MPa (the roof steel works at up to its `working_mpa`).
    pub bar_mpa: f64,
}

impl FrontWall {
    /// How far ahead of the ring it reaches: its bow, and its bars standing outside its panes.
    pub fn depth_m(&self, rules: &GenRules) -> f64 {
        self.bow_m + rules.structure.roof_panes_m + self.bar_m
    }

    /// Its own mass a square metre of glass, kg: the roof's panes and its own bars.
    pub fn kg_m2(&self, rules: &GenRules) -> f64 {
        pane_kg_m2(rules) + roof_steel(rules).density_kg_m3 * PI * self.bar_m * self.bar_m / 4.0 / rules.structure.roof_rib_every_m
    }

    /// Its glass, m2, on a ring `radius_m` in radius at the grass: its bowed height round its middle.
    pub fn glass_m2(&self, radius_m: f64) -> f64 {
        let (arc, _) = vault_geometry(self.height_m, self.bow_m);
        arc * self.height_m * 2.0 * PI * (radius_m - self.height_m / 2.0)
    }
}

/// Size a glazed front wall `height_m` tall. A flat glass wall this tall would need girders metres
/// deep against the air; bowed out, its bars are pulled evenly along their length, as the roof's
/// ribs are, and stay slim (the band-roof research's follow-up of 2026-12-20, section 4: bars bowed
/// out 10 m over 66 m).
pub fn front_wall(rules: &GenRules, height_m: f64) -> FrontWall {
    let bow_m = rules.structure.front_bow_of_height * height_m;
    let (_, needs_m) = bar_stress(rules, height_m, bow_m, 1.0);
    let bar_m = (needs_m * 100.0).ceil() / 100.0;
    let (bar_mpa, _) = bar_stress(rules, height_m, bow_m, bar_m);
    FrontWall { height_m, bow_m, bar_m, bar_mpa }
}

/// The radius a band's edge walls reach in to: the crown where the vaults run along the axis (a
/// vault's end is its whole arch), the gutters where they run round (an end vault springs from its
/// wall's top, which carries it as a gutter does).
pub fn edge_wall_top(v: Vaults, layout: VaultLayout, radius_m: f64) -> f64 {
    match layout {
        VaultLayout::Along { .. } => radius_m - v.spring_m - v.rise_m,
        VaultLayout::Round { .. } => radius_m - v.spring_m,
    }
}

/// Where the columns stand round a ring whose vaults run round it (master plan 1.21): they stand in
/// the valley streets, where every home keeps part of its street to itself (its car berth and its
/// gate's walk, `roof_column_clear_m`, metres round from each cell's start). So the columns stand
/// evenly round, as many to a block as leaves them at least `roof_column_every_m` apart and every
/// one outside every span of every cell (the cells repeat from one town centre's path to the next), with
/// the first where the nearest stands farthest from a span. Returns how many stand round, where the
/// first stands (metres round the floor from the lowest point, the way `RingGrid::cell_s` counts)
/// and how far the nearest stands from a span, metres. With no spans, or none that every count
/// clears, they stand every `roof_column_every_m` from the lowest point (the plot tests check the
/// shipped homes' berths against them: ring_plots.rs).
///
/// How: with `n` columns a block, `p` apart, column `j` touches a span from `lo` to `hi` (its
/// half width added) when the first stands between `lo - j p` and `hi - j p`, the same stretch
/// for every `j` once taken modulo `p`. So the spans, taken modulo `p`, are where the first may
/// not stand, and the middle of the widest gap between them is the place with the most room.
pub fn round_columns(rules: &GenRules, grid: &RingGrid) -> (u64, f64, f64) {
    let s = &rules.structure;
    let every = s.roof_column_every_m.max(1e-6);
    let plain = (((2.0 * PI * grid.radius_m) / every).round() as u64).max(1);
    if s.roof_column_clear_m.is_empty() || grid.blocks == 0 || grid.block_pitch_m <= 0.0 {
        return (plain, 0.0, f64::INFINITY);
    }
    let per = (grid.cells_around / grid.blocks).max(1);
    // As many stand to every block on average, so a town centre's group of blocks holds whole steps of them.
    let block = grid.ways_round().group() / grid.town_every as f64;
    let hw = s.roof_column_width_m / 2.0;
    let most = ((block / every).floor() as u64).max(1);
    for n in (1..=most).rev() {
        let p = block / n as f64;
        let mut shut: Vec<(f64, f64)> = Vec::new();
        let mut all = false;
        for i in 0..per * grid.town_every {
            let start = grid.cell_s(i);
            for &(a, b) in &s.roof_column_clear_m {
                let (lo, hi) = (start + a.min(b) - hw, start + a.max(b) + hw);
                if hi - lo >= p {
                    all = true;
                }
                let l = lo.rem_euclid(p);
                let h = l + (hi - lo);
                if h > p {
                    shut.push((l, p));
                    shut.push((0.0, h - p));
                } else {
                    shut.push((l, h));
                }
            }
        }
        if all {
            continue;
        }
        shut.sort_by(|x, y| x.0.total_cmp(&y.0));
        let mut merged: Vec<(f64, f64)> = Vec::new();
        for (l, h) in shut {
            match merged.last_mut() {
                Some(last) if l <= last.1 => last.1 = last.1.max(h),
                _ => merged.push((l, h)),
            }
        }
        // The widest gap between the shut stretches, round the circle of length p.
        let mut best: Option<(f64, f64)> = None;
        for w in 0..merged.len() {
            let from = merged[w].1;
            let to = if w + 1 < merged.len() { merged[w + 1].0 } else { merged[0].0 + p };
            if to - from > best.map_or(0.0, |b| b.0) {
                best = Some((to - from, (from + to) / 2.0));
            }
        }
        // A gap of a millimetre or less leaves a column touching a span.
        if let Some((width, middle)) = best.filter(|b| b.0 > 1e-3) {
            return (n * grid.blocks, middle.rem_euclid(p), width / 2.0);
        }
    }
    (plain, 0.0, 0.0)
}

/// Where a band roof's vaults meet on one ring whose grid starts at `x0` (ring frame), its edge
/// walls' inner faces at `a` and `b`.
/// - Vaults that run along the axis: one every `blocks_per_vault` blocks round, the valleys over
///   the cross paths (master plan 3.21.3).
/// - Vaults that run round the ring: a valley over the middle of every `streets_per_vault`th
///   street, counted from the fore end's street, the end vaults springing from the edge walls
///   (master plan 1.21). The last valley stands only where it leaves the aft end vault at least
///   half a vault's streets, so no vault is much narrower than the rest (judgement).
pub fn vault_layout(runs: VaultsRun, rules: &GenRules, grid: &RingGrid, x0: f64, a: f64, b: f64) -> VaultLayout {
    match runs {
        VaultsRun::Along { blocks_per_vault } => VaultLayout::Along { count: (grid.blocks / blocks_per_vault.max(1) as u64).max(1) },
        VaultsRun::Round { streets_per_vault } => {
            let n = streets_per_vault.max(1) as u64;
            let mut count = 0;
            while (count + 1) * n < grid.pairs && grid.pairs - (count + 1) * n >= n.div_ceil(2) {
                count += 1;
            }
            VaultLayout::Round { x0: a, x1: b, first_m: x0 + grid.round_path_x(n) + rules.grid.path_min_m / 2.0, pitch_m: n as f64 * grid.pair_pitch_m, count }
        }
    }
}

/// The load the hull wall carries a square metre of floor, Pa (hull-materials.js; for a band,
/// glass-roof.js case 10: the roof tied down by its columns leaves the air's push on the hull at the
/// pressure times the hull-to-roof gap over the radius, and the roof's water and glass hang on it).
pub fn hull_load_pa(order: &Order, rules: &GenRules, radius_m: f64, span_m: f64) -> f64 {
    let g = rules.gravity_m_s2;
    let l = &rules.loads;
    let p = l.air_kpa * 1e3;
    let floor = l.floor_t_m2 * 1e3 * g;
    let shield = if order.shield == Shield::OnRing { l.shield_t_m2 * 1e3 * g } else { 0.0 };
    match order.shape.vaults() {
        None => floor + shield + p,
        Some(v) => {
            let (arc, mean_h) = vault_geometry(span_m, v.rise_m);
            let roof_water = if order.shield == Shield::OnRing {
                l.shield_t_m2 * 1e3 * arc * g * (radius_m - v.spring_m - v.rise_m / 2.0) / radius_m
            } else {
                0.0
            };
            let glass = roof_kg_m2(rules) * arc * g;
            let air_weight = rules.air.floor_density_kg_m3 * (v.spring_m + mean_h) * g;
            let tie_gap = rules.stack.total_m() + v.spring_m + v.rise_m / 2.0;
            floor + shield + roof_water + glass + air_weight + p * tie_gap / radius_m
        }
    }
}

/// The hull wall in one material at the hull's radius under a load (the drum-limits finding's
/// t = q R / (s_w - rho g R), as the scripts write it).
pub fn hull_wall(rules: &GenRules, material: &super::HullMaterial, hull_radius_m: f64, load_pa: f64) -> HullFigure {
    let g = rules.gravity_m_s2;
    let s = material.working_mpa * 1e6;
    let own = material.density_kg_m3 * g * hull_radius_m;
    let (wall_m, wall_t_m2) = if own >= s {
        (None, None)
    } else {
        let t = load_pa * hull_radius_m / (s - own);
        (Some(t), Some(t * material.density_kg_m3 / 1000.0))
    };
    HullFigure {
        material: material.id.clone(),
        material_name_key: material.name_key.clone(),
        load_kpa: load_pa / 1e3,
        wall_m,
        wall_t_m2,
        own_mpa: own / 1e6,
        working_mpa: material.working_mpa,
        widest_m: s / (material.density_kg_m3 * g),
    }
}

// ─────────────────────────────── The air ───────────────────────────────

/// The air in a spinning drum, kg, and the pressure at the axis over the floor's
/// (colony-any-size.js: p(r) = p0 exp(-(w^2/2)(R^2 - r^2)/(Rs T)), counted in slices).
pub fn drum_air(rules: &GenRules, radius_m: f64, length_m: f64, w: f64) -> (f64, f64) {
    let a = &rules.air;
    let rst = a.gas_constant_j_kg_k * a.temperature_k;
    let n = a.slices.max(1);
    let dr = radius_m / n as f64;
    let mut kg = 0.0;
    for i in 0..n {
        let r = (i as f64 + 0.5) * dr;
        kg += a.floor_density_kg_m3 * det_math::exp(-(w * w / 2.0) * (radius_m * radius_m - r * r) / rst) * 2.0 * PI * r * dr * length_m;
    }
    let at_axis = det_math::exp(-(w * w / 2.0) * radius_m * radius_m / rst);
    (kg, at_axis)
}

// ─────────────────────────────── The figures ───────────────────────────────

/// Mass by kind, the whole ship, tonnes. The members (ribs, stringers, spokes, columns) are not
/// counted until the structural solver sizes them (the generator's rung 4).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct MassFigures {
    pub hull_t: f64,
    pub shield_t: f64,
    pub floor_and_soil_t: f64,
    pub air_t: f64,
    /// A band's roof, its glass, ribs and deep arches, and its glazed front wall (none for a drum).
    pub roof_t: f64,
    /// The stern disc's clear water with its skirt's and the collars' (none since master plan 1.16),
    /// and the disc's steel frame (3.22.5 and 1.18; none without a disc, `Tail::None`).
    pub discs_water_t: f64,
    pub discs_frame_t: f64,
    /// What stands on the disc's back, its tanks full (gen_rules.ron's `discs.back`).
    pub discs_back_t: f64,
    /// The still tube down the axis (master plan 1.19 and 1.26; none without a disc), measured from its
    /// parts (`generate`).
    pub spine_t: f64,
}

/// Power, the whole ship, MW (master plan 3.18.1).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct PowerFigures {
    pub near_star_all_on_mw: f64,
    pub near_star_average_mw: f64,
    pub food_under_lamps_mw: f64,
}

/// The locomotive (master plan 3.19.3).
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct LocomotiveFigure {
    pub people: u64,
    pub diameter_m: f64,
    pub bays_gross_m2: f64,
    pub parking_gross_m2: f64,
    pub craft: u64,
    pub parking: Parking,
    /// The decks the locomotive holds (the bays, and the parking when it is parked there).
    pub decks: f64,
    pub length_m: f64,
    /// When the craft berth in the end caps: how deep their decks stand inside each cap.
    pub berth_depth_m: f64,
}

/// What every plan reports (the design's section 5), so the lineup compares them in one table.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct Figures {
    pub homes: u64,
    pub homes_per_ring: u64,
    pub rings: u32,
    pub radius_m: f64,
    pub length_m: f64,
    pub hull_radius_m: f64,
    pub spin_rpm: f64,
    pub turn_s: f64,
    pub hull_speed_m_s: f64,
    /// The sideways push on a walker at 1.4 m/s along the spin, in g.
    pub walking_push_g: f64,
    /// The whole ship, head included, and without its head; and how wide it is. Measured from the
    /// parts once they are laid out (`generate`).
    pub ship_length_m: f64,
    pub length_without_head_m: f64,
    pub width_m: f64,
    pub hull: Option<HullFigure>,
    pub mass: MassFigures,
    pub power: PowerFigures,
    pub radiator_m2: f64,
    /// One ring's spin energy, TWh: the floor alone, and with what spins with it (its shield, a
    /// band's roof).
    pub spin_energy_bare_twh: f64,
    pub spin_energy_twh: f64,
    /// Spinning up every ring, at the ship's all-on power near its star, in months of 30.4 days.
    pub spin_up_months: f64,
    pub floor_m2: f64,
    pub floor_m2_per_person: f64,
    /// A drum's air pressure at the axis over the floor's (None for a band: its air is shallow).
    pub air_at_axis: Option<f64>,
    pub air_t_per_person: f64,
    pub shield_t_per_person: f64,
    pub locomotive: Option<LocomotiveFigure>,
}

/// The locomotive for `people`, from the space program's bow rows (colony-locomotive.js; a row the
/// program marks net gets its circulation and structure allowances, as its own counting rule says).
pub fn locomotive(rules: &GenRules, bow: &BowProgram, people: u64, diameter_m: f64, parking: Parking, caps_area_m2: f64) -> LocomotiveFigure {
    let n = people as f64;
    let allowance = bow.indoor_circulation * (1.0 + bow.structure_allowance);
    let mut bays = 0.0;
    let mut park = 0.0;
    let mut craft = 0u64;
    for row in &bow.rows {
        let units = match row.per {
            BowPer::Ship => 1.0,
            BowPer::Unit => {
                let need = if row.people_per_unit > 0.0 { (n / row.people_per_unit).ceil() } else { 1.0 };
                need.max(row.min_units) + row.spare_units
            }
        };
        let gross = row.unit_m2 * units * if row.net { allowance } else { 1.0 };
        if row.id == rules.locomotive.parking_row {
            park += gross;
            craft += units as u64;
        } else {
            bays += gross;
        }
    }
    let deck = PI * (diameter_m / 2.0) * (diameter_m / 2.0) * rules.locomotive.usable;
    let in_loco = if parking == Parking::InLocomotive { bays + park } else { bays };
    let decks = if deck > 0.0 { in_loco / deck } else { 0.0 };
    let berth_depth_m = if parking == Parking::InEndCaps && caps_area_m2 > 0.0 {
        park / (caps_area_m2 * rules.locomotive.usable) * rules.locomotive.deck_spacing_m
    } else {
        0.0
    };
    LocomotiveFigure {
        people,
        diameter_m,
        bays_gross_m2: bays,
        parking_gross_m2: park,
        craft,
        parking,
        decks,
        length_m: decks * rules.locomotive.deck_spacing_m,
        berth_depth_m,
    }
}

/// Every figure of an order with rings of `radius_m` (the layout's length and width are filled in
/// by `generate` once the parts are laid out). Refusals found on the way go into `refusals`.
pub fn figures(order: &Order, rules: &GenRules, bow: &BowProgram, radius_m: f64, refusals: &mut Vec<Refusal>) -> Figures {
    let g = rules.gravity_m_s2;
    let length_m = ring_length(rules, radius_m, order.size.row_pairs());
    let grid = RingGrid::new(rules, radius_m, length_m);
    let rings = order.rings_per_car * order.cars;
    let homes = grid.homes * rings as u64;
    let hull_radius_m = radius_m + rules.stack.total_m();
    let w = spin_rad_s(rules, radius_m, order.gravity_g);
    let floor_m2 = 2.0 * PI * radius_m * length_m;
    let vaults: Option<Vaults> = order.shape.vaults();
    // The roof's vaults on a ring from 0 to its length (the edge walls' centimetres aside), and the
    // widest one's span: round the ring at the floor where they run along the axis, as the hull's
    // load and the air under the roof are worked; along it where they run round.
    let layout = vaults.map(|v| vault_layout(v.runs, rules, &grid, 0.0, 0.0, length_m));
    let span_m = layout.map(|l| l.widest_span_m(radius_m)).unwrap_or(0.0);

    // The hull wall, or the reason its material cannot be.
    let load = hull_load_pa(order, rules, radius_m, span_m);
    let hull = match rules.material(&order.hull_material) {
        None => {
            refusals.push(Refusal::UnknownMaterial { id: order.hull_material.clone() });
            None
        }
        Some(m) => {
            let h = hull_wall(rules, m, hull_radius_m, load);
            if h.wall_m.is_none() {
                refusals.push(Refusal::HullCannotHoldItself {
                    material: m.id.clone(),
                    own_mpa: h.own_mpa,
                    working_mpa: h.working_mpa,
                    widest_m: h.widest_m,
                });
            }
            Some(h)
        }
    };
    // The roof's round ribs, in tension with the air in (master plan 3.21.3, question 39).
    if let (Some(v), Some(l)) = (vaults, layout) {
        let (mpa, needs_m) = roof_rib_stress(rules, l.widest_span_m(radius_m - v.spring_m), v.rise_m);
        let working_mpa = roof_steel(rules).working_mpa;
        if mpa > working_mpa {
            refusals.push(Refusal::RoofRibsTooThin { diameter_m: rules.structure.roof_rib_diameter_m, mpa, working_mpa, needs_m });
        }
    }

    // The skin, one ring: a drum's wall and its two flat caps; a band's wall, its roof and its two
    // edge walls (master plan 3.21.7's "skin to shield").
    let cyl = 2.0 * PI * hull_radius_m * length_m;
    let (skin_hull, skin_shield, air_kg, at_axis, roof_kg) = match vaults {
        None => {
            let caps = 2.0 * PI * hull_radius_m * hull_radius_m;
            let (air, at_axis) = drum_air(rules, radius_m, length_m, w);
            (cyl + caps, cyl + caps, air, Some(at_axis), 0.0)
        }
        Some(v) => {
            let (arc, mean_h) = vault_geometry(span_m, v.rise_m);
            let wall_top_r = layout.map(|l| edge_wall_top(v, l, radius_m)).unwrap_or(radius_m);
            let walls = 2.0 * PI * (hull_radius_m * hull_radius_m - wall_top_r * wall_top_r);
            let roof = arc * floor_m2;
            let air = floor_m2 * (v.spring_m + mean_h) * rules.air.floor_density_kg_m3;
            (cyl + walls, cyl + walls + roof, air, None, roof_kg_m2(rules) * roof)
        }
    };
    let shield_ring_kg = if order.shield == Shield::OnRing { skin_shield * rules.loads.shield_t_m2 * 1e3 } else { 0.0 };
    // A still shell round each pair, ends included (colony-module.js).
    let shield_still_kg = if order.shield == Shield::StillShell {
        let hub = rules.hub_for(radius_m);
        let car = car_length(order, rules, length_m, hub.length_m);
        let rs = hull_radius_m + rules.loads.still_shell_gap_m;
        (2.0 * PI * rs * car + 2.0 * PI * rs * rs) * rules.loads.shield_t_m2 * 1e3 * order.cars as f64
    } else {
        0.0
    };
    let floor_kg = floor_m2 * rules.loads.floor_t_m2 * 1e3;
    let wall_kg_m2 = hull.as_ref().and_then(|h| h.wall_t_m2).unwrap_or(0.0) * 1e3;
    let hull_kg = wall_kg_m2 * skin_hull;
    // The first ring's glazed front (master plan 1.21): its glass and bars, in place of the steel
    // edge wall above the grass and any shield that wall carried. Too little beside a ring to
    // count in the spin (under 0.1% of the steel ship's).
    let (front_kg, front_steel_kg, front_shield_kg) = match (order.shape.glazed_front(), vaults, layout) {
        (true, Some(v), Some(l)) => {
            let top = edge_wall_top(v, l, radius_m);
            let f = front_wall(rules, radius_m - top);
            let face_m2 = PI * (radius_m * radius_m - top * top);
            let shield = if order.shield == Shield::OnRing { rules.loads.shield_t_m2 * 1e3 } else { 0.0 };
            (f.kg_m2(rules) * f.glass_m2(radius_m), wall_kg_m2 * face_m2, shield * face_m2)
        }
        _ => (0.0, 0.0, 0.0),
    };

    // Spin energy, all the spinning mass at the hull (colony-any-size.js: a thin shell, rough).
    let v_hull = w * hull_radius_m;
    let e_twh = |kg: f64| 0.5 * kg * v_hull * v_hull / 3.6e15;
    let spinning = floor_kg + shield_ring_kg + roof_kg;

    // Power and heat (master plan 3.18.1 and 3.18.4).
    let k = homes as f64 / rules.power.per_homes;
    let power = PowerFigures {
        near_star_all_on_mw: rules.power.near_star_all_on_mw * k,
        near_star_average_mw: rules.power.near_star_average_mw * k,
        food_under_lamps_mw: rules.power.food_under_lamps_mw * k,
    };
    let radiator_m2 = power.food_under_lamps_mw * 1e3 * rules.power.radiator_m2_per_kw;
    let spin_up_months = if power.near_star_all_on_mw > 0.0 {
        rings as f64 * e_twh(spinning) * 1e6 / power.near_star_all_on_mw / 24.0 / 30.4
    } else {
        0.0
    };

    // The disc at the stern (master plan 3.22.5 and 1.18; material-rings.js's caps): its frame over
    // its whole face, and any clear water the rules give it over its face, its skirt and the
    // collars, at their inner radius (none since 1.16).
    let (discs_water_kg, discs_frame_kg) = if order.tail == Tail::Disc {
        let d = &rules.discs;
        let t = d.water_t_m2(&rules.loads) * 1e3;
        let disc_r = radius_m + d.past_floor_m;
        let collar_r = radius_m + d.collar_past_floor_m;
        let faces_m2 = PI * disc_r * disc_r;
        let skirts_m2 = 2.0 * PI * collar_r * d.skirt_m;
        let collars_m2 = rings.saturating_sub(1) as f64 * 2.0 * PI * collar_r * d.collar_m;
        ((faces_m2 + skirts_m2 + collars_m2) * t, d.frame_t_m2.max(0.0) * 1e3 * faces_m2)
    } else {
        (0.0, 0.0)
    };

    let locomotive = match order.head {
        Head::None => None,
        Head::Mast => {
            if rules.spine_for(order, radius_m).is_none() {
                refusals.push(Refusal::MastNeedsASpine { from_radius_m: rules.spine.from_radius_m });
            }
            None
        }
        Head::Locomotive { diameter_m, parking } => {
            if parking == Parking::InEndCaps && vaults.is_some() {
                refusals.push(Refusal::NoEndCapsToBerthIn);
            }
            let bearing = rules.bearing_for(order, radius_m);
            let caps = 2.0 * rings as f64 * PI * (hull_radius_m * hull_radius_m - bearing * bearing);
            Some(locomotive(rules, bow, homes, diameter_m, parking, caps))
        }
    };

    let ring_count = rings as f64;
    Figures {
        homes,
        homes_per_ring: grid.homes,
        rings,
        radius_m,
        length_m,
        hull_radius_m,
        spin_rpm: w * 60.0 / (2.0 * PI),
        turn_s: if w > 0.0 { 2.0 * PI / w } else { 0.0 },
        hull_speed_m_s: v_hull,
        walking_push_g: 2.0 * w * 1.4 / g,
        ship_length_m: 0.0,
        length_without_head_m: 0.0,
        width_m: 0.0,
        hull,
        mass: MassFigures {
            hull_t: (hull_kg * ring_count - front_steel_kg) / 1e3,
            shield_t: (shield_ring_kg * ring_count - front_shield_kg + shield_still_kg) / 1e3,
            floor_and_soil_t: floor_kg * ring_count / 1e3,
            air_t: air_kg * ring_count / 1e3,
            roof_t: (roof_kg * ring_count + front_kg) / 1e3,
            discs_water_t: discs_water_kg / 1e3,
            discs_frame_t: discs_frame_kg / 1e3,
            discs_back_t: if order.tail == Tail::Disc { rules.discs.back_t(radius_m + rules.discs.past_floor_m) } else { 0.0 },
            spine_t: 0.0,
        },
        power,
        radiator_m2,
        spin_energy_bare_twh: e_twh(floor_kg),
        spin_energy_twh: e_twh(spinning),
        spin_up_months,
        floor_m2,
        floor_m2_per_person: if grid.homes > 0 { floor_m2 / grid.homes as f64 } else { 0.0 },
        air_at_axis: at_axis,
        air_t_per_person: if grid.homes > 0 { air_kg / 1e3 / grid.homes as f64 } else { 0.0 },
        shield_t_per_person: if homes > 0 { (shield_ring_kg * ring_count - front_shield_kg + shield_still_kg) / 1e3 / homes as f64 } else { 0.0 },
        locomotive,
    }
}

/// One car along the axis: its rings, and between each two a bearing gap, a hub and a bearing gap
/// (master plan 3.17.2: a sector car is 2 x 300 + 2 x 10 + 40 = 660 m).
pub fn car_length(order: &Order, rules: &GenRules, ring_length_m: f64, hub_length_m: f64) -> f64 {
    let n = order.rings_per_car.max(1) as f64;
    n * ring_length_m + (n - 1.0) * (2.0 * rules.bearing_gap_m + hub_length_m)
}
