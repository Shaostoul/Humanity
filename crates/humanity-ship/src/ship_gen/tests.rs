//! The ship generator held to the master plan's numbers (mothership-master-plan.md 3.17 to 3.21;
//! ship-generator.md section 9, rung 0). Each figure is rounded the way the plan prints it, so a
//! rule changed in data/ship/gen_rules.ron that moves a ship fails here until the design doc and
//! the sizing scripts move with it (ship-generator.md, section 10).
//!
//! Seen red first (2026-12-17): with gen_rules.ron's path_min_m set to 7.0 every grid, spin-search,
//! spacing, length and figure test failed; with carbon composite's working stress at 1,000 MPa the
//! hull tests failed; with the part-count ceiling at 20 the few-hundred-parts test failed; with
//! one en.json key renamed the words test failed. Each was put back and passes.

use std::path::{Path, PathBuf};

use super::sizing::{hull_wall, ring_length, radius_for_homes, RingGrid};
use super::*;

fn data_dir() -> PathBuf {
    Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn data() -> GenData {
    GenData::load(&data_dir()).expect("the ship generator's data loads")
}

/// The generator's data with the home grid the master plan's tables of 3.17 to 3.21 were worked
/// for: the 21 x 34 m cell, 34 m round the ring and 21 m along it (home-grid.md section 8 before
/// master plan 1.12 made a home's plot 34 x 55 m), and 3.18.1's power for the homes that stood on it.
/// The sums under those tables are the generator's own; only the grid and the homes' power changed, and the
/// herds' grass came (ship-animals.md), so the tests holding them to the plan's worked figures run on these.
fn old_cell() -> GenData {
    let mut d = data();
    d.rules.grid.cell_around_m = 34.0;
    d.rules.grid.cell_along_m = 21.0;
    d.rules.sections.clear();
    d.rules.kept_rows.clear();
    d.rules.centres = Default::default();
    (d.rules.power.near_star_all_on_mw, d.rules.power.near_star_average_mw, d.rules.power.food_under_lamps_mw) = (11.4, 1.0, 27.57);
    d
}

fn plan(d: &GenData, id: &str) -> ShipPlan {
    if let Some(order) = colony(id) {
        return generate(id, &order, &d.rules, &d.bow);
    }
    let order = &d.orders.iter().find(|(i, _)| i == id).unwrap_or_else(|| panic!("data/ship/orders/{id}.ron is in the repo")).1;
    generate(id, order, &d.rules, &d.bow)
}

/// THE MASTER PLAN'S THREE COLONY MODULES (3.19 to 3.21: 10,000, 100,000 and 1,000,000 people), as
/// the orders the generator shipped as data/ship/orders/colony_*.ron until the steel ship became the
/// world ship (2026-12-19, the orchestrator's approved plan, step 6). The tables under 3.17 to 3.21
/// were worked for these three, so the tests holding the generator's sums to those tables build them
/// here; the shell's tests draw them too (shell.rs `shell_of`). Any other id is None.
pub(super) fn colony(id: &str) -> Option<Order> {
    // Their vaults run along the ring, one a block round, as the tables were worked (3.21.3).
    let vaults = RingShape::Band { roof: Roof::Vaults { runs: VaultsRun::Along { blocks_per_vault: 1 }, rise_m: 36.0, spring_m: 30.0 }, front: Front::Steel };
    let (size, shape, material, head_d) = match id {
        "colony_10k" => (RingSize::Radius(1000.0), RingShape::Drum, "steel_s690ql", 200.0),
        "colony_100k" => (RingSize::HomesPerRing(50000), vaults, "carbon_t700s_composite", 300.0),
        "colony_1m" => (RingSize::HomesPerRing(500000), vaults, "carbon_t700s_composite", 1000.0),
        _ => return None,
    };
    Some(Order {
        name_key: "ship_gen.orders.steel_ship".into(),
        size,
        rings_per_car: 2,
        cars: 1,
        shape,
        gravity_g: 1.0,
        shield: Shield::OnRing,
        hull_material: material.into(),
        head: Head::Locomotive { diameter_m: head_d, parking: Parking::InLocomotive },
        tail: Tail::None,
    })
}

/// An order of the given ring size as a drum with its shield on the ring, for the master plan's
/// drum tables (3.20.1 compares all three colony sizes as drums).
fn drum(d: &GenData, size: RingSize, material: &str) -> ShipPlan {
    let order = Order {
        name_key: "ship_gen.orders.steel_ship".into(),
        size,
        rings_per_car: 2,
        cars: 1,
        shape: RingShape::Drum,
        gravity_g: 1.0,
        shield: Shield::OnRing,
        hull_material: material.into(),
        head: Head::None,
        tail: Tail::None,
    };
    generate("test", &order, &d.rules, &d.bow)
}

fn round(x: f64, places: i32) -> f64 {
    let k = 10f64.powi(places);
    (x * k).round() / k
}

#[test]
fn ship_gen_data_parses() {
    // In `just validate-data` (its name holds "parses"): the rules, the zone kinds, the space
    // program's bow and every order load, and the design's sector car and Drum 1 train and the steel
    // ship (master plan 1.14), the world ship, are there. The three colony modules left the data on
    // 2026-12-19 (`colony` above builds them for the tests).
    let d = data();
    let ids: Vec<&str> = d.orders.iter().map(|(i, _)| i.as_str()).collect();
    for id in ["sector_car", "drum1_train", "steel_ship"] {
        assert!(ids.contains(&id), "data/ship/orders/{id}.ron is missing (orders: {ids:?})");
    }
    assert_eq!(d.kinds.kinds.len(), 11, "the zone key has eleven kinds (ship-generator.md section 6)");
    assert_eq!(d.bow.rows.len(), 9, "the space program's bow has nine rows");
    for (id, o) in &d.orders {
        assert!(d.rules.material(&o.hull_material).is_some(), "order {id} names hull material {} that gen_rules.ron lacks", o.hull_material);
    }
}

#[test]
fn ship_gen_homes_on_the_grid_match_the_master_plan() {
    // 3.17.1: 496 a sector ring; 3.17.2: 2,976 on Drum 1 as three cars; 3.19.2: 7,941 a 1 km ring;
    // 3.20.1: 50,000 at 2,465 m and 500,395 at 7,765 m.
    let d = old_cell();
    let r = &d.rules;
    assert_eq!(RingGrid::new(r, 250.0, 300.0).homes, 496);
    assert_eq!(RingGrid::new(r, 1000.0, 1200.0).homes, 7941);
    assert_eq!(RingGrid::new(r, 2465.0, ring_length(r, 2465.0, None)).homes, 50000);
    assert_eq!(RingGrid::new(r, 7765.0, ring_length(r, 7765.0, None)).homes, 500395);
    // 3.20.1's rings are 1.2 radii long, 2,958 and 9,318 m. Since master plan 1.13 a ring is its
    // whole row pairs and a path: 61 pairs of 48 m and 6 m, 2,934 m, and 194 pairs, 9,318 m still
    // (the homes, on whole pairs only, are the same).
    assert_eq!(ring_length(r, 2465.0, None), 2934.0);
    assert_eq!(ring_length(r, 7765.0, None), 9318.0);
    assert_eq!(radius_for_homes(r, 50000), Some(2465.0), "colony-any-size.js 50000");
    assert_eq!(radius_for_homes(r, 500000), Some(7765.0), "colony-any-size.js 500000");
    assert_eq!(plan(&d, "sector_car").figures.homes, 992);
    assert_eq!(plan(&d, "drum1_train").figures.homes, 2976);
    assert_eq!(plan(&d, "colony_10k").figures.homes, 15882);
    assert_eq!(plan(&d, "colony_100k").figures.homes, 100000);
    assert_eq!(plan(&d, "colony_1m").figures.homes, 1000790);
    // 3.17.1: 950 m2 of drum floor a person on the sector ring, 300 m long; since master plan 1.13
    // the ring is its whole row pairs, 294 m, so 931 m2 (the same 496 homes on less floor).
    assert_eq!(plan(&d, "sector_car").figures.floor_m2_per_person.round(), 931.0);
}

#[test]
fn ship_gen_the_plot_and_the_steel_ring_match_master_plan_1_12_and_1_14() {
    // 1.12: a home's plot is 34 m along the axis and 55 m round the ring; four plots and a 6 m cross
    // path make a block of at least 226 m, and two plots and a 6 m round path a row pair of 74 m.
    // 1.14: the steel ring, 2,322.4 m in radius at the floor since 2026-12-23 (2,286 m and 63 blocks before, so that eight town
    // centres stand evenly round it), holds 256 plots round (64 blocks of four) and 36 row pairs, and is 2,670 m long
    // (36 x 74 m and a path). Its last row pair is the pasture belt (ship-animals.md section 3), and three rows hold no homes (1.30).
    let d = data();
    let r = &d.rules;
    assert_eq!((r.grid.cell_along_m, r.grid.cell_around_m), (34.0, 55.0));
    assert_eq!(r.grid.block_cells as f64 * r.grid.cell_around_m + r.grid.path_min_m, 226.0);
    let steel = RingGrid::new(r, 2322.4, ring_length(r, 2322.4, Some(36)));
    assert_eq!(steel.length_m, 2670.0);
    assert_eq!(steel.pair_pitch_m, 74.0);
    assert_eq!((steel.blocks, steel.cells_around, steel.pairs), (64, 256, 36));
    assert_eq!((steel.homes, steel.shared, steel.grass, steel.centre, steel.kept), (16_005, 1_080, 504, 96, 747));
    assert_eq!(steel.margin_m, 0.0, "the ring is its whole row pairs and a path, no floor left at its ends");
    // 1.2 radii is 2,786.9 m, room for a 37th pair, which the order leaves out. An order for more rows than spin steadily gets
    // those that do.
    assert_eq!((ring_length(r, 2322.4, None), ring_length(r, 2322.4, Some(99)), ring_length(r, 2322.4, Some(35))), (2744.0, 2744.0, 2596.0));
}

/// THE HANGARS ON THE UNDERSIDE (master plan 1.12, decided 2026-12-19). On the steel ship's first
/// ring: a 55 m hangar centred under every round path, where two rows of homes face each other
/// across it, 37 of them; the two at the ends cut off at the ring's ends, 30.5 m; the 36 strips
/// between them each 19 m (a row pair, 74 m, less 55), centred under a pair's middle where its two
/// rows' backs meet, the cores and the freight lanes in them; hangars and strips cover the ring
/// once. The underside's height, 13 m, is the stack's (home-grid.md section 7, a proposal).
#[test]
fn ship_gen_the_hangars_stand_under_each_pair_of_facing_homes() {
    let d = data();
    let order = &d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship's order").1;
    let plan = generate("steel_ship", order, &d.rules, &d.bow);
    let rp = &plan.rings[0];
    let g = &rp.grid;
    assert_eq!(d.rules.stack.hangar_m, 55.0, "gen_rules.ron's hangar");
    let halls = g.underside_bands(55.0, true);
    let strips = g.underside_bands(55.0, false);
    assert_eq!((halls.len() as u64, strips.len() as u64), (g.pairs + 1, g.pairs), "a hangar under each round path, a strip under each pair");
    for (k, &(a, b)) in halls.iter().enumerate() {
        let path_mid = g.round_path_x(k as u64) + g.round_path_m / 2.0;
        if k == 0 || k as u64 == g.pairs {
            assert!((b - a - 30.5).abs() < 1e-6, "end hangar {k}: {} m", b - a);
        } else {
            assert!((b - a - 55.0).abs() < 1e-6 && ((a + b) / 2.0 - path_mid).abs() < 1e-6, "hangar {k} is 55 m, under its path");
        }
    }
    let cell = d.rules.grid.cell_along_m;
    for (k, &(a, b)) in strips.iter().enumerate() {
        let backs = g.round_path_x(k as u64) + g.round_path_m + cell;
        assert!((b - a - 19.0).abs() < 1e-6 && ((a + b) / 2.0 - backs).abs() < 1e-6, "strip {k} is 19 m, under the pair's backs");
    }
    let mut all: Vec<(f64, f64)> = halls.iter().chain(&strips).copied().collect();
    all.sort_by(|p, q| p.0.total_cmp(&q.0));
    assert_eq!(all[0].0, 0.0);
    assert!((all.last().unwrap().1 - g.length_m).abs() < 1e-6);
    assert!(all.windows(2).all(|w| (w[0].1 - w[1].0).abs() < 1e-6), "no gap and no overlap");
    // The parts: the hangars in the hangars' colour, the strips as works, both the underside's height.
    let part = |role: &str| plan.parts.iter().find(|p| p.id == format!("car0.ring0.{role}")).unwrap_or_else(|| panic!("{role}"));
    for (role, kind, want) in [("hangars", "hangars", true), ("underside", "works", false)] {
        let p = part(role);
        let Shape::Underside { hangar_m, hangars, r_in, r_out, .. } = p.shape else { panic!("{role} is the underside") };
        assert_eq!((p.kind.as_str(), hangar_m, hangars), (kind, 55.0, want));
        assert!((r_out - r_in - 13.0 - 1.2).abs() < 1e-9, "{role} is 13 m clear, and its air goes up 1.2 m more between the girders");
        // The deck stops at its plate: were it drawn to the girders' feet, they would be hidden from everybody under them (BUG-958).
        let Shape::Ring { r_out: plate, .. } = part("deck").shape else { panic!("the deck is a ring") };
        assert!((plate - r_in).abs() < 1e-9, "{role} reaches the deck's plate");
    }
    // No hangar, one hall; a hangar past a row pair stops at one.
    assert_eq!(g.underside_bands(0.0, false), vec![(0.0, g.length_m)]);
    assert!(g.underside_bands(0.0, true).is_empty());
    assert!(g.underside_bands(500.0, false).is_empty() && g.underside_bands(500.0, true).len() as u64 == g.pairs + 1);
}

#[test]
fn ship_gen_the_steel_ship_matches_master_plan_1_14() {
    // 1.14: two counter-turning rings, 34,110 homes, a turn every 96 s (32,010 and 97 s since 2026-12-24, with the pasture belts,
    // 64 blocks round, eight town centres and three rows a ring kept for a race track, a sea and a stream), the rings bare (1.11) so
    // no water rides them; 2 x 2,670 m and the 80 m between them (the bearing gaps and the hub),
    // 5,420 m without the discs. The hull: the floor and the roof, 41.9 kPa, and, as glass-roof.js
    // case 10 counts them, the air's push across the 68 m from the roof's ties to the hull, 3.0 kPa,
    // and the air's own weight, 0.7 kPa: 45.6 kPa, so 592 mm (4.65 t/m2). Steel holds itself here.
    // (1.14 first read 544 mm, its script leaving the air off the hull; it counts the air since
    // 2026-12-19 and agrees.) Since question 39 (2026-12-20: "Let's proceed with the 2m ones.") the
    // roof is 2 m panes on round bars over deep arches, 1,240 kg a square metre of roof, 1.32 t a
    // square metre of floor under the steel ship's flat vaults against 1.14's 0.3: the floor and
    // the roof 51.9 kPa, 55.6 in all, so 722 mm (5.67 t/m2); 745 mm on the wider ring of 64 blocks.
    let d = data();
    let p = plan(&d, "steel_ship");
    let f = &p.figures;
    assert!(p.refusals.is_empty(), "the steel ship is refused: {:?}", p.refusals);
    assert_eq!(f.homes, 32_010);
    assert_eq!((60.0 / f.spin_rpm).round(), 97.0);
    let spins = [p.rings[0].spin_rad_s, p.rings[1].spin_rad_s];
    assert!((std::f64::consts::TAU / spins[0] - f.turn_s).abs() < 1e-9 && spins[1] == -spins[0], "the pair turns opposite ways, the first towards the way its columns are counted: {spins:?}");
    assert_eq!(round(p.rings[1].x1 - p.rings[0].x0, 3), 5420.0, "the rings and the 80 m between them");
    assert_eq!(f.mass.shield_t, 0.0, "a bare ring carries no water");
    let h = f.hull.as_ref().expect("the steel ship has a hull");
    assert_eq!(h.material, "steel_s690ql");
    assert_eq!(h.load_kpa.round(), 56.0);
    assert_eq!(round(h.wall_m.expect("S690QL holds itself at 2,342 m"), 2), 0.75);
    assert_eq!(f.hull_radius_m, 2342.4);
}

/// THE ROOF'S 2 M PANES (master plan 3.21.3, question 39, 2026-12-20: "Let's proceed with the 2m
/// ones."). Each pane spans the 2 m between two round ribs, so each of its two pressure panes is 6%
/// of 2 m, 12 cm (4 to 8%: 8 to 16 cm), with 3 cm of debris and scratch pane: 675 kg of glass a
/// square metre of roof. The ribs are round S690QL bars 38 cm across, 445 kg; a deep box arch 1 by
/// 3 m with 4 cm walls every 21 m, 120 kg: 1,240 kg a square metre of roof. Each rib pulls 39.3 MN
/// with the air in (101.3 kPa over its 2 m strip times the 194 m vault radius at the steel ship's
/// widest span, 225 m), 346 MPa, under S690QL's 355: a 37.5 cm bar would just carry it. The span is
/// the same either way the vaults run (question 40): along the ring, one block round at the
/// gutters; round it, from an edge wall to the first valley over street 3.
#[test]
fn ship_gen_the_roof_weighs_its_panes_ribs_and_arches() {
    let d = data();
    let s = &d.rules.structure;
    assert_eq!(round(s.roof_pane_thickness_of_span * s.roof_rib_every_m, 2), 0.12, "each pressure pane");
    assert_eq!(sizing::roof_kg_m2(&d.rules).round(), 1240.0);
    let p = plan(&d, "steel_ship");
    assert!(p.refusals.is_empty(), "{:?}", p.refusals);
    let along = generate("steel_ship", &steel_ship_along(&d), &d.rules, &d.bow);
    let roof = |p: &ShipPlan| match p.parts.iter().find(|q| q.role == "roof" && q.id.starts_with("car0.ring0")).map(|q| q.shape.clone()) {
        Some(Shape::Vaults { spring_r, rise_m, layout, .. }) => (layout.widest_span_m(spring_r), rise_m),
        _ => panic!("ring 0's roof is vaults"),
    };
    let wall = p.figures.hull.as_ref().and_then(|h| h.wall_m).expect("the hull holds");
    let ((turned, rise), (round_span, _)) = (roof(&p), roof(&along));
    assert_eq!((round(turned + wall, 6), round_span.round(), rise), (225.0, 225.0, 36.0), "the widest span either way");
    let span = 225.0;
    assert_eq!(sizing::vault_radius(span, rise).round(), 194.0);
    let (mpa, needs) = sizing::roof_rib_stress(&d.rules, span, rise);
    assert_eq!((mpa.round(), round(needs, 3)), (346.0, 0.375));
    // Ribs too thin for the pull are refused, with the size they need.
    let mut thin = d.rules.clone();
    thin.structure.roof_rib_diameter_m = 0.3;
    let order = &d.orders.iter().find(|(i, _)| i == "steel_ship").unwrap().1;
    let refused = generate("thin", order, &thin, &d.bow);
    let r = refused.refusals.iter().find_map(|r| match r {
        Refusal::RoofRibsTooThin { mpa, needs_m, .. } => Some((mpa.round(), round(*needs_m, 3))),
        _ => None,
    });
    // At the turned roof's widest span, an edge wall's inner face to the first valley, 225 m less
    // the wall, 224.3 m: 555 MPa (along the ring, a block round at the gutters, 225 m: 556).
    assert_eq!(r, Some((555.0, 0.375)));
}

/// THE DEEP ARCHES (question 39): without its air the roof stands on a deep arch over each pair of
/// columns, centred on them, one over every vault, either way the vaults run (question 40): along
/// the ring, an arch round it over each row of columns along; round the ring, an arch along it at
/// each column's angle round. The ribs between them are round bars.
#[test]
fn ship_gen_a_deep_arch_stands_over_each_pair_of_columns() {
    let d = data();
    let turned = plan(&d, "steel_ship");
    let along = generate("steel_ship", &steel_ship_along(&d), &d.rules, &d.bow);
    for (p, runs_round) in [(&turned, true), (&along, false)] {
        for ring in ["car0.ring0.", "car0.ring1."] {
            let part = |role: &str| p.parts.iter().find(|q| q.role == role && q.id.starts_with(ring)).unwrap_or_else(|| panic!("{ring} has {role}"));
            let Shape::Posts { x0: cx, pitch_m: cp, count_along, count_around, phase, .. } = part("roof_columns").shape else { panic!("columns are posts") };
            let Shape::Arches { first_m, pitch_m, count, width_m, round: false, spring_r, layout, .. } = part("roof_arches").shape else { panic!("the deep arches are box arches") };
            match layout {
                VaultLayout::Along { count: vaults } => {
                    assert!(!runs_round);
                    assert_eq!((round(first_m + width_m / 2.0, 6), pitch_m, count, vaults), (round(cx, 6), cp, count_along, count_around));
                }
                VaultLayout::Round { .. } => {
                    assert!(runs_round);
                    assert_eq!((round(first_m + width_m / 2.0, 6), round(pitch_m * count as f64, 6), count), (round(phase * spring_r, 6), round(std::f64::consts::TAU * spring_r, 6), count_around));
                }
            }
            let Shape::Arches { width_m: rib, depth_m, round: true, .. } = part("roof_ribs").shape else { panic!("the ribs are round") };
            assert_eq!((rib, depth_m), (d.rules.structure.roof_rib_diameter_m, d.rules.structure.roof_rib_diameter_m));
        }
    }
}

/// The steel ship's order with its vaults run the other way: along the ring, one a block round
/// (master plan 3.21.3), to compare with the order's own round the ring (1.21).
fn steel_ship_along(d: &GenData) -> Order {
    let mut o = d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship's order").1.clone();
    let RingShape::Band { roof: Roof::Vaults { runs, .. }, .. } = &mut o.shape else { panic!("the steel ship has a glass roof") };
    assert!(matches!(runs, VaultsRun::Round { .. }), "the steel ship's vaults run round the ring");
    *runs = VaultsRun::Along { blocks_per_vault: 1 };
    o
}

/// THE GLASS FRONT WALL (master plan 1.19 and 1.21, question 40; the operator, 2026-12-20: "I
/// definitely want to keep this. Great idea."). The steel ship's first ring, whose fore end faces the
/// open bow, is glass there from the grass to the wall's top, bowed out ahead of the ring, on
/// upright bars its own air pulls straight along; steel below the grass, as before; and every other
/// end of a ring keeps its steel wall. The end street behind it is its promenade, and the columns
/// that carry its top stand where the roof's stand round, short of the first homes' car berths.
#[test]
fn ship_gen_the_first_rings_front_wall_is_glass_over_a_promenade() {
    let d = data();
    let p = plan(&d, "steel_ship");
    let by_id = |id: &str| p.parts.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("no part {id}")).shape.clone();
    let (rp, v) = (&p.rings[0], p.shape.vaults().expect("a glass roof"));
    let (grass, gutter) = (rp.radius_m, rp.radius_m - v.spring_m);
    // Glass from the grass to the top the steel wall had, in front of the first ring alone.
    let glass: Vec<&Part> = p.parts.iter().filter(|q| q.role == "front_glass").collect();
    assert_eq!(glass.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(), ["car0.ring0.fore.front_glass"]);
    let Shape::FrontGlass { x, r_in, r_out, bow_m } = glass[0].shape else { panic!("the front is bowed glass") };
    assert_eq!((x, r_in, r_out, round(bow_m, 6)), (rp.x0, gutter, grass, 4.5));
    for (id, top) in [("car0.ring0.fore", grass), ("car0.ring0.aft", gutter), ("car0.ring1.fore", gutter), ("car0.ring1.aft", gutter)] {
        let Shape::Ring { r_in, .. } = by_id(&format!("{id}.edge_wall")) else { panic!("an edge wall is a ring") };
        assert_eq!(r_in, top, "{id}'s steel reaches in to here");
    }
    // With no mast ahead of it the whole ship still starts at 0: the ring stands aft of its bowed wall
    // and its bars. (The mast reaches 825 m ahead: mast.rs's tests.)
    let Shape::FrontBars { width_m, gap_m, pitch_m, .. } = by_id("car0.ring0.fore.front_bars") else { panic!("bars") };
    let mut o = d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship's order").1.clone();
    o.head = Head::None;
    let open = generate("steel_ship", &o, &d.rules, &d.bow);
    assert!(open.extent().0.abs() < 1e-9 && (open.rings[0].x0 - (4.5 + gap_m + width_m)).abs() < 1e-9, "{:?} {}", open.extent(), open.rings[0].x0);
    // The bars hold: the air's push on 2 m of glass times the wall's 27.25 m radius, 5.52 MN, needs
    // 14.1 cm of the roof steel; a centimetre less than the 15 they have would not do.
    let f = sizing::front_wall(&d.rules, v.spring_m);
    let working = d.rules.material(&d.rules.structure.roof_steel).expect("the roof's steel").working_mpa;
    let pull = d.rules.loads.air_kpa * 1e3 * 27.25 * pitch_m;
    let mpa = |across: f64| pull / (std::f64::consts::PI * across * across / 4.0) / 1e6;
    assert_eq!((width_m, f.bar_m), (0.15, 0.15));
    assert!((f.bar_mpa - mpa(0.15)).abs() < 0.01 && mpa(0.15) <= working && mpa(0.14) > working, "{} MPa", f.bar_mpa);
    // The promenade: the end street, from the glass to the first homes' plots. Its columns stand
    // where the roof's stand round, and short of the berths, 3.5 m before the plots.
    let plots = rp.x0 + rp.grid.row_x(&d.rules, 0);
    let Shape::Ring { x0, x1, r_out, .. } = by_id("car0.ring0.fore.promenade") else { panic!("the promenade is a ring") };
    assert_eq!((x0, round(x1, 6), r_out), (rp.x0, round(plots, 6), grass));
    let (Shape::Posts { x0: cx, count_along, count_around, phase, width_m, .. }, Shape::Posts { count_around: n, phase: ph, .. }) = (by_id("car0.ring0.fore.roof_columns"), by_id("car0.ring0.roof_columns")) else {
        panic!("columns are posts")
    };
    assert_eq!((count_along, count_around, phase), (1, n, ph));
    assert!(cx - width_m / 2.0 >= rp.x0 && cx + width_m / 2.0 <= plots - 3.5, "a column from {} to {}", cx - width_m / 2.0, cx + width_m / 2.0);
    // A steel front puts the wall back: heavier by its steel, lighter by the glass and bars, and
    // nothing of the front left.
    let RingShape::Band { front, .. } = &mut o.shape else { panic!("a band") };
    *front = Front::Steel;
    let s = generate("steel_ship", &o, &d.rules, &d.bow);
    assert!(!s.parts.iter().any(|q| ["front_glass", "front_bars", "promenade"].contains(&q.role)) && s.rings[0].x0 == 0.0);
    let face_m2 = std::f64::consts::PI * (grass * grass - gutter * gutter);
    let steel_t = face_m2 * p.figures.hull.as_ref().and_then(|h| h.wall_t_m2).expect("the hull holds");
    assert!((s.figures.mass.hull_t - p.figures.mass.hull_t - steel_t).abs() < 1.0);
    let glass_t = p.figures.mass.roof_t - s.figures.mass.roof_t;
    assert!((glass_t / face_m2 * 1e3 - 790.0).abs() < 10.0, "{} kg a square metre of the wall it stands in", glass_t / face_m2 * 1e3);
}

