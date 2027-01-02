//! The parts every ring, hub and head is made of (docs/design/ship-generator.md, section 4).
//!
//! Each part is a rule about the spin axis (`Shape`): a shell, a disc, a repeat along the axis or
//! round it, the grid's cells and cores, a band's vaults. Where a member runs comes from the grid
//! (hoop ribs under the round paths, stringers under the cross paths, a column at every core);
//! how big each member is stays the rules' judgement until the structural solver sizes it (rung 4).
//!
//! The ship lies along +x from the fore end of its head: the head, a coupler gap, then each car's
//! rings with a bearing gap, a hub and a bearing gap between each two. Radii run from the axis: the
//! grass at the ring's radius, the deck, underside and floor zone outward, then the hull and the
//! shield; houses, a band's roof, the spokes and the hub inward.

use crate::det_math;
use crate::ways::{HALL_ROAD, LANE, ROUND_TRAM, TRAM};

use super::sizing::{self, car_length, Figures, RingGrid};
use super::{GenRules, Head, Order, Parking, Part, RingPlan, Shape, Shield, Tail, VaultLayout};

const PI: f64 = std::f64::consts::PI;

/// How thick a surface is drawn when its material was refused (it cannot be built, but the ship is
/// still shown, with the reason beside it).
const REFUSED_WALL_M: f64 = 0.1;

/// A surface layer of a path on the grass: how deep the side view and the 3D view draw it, and how
/// far its top stands over the grass. Paving a hand's breadth proud of the soil, so a place that stands and the
/// picture of one beside it (`plot_floor`) meet without a step to see. It was 0.3 m until 2026-12-23.
pub const PATH_DEPTH_M: f64 = 0.05;

/// How far over the grass the homes, halls and streets that stand as themselves have their floors, metres: y 0 of
/// ship metres (`crate::floor`). The width of a finger over the ring's own paving, which lies under theirs, so
/// the two never show through one another.
pub const LEVEL_M: f64 = PATH_DEPTH_M + 0.01;

/// How deep the underside's ways are drawn on its floor in the side view, metres.
const WAY_DEPTH_M: f64 = 1.0;

/// The gap between a lift to the axis and the edge wall's lift beside it, metres.
const LIFTS_APART_M: f64 = 0.5;

/// Collects parts with ids under one prefix.
struct Parts<'a> {
    out: &'a mut Vec<Part>,
}

impl Parts<'_> {
    fn add(&mut self, prefix: &str, role: &'static str, kind: &str, shape: Shape) {
        self.out.push(Part { id: format!("{prefix}.{role}"), role, kind: kind.to_string(), shape });
    }
}

