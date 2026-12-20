//! The ship generator's arithmetic, ported from the sizing research's scripts
//! (docs/reference/research/2026-12-15-ship-sizing/: ring-sizes.js, colony-module.js,
//! colony-any-size.js, colony-locomotive.js, hull-materials.js, glass-roof.js). The tests in
//! `tests.rs` pin the master plan's numbers (3.17 to 3.21) through these functions, so a rule
//! changed here changes the scripts and the design doc in the same change (ship-generator.md,
//! section 10).

use serde::Serialize;

use super::{BowPer, BowProgram, GenRules, Head, Order, Parking, Refusal, Shield, Vaults};
use crate::det_math;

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
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct RingGrid {
    pub radius_m: f64,
    pub length_m: f64,
    pub blocks: u64,
    pub cells_around: u64,
    /// Each cross path's width (the rule's minimum or a little more).
    pub path_around_m: f64,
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
    pub cells: u64,
    pub homes: u64,
    pub shared: u64,
}

impl RingGrid {
    /// The grid on a ring `radius_m` in radius and `length_m` long (the scripts' `homes(R, L)`).
    pub fn new(rules: &GenRules, radius_m: f64, length_m: f64) -> RingGrid {
        let g = &rules.grid;
        let circumference = 2.0 * PI * radius_m;
        let block_min = g.block_cells as f64 * g.cell_around_m + g.path_min_m;
        let blocks = (circumference / block_min).floor().max(0.0) as u64;
        let cells_around = blocks * g.block_cells as u64;
        let path_around_m = if blocks > 0 {
            (circumference - cells_around as f64 * g.cell_around_m) / blocks as f64
        } else {
            0.0
        };
        let pair_pitch_m = 2.0 * g.cell_along_m + g.path_min_m;
        let pairs = ((length_m - g.path_min_m) / pair_pitch_m).floor().max(0.0) as u64;
        let rows = pairs * 2;
        let used = pairs as f64 * pair_pitch_m + g.path_min_m;
        let margin_m = ((length_m - used) * 0.5).max(0.0);
        let cells = cells_around * rows;
        let homes = (cells as f64 * (1.0 - g.shared_fraction)).floor() as u64;
        RingGrid {
            radius_m,
            length_m,
            blocks,
            cells_around,
            path_around_m,
            block_pitch_m: g.block_cells as f64 * g.cell_around_m + path_around_m,
            pairs,
            rows,
            pair_pitch_m,
            round_path_m: g.path_min_m,
            margin_m,
            cells,
            homes,
            shared: cells - homes,
        }
    }

    /// The fore edge of row `row` (0 is nearest the ring's fore end), metres from the ring's fore end.
    pub fn row_x(&self, rules: &GenRules, row: u64) -> f64 {
        let g = &rules.grid;
        let pair = row / 2;
        self.margin_m + g.path_min_m + pair as f64 * self.pair_pitch_m + (row % 2) as f64 * g.cell_along_m
    }

    /// Where column `col` starts round the floor, metres from the floor's lowest point. Cross path k is centred k blocks round from that point, the
    /// first straight down, as the spoke lifts are (`Shape::BarsAround`: the first bar on the
    /// angle 0), so a block's first cell starts half a cross path past its path
    /// (crates/humanity-ship/src/ring_plots.rs stands the homes on these).
    pub fn cell_s(&self, col: u64) -> f64 {
        let per = (self.cells_around / self.blocks.max(1)).max(1);
        let cell = (self.block_pitch_m - self.path_around_m) / per as f64;
        (col / per) as f64 * self.block_pitch_m + self.path_around_m / 2.0 + (col % per) as f64 * cell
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

    /// What cell (`row`, `col`) holds: None for a home, Some(i) for a shared cell of the rules'
    /// `shared_cells[i]`. The shared cells are spread evenly over every cell in turn (a cell is
    /// shared when the running count of shared cells steps up at it), so a ring has exactly
    /// `shared` of them; their kinds take turns by weight.
    pub fn cell_kind(&self, rules: &GenRules, row: u64, col: u64) -> Option<usize> {
        if self.cells == 0 || self.shared == 0 || row >= self.rows || col >= self.cells_around {
            return None;
        }
        let i = row as u128 * self.cells_around as u128 + col as u128;
        let (s, n) = (self.shared as u128, self.cells as u128);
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
                return Some(k);
            }
            turn -= c.weight as u128;
        }
        None
    }
}