/// THE VAULTS TURNED ROUND THE RING (master plan 1.21, question 40; the operator, 2026-12-20: "I
/// guess we can see how it looks this way."). The steel ship's order runs its vaults round the ring
/// (`runs: Round(streets_per_vault: 3)`): on each 2,670 m ring of 36 row pairs, a valley over the
/// middle of streets 3, 6 and on to 33, eleven of them 222 m apart, and twelve vaults, the end ones
/// springing from the edge walls' tops 225 m from the first and last valleys (less the walls'
/// 0.59 m). The edge walls then reach in only to the gutters, 30 m up, not the crown. The columns
/// stand in those streets, 504 round under each valley, 5,544 a ring, where vaults one block round
/// stand 8,001 on the cross paths (the master plan's 8,200 counted a row at one end wall too). Both
/// ways are built from the same members, and the ribs and the deep arches come to about the same
/// metres of steel either way.
#[test]
fn ship_gen_the_steel_ships_vaults_run_round_the_ring() {
    let d = data();
    let turned = plan(&d, "steel_ship");
    let along = generate("steel_ship", &steel_ship_along(&d), &d.rules, &d.bow);
    assert!(turned.refusals.is_empty() && along.refusals.is_empty(), "{:?} {:?}", turned.refusals, along.refusals);
    let part = |p: &ShipPlan, role: &str| p.parts.iter().find(|q| q.role == role && q.id.starts_with("car0.ring0")).map(|q| q.shape.clone()).unwrap_or_else(|| panic!("ring 0 has {role}"));
    let rp = &turned.rings[0];
    let wall = turned.figures.hull.as_ref().and_then(|h| h.wall_m).expect("the hull holds");
    let Shape::Vaults { spring_r, rise_m, layout, .. } = part(&turned, "roof") else { panic!("the roof is vaults") };
    let springs = layout.springs_along().expect("the vaults run round the ring");
    let from = |x: f64| round(x - rp.x0, 6);
    assert_eq!(springs.len(), 13, "twelve vaults");
    assert_eq!(
        (from(springs[0]), from(springs[1]), from(springs[2]), from(springs[11]), from(springs[12])),
        (round(wall, 6), 225.0, 447.0, 2445.0, round(2670.0 - wall, 6))
    );
    let VaultLayout::Round { pitch_m, count, .. } = layout else { unreachable!("springs_along said round") };
    assert_eq!((pitch_m, count), (222.0, 11));
    // The edge walls reach in to the gutters where the vaults run round, to the crown where along
    // (the first ring's aft one: its fore one is glass above the grass).
    let wall_top = |p: &ShipPlan| match p.parts.iter().find(|q| q.id == "car0.ring0.aft.edge_wall").expect("an aft wall").shape {
        Shape::Ring { r_in, .. } => r_in,
        _ => panic!("an edge wall is a ring"),
    };
    assert_eq!((wall_top(&turned), wall_top(&along)), (spring_r, spring_r - rise_m));
    let columns = |p: &ShipPlan| match part(p, "roof_columns") {
        Shape::Posts { count_along, count_around, .. } => (count_along, count_around),
        _ => panic!("columns are posts"),
    };
    // Turned, eight columns a block round, 28.5 m apart, clear of every home's berth and gate
    // (gen_rules.ron's roof_column_clear_m, sizing::round_columns).
    assert_eq!(columns(&turned), (11, 512));
    let (a, b) = columns(&along);
    assert_eq!(a * b, 8128, "{a} along, {b} round");
    let roles = |p: &ShipPlan| {
        let mut r: Vec<&str> = p.parts.iter().filter(|q| q.id.starts_with("car0.ring0")).map(|q| q.role).collect();
        r.sort();
        r.dedup();
        r
    };
    assert_eq!(roles(&turned), roles(&along), "both ways from the same members");
    let metres = |s: Shape| match s {
        Shape::Arches { count, spring_r, layout: VaultLayout::Along { .. }, .. } => count as f64 * std::f64::consts::TAU * spring_r,
        Shape::Arches { count, layout: VaultLayout::Round { x0, x1, .. }, .. } => count as f64 * (x1 - x0),
        _ => panic!("arches"),
    };
    // Measured at the gutters (each arch's rise adds the same share either way): the ribs every 2 m
    // either way come within 0.1%. The deep arches stand one a column, and the columns 28.5 m apart
    // turned (512 x 2,669 m) against 21 m along (127 x 14,400 m), so a turned arch carries 1.36
    // times the roof; the roof each way's arches carry, their metres times the space between them,
    // comes within 0.1%.
    let (t, a) = (metres(part(&turned, "roof_ribs")), metres(part(&along, "roof_ribs")));
    assert!((t / a - 1.0).abs() < 0.001, "roof_ribs: {t} m turned, {a} m along");
    let carried = |s: Shape| match s {
        Shape::Arches { pitch_m, .. } => metres(s) * pitch_m,
        _ => panic!("arches"),
    };
    let (t, a) = (carried(part(&turned, "roof_arches")), carried(part(&along, "roof_arches")));
    assert!((t / a - 1.0).abs() < 0.001, "roof_arches: {t} m2 turned, {a} m2 along");
}