/// Lay out the order's head, cars, rings and hubs, and make every part. Returns the rings and the
/// parts; the plan's length and width are measured from them (`generate`).
pub(super) fn build(order: &Order, rules: &GenRules, fig: &Figures, radius_m: f64) -> (Vec<RingPlan>, Vec<Part>) {
    let mut rings = Vec::new();
    let mut out = Vec::new();
    let mut parts = Parts { out: &mut out };
    let length = fig.length_m;
    let hull_r = fig.hull_radius_m;
    let wall = fig.hull.as_ref().and_then(|h| h.wall_m).unwrap_or(REFUSED_WALL_M);
    let water = rules.loads.shield_water_m;
    let hub = rules.hub_for(radius_m);
    // The spine down the axis, which the hubs and bearings stand round (none, and they stand round
    // the axis itself).
    let spine = rules.spine_for(order, radius_m);
    let core = spine.map_or(0.0, |s| s.radius_m);
    let still = order.shield == Shield::StillShell;
    let still_r = hull_r + rules.loads.still_shell_gap_m;
    let mut x = 0.0;
    // The disc at the stern (master plan 3.22.5 and 1.18, one disc a train): its steel frame, and,
    // where the rules give it water (none since 1.16), the water face outward with a skirt over the
    // last ring and the collars of it. The bow stays open.
    let discs = order.tail == Tail::Disc;
    let d = &rules.discs;
    let disc_water = d.water_m.max(0.0);
    let wet = disc_water > 0.0;
    let disc_r = radius_m + d.past_floor_m;
    let collar_r = radius_m + d.collar_past_floor_m;
    // The head: the locomotive, everything that does not spin (master plan 3.19.3).
    if let (Head::Locomotive { diameter_m, .. }, Some(loco)) = (order.head, fig.locomotive.as_ref()) {
        let r = diameter_m / 2.0;
        let frame = 3.0f64.min(r * 0.1);
        let len = loco.length_m.max(frame * 2.0);
        parts.add("head", "locomotive_frame", "still", Shape::Ring { x0: 0.0, x1: len, r_in: r - frame, r_out: r });
        parts.add("head", "hangar_decks", "hangars", Shape::Ring { x0: frame, x1: len - frame, r_in: 0.0, r_out: r - frame });
        let gap = rules.locomotive.coupler_gap_m;
        parts.add("head", "coupler", "still", Shape::Ring { x0: len, x1: len + gap, r_in: 0.0, r_out: hub.across_m / 4.0 });
        x = len + gap;
    }

    // A glazed front wall bows out ahead of the first ring: the ring starts that much farther aft.
    let front = match (order.shape.glazed_front(), order.shape.vaults()) {
        (true, Some(v)) => {
            let layout = sizing::vault_layout(v.runs, rules, &RingGrid::new(rules, radius_m, length), 0.0, 0.0, length);
            Some(sizing::front_wall(rules, radius_m - sizing::edge_wall_top(v, layout, radius_m)))
        }
        _ => None,
    };
    // The mast on the spine's end (master plan 1.26; mast.rs) reaches farther ahead than that. Without a
    // spine there is nothing for it to stand on, and the plan is refused (sizing.rs).
    let panes = rules.structure.roof_panes_m;
    let mast = spine.filter(|_| order.head == Head::Mast).map(|s| (&rules.mast, s));
    x += front.map_or(0.0, |f| f.depth_m(rules)).max(mast.map_or(0.0, |(m, _)| m.reach_m(panes)));

    for c in 0..order.cars {
        let car = format!("car{c}");
        if still {
            // The still shell's fore end stands outside the car.
            x += water + rules.loads.still_shell_gap_m;
        }
        let car_x0 = x;
        for k in 0..order.rings_per_car {
            let x0 = x;
            let x1 = x0 + length;
            let ring_index = rings.len();
            let grid = RingGrid::new(rules, radius_m, length);
            let fore_is_outer = k == 0;
            let aft_is_outer = k + 1 == order.rings_per_car;
            ring_parts(
                &mut parts,
                &format!("{car}.ring{k}"),
                order,
                rules,
                fig,
                RingAt { index: ring_index, x0, x1, radius_m, hull_r, wall, core, fore_is_outer, aft_is_outer, front: front.filter(|_| ring_index == 0) },
                &grid,
            );
            rings.push(RingPlan {
                id: format!("{car}.ring{k}"),
                x0,
                x1,
                radius_m,
                hull_radius_m: hull_r,
                spin_rad_s: sizing::spin_rad_s(rules, radius_m, order.gravity_g) * if k % 2 == 0 { 1.0 } else { -1.0 },
                grid,
            });
            x = x1;
            if k + 1 < order.rings_per_car {
                // The still hub between two rings (master plan 3.17.3): its frame, the pair's motors
                // and data room at its core, the transfer cars and zero-g works round them, and the
                // docking collars on its rim. The shares of its inside are judgement. Round a spine
                // it stands as deep from the spine's skin as it does from the axis without one.
                let hx0 = x + rules.bearing_gap_m;
                let hx1 = hx0 + hub.length_m;
                let deep = hub.across_m / 2.0;
                let hr = core + deep;
                let id = format!("{car}.hub{k}");
                parts.add(&id, "hub_frame", "still", Shape::Ring { x0: hx0, x1: hx1, r_in: hr - 2.0, r_out: hr });
                parts.add(&id, "hub_motors_and_data", "power", Shape::Ring { x0: hx0, x1: hx1, r_in: core, r_out: core + deep * 0.5 });
                parts.add(&id, "hub_works", "works", Shape::Ring { x0: hx0, x1: hx1, r_in: core + deep * 0.5, r_out: hr - 2.0 });
                let third = hub.length_m / 3.0;
                parts.add(&id, "docking_collars", "hangars", Shape::Ring { x0: hx0 + third, x1: hx1 - third, r_in: hr, r_out: hr + 4.0 });
                x = hx1 + rules.bearing_gap_m;
            }
        }
        let car_x1 = x;
        debug_assert!((car_x1 - car_x0 - car_length(order, rules, length, hub.length_m)).abs() < 1e-6);
        if still {
            // A still shell round the pair, ends included (master plan 3.17.3; colony-module.js).
            let gap = rules.loads.still_shell_gap_m;
            parts.add(&car, "still_shield", "hull", Shape::Ring { x0: car_x0 - gap, x1: car_x1 + gap, r_in: still_r, r_out: still_r + water });
            parts.add(&car, "still_shield_fore", "hull", Shape::Ring { x0: car_x0 - gap - water, x1: car_x0 - gap, r_in: if c == 0 { 0.0 } else { core }, r_out: still_r + water });
            parts.add(&car, "still_shield_aft", "hull", Shape::Ring { x0: car_x1 + gap, x1: car_x1 + gap + water, r_in: core, r_out: still_r + water });
            x += gap + water;
        }
    }
    if discs && wet {
        // A collar of water over each gap between two rings, centred on it (master plan 3.22.4).
        for k in 1..rings.len() {
            let (a, b): (&RingPlan, &RingPlan) = (&rings[k - 1], &rings[k]);
            let mid = (a.x1 + b.x0) / 2.0;
            parts.add(&format!("collar{}", k - 1), "collar", "hull", Shape::Ring { x0: mid - d.collar_m / 2.0, x1: mid + d.collar_m / 2.0, r_in: collar_r, r_out: collar_r + disc_water });
        }
    }
    if discs {
        let face = x + d.gap_m;
        // The spine, from the first ring's open end to the disc, a plate closing its fore end.
        if let (Some(s), Some(first)) = (spine, rings.first()) {
            let inside = s.radius_m - s.wall_m;
            parts.add("spine", "spine", "still", Shape::Ring { x0: first.x0, x1: face, r_in: inside, r_out: s.radius_m });
            parts.add("spine", "spine_end", "still", Shape::Ring { x0: first.x0, x1: first.x0 + s.wall_m, r_in: 0.0, r_out: inside });
        }
        if let (Some((m, s)), Some(first)) = (mast, rings.first()) {
            for (role, kind, shape) in m.parts(first.x0, s.radius_m, panes) {
                parts.add("head", role, kind, shape);
            }
        }
        if wet {
            parts.add("stern_disc", "skirt", "hull", Shape::Ring { x0: face - d.skirt_m, x1: face, r_in: collar_r, r_out: collar_r + disc_water });
        }
        parts.add("stern_disc", "disc_frame", "still", Shape::Ring { x0: face, x1: face + d.deep_m, r_in: 0.0, r_out: disc_r });
        let mut back = face + d.deep_m;
        if wet {
            parts.add("stern_disc", "disc_water", "hull", Shape::Ring { x0: back, x1: back + disc_water, r_in: 0.0, r_out: disc_r });
            back += disc_water;
        }
        // What stands on its back, a part a row (fittings.rs).
        for (n, f) in d.back.iter().enumerate() {
            if let Some(shape) = f.shape(back, disc_r) {
                parts.add(&format!("stern_disc.back{n}"), super::role_named(&f.role), "still", shape);
            }
        }
    }
    (rings, out)
}