/// A ring's length for its radius: the whole row pairs that fit in `length_over_radius` radii, and
/// the round path after the last of them, so no floor is left over at its ends (master plan 1.13
/// and 1.14; material-rings.js: `rp = floor((1.2 R - lane) / 74)`, the ring `rp x 74 + lane`).
/// A ring too short for one pair is the steady-spin length itself, with no homes on it.
pub fn ring_length(rules: &GenRules, radius_m: f64) -> f64 {
    let g = &rules.grid;
    let widest = radius_m * rules.length_over_radius;
    let pitch = 2.0 * g.cell_along_m + g.path_min_m;
    // The small step up keeps a whole number of pairs that is exact in decimal (1.2 x 250 = 300,
    // a hair under in binary) from losing its last pair.
    let pairs = ((widest - g.path_min_m) / pitch + 1e-9).floor();
    if pairs < 1.0 {
        return widest;
    }
    pairs * pitch + g.path_min_m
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
        if RingGrid::new(rules, r, ring_length(rules, r)).homes >= homes {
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

/// A band roof's arc over its span (an arc of a circle through the gutters and the crown): the
/// arc's length over the span, and the mean height of the air under it above the gutters.
pub fn vault_geometry(span_m: f64, rise_m: f64) -> (f64, f64) {
    if span_m <= 0.0 || rise_m <= 0.0 {
        return (1.0, 0.0);
    }
    let rr = (span_m * span_m / 4.0 + rise_m * rise_m) / (2.0 * rise_m);
    let half = det_math::asin((span_m / 2.0 / rr).min(1.0));
    let arc_over_span = 2.0 * rr * half / span_m;
    // The circular segment's area over the span (glass-roof.js: 25 m for 142.8 by 36 m).
    let segment = rr * rr * det_math::acos(((rr - rise_m) / rr).clamp(-1.0, 1.0))
        - (rr - rise_m) * (2.0 * rr * rise_m - rise_m * rise_m).max(0.0).sqrt();
    (arc_over_span, segment / span_m)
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
            let glass = rules.structure.roof_t_m2_of_floor * 1e3 * g;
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
    /// A band's roof: its glass, ribs and mullions (none for a drum).
    pub roof_t: f64,
    /// The end discs' clear water with their skirts' and the collars' (none since master plan 1.16),
    /// and the discs' steel frames (3.22.5; none without end discs).
    pub discs_water_t: f64,
    pub discs_frame_t: f64,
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
    let length_m = ring_length(rules, radius_m);
    let grid = RingGrid::new(rules, radius_m, length_m);
    let rings = order.rings_per_car * order.cars;
    let homes = grid.homes * rings as u64;
    let hull_radius_m = radius_m + rules.stack.total_m();
    let w = spin_rad_s(rules, radius_m, order.gravity_g);
    let floor_m2 = 2.0 * PI * radius_m * length_m;
    let vaults: Option<Vaults> = order.shape.vaults();
    let span_m = vaults.map(|v| v.blocks_per_vault as f64 * grid.block_pitch_m).unwrap_or(0.0);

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
            let crown_r = radius_m - v.spring_m - v.rise_m;
            let walls = 2.0 * PI * (hull_radius_m * hull_radius_m - crown_r * crown_r);
            let roof = arc * floor_m2;
            let air = floor_m2 * (v.spring_m + mean_h) * rules.air.floor_density_kg_m3;
            (cyl + walls, cyl + walls + roof, air, None, rules.structure.roof_t_m2_of_floor * 1e3 * floor_m2)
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
    let hull_kg = hull.as_ref().and_then(|h| h.wall_t_m2).map(|t| t * 1e3 * skin_hull).unwrap_or(0.0);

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

    // The end discs (master plan 3.22.5; material-rings.js's caps): each disc's frame over its
    // whole face, and any clear water the rules give them over each face and over each skirt and
    // collar, at their inner radius (none since 1.16).
    let (discs_water_kg, discs_frame_kg) = if order.head == Head::EndDiscs {
        let d = &rules.discs;
        let t = d.water_t_m2(&rules.loads) * 1e3;
        let disc_r = radius_m + d.past_floor_m;
        let collar_r = radius_m + d.collar_past_floor_m;
        let faces_m2 = 2.0 * PI * disc_r * disc_r;
        let skirts_m2 = 2.0 * 2.0 * PI * collar_r * d.skirt_m;
        let collars_m2 = rings.saturating_sub(1) as f64 * 2.0 * PI * collar_r * d.collar_m;
        ((faces_m2 + skirts_m2 + collars_m2) * t, d.frame_t_m2.max(0.0) * 1e3 * faces_m2)
    } else {
        (0.0, 0.0)
    };

    let locomotive = match order.head {
        Head::None | Head::EndDiscs => None,
        Head::Locomotive { diameter_m, parking } => {
            if parking == Parking::InEndCaps && vaults.is_some() {
                refusals.push(Refusal::NoEndCapsToBerthIn);
            }
            let caps = 2.0 * rings as f64 * PI * (hull_radius_m * hull_radius_m - rules.bearing_radius_m * rules.bearing_radius_m);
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
            hull_t: hull_kg * ring_count / 1e3,
            shield_t: (shield_ring_kg * ring_count + shield_still_kg) / 1e3,
            floor_and_soil_t: floor_kg * ring_count / 1e3,
            air_t: air_kg * ring_count / 1e3,
            roof_t: roof_kg * ring_count / 1e3,
            discs_water_t: discs_water_kg / 1e3,
            discs_frame_t: discs_frame_kg / 1e3,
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
        shield_t_per_person: if homes > 0 { (shield_ring_kg * ring_count + shield_still_kg) / 1e3 / homes as f64 } else { 0.0 },
        locomotive,
    }
}

/// One car along the axis: its rings, and between each two a bearing gap, a hub and a bearing gap
/// (master plan 3.17.2: a sector car is 2 x 300 + 2 x 10 + 40 = 660 m).
pub fn car_length(order: &Order, rules: &GenRules, ring_length_m: f64, hub_length_m: f64) -> f64 {
    let n = order.rings_per_car.max(1) as f64;
    n * ring_length_m + (n - 1.0) * (2.0 * rules.bearing_gap_m + hub_length_m)
}