/// THE DISC AT THE STERN (master plan 3.22.5, 1.16 and 1.18, 2026-12-20). The steel ship ends in
/// one still disc past its last ring, 4,755 m across (the floor's radius and 55 m), 30 m off it, and
/// its bow is open (the operator: "Also, let's only have one disc. That way one side of the ship is
/// always open with a place to see stars or the planet."). As the rules ship, 1.16's: dry, the disc
/// its steel frame alone, 1.5 t a square metre (0.19 m of S690QL were it one plate, the size it had for 10 t/m2 of
/// water), 60 m deep since 2026-12-24, with no skirt and no collar. 5,515 m long without its mast and the
/// cooling blades on its back, the frame 26 Mt, the spine 14, the ship 0.93 Gt (1.18: 0.72, before question 39's roof). Measured 2026-12-21, when it was 0.91: the
/// hull 455 Mt, its band's end walls up to the gutters included, the floor and soil 305, the roof
/// 101 (question 39's 2 m panes on round bars over deep arches, 1,240 kg a square metre of roof),
/// the air 5. Until question 39 the roof was a judgement of 0.3 t a square metre of floor, 23 Mt,
/// the hull 382 and the ship 0.74 Gt; the hull carries what the roof adds, so it grew as much
/// again. On the ring of 64 blocks (2026-12-23): the hull 474, the floor and soil 310, the roof 103, the frame 27. (Question 39 priced the bigger panes at 0.79 to 0.84 Gt counting the thicker glass
/// alone, rib-view.js; the generator counts the bars and the deep arches as well.)
///
/// With 3.22.5's 10 m of water (the rules' `discs.water_m`, a value a modder may set) the disc's
/// water face is its own part and outward, its frame behind it, with a skirt from the disc back over
/// the last ring and a 120 m collar over the gap between the rings, 2,367 to 2,377 m round the axis:
/// 5,525 m long with the glass front's bow, the disc, skirt and collar 240 Mt and the ship 1.15 Gt.
#[test]
fn ship_gen_the_steel_ship_ends_in_one_disc() {
    let d = data();
    let order = &d.orders.iter().find(|(i, _)| i == "steel_ship").expect("the steel ship's order").1;
    assert_eq!((order.head, order.tail), (Head::Mast, Tail::Disc), "the bow open round its mast, one disc at the stern");
    let ring_of = |p: &ShipPlan, id: &str| match p.parts.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("{id}")).shape {
        Shape::Ring { x0, x1, r_in, r_out } => (x0, x1, r_in, r_out),
        _ => panic!("{id} is a ring"),
    };
    // Nothing stands ahead of the first ring but the mast, which leaves the bow open (mast.rs's tests).
    let no_fore = |p: &ShipPlan| p.parts.iter().filter(|q| q.id.starts_with("fore_disc") || q.id.contains("locomotive")).map(|q| q.id.clone()).collect::<Vec<_>>();
    let reach = d.rules.mast.reach_m(d.rules.structure.roof_panes_m);

    // As shipped: a dry disc, its frame alone.
    let dry = plan(&d, "steel_ship");
    assert!(dry.refusals.is_empty(), "{:?}", dry.refusals);
    assert_eq!(d.rules.discs.water_m, 0.0, "no shield water on the train (master plan 1.16)");
    let wet_parts: Vec<&str> = dry.parts.iter().map(|q| q.id.as_str()).filter(|id| id.ends_with(".disc_water") || id.ends_with(".skirt") || id.starts_with("collar")).collect();
    assert!(wet_parts.is_empty(), "no water, skirt or collar: {wet_parts:?}");
    assert!(no_fore(&dry).is_empty(), "nothing ahead of the first ring: {:?}", no_fore(&dry));
    // The first ring begins the ship behind the mast's 825 m, its glass front bowed out 4.71 m: the bow is open.
    assert!((dry.rings[0].x0 - reach).abs() < 1e-9 && dry.extent().0.abs() < 1e-9, "the mast, then the first ring: {} {}", dry.rings[0].x0, dry.extent().0);
    let (a0, a1, ai, ao) = ring_of(&dry, "stern_disc.disc_frame");
    assert!(ai == 0.0 && (ao - 2377.4).abs() < 1e-9, "the disc's frame, 2,377 m in radius");
    assert!((a1 - a0 - 60.0).abs() < 1e-9, "the disc is 60 m deep, not {} m", a1 - a0);
    assert!((a0 - dry.rings[1].x1 - 30.0).abs() < 1e-9, "30 m past the last ring");
    // Behind it only what stands on its back: the cooling blades reach 435 m off the plate. And out past its
    // rim only the dishes on their masts, 155 m.
    let blades = d.rules.discs.back.iter().find(|f| f.role == "disc_blade").expect("the cooling blades");
    assert_eq!(blades.foot_m, 60.0);
    assert!((dry.extent().1 - a1 - 435.0).abs() < 1e-9, "the blades end the ship: {} m behind the plate", dry.extent().1 - a1);
    assert!((dry.figures.width_m / 2.0 - (2377.4f64 + 155.0).hypot(35.0)).abs() < 1e-6, "to the tips of the dishes: {} m", dry.figures.width_m);
    assert_eq!((dry.figures.length_without_head_m - 435.0).round(), 5515.0, "the glass front's bow, the rings, the 30 m gap and the disc");
    assert_eq!(dry.figures.mass.discs_water_t, 0.0);
    assert_eq!((dry.figures.mass.discs_frame_t / 1e6).round(), 27.0, "the frame: {} t", dry.figures.mass.discs_frame_t);
    let m = &dry.figures.mass;
    assert_eq!(m.discs_back_t, 8.0 * (1_112_500.0 + 400_000.0), "eight tanks of water and eight of liquid air");
    let all = m.hull_t + m.shield_t + m.floor_and_soil_t + m.air_t + m.roof_t + m.discs_water_t + m.discs_frame_t + m.spine_t;
    assert!((all / 1e6 - 933.0).abs() < 4.0, "the ship: {all} t");

    // With 3.22.5's 10 m of water.
    let mut rules = d.rules.clone();
    rules.discs.water_m = 10.0;
    let p = generate("steel_ship", order, &rules, &d.bow);
    let f = &p.figures;
    assert!(p.refusals.is_empty(), "{:?}", p.refusals);
    assert!(no_fore(&p).is_empty(), "still nothing ahead of the first ring: {:?}", no_fore(&p));
    let ring = |id: &str| ring_of(&p, id);
    let (r0, r1) = (&p.rings[0], &p.rings[1]);
    let (af0, af1, _, afo) = ring("stern_disc.disc_frame");
    let (aw0, aw1, awi, awo) = ring("stern_disc.disc_water");
    assert!((afo - 2377.4).abs() < 1e-9 && (awo - 2377.4).abs() < 1e-9 && awi == 0.0, "the disc 2,377 m in radius");
    assert!((af0 - r1.x1 - 30.0).abs() < 1e-9 && (aw0 - af1).abs() < 1e-12 && (aw1 - aw0 - 10.0).abs() < 1e-9 && (aw1 + 435.0 - p.extent().1).abs() < 1e-9, "the disc's water outward, and what stands on its back past that");
    let (s0, s1, si, so) = ring("stern_disc.skirt");
    assert!((s1 - af0).abs() < 1e-9 && (s1 - s0 - 120.0).abs() < 1e-9 && (si - 2367.4).abs() < 1e-9 && (so - 2377.4).abs() < 1e-9, "the skirt back over the last ring");
    let (c0, c1, ci, co) = ring("collar0.collar");
    assert!(((c0 + c1) / 2.0 - (r0.x1 + r1.x0) / 2.0).abs() < 1e-9 && (c1 - c0 - 120.0).abs() < 1e-9 && (ci, co) == (si, so), "the collar over the gap between the rings");
    assert!((f.ship_length_m - (p.rings[1].x1 - p.rings[0].x0) - reach - (aw1 + 435.0 - r1.x1)).abs() < 1e-9, "the mast, the rings, the disc and its blades: {} m", f.ship_length_m);
    assert_eq!((f.length_without_head_m - 435.0).round(), 5525.0, "the disc is no head: it counts in the length");
    let discs = f.mass.discs_water_t + f.mass.discs_frame_t;
    assert_eq!((discs / 1e6).round(), 240.0, "the disc, skirt and collar: {discs} t");
    let all = f.mass.hull_t + f.mass.shield_t + f.mass.floor_and_soil_t + f.mass.air_t + f.mass.roof_t + discs + f.mass.spine_t;
    assert!((all / 1e6 - 1148.0).abs() < 4.0, "the ship: {all} t");
}