/// Where one ring stands, and which of its ends face away from its hub.
struct RingAt {
    index: usize,
    x0: f64,
    x1: f64,
    radius_m: f64,
    hull_r: f64,
    wall: f64,
    /// The skin of the spine it turns round, out from the axis (0 without one).
    core: f64,
    fore_is_outer: bool,
    aft_is_outer: bool,
    /// The train's first ring, its front wall glazed.
    front: Option<sizing::FrontWall>,
}

/// The parts of one ring.
fn ring_parts(p: &mut Parts, id: &str, order: &Order, rules: &GenRules, fig: &Figures, at: RingAt, grid: &RingGrid) {
    let RingAt { index, x0, x1, radius_m: r, hull_r, wall, core, fore_is_outer, aft_is_outer, front } = at;
    let st = &rules.stack;
    let s = &rules.structure;
    let water = rules.loads.shield_water_m;
    let on_ring = order.shield == Shield::OnRing;
    let vaults = order.shape.vaults();
    // The deck's plate, with the girders that carry it hanging open under it: between them the underside reaches up to it. Were
    // the deck drawn down to the girders' feet, a flat slab would hide them from everybody in the halls (BUG-958).
    let plate = r + st.deck_m - st.girders_m;
    let underside_floor = r + st.deck_m + st.underside_m;

    // The hull and the shield it carries (the hull kind covers both).
    p.add(id, "hull", "hull", Shape::Ring { x0, x1, r_in: hull_r, r_out: hull_r + wall });
    if on_ring {
        p.add(id, "shield", "hull", Shape::Ring { x0, x1, r_in: hull_r + wall, r_out: hull_r + wall + water });
    }

    // The stack under the grass (home-grid.md section 7).
    p.add(id, "deck", "structure", Shape::Ring { x0, x1, r_in: r, r_out: plate });
    // The underside: a hangar under each pair of facing homes, and the strips between the hangars
    // under the homes' backs, where their lifts and pods stand (master plan 1.12).
    p.add(id, "hangars", "hangars", Shape::Underside { ring: index, hangar_m: st.hangar_m, hangars: true, r_in: plate, r_out: underside_floor });
    p.add(id, "underside", "works", Shape::Underside { ring: index, hangar_m: st.hangar_m, hangars: false, r_in: plate, r_out: underside_floor });
    p.add(id, "floor_zone", "life_support", Shape::Ring { x0, x1, r_in: underside_floor, r_out: hull_r });

    // The floor: cells, paths, cores (home-grid.md sections 4 and 8).
    let g = &rules.grid;
    p.add(id, "cells", "homes", Shape::Cells { ring: index, r_in: r - g.house_height_m, r_out: r });
    p.add(id, "round_paths", "ways", Shape::RingsAlong {
        x0: x0 + grid.round_path_x(0),
        pitch_m: grid.pair_pitch_m,
        count: grid.pairs + 1,
        width_m: g.path_min_m,
        r_in: r - PATH_DEPTH_M,
        r_out: r,
    });
    p.add(id, "cross_paths", "ways", Shape::BarsAround { x0, x1, r_in: r - PATH_DEPTH_M, r_out: r, count: grid.blocks, width_m: grid.mean_path_m() });
    p.add(id, "cores", "ways", Shape::CellCores { ring: index, r_in: r - g.house_height_m, r_out: underside_floor });
    // The tram's lines along the ring, hung under the deck under every fourth cross path (docs/design/ship-network.md 2.1). Freight
    // goes round the ring in the hangar halls: the strips between them hold the homes' pods, back to back.
    let lines = grid.tram_lines(rules);
    if lines > 0 {
        if let Some((_, tram)) = rules.ways.laid(TRAM) {
            p.add(id, "tram_lines", "ways", Shape::BarsAround { x0, x1, r_in: plate, r_out: r + rules.ways.ring.hung_m, count: lines, width_m: tram.wide_m() });
        }
        underside_ways(p, id, rules, grid, (x0, x1), (plate, underside_floor));
    }

    // The support structure (ship-generator.md 4.2): hoop ribs under every round path, stringers
    // along the hull under every cross path.
    p.add(id, "hoop_ribs", "structure", Shape::RingsAlong {
        x0: x0 + grid.round_path_x(0) + (g.path_min_m - s.rib_width_m) / 2.0,
        pitch_m: grid.pair_pitch_m,
        count: grid.pairs + 1,
        width_m: s.rib_width_m,
        r_in: plate,
        r_out: hull_r,
    });
    p.add(id, "stringers", "structure", Shape::BarsAround { x0, x1, r_in: hull_r - s.stringer_depth_m, r_out: hull_r, count: grid.blocks, width_m: s.stringer_width_m });

    // The ends: a drum's caps, or a band's edge walls and roof.
    let rim = 2.0 * PI * r;
    let spokes = (rim / s.spoke_every_m).ceil().max(3.0) as u64;
    let bearing = core + rules.bearing_radius_m;
    // As many lifts as the rim asks for, but no more than pass through the cap side by side just
    // outside the bearing, a lift's width apart (2026-12-18, rung 1's openings, shell.rs): the
    // million-home ring's rim asks for 124 a cap, whose 6 m openings would need 1,488 m round a
    // circle of 220 m there. Drum 1's four fit (the circle holds 18).
    let lift_room = (2.0 * PI * (bearing + 2.0 + s.spoke_lift_width_m / 2.0) / (2.0 * s.spoke_lift_width_m)).floor().max(1.0) as u64;
    let spoke_lifts = ((rim / s.spoke_lift_every_m).round().max(1.0) as u64).min(lift_room);
    match vaults {
        None => {
            for (end, outer, cx0, cx1, inward) in [
                ("fore", fore_is_outer, x0, x0 + wall, 1.0),
                ("aft", aft_is_outer, x1 - wall, x1, -1.0),
            ] {
                let eid = format!("{id}.{end}");
                p.add(&eid, "end_cap", "hull", Shape::Ring { x0: cx0, x1: cx1, r_in: core, r_out: hull_r + wall });
                // The cap's shield stands just inside it (its water reaches the bearing).
                let (sx0, sx1) = if inward > 0.0 { (cx1, cx1 + water) } else { (cx0 - water, cx0) };
                if on_ring {
                    p.add(&eid, "end_cap_shield", "hull", Shape::Ring { x0: sx0, x1: sx1, r_in: bearing, r_out: hull_r });
                }
                // Spokes hold the cap like a wheel; spoke lifts run from the floor to the axis; the
                // bearing ring turns on the hub (master plan 3.21.5; ship-geometry.md section 4).
                let (bx0, bx1) = if inward > 0.0 { (sx1, sx1 + s.spoke_width_m) } else { (sx0 - s.spoke_width_m, sx0) };
                p.add(&eid, "spokes", "structure", Shape::BarsAround { x0: bx0, x1: bx1, r_in: bearing, r_out: r, count: spokes, width_m: s.spoke_width_m });
                p.add(&eid, "spoke_lifts", "ways", Shape::BarsAround { x0: bx0, x1: bx1, r_in: bearing, r_out: r, count: spoke_lifts, width_m: s.spoke_lift_width_m });
                p.add(&eid, "bearing", "structure", Shape::Ring { x0: cx0, x1: cx1, r_in: bearing - 2.0, r_out: bearing + 2.0 });
                if outer {
                    // The radiators for the mirrors-lost case (6.2 m2 a kW, master plan 3.18.4) on the
                    // cap that faces away from the hub, as far in as the area needs. Where they go for
                    // good is the generator's rung 5; this is the cap's free face.
                    let need = fig.radiator_m2 / fig.rings.max(1) as f64;
                    let outer_r = hull_r + wall;
                    let inner_r = (outer_r * outer_r - need / PI).max(bearing * bearing).sqrt();
                    // On the cap's outer face, inside the ring's length (a radiator adds no length).
                    p.add(&eid, "radiators", "heat", Shape::Ring { x0: cx0, x1: cx1, r_in: inner_r, r_out: outer_r });
                }
                if let Head::Locomotive { parking: Parking::InEndCaps, .. } = order.head {
                    if let Some(loco) = fig.locomotive.as_ref() {
                        let d = loco.berth_depth_m.min(fig.length_m * 0.25);
                        let (hx0, hx1) = if inward > 0.0 { (bx1, bx1 + d) } else { (bx0 - d, bx0) };
                        p.add(&eid, "craft_berths", "hangars", Shape::Ring { x0: hx0, x1: hx1, r_in: bearing, r_out: r - g.house_height_m });
                    }
                }
            }
        }
        Some(v) => {
            // A band (master plan 3.21): edge walls, the roof of vaults with round ribs every 2 m,
            // gutters along the valleys on columns every 21 m, and a deep arch over each pair of
            // columns (master plan 3.21.3, question 39). Which way the vaults run is the order's
            // `runs` (question 40): along the axis, the valleys over the cross paths; round the
            // ring, over every third street (master plan 1.21).
            let gutter = r - v.spring_m;
            let layout = sizing::vault_layout(v.runs, rules, grid, x0, x0 + wall, x1 - wall);
            let wall_top = sizing::edge_wall_top(v, layout, r);
            for (end, cx0, cx1) in [("fore", x0, x0 + wall), ("aft", x1 - wall, x1)] {
                let eid = format!("{id}.{end}");
                // A glazed front is steel below the grass alone, with no shield over its glass.
                let glazed = end == "fore" && front.is_some();
                p.add(&eid, "edge_wall", "hull", Shape::Ring { x0: cx0, x1: cx1, r_in: if glazed { r } else { wall_top }, r_out: hull_r + wall });
                if on_ring && !glazed {
                    let (sx0, sx1) = if end == "fore" { (cx1, cx1 + water) } else { (cx0 - water, cx0) };
                    p.add(&eid, "edge_wall_shield", "hull", Shape::Ring { x0: sx0, x1: sx1, r_in: wall_top, r_out: r });
                }
            }
            p.add(id, "roof", "hull", Shape::Vaults { x0, x1, spring_r: gutter, rise_m: v.rise_m, layout });
            let (pitch, rw, aw) = (s.roof_rib_every_m, s.roof_rib_diameter_m, s.roof_arch_width_m);
            // A rib, a round bar arching over every vault and standing on the panes, centred on every
            // whole multiple of its pitch where the glass's own lines run (data/ship/looks.ron): along
            // the axis between the edge walls, or round the ring at the gutters' radius from straight
            // down, as many as close the circle without the last touching the first.
            let ribs = |first_m: f64, count: u64| Shape::Arches {
                first_m,
                pitch_m: pitch,
                count,
                width_m: rw,
                depth_m: rw,
                round: true,
                gap_m: s.roof_panes_m,
                spring_r: gutter,
                rise_m: v.rise_m,
                layout,
            };
            // A deep arch over each pair of columns, centred on them, over every vault: without its
            // air the roof stands on these (a round rib alone buckles under the glass's weight).
            let arches = |first_m: f64, pitch_m: f64, count: u64| Shape::Arches {
                first_m,
                pitch_m,
                count,
                width_m: aw,
                depth_m: s.roof_arch_depth_m,
                round: false,
                gap_m: s.roof_panes_m,
                spring_r: gutter,
                rise_m: v.rise_m,
                layout,
            };
            match layout {
                VaultLayout::Along { count: vaults_round } => {
                    let first = ((x0 + wall + rw / 2.0) / pitch).ceil() * pitch;
                    let last_ok = x1 - wall - rw / 2.0;
                    let count = if last_ok >= first { ((last_ok - first) / pitch).floor() as u64 + 1 } else { 0 };
                    p.add(id, "roof_ribs", "structure", ribs(first - rw / 2.0, count));
                    // A gutter along every valley; columns every 21 m along each, on the cross paths.
                    p.add(id, "gutters", "ways", Shape::BarsAround { x0, x1, r_in: gutter - s.gutter_depth_m, r_out: gutter, count: vaults_round, width_m: s.gutter_width_m });
                    let along = ((x1 - x0) / s.roof_column_every_m).floor() as u64;
                    let cx = x0 + s.roof_column_every_m / 2.0;
                    p.add(id, "roof_columns", "structure", Shape::Posts {
                        x0: cx,
                        pitch_m: s.roof_column_every_m,
                        count_along: along,
                        phase: 0.0,
                        count_around: vaults_round,
                        width_m: s.roof_column_width_m,
                        r_in: gutter,
                        r_out: r,
                    });
                    p.add(id, "roof_arches", "structure", arches(cx - aw / 2.0, s.roof_column_every_m, along));
                }
                VaultLayout::Round { first_m, pitch_m: valley_pitch, count: valleys, .. } => {
                    let round_m = 2.0 * PI * gutter;
                    let count = ((round_m - rw) / pitch).floor() as u64 + 1;
                    p.add(id, "roof_ribs", "structure", ribs(-rw / 2.0, count));
                    // A gutter round the ring over every valley, columns under each in the street
                    // below (2 m wide in its 6 m, master plan 1.21), as near 21 m apart round as
                    // keeps every one out of each home's car berth and gate's walk
                    // (`sizing::round_columns`); the end vaults' gutters are the edge walls' tops.
                    if valleys > 0 {
                        let gw = s.gutter_width_m;
                        p.add(id, "gutters", "ways", Shape::RingsAlong { x0: first_m - gw / 2.0, pitch_m: valley_pitch, count: valleys, width_m: gw, r_in: gutter - s.gutter_depth_m, r_out: gutter });
                        let (around, first_s, _) = sizing::round_columns(rules, grid);
                        // The first column's turn from straight down, round the floor it stands on.
                        let phase = first_s / grid.radius_m;
                        p.add(id, "roof_columns", "structure", Shape::Posts {
                            x0: first_m,
                            pitch_m: valley_pitch,
                            count_along: valleys,
                            count_around: around,
                            phase,
                            width_m: s.roof_column_width_m,
                            r_in: gutter,
                            r_out: r,
                        });
                        // Each deep arch over a column of every valley, so at each column's angle
                        // round (evenly round, as the columns stand).
                        p.add(id, "roof_arches", "structure", arches(phase * gutter - aw / 2.0, round_m / around as f64, around));
                    }
                }
            }
            if let Some(f) = front {
                front_parts(p, &format!("{id}.fore"), rules, grid, (x0, r, wall_top, gutter), layout, f);
            }
            // The band joins its hub at its inner end: spokes and spoke lifts from the edge wall's
            // top to the bearing (judgement: master plan 3.21 leaves how the band meets its hub open).
            let inner_fore = !fore_is_outer;
            let (end, bx0, bx1) = if inner_fore { ("fore", x0, x0 + s.spoke_width_m) } else { ("aft", x1 - s.spoke_width_m, x1) };
            let eid = format!("{id}.{end}");
            p.add(&eid, "spokes", "structure", Shape::BarsAround { x0: bx0, x1: bx1, r_in: bearing, r_out: wall_top, count: spokes, width_m: s.spoke_width_m });
            p.add(&eid, "spoke_lifts", "ways", Shape::BarsAround { x0: bx0, x1: bx1, r_in: bearing, r_out: wall_top, count: spoke_lifts, width_m: s.spoke_lift_width_m });
            p.add(&eid, "bearing", "structure", Shape::Ring { x0: bx0, x1: bx1, r_in: bearing - 2.0, r_out: bearing + 2.0 });
            if lines > 0 {
                // A lift up the wall's inside from the underside to the foot of each lift to the axis,
                // beside it (home-grid.md 12.7), in the end street.
                let lift = s.edge_lift_m;
                let at = if inner_fore { x0 + wall + lift / 2.0 } else { x1 - wall - lift / 2.0 };
                let beside = (s.spoke_lift_width_m + lift) / 2.0 + LIFTS_APART_M;
                p.add(&eid, "edge_wall_lifts", "ways", Shape::Posts {
                    x0: at,
                    pitch_m: lift,
                    count_along: 1,
                    count_around: spoke_lifts,
                    phase: beside / wall_top,
                    width_m: lift,
                    r_in: wall_top,
                    r_out: underside_floor,
                });
            }
        }
    }
}

/// The underside's ways besides the tram's lines along the ring (home-grid.md sections 12.5 to
/// 12.9): the fire walls along both edges of every hangar hall; the round tram line's strip along
/// the middle hall's fore edge, under the town's street; a road along an edge of every hall (its
/// aft one, and the last hall's fore one, whose aft edge is the ring's end); and a lane under every
/// cross path without a tram, half of them running aft and half fore. All on the underside's
/// floor, `(plate, floor)` being the radii of the deck's plate and that floor. A ring whose
/// halls meet, or that has none, has no strips between them to wall off, so none of it but the
/// lanes.
fn underside_ways(p: &mut Parts, id: &str, rules: &GenRules, grid: &RingGrid, (x0, x1): (f64, f64), (plate, floor): (f64, f64)) {
    let w = &rules.ways;
    let wide = |id: &str| w.laid_on(id, grid.radius_m).map(|(_, k)| k.wide_m());
    let fire_wall_m = w.ring.fire_wall_m;
    let on_floor = floor - WAY_DEPTH_M;
    let (halls, strips) = (grid.underside_bands(rules.stack.hangar_m, true), grid.underside_bands(rules.stack.hangar_m, false));
    if let (Some(&strip), Some(&last), true) = (strips.first(), halls.last(), halls.len() == strips.len() + 1) {
        let every_pair = |first_m: f64, width_m: f64, r_in: f64| Shape::RingsAlong { x0: x0 + first_m, pitch_m: grid.pair_pitch_m, count: strips.len() as u64, width_m, r_in, r_out: floor };
        p.add(&format!("{id}.strips_fore"), "fire_walls", "structure", every_pair(strip.0, fire_wall_m, plate));
        p.add(&format!("{id}.strips_aft"), "fire_walls", "structure", every_pair(strip.1 - fire_wall_m, fire_wall_m, plate));
        let once = |at_m: f64, width_m: f64, r_in: f64, r_out: f64| Shape::RingsAlong { x0: x0 + at_m, pitch_m: width_m, count: 1, width_m, r_in, r_out };
        if let Some(road_m) = wide(HALL_ROAD) {
            p.add(&format!("{id}.halls"), "hall_roads", "ways", every_pair(strip.0 - road_m, road_m, on_floor));
            p.add(&format!("{id}.last_hall"), "hall_roads", "ways", once(last.0, road_m, on_floor, floor));
        }
        // The hall under the street between the two middle row pairs (hall k is under street k).
        if let (Some(&middle), Some(line_m)) = (halls.get(grid.mid_pair() as usize + 1), wide(ROUND_TRAM)) {
            p.add(id, "round_line", "ways", once(middle.0, line_m, plate, grid.radius_m + w.ring.hung_m));
        }
    }
    let lanes = grid.axis_lanes(rules);
    let Some(width_m) = wide(LANE) else { return };
    for (end, aft) in [("aftward", true), ("foreward", false)] {
        let paths: Vec<u64> = lanes.iter().filter(|l| l.1 == aft).map(|l| l.0).collect();
        if !paths.is_empty() {
            p.add(&format!("{id}.{end}"), "axis_lanes", "ways", Shape::UnderPaths { x0, x1, r_in: on_floor, r_out: floor, width_m, of: grid.blocks, paths });
        }
    }
}