/// THE SPINE (master plan 3.22.4, 1.19 and 1.26, 2026-12-23): a train that ends in a disc has one still
/// tube down its axis, 300 m across with a wall of 0.35 m, from its first ring's open end, closed
/// there, to the disc. Nothing of the hub or the bearings stands inside it, and a ring's spokes and
/// lifts have room side by side where they meet its bearing: round the 60 m hub of before, 111
/// spokes 4 m wide had 188 m to share. It weighs about 14 Mt. An order without a disc, or with
/// rings too narrow for it, has none, and its hub stands round the axis as it did.
#[test]
fn ship_gen_one_spine_runs_from_the_open_end_to_the_disc() {
    let d = data();
    let p = plan(&d, "steel_ship");
    let ring = |id: &str| match p.parts.iter().find(|q| q.id == id).unwrap_or_else(|| panic!("{id}")).shape {
        Shape::Ring { x0, x1, r_in, r_out } => (x0, x1, r_in, r_out),
        _ => panic!("{id} is a ring"),
    };
    let (x0, x1, r_in, skin) = ring("spine.spine");
    assert_eq!((x0, x1), (p.rings[0].x0, ring("stern_disc.disc_frame").0), "from the open end to the disc");
    assert!(skin == 150.0 && (skin - r_in - 0.35).abs() < 1e-9, "{r_in} to {skin} m");
    let end = ring("spine.spine_end");
    assert_eq!((end.0, end.2, end.3), (x0, 0.0, r_in), "its fore end is closed");
    let t = p.figures.mass.spine_t;
    assert!((14.0e6..14.6e6).contains(&t), "{t} t");
    for q in p.parts.iter().filter(|q| q.id.contains(".hub") || ["bearing", "spokes", "spoke_lifts"].contains(&q.role)) {
        let (inner, across) = match q.shape {
            Shape::Ring { r_in, .. } => (r_in, 0.0),
            Shape::BarsAround { r_in, count, width_m, .. } => (r_in, count as f64 * width_m),
            _ => panic!("{}", q.id),
        };
        assert!(inner >= skin, "{} reaches {inner} m from the axis, into the spine", q.id);
        assert!(across < 2.0 * std::f64::consts::PI * inner, "{}: {across} m of them side by side, {inner} m out", q.id);
    }
    assert_eq!(ring("car0.hub0.hub_motors_and_data").2, skin, "the hub stands on its skin");

    // No disc, no spine; nor on rings too narrow for it. The hub is then the axis's own.
    let none = |p: &ShipPlan| {
        assert!(!p.parts.iter().any(|q| q.id.starts_with("spine.")) && p.figures.mass.spine_t == 0.0, "{} has a spine", p.order_id);
        let hub = p.parts.iter().find(|q| q.role == "hub_motors_and_data").expect("a hub");
        assert!(matches!(hub.shape, Shape::Ring { r_in: 0.0, .. }), "{}: {:?}", p.order_id, hub.shape);
    };
    none(&plan(&d, "sector_car"));
    none(&plan(&d, "drum1_train"));
    let mut narrow = d.orders.iter().find(|(i, _)| i == "sector_car").expect("the sector car").1.clone();
    narrow.tail = Tail::Disc;
    none(&generate("narrow", &narrow, &d.rules, &d.bow));
}

#[test]
fn ship_gen_spins_match_the_master_plan() {
    // 3.17.1 and 3.20.1: 1.89, 0.95, 0.60 and 0.34 rpm.
    let d = old_cell();
    for (id, rpm) in [("sector_car", 1.89), ("colony_10k", 0.95), ("colony_100k", 0.60), ("colony_1m", 0.34)] {
        assert_eq!(round(plan(&d, id).figures.spin_rpm, 2), rpm, "{id}'s spin");
    }
}

#[test]
fn ship_gen_hull_walls_match_the_master_plan() {
    // 3.19.2 at the 1 km ring (hull at 1,020 m): carbon composite 0.18 t/m2 with a still shield and
    // 0.30 with it on the ring. Steel 4.1 with a still shield; with it on the ring 6.9, the S690QL
    // row of 3.20.3 (3.19.2's 7.0 assumed 350 MPa, half of 700, before the materials scan; noted
    // there 2026-12-17).
    let d = old_cell();
    let r = &d.rules;
    let carbon = r.material("carbon_t700s_composite").unwrap();
    let steel = r.material("steel_s690ql").unwrap();
    let g = r.gravity_m_s2;
    let still = r.loads.air_kpa * 1e3 + r.loads.floor_t_m2 * 1e3 * g;
    let on = still + r.loads.shield_t_m2 * 1e3 * g;
    let t = |m: &HullMaterial, q: f64| hull_wall(r, m, 1020.0, q).wall_t_m2.unwrap();
    assert_eq!(round(t(carbon, still), 2), 0.18);
    assert_eq!(round(t(carbon, on), 2), 0.30);
    assert_eq!(round(t(steel, still), 1), 4.1);
    assert_eq!(round(t(steel, on), 1), 6.9);
    // 3.20.3: carbon at the 1,000,000 drum (hull at 7,785 m), shield on: 1.6 m, 2.5 t/m2; at the
    // 100,000 drum (2,485 m): 48 cm, 0.7 t/m2.
    let big = drum(&d, RingSize::HomesPerRing(500000), "carbon_t700s_composite");
    let h = big.figures.hull.as_ref().unwrap();
    assert_eq!(round(h.wall_m.unwrap(), 1), 1.6);
    assert_eq!(round(h.wall_t_m2.unwrap(), 1), 2.5);
    let mid = drum(&d, RingSize::HomesPerRing(50000), "carbon_t700s_composite");
    let h = mid.figures.hull.as_ref().unwrap();
    assert_eq!(round(h.wall_m.unwrap() * 100.0, 0), 48.0);
    assert_eq!(round(h.wall_t_m2.unwrap(), 1), 0.7);
}

#[test]
fn ship_gen_refuses_steel_at_the_million_size_with_its_reason() {
    // 3.20.3: S690QL "cannot hold itself" at 7.8 km; it holds only itself up to 4.6 km. The plan
    // says so and keeps the ship drawn, never swapping the material.
    let d = old_cell();
    let p = drum(&d, RingSize::HomesPerRing(500000), "steel_s690ql");
    let refusal = p.refusals.iter().find_map(|r| match r {
        Refusal::HullCannotHoldItself { material, own_mpa, working_mpa, widest_m } => Some((material.clone(), *own_mpa, *working_mpa, *widest_m)),
        _ => None,
    });
    let (material, own, working, widest) = refusal.expect("steel at 7,785 m is refused");
    assert_eq!(material, "steel_s690ql");
    assert_eq!(own.round(), 599.0, "steel's own stress at 7.8 km (3.20.3: 599 MPa)");
    assert_eq!(working, 355.0);
    assert_eq!(round(widest / 1000.0, 1), 4.6);
    assert_eq!(p.figures.hull.as_ref().unwrap().material, "steel_s690ql", "the material is never swapped");
    assert!(!p.parts.is_empty(), "the refused ship is still drawn");
    // The shipped 1,000,000 order's carbon hull is not refused.
    assert!(plan(&d, "colony_1m").refusals.is_empty());
}

/// More pairs of rows than a ring of its radius spins steadily with are refused with both numbers, and the ship is drawn with the most it can
/// have; the steel ship's own 36 are within it.
#[test]
fn ship_gen_refuses_more_rows_than_spin_steadily() {
    let d = data();
    let (id, order) = d.orders.iter().find(|(id, _)| id == "steel_ship").expect("the steel ship's order");
    let RingSize::RadiusAndRows { radius_m, row_pairs } = order.size else { panic!("the steel ship says its radius and rows") };
    let fit = sizing::row_pairs_that_fit(&d.rules, radius_m);
    assert!(row_pairs <= fit, "{row_pairs} pairs, and {fit} spin steadily");
    let with = |row_pairs: u64| generate(id, &Order { size: RingSize::RadiusAndRows { radius_m, row_pairs }, ..order.clone() }, &d.rules, &d.bow);
    let (most, over) = (with(fit), with(fit + 3));
    // Another length may stop another part: the roof's ribs are sized for the ship's own rows.
    let rows = |p: &ShipPlan| p.refusals.iter().filter(|r| matches!(r, Refusal::TooManyRowPairs { .. })).cloned().collect::<Vec<_>>();
    assert!(rows(&most).is_empty(), "{:?}", most.refusals);
    assert_eq!(rows(&over), [Refusal::TooManyRowPairs { asked: fit + 3, fit }]);
    assert_eq!(over.rings[0].grid.length_m, most.rings[0].grid.length_m, "it is drawn with the most");
}

#[test]
fn ship_gen_rib_and_stringer_spacing_at_drum_1() {
    // ship-generator.md 4.2: a hoop rib every 48 m along the ring (two 21 m rows and a 6 m path)
    // and a stringer every 142.8 m round it (four 34 m cells and a 6.8 m path) at Drum 1.
    let d = old_cell();
    let p = plan(&d, "sector_car");
    let grid = &p.rings[0].grid;
    assert_eq!(grid.pair_pitch_m, 48.0);
    assert_eq!(round(grid.block_pitch_m, 1), 142.8);
    assert_eq!(round(grid.path_around_m, 1), 6.8);
    assert_eq!(grid.blocks, 11);
    let ribs = p.parts.iter().find(|q| q.id == "car0.ring0.hoop_ribs").expect("the sector ring has hoop ribs");
    match ribs.shape {
        Shape::RingsAlong { pitch_m, count, .. } => {
            assert_eq!(pitch_m, 48.0);
            assert_eq!(count, grid.pairs + 1, "a rib under every round path");
        }
        ref other => panic!("hoop ribs are rings along the axis, not {other:?}"),
    }
    let stringers = p.parts.iter().find(|q| q.id == "car0.ring0.stringers").expect("the sector ring has stringers");
    match stringers.shape {
        Shape::BarsAround { count, .. } => assert_eq!(count, 11, "a stringer under every cross path"),
        ref other => panic!("stringers are bars round the axis, not {other:?}"),
    }
}

#[test]
fn ship_gen_lengths_match_the_design_table() {
    // ship-generator.md section 3's table: 660, 1,980, 2,480, 5,996 and 18,716 m without their
    // heads, with rings 1.2 radii long. Since master plan 1.13 a ring is its whole row pairs and a
    // path, so on that table's cell they are 648, 1,944, 2,396, 5,948 and 18,716 m (the sector ring
    // 294 m, the 1 km ring 1,158 m, the 2,465 m ring 2,934 m; the 7,765 m ring's 9,318 m is whole
    // pairs already).
    let d = old_cell();
    for (id, len) in [("sector_car", 648.0), ("drum1_train", 1944.0), ("colony_10k", 2396.0), ("colony_100k", 5948.0), ("colony_1m", 18716.0)] {
        let p = plan(&d, id);
        assert_eq!(round(p.figures.length_without_head_m, 3), len, "{id}'s length without its head");
        assert!(p.figures.ship_length_m >= p.figures.length_without_head_m);
    }
    // 3.20.1: the pairs are 2.04, 4.97 and 15.57 km across at the hull.
    for (id, across) in [("colony_10k", 2.04), ("colony_100k", 4.97), ("colony_1m", 15.57)] {
        let p = plan(&d, id);
        assert_eq!(round(2.0 * p.figures.hull_radius_m / 1000.0, 2), across, "{id} across at the hull");
    }
}

#[test]
fn ship_gen_drum_figures_match_the_master_plans_three_sizes() {
    // 3.20.1, every colony size as a drum with its shield on the ring. Its air a person, 565 and
    // 1,290 t, counts rings 1.2 radii long; since master plan 1.13 a ring is its whole row pairs
    // (1,158 m and 2,934 m), so 545 and 1,280 t. The rest stands.
    let d = old_cell();
    let sizes = [
        (RingSize::Radius(1000.0), "steel_s690ql", 94.0, 545.0, 1.8, 0.37, 0.88, 5.5),
        (RingSize::HomesPerRing(50000), "carbon_t700s_composite", 86.0, 1280.0, 4.2, 2.3, 5.6, 34.0),
        (RingSize::HomesPerRing(500000), "carbon_t700s_composite", 63.0, 3460.0, 12.9, 23.0, 55.6, 345.0),
    ];
    for (size, mat, axis_pct, air_pp, months, gw, food_gw, rad_km2) in sizes {
        let f = drum(&d, size, mat).figures;
        assert_eq!((f.air_at_axis.unwrap() * 100.0).round(), axis_pct, "{size:?} air at the axis");
        let air = f.air_t_per_person;
        let air = if air > 1000.0 { (air / 10.0).round() * 10.0 } else { (air / 5.0).round() * 5.0 };
        assert_eq!(air, air_pp, "{size:?} air a person");
        assert_eq!(round(f.spin_up_months, 1), months, "{size:?} spin-up");
        let near = f.power.near_star_all_on_mw / 1000.0;
        assert_eq!(if near < 1.0 { round(near, 2) } else if near < 10.0 { round(near, 1) } else { near.round() }, gw, "{size:?} power near the star");
        let food = f.power.food_under_lamps_mw / 1000.0;
        assert_eq!(if food < 1.0 { round(food, 2) } else { round(food, 1) }, food_gw, "{size:?} food under lamps");
        let rad = f.radiator_m2 / 1e6;
        assert_eq!(if rad < 10.0 { round(rad, 1) } else { rad.round() }, rad_km2, "{size:?} radiators");
    }
}

/// THE STEEL SHIP'S POWER IS THE PLAN'S (1.24, 2026-12-23): every machine on at once takes 1,323 MW and an
/// ordinary day 176, which its reactors, one for every 500 homes, were worked out from.
#[test]
fn ship_gen_steel_ship_power_is_the_reactor_sections() {
    let d = data();
    let p = plan(&d, "steel_ship").figures.power;
    assert!((p.near_star_all_on_mw - 1323.0).abs() < 1323.0 * 0.01, "all on {} MW", p.near_star_all_on_mw);
    assert!((p.near_star_average_mw - 176.2).abs() < 176.2 * 0.01, "an ordinary day {} MW", p.near_star_average_mw);
}