/// The first ring's glazed front (master plan 1.19 and 1.21, question 40): the glass from the grass
/// to the wall's top, bowed out ahead of the ring; its upright bars outside it, one every 2 m round
/// where the glass's own lines run; the beam round its top, which the end vault springs from as it
/// did from the steel wall's, on a column at every place the roof's columns stand round; and the
/// promenade, the end street paved from the glass to the first homes' gates.
/// `(x0, r, top, gutter)`: the ring's fore end, and the radii of the grass, the wall's top and the
/// roof's gutters.
fn front_parts(p: &mut Parts, id: &str, rules: &GenRules, grid: &RingGrid, (x0, r, top, gutter): (f64, f64, f64, f64), layout: VaultLayout, f: sizing::FrontWall) {
    let s = &rules.structure;
    p.add(id, "front_glass", "hull", Shape::FrontGlass { x: x0, r_in: top, r_out: r, bow_m: f.bow_m });
    let count = ((2.0 * PI * r - f.bar_m) / s.roof_rib_every_m).floor() as u64 + 1;
    p.add(id, "front_bars", "structure", Shape::FrontBars { x: x0, r_in: top, r_out: r, bow_m: f.bow_m, pitch_m: s.roof_rib_every_m, count, width_m: f.bar_m, gap_m: s.roof_panes_m });
    let gw = s.gutter_width_m;
    p.add(id, "gutters", "ways", Shape::RingsAlong { x0, pitch_m: gw, count: 1, width_m: gw, r_in: top - s.gutter_depth_m, r_out: top });
    let (count_around, phase) = match layout {
        VaultLayout::Along { count } => (count, 0.0),
        VaultLayout::Round { .. } => {
            let (around, first_s, _) = sizing::round_columns(rules, grid);
            (around, first_s / grid.radius_m)
        }
    };
    p.add(id, "roof_columns", "structure", Shape::Posts { x0: x0 + gw / 2.0, pitch_m: gw, count_along: 1, count_around, phase, width_m: s.roof_column_width_m, r_in: gutter, r_out: r });
    p.add(id, "promenade", "ways", Shape::Ring { x0, x1: x0 + grid.round_path_x(0) + rules.grid.path_min_m, r_in: r - PATH_DEPTH_M, r_out: r });
}