#[test]
fn ship_gen_band_figures_match_the_glass_roof_section() {
    // 3.21.7, one ring of the 1,000,000 module under the greenhouse roof: 0.031 billion t of air,
    // 61 t a person; 2.18 m2 of skin to shield a m2 of floor; the hull's hoop load 255 kPa with the
    // shield on the ring and 43 kPa with a still shield. 3.21.3: the roof is 1.16 m2 a m2 of floor.
    // (3.21.7 counts the roof 0.3 t a square metre of floor; since question 39 the generator's is
    // 2 m panes on round bars over deep arches, 1,240 kg a square metre of roof, so the hull carries
    // 11 kPa more: 266 and 55 kPa.)
    // (3.21.7's 989 km2 counts the wall at the floor's radius and the edge walls 66 m high; the
    // generator puts the wall at the hull's and the edge walls from the crown to the hull, 993 km2,
    // the same 2.18 a m2 of floor.)
    let d = old_cell();
    let p = plan(&d, "colony_1m");
    let f = &p.figures;
    assert_eq!(round(f.mass.air_t / 2.0 / 1e9, 3), 0.031);
    assert_eq!(f.air_t_per_person.round(), 61.0);
    assert_eq!((f.hull.as_ref().unwrap().load_kpa).round(), 266.0);
    let shield_m2 = f.mass.shield_t / 2.0 / d.rules.loads.shield_t_m2;
    assert_eq!(round(shield_m2 / f.floor_m2, 2), 2.18);
    let mut still = colony("colony_1m").expect("colony_1m");
    still.shield = Shield::StillShell;
    let s = generate("still", &still, &d.rules, &d.bow);
    assert_eq!((s.figures.hull.as_ref().unwrap().load_kpa).round(), 55.0);
    let (arc, mean) = sizing::vault_geometry(142.8, 36.0);
    assert_eq!(round(arc, 2), 1.16);
    assert_eq!(mean.round(), 25.0);
}

#[test]
fn ship_gen_locomotive_from_the_space_program() {
    // 3.19.3 for 15,882 people: the bays and halls 50,400 m2 bare; 795 parking spots, 159,000 m2.
    // The space program counts its allowances only on the rows it marks `net` (its own rule, as
    // scripts/space-program.js reads it): of the bow's rows only the bridge is net, every bay's area
    // already holds its clearances and aprons. So the bays come to about 50,800 m2 and the parking
    // stays 159,000, and the locomotive 200 m across holds about 9.5 decks, about 143 m long.
    // (3.19.3's 77,600, 244,900 and 220 m put the allowances on every row; corrected there
    // 2026-12-17, with colony-locomotive.js.)
    let d = old_cell();
    let p = plan(&d, "colony_10k");
    let l = p.figures.locomotive.as_ref().expect("the 10,000 module has a locomotive");
    assert_eq!(l.people, 15882);
    assert_eq!((l.bays_gross_m2 / 100.0).round() * 100.0, 50800.0);
    assert_eq!(l.craft, 795);
    assert_eq!(l.parking_gross_m2, 159000.0);
    assert_eq!(l.length_m.round(), 143.0);
}

#[test]
fn ship_gen_plans_stay_small_whatever_the_size() {
    // ship-generator.md 4: grids are rules, not lists, so the 1,000,000 module's plan stays at a few
    // hundred parts at most, and exactly as many as the 100,000 module's (same shape, same head).
    let d = data();
    let big = plan(&d, "colony_1m");
    let mid = plan(&d, "colony_100k");
    assert!(big.parts.len() < 300, "the 1,000,000 module's plan has {} parts", big.parts.len());
    assert_eq!(big.parts.len(), mid.parts.len());
    let sector = plan(&d, "sector_car");
    let train = plan(&d, "drum1_train");
    assert_eq!(train.parts.len(), 3 * sector.parts.len(), "three cars, three times the parts");
}

#[test]
fn ship_gen_makes_any_plan_inside_its_budget() {
    // ship-generator.md 8: under 25 ms for any order on one core (the best of five runs, so a busy
    // machine does not fail it). It was 10 until 2026-12-24; the ring of 64 paths with its towns, its bands
    // and the disc's back took 13 to 14 on two busy machines, once for a game or a server that starts.
    let d = data();
    for (id, o) in &d.orders {
        let best = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                let p = generate(id, o, &d.rules, &d.bow);
                std::hint::black_box(&p);
                t.elapsed()
            })
            .min()
            .unwrap();
        eprintln!("{id}: {:.2} ms", best.as_secs_f64() * 1e3);
        assert!(best.as_secs_f64() < 0.025, "{id} took {:.2} ms", best.as_secs_f64() * 1e3);
    }
}

#[test]
fn ship_gen_cells_start_half_a_cross_path_round_from_the_lowest_point() {
    // Column 0 starts half a cross path round, a block's cells follow one another 34 m apart, and
    // the next block's first cell starts a whole cross path past the last one's end; the last cell
    // round ends half a cross path short of the lowest point, coming the other way. The first path is a town centre's,
    // wider than the next, and all of them and the cells go round once.
    let d = data();
    let grid = RingGrid::new(&d.rules, 7797.0, 9357.0);
    let g = &d.rules.grid;
    let per = g.block_cells as u64;
    assert!((grid.cell_s(0) - grid.town_path_m / 2.0).abs() < 1e-9);
    assert!((grid.cell_s(1) - grid.cell_s(0) - g.cell_around_m).abs() < 1e-9);
    assert!((grid.cell_s(per) - (grid.cell_s(per - 1) + g.cell_around_m + grid.path_at(1).1)).abs() < 1e-9);
    let paths: f64 = (0..grid.blocks).map(|k| grid.path_at(k).1).sum();
    let circumference = 2.0 * std::f64::consts::PI * 7797.0;
    let last_end = grid.cell_s(grid.cells_around - 1) + g.cell_around_m;
    assert!((circumference - last_end - grid.town_path_m / 2.0).abs() < 1e-6, "the last cell ends {} m short", circumference - last_end);
    assert!((circumference - paths - grid.cells_around as f64 * g.cell_around_m).abs() < 1e-6, "{paths} m of cross paths");
}

#[test]
fn ship_gen_shared_cells_number_exactly_what_the_grid_keeps() {
    // Every ring has exactly cells - homes shared cells, and each kind of shared cell appears.
    let d = old_cell();
    let grid = RingGrid::new(&d.rules, 250.0, 300.0);
    let mut shared = 0;
    let mut seen = vec![0u32; d.rules.shared_cells.len()];
    for row in 0..grid.rows {
        for col in 0..grid.cells_around {
            if let Some(k) = grid.cell_kind(&d.rules, row, col).shared() {
                shared += 1;
                seen[k] += 1;
            }
        }
    }
    assert_eq!(shared, grid.shared);
    assert_eq!(grid.shared, 528 - 496);
    assert!(seen.iter().all(|&n| n > 0), "every kind of shared cell appears: {seen:?}");
}

/// THE PASTURE BELT (ship-animals.md section 3, rung 3, 2026-12-23). The steel ship's last pair of rows is
/// grass right round: every home, park and commons of them, and nothing else on the ring changes. The stairs, ramps
/// and air shafts in it stay, so no hall loses its way out. The ring's counts are what its cells hold. A ring
/// under the section's radius has none, and two sections lie side by side from the disc's end.
#[test]
fn ship_gen_the_belt_is_grass_and_moves_no_other_cell() {
    let mut d = data();
    let g = plan(&d, "steel_ship").rings[0].grid.clone();
    // The town centres' cells are nobody's here, as if none stood, and no row is kept.
    d.rules.centres = Default::default();
    d.rules.kept_rows.clear();
    let g = RingGrid::new(&d.rules, g.radius_m, g.length_m);
    let mut without = d.rules.clone();
    without.sections.clear();
    let before = RingGrid::new(&without, g.radius_m, g.length_m);
    assert_eq!((before.homes, before.grass), (17_326, 0));
    let keeps = |k: usize| ["stair", "ramp", "shaft"].contains(&d.rules.shared_cells[k].id.as_str());
    let (mut homes, mut shared, mut grass) = (0, 0, 0);
    for ((cell, now), (_, was)) in g.cell_kinds(&d.rules).into_iter().zip(before.cell_kinds(&without)) {
        assert_eq!(now, g.cell_kind(&d.rules, cell.0, cell.1), "{cell:?} alone and among them all");
        match now {
            CellKind::Home => homes += 1,
            CellKind::Shared(_) => shared += 1,
            CellKind::Grass(_) => grass += 1,
            CellKind::Centre(_) | CellKind::Kept(_) => panic!("{cell:?} is {now:?}"),
        }
        let stays = cell.0 < 70 || was.shared().is_some_and(keeps);
        assert_eq!(now, if stays { was } else { CellKind::Grass(0) }, "{cell:?} was {was:?}");
    }
    assert_eq!((homes, shared, grass), (g.homes, g.shared, g.grass));
    assert_eq!((g.plots, g.cells - g.plots), (before.homes, before.shared), "the deck's own counts stay");
    let took = g.gives_way(&d.rules, 0);
    assert_eq!((took.homes + took.shared, before.homes - took.homes), (g.grass, g.homes));
    println!("{} homes and {} parks and commons are grass; {} homes stay", took.homes, took.shared, g.homes);
    assert_eq!((took.homes, took.shared), (485, 19), "ship-animals.md section 3");
    for r in [250.0, 1000.0, 2260.0] {
        let small = RingGrid::new(&d.rules, r, ring_length(&d.rules, r, None));
        assert_eq!((small.grass, small.homes), (0, small.plots), "a ring of {r} m keeps its homes");
    }
    let mut two = d.rules.clone();
    two.sections.push(GrassSection { id: "second".into(), row_pairs: 2, ..two.sections[0].clone() });
    assert_eq!((g.section_rows(&two, 0), g.section_rows(&two, 1)), (70..72, 66..70));
    let err = GrassSection::from_ron("(sections: [(id: \"a\", from_radius_m: 0.0, row_pairs: 1, keeps: [\"barn\"], herds: [(id: \"b\")])])", &d.rules.shared_cells);
    assert!(err.as_ref().is_err_and(|e| e.contains("keeps 'barn'")), "{err:?}");
}

/// THE ROWS WITHOUT HOMES (master plan 1.30, 2026-12-24). On the steel ship the two rows at the fore end and the aft row of the
/// middle pair are meadow: the first two without a single shared cell, whose share stands on the other rows; the middle one with
/// its commons, parks, stairs and shafts, its ramps in the row behind it, and the town centres. No kind has fewer cells for it. A
/// longer or a shorter ring keeps the same ones, counted from its own end and its own middle, and a small ring none.
#[test]
fn ship_gen_three_rows_hold_no_homes() {
    let d = data();
    let g = plan(&d, "steel_ship").rings[0].grid.clone();
    assert_eq!(g.kept_rows, [(0, 0), (1, 1), (35, 2)]);
    assert_eq!(d.rules.kept_rows.iter().map(|k| k.id.as_str()).collect::<Vec<_>>(), ["race_track", "sea", "stream"]);
    let kinds = g.cell_kinds(&d.rules);
    let in_row = |row: u64| kinds.iter().filter(move |((r, _), _)| *r == row).map(|(_, k)| *k);
    assert!(in_row(0).all(|k| k == CellKind::Kept(0)) && in_row(1).all(|k| k == CellKind::Kept(1)), "the first two rows are bare from end to end");
    let named = |k: CellKind| k.shared().map(|k| d.rules.shared_cells[k].id.as_str());
    let mut along = std::collections::BTreeMap::<&str, u32>::new();
    for k in in_row(35) {
        assert!(!matches!(k, CellKind::Home | CellKind::Grass(_)), "{k:?} in the stream's row");
        if let Some(name) = named(k) {
            assert_ne!(name, "ramp", "a ramp stands in the stream");
            *along.entry(name).or_default() += 1;
        }
    }
    assert_eq!(in_row(35).filter(|k| matches!(k, CellKind::Centre(_))).count(), 8, "the stream runs through every town centre");
    // What the row lets nobody have stands behind it, and no kind numbers fewer than on a ring whose every row is open, but for
    // what the town centres and the belt take.
    let count = |rules: &GenRules| -> Vec<u64> {
        let mut bare = rules.clone();
        (bare.centres, bare.sections) = Default::default();
        let g = RingGrid::new(&bare, g.radius_m, g.length_m);
        let mut out = vec![0; bare.shared_cells.len()];
        g.cell_kinds(&bare).into_iter().filter_map(|(_, k)| k.shared()).for_each(|k| out[k] += 1);
        assert_eq!(out.iter().sum::<u64>(), g.shared);
        assert_eq!(g.homes + g.shared + g.kept, g.cells);
        out
    };
    let mut open = d.rules.clone();
    open.kept_rows.clear();
    assert_eq!(count(&d.rules), count(&open), "each kind numbers what it did");
    let tally = |want: fn(&CellKind) -> bool| kinds.iter().filter(|(_, k)| want(k)).count() as u64;
    let held = [tally(|k| *k == CellKind::Home), tally(|k| k.shared().is_some()), tally(|k| k.grass().is_some()), tally(|k| matches!(k, CellKind::Centre(_))), tally(|k| matches!(k, CellKind::Kept(_)))];
    assert_eq!(held, [g.homes, g.shared, g.grass, g.centre, g.kept], "the ring's counts are what its cells hold");
    println!("{} homes a ring; the stream's row keeps {along:?}", g.homes);
    for (r, pairs, want) in [(2322.4, 20, vec![0, 1, 19]), (3000.0, 41, vec![0, 1, 41]), (2300.0, 36, vec![])] {
        let g = RingGrid::new(&d.rules, r, ring_length(&d.rules, r, Some(pairs)));
        assert_eq!(g.kept_rows.iter().map(|k| k.0).collect::<Vec<_>>(), want, "{pairs} pairs on {r} m");
    }
}

/// THE TRAMS AND THEIR STAIRS (home-grid.md 12.6, 2026-12-22). On the steel ship: 16 lines, one
/// under every fourth cross path, each stopping under ten row pairs, and over every stop a public
/// stair, in the last plots before the line's path. Every other kind's cells stand where the even
/// spread puts them, and every kind numbers what it did. Where a stair leaves for a stop there is a home,
/// or grass if it stood in the herds' rows.
#[test]
fn ship_gen_a_public_stair_stands_over_every_tram_stop() {
    let d = data();
    let p = plan(&d, "steel_ship");
    let g = &p.rings[0].grid;
    let stair = d.rules.shared_cells.iter().position(|c| c.at_tram_stops).expect("a kind stands at the stops");
    assert_eq!(d.rules.shared_cells[stair].id, "stair");
    assert_eq!((g.blocks, g.tram_lines(&d.rules), g.mid_pair()), (64, 16, 17));
    let line = p.parts.iter().find(|q| q.role == "tram_lines").expect("the tram's lines are a part");
    let Shape::BarsAround { count, width_m, .. } = line.shape else { panic!("the lines are bars round") };
    assert_eq!((count, width_m), (16, 5.9));
    assert!(width_m < g.path_around_m, "a line fits under its cross path, {} m wide", g.path_around_m);
    let stops = g.stop_cells(&d.rules);
    let pairs: std::collections::BTreeSet<u64> = stops.iter().map(|&(row, _)| row / 2).collect();
    assert_eq!(pairs.into_iter().collect::<Vec<_>>(), [1, 5, 9, 13, 17, 18, 22, 26, 30, 34], "pairs 0 and +1 and every fourth outward");
    assert_eq!(stops.iter().collect::<std::collections::HashSet<_>>().len(), 160, "a cell of its own for each stop");
    for &(row, col) in &stops {
        assert_eq!(g.cell_kind(&d.rules, row, col), CellKind::Shared(stair), "a stair over the stop at row {row}, column {col}");
        assert_eq!((col / 4 + 1) % 4, 0, "column {col} is in the block before a line's path");
        assert!(col % 4 >= 2, "column {col} is one of the two plots nearest the path");
    }
    // Without the stops: the even spread, before any town centre or kept row takes its cells.
    let mut rules = d.rules.clone();
    rules.centres = Default::default();
    rules.kept_rows.clear();
    let g = &RingGrid::new(&rules, g.radius_m, g.length_m);
    let mut even = rules.clone();
    even.shared_cells[stair].at_tram_stops = false;
    let (mut now, mut before) = (vec![0u64; d.rules.shared_cells.len()], vec![0u64; d.rules.shared_cells.len()]);
    for row in 0..g.rows {
        for col in 0..g.cells_around {
            let (a, b) = (g.cell_kind(&rules, row, col), g.cell_kind(&even, row, col));
            if let Some(k) = a.shared() { now[k] += 1; }
            if let Some(k) = b.shared() { before[k] += 1; }
            if a != b {
                let is_stair = |k: CellKind| k == CellKind::Shared(stair);
                assert!(is_stair(a) != is_stair(b) && [a, b].iter().all(|k| is_stair(*k) || k.shared().is_none()), "row {row}, column {col} was {b:?} and is {a:?}: only stairs change places, with homes and grass");
            }
        }
    }
    assert_eq!(now, before, "each kind numbers what it did");
    assert_eq!(now.iter().sum::<u64>(), g.shared);
    assert!(now[stair] > 160, "a few stairs stay spread: {}", now[stair]);
}

/// THE UNDERSIDE'S WAYS FIT TOGETHER (home-grid.md 12.5 to 12.9, 2026-12-22). On each ring of the
/// steel ship: a fire wall inside each edge of all 36 strips between the 37 hangar halls, leaving
/// room for two 8 m pods back to back; one road in every hall; the round tram line in the hall
/// under Street 19, the middle one, clear of its road; and a lane under every cross path without a
/// tram, 24 aft and 24 fore, turn about, each no wider than its path. The hall roads' limit keeps a
/// driver's weight within 10% either way round the ring.
#[test]
fn ship_gen_the_undersides_ways_fit_together() {
    let d = data();
    let p = plan(&d, "steel_ship");
    let w = &d.rules.ways;
    let road = w.kinds.get("hall_road").expect("the road in every hall");
    for rp in &p.rings {
        let g = &rp.grid;
        // Each run of rings of a role on this ring, from the ring's own fore end.
        let runs = |role: &str| -> Vec<(f64, f64)> {
            let mut out: Vec<(f64, f64)> = Vec::new();
            for q in p.parts.iter().filter(|q| q.role == role && q.id.starts_with(&format!("{}.", rp.id))) {
                let Shape::RingsAlong { x0, pitch_m, count, width_m, r_out, .. } = q.shape else { panic!("{} are rings", q.id) };
                let under_m = if role == "round_line" { d.rules.ways.ring.hung_m } else { d.rules.stack.deck_m + d.rules.stack.underside_m };
                assert!((r_out - (rp.radius_m + under_m)).abs() < 1e-9, "{} stands on the underside's floor, or hangs over it", q.id);
                out.extend((0..count).map(|k| (x0 + k as f64 * pitch_m - rp.x0, x0 + k as f64 * pitch_m + width_m - rp.x0)));
            }
            out.sort_by(|a, b| a.0.total_cmp(&b.0));
            out
        };
        let near = |a: f64, b: f64| (a - b).abs() < 1e-6;
        let (halls, strips) = (g.underside_bands(d.rules.stack.hangar_m, true), g.underside_bands(d.rules.stack.hangar_m, false));
        assert_eq!((halls.len(), strips.len()), (37, 36));
        let walls = runs("fire_walls");
        assert_eq!(walls.len(), 72);
        for (s, w) in strips.iter().zip(walls.chunks(2)) {
            assert!(near(w[0].0, s.0) && near(w[1].1, s.1), "the strip {s:?} is walled at {w:?}");
            assert!(w[1].0 - w[0].1 >= 16.0, "two pods fit between {w:?}");
        }
        let roads = runs("hall_roads");
        assert_eq!(roads.len(), 37);
        for (h, r) in halls.iter().zip(&roads) {
            assert!(r.0 >= h.0 - 1e-6 && r.1 <= h.1 + 1e-6 && near(r.1 - r.0, road.wide_m()), "the hall {h:?} has the road {r:?}");
        }
        let line = runs("round_line");
        assert_eq!(line.len(), 1);
        let street_19 = g.round_path_x(18) + g.round_path_m / 2.0;
        assert!(near((halls[18].0 + halls[18].1) / 2.0, street_19), "hall 19 is under Street 19");
        assert!(line[0].0 >= halls[18].0 - 1e-6 && line[0].1 <= roads[18].0, "the round line {line:?} in {:?}, clear of the road {:?}", halls[18], roads[18]);
        assert!(near(halls[18].1 - line[0].1, 41.0), "41 m of the hall are left");
        // The lanes.
        let mut lanes: Vec<(u64, bool)> = Vec::new();
        for q in p.parts.iter().filter(|q| q.role == "axis_lanes" && q.id.starts_with(&format!("{}.", rp.id))) {
            let Shape::UnderPaths { width_m, of, paths, .. } = &q.shape else { panic!("{} lie under cross paths", q.id) };
            assert_eq!(*of, g.blocks);
            assert!(*width_m <= g.path_around_m, "a lane and its footway, {width_m} m, fit under a path {} m wide", g.path_around_m);
            lanes.extend(paths.iter().map(|&k| (k, q.id.contains(".aftward."))));
        }
        lanes.sort();
        assert_eq!(lanes.len() as u64 + g.tram_lines(&d.rules), g.blocks, "each cross path has a tram or a lane under it");
        let every = g.blocks / g.tram_lines(&d.rules);
        assert!(lanes.iter().all(|l| l.0 % every != 0), "no lane under a tram's path");
        assert!((0..lanes.len()).all(|i| lanes[i].1 != lanes[(i + 1) % lanes.len()].1), "each lane runs the other way from its neighbours: {lanes:?}");
        // Driving round the ring at the limit, with the spin and against it.
        let rim = (d.rules.gravity_m_s2 * rp.radius_m).sqrt();
        let weight = |kmh: f64| ((rim + kmh / 3.6) / rim).powi(2) - 1.0;
        assert!(weight(road.speed_kmh) <= 0.10 && weight(-road.speed_kmh) >= -0.10, "{} and {}", weight(road.speed_kmh), weight(-road.speed_kmh));
    }
    // A ring without trams has none of it.
    let small = plan(&d, "sector_car");
    let ways = ["fire_walls", "hall_roads", "round_line", "axis_lanes", "edge_wall_lifts"];
    assert!(!small.parts.iter().any(|q| ways.contains(&q.role)), "the sector car's underside is a hall and strips alone");
}