/// The extent of the part of a ball round `x` that is `from` to `to` radians round from dead ahead.
fn ball_extent(x: f64, r: f64, from: f64, to: f64) -> (f64, f64, f64) {
    let widest = if from <= PI / 2.0 && to >= PI / 2.0 { r } else { r * det_math::sin(from).max(det_math::sin(to)) };
    (x - r * det_math::cos(from), x - r * det_math::cos(to), widest)
}

/// A shape's extent: along the axis from, to, and its outermost radius.
pub(super) fn shape_extent(shape: &Shape, rings: &[RingPlan]) -> (f64, f64, f64) {
    match *shape {
        Shape::Ring { x0, x1, r_out, .. } => (x0, x1, r_out),
        Shape::RingsAlong { x0, pitch_m, count, width_m, r_out, .. } => {
            (x0, x0 + pitch_m * count.saturating_sub(1) as f64 + width_m, r_out)
        }
        Shape::BarsAround { x0, x1, r_out, .. } | Shape::UnderPaths { x0, x1, r_out, .. } => (x0, x1, r_out),
        Shape::Cone { x0, x1, r0, r1, .. } => (x0, x1, r0.max(r1)),
        Shape::Leaning { x, r_out, thick_m, .. } | Shape::Struts { x, r_out, thick_m, .. } => (x - r_out - thick_m, x + r_out, r_out),
        Shape::Ball { x, radius_m, from, to } => ball_extent(x, radius_m, from, to),
        Shape::Fittings { x, form, out_m, beside_m, .. } => super::fittings::extent(x, &form, out_m, beside_m),
        Shape::BallBars { x, radius_m, to, width_m, .. } => ball_extent(x, radius_m + width_m / 2.0, 0.0, to),
        Shape::Posts { x0, pitch_m, count_along, width_m, r_out, .. } => {
            (x0 - width_m / 2.0, x0 + pitch_m * count_along.saturating_sub(1) as f64 + width_m / 2.0, r_out)
        }
        Shape::Cells { ring, r_out, .. } | Shape::CellCores { ring, r_out, .. } | Shape::Underside { ring, r_out, .. } => match rings.get(ring) {
            Some(rp) => (rp.x0, rp.x1, r_out),
            None => (0.0, 0.0, 0.0),
        },
        Shape::Vaults { x0, x1, spring_r, .. } => (x0, x1, spring_r),
        Shape::FrontGlass { x, r_out, bow_m, .. } => (x - bow_m, x, r_out),
        Shape::FrontBars { x, r_out, bow_m, width_m, gap_m, .. } => (x - bow_m - gap_m - width_m, x, r_out),
        // Arches standing along the axis reach from the first to the last; arches standing round
        // the ring each run from edge wall to edge wall.
        Shape::Arches { first_m, pitch_m, count, width_m, spring_r, layout, .. } => match layout {
            VaultLayout::Along { .. } => (first_m, first_m + pitch_m * count.saturating_sub(1) as f64 + width_m, spring_r),
            VaultLayout::Round { x0, x1, .. } => (x0, x1, spring_r),
        },
    }
}