/// THE EDGE WALL'S LIFTS (home-grid.md 12.7, 2026-12-22): at the end where each ring meets the hub,
/// and no other, one lift beside the foot of every lift to the axis, clear of it and under a metre
/// off, from the underside's floor to where that lift starts; against the edge wall's inside, within
/// the 6 m end street, with room to pass.
#[test]
fn ship_gen_a_lift_climbs_the_edge_wall_to_each_lift_to_the_axis() {
    let d = data();
    let p = plan(&d, "steel_ship");
    let s = &d.rules.structure;
    for (ring, end) in [(0, "aft"), (1, "fore")] {
        let rp = &p.rings[ring];
        let part = |role: &str| {
            let here: Vec<&Part> = p.parts.iter().filter(|q| q.role == role && p.ring_of(&q.id) == Some(ring)).collect();
            assert_eq!(here.iter().map(|q| q.id.as_str()).collect::<Vec<_>>(), [format!("{}.{end}.{role}", rp.id)]);
            here[0].shape.clone()
        };
        let Shape::BarsAround { count, r_out: foot, .. } = part("spoke_lifts") else { panic!("lifts to the axis are bars") };
        let Shape::Posts { x0, count_along, count_around, phase, width_m, r_in, r_out, .. } = part("edge_wall_lifts") else { panic!("the wall's lifts are posts") };
        assert_eq!((count_along, count_around, r_in), (1, count, foot), "one beside each, up to its foot");
        assert!((r_out - (rp.radius_m + d.rules.stack.deck_m + d.rules.stack.underside_m)).abs() < 1e-9, "from the underside's floor");
        let gap = phase * foot - (s.spoke_lift_width_m + width_m) / 2.0;
        assert!(gap > 0.0 && gap < 1.0, "{gap} m between the two shafts");
        let Shape::Ring { x0: w0, x1: w1, .. } = p.parts.iter().find(|q| q.id == format!("{}.{end}.edge_wall", rp.id)).expect("the wall").shape else { panic!("a wall is a ring") };
        // How far the shaft reaches in from the wall, and what is left of the end street.
        let (from, to) = if end == "aft" { (w0 - (x0 + width_m / 2.0), w0 - (x0 - width_m / 2.0)) } else { (x0 - width_m / 2.0 - w1, x0 + width_m / 2.0 - w1) };
        let street = rp.grid.row_x(&d.rules, 0) - (w1 - w0);
        assert!(from.abs() < 1e-9 && street - to >= 1.5, "the shaft stands {from} to {to} m off the wall in a street of {street} m");
    }
}

/// A ring whose blocks three does not divide keeps its lines evenly round, under cross paths; a
/// ring with more stops than stairs gives every line its middle stops first; a small ring has none.
#[test]
fn ship_gen_trams_fit_any_ring() {
    let d = data();
    let lines = |r: f64| {
        let g = RingGrid::new(&d.rules, r, ring_length(&d.rules, r, None));
        (g.blocks, g.tram_lines(&d.rules), g.stop_cells(&d.rules), g)
    };
    let (_, none, stops, _) = lines(500.0);
    assert_eq!((none, stops.len()), (0, 0), "a ring under trams.from_radius_m has no tram");
    let mut short = false;
    for r in [1000.0, 1050.0, 1100.0, 1500.0, 2286.0] {
        let (blocks, lines, stops, g) = lines(r);
        assert!(lines > 0 && blocks % lines == 0 && blocks / lines <= 3, "{r} m: {lines} lines under {blocks} cross paths");
        let share = g.shared * d.rules.shared_cells.iter().find(|c| c.at_tram_stops).unwrap().weight as u64 / 10;
        assert!(stops.len() as u64 <= share + 2, "{r} m: {} stops, {share} stairs", stops.len());
        // Every line has its middle stop.
        let middle = stops.iter().filter(|&&(row, _)| row == g.mid_pair() * 2).count() as u64;
        assert_eq!(middle, lines, "{r} m: a stair over every line's middle stop");
        short |= (stops.len() as u64) < lines * g.pairs.div_ceil(4);
    }
    assert!(short, "one of these rings has more stops than stairs");
}

#[test]
fn ship_gen_every_part_names_a_zone_kind_and_every_word_exists() {
    // Every part's kind is a row of zone_kinds.ron, and every word the lineup shows (orders, kinds,
    // materials, parts, shared cells) is a key of en.json (the ELI5 mandate: one word source).
    let d = data();
    let en: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(data_dir().join("i18n/en.json")).expect("en.json is in the repo"),
    )
    .expect("en.json parses");
    let has = |key: &str| key.split('.').try_fold(&en, |v, k| v.get(k)).map(|v| v.is_string()).unwrap_or(false);
    let mut missing = Vec::new();
    for k in &d.kinds.kinds {
        for key in [&k.name_key, &k.covers_key] {
            if !has(key) {
                missing.push(key.clone());
            }
        }
    }
    for m in &d.rules.hull_materials {
        if !has(&m.name_key) {
            missing.push(m.name_key.clone());
        }
    }
    for c in &d.rules.shared_cells {
        let key = format!("ship_gen.shared.{}", c.id);
        if !has(&key) {
            missing.push(key);
        }
        assert!(d.kinds.get(&c.zone).is_some(), "shared cell {} paints zone kind {} that zone_kinds.ron lacks", c.id, c.zone);
    }
    for s in &d.rules.sections {
        let key = format!("ship_gen.sections.{}", s.id);
        if !has(&key) {
            missing.push(key);
        }
    }
    for k in &d.rules.kept_rows {
        let key = format!("ship_gen.kept.{}", k.id);
        if !has(&key) {
            missing.push(key);
        }
    }
    for p in d.plans() {
        if !has(&p.name_key) {
            missing.push(p.name_key.clone());
        }
        for part in &p.parts {
            assert!(d.kinds.get(&part.kind).is_some(), "{}'s part {} names zone kind {} that zone_kinds.ron lacks", p.order_id, part.id, part.kind);
            let key = format!("ship_gen.parts.{}", part.role);
            if !has(&key) {
                missing.push(key);
            }
        }
    }
    missing.sort();
    missing.dedup();
    assert!(missing.is_empty(), "en.json lacks: {missing:?}");
}

#[test]
fn ship_gen_order_panel_rewrites_fields_in_place() {
    // The order panel (GUI-first) writes the fields into the file's own lines, so its comments
    // stay, and what it writes reads back as the order it meant.
    let text = std::fs::read_to_string(order_path(&data_dir(), "steel_ship")).unwrap();
    let mut o = Order::from_ron(&text).unwrap();
    o.shape = RingShape::Drum;
    o.size = RingSize::Radius(5000.0);
    o.head = Head::Locomotive { diameter_m: 800.0, parking: Parking::InEndCaps };
    let out = o.written_into(&text).expect("the shipped order's layout takes the panel's rewrite");
    assert_eq!(Order::from_ron(&out).unwrap(), o);
    assert!(out.contains("// HumanityOS SHIP ORDER"), "the header comment stays");
    assert!(out.contains("Master plan 1.13 and 1.14: S690QL at its widest ring"), "a comment inside the order stays");
    let band = Order::from_ron(&text).unwrap();
    let (again, want) = (band.written_into(&text).unwrap(), text.replace("\r\n", "\n"));
    let first = again.lines().zip(want.lines()).find(|(a, b)| a != b);
    assert!(again == want, "an unchanged order rewrites to the same text; the first line that differs (written, in the file): {first:?}");
}

/// The spoke lifts pass through their caps side by side just outside the bearing, a lift's width
/// apart (2026-12-18, the openings of ship-geometry's rung 1): on every plan, a cap's lifts and the
/// gaps between them fit round the circle there; Drum 1 keeps its four (ship-geometry.md section 4).
#[test]
fn ship_gen_spoke_lifts_fit_round_the_bearing() {
    let d = data();
    for (id, _) in &d.orders {
        let p = plan(&d, id);
        for lifts in p.parts.iter().filter(|q| q.role == "spoke_lifts") {
            let Shape::BarsAround { r_in, count, width_m, .. } = lifts.shape else { panic!("{}: spoke lifts are bars", lifts.id) };
            let room = 2.0 * std::f64::consts::PI * (r_in + 2.0 + width_m / 2.0);
            assert!(count as f64 * 2.0 * width_m <= room + 1e-9, "{}: {count} lifts of {width_m} m round {room:.0} m", lifts.id);
        }
    }
    let p = plan(&d, "drum1_train");
    let four = p.parts.iter().filter(|q| q.role == "spoke_lifts").all(|q| matches!(q.shape, Shape::BarsAround { count: 4, .. }));
    assert!(four, "Drum 1 has four spoke lifts a cap");
}

#[test]
fn ship_gen_still_shell_and_end_cap_berths_lay_out() {
    // The other choices of an order build too: a still shell round each pair adds its ends and gap
    // to the length; craft berthing in a drum's end caps leave the locomotive the bays alone; and a
    // band asked to berth craft in end caps it does not have is refused with that reason.
    let d = old_cell();
    let mut o = colony("colony_10k").expect("colony_10k");
    o.shield = Shield::StillShell;
    let p = generate("still", &o, &d.rules, &d.bow);
    let extra = 2.0 * (d.rules.loads.still_shell_gap_m + d.rules.loads.shield_water_m);
    assert_eq!(round(p.figures.length_without_head_m, 3), 2396.0 + extra);
    assert!(p.parts.iter().any(|q| q.role == "still_shield"));
    o.shield = Shield::OnRing;
    o.head = Head::Locomotive { diameter_m: 200.0, parking: Parking::InEndCaps };
    let p = generate("caps", &o, &d.rules, &d.bow);
    let l = p.figures.locomotive.as_ref().unwrap();
    assert!(l.berth_depth_m > 0.0);
    assert!(p.parts.iter().any(|q| q.role == "craft_berths"));
    let mut band = colony("colony_1m").expect("colony_1m");
    band.head = Head::Locomotive { diameter_m: 1000.0, parking: Parking::InEndCaps };
    let p = generate("band", &band, &d.rules, &d.bow);
    assert!(p.refusals.contains(&Refusal::NoEndCapsToBerthIn));
}
