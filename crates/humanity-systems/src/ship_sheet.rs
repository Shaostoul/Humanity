//! WHAT A SPEC SHEET CAN SAY OF A SHIP (docs/design/spec-sheets.md, rung 1): every figure of one generated ship by
//! name, as one JSON object the rows of `data/sheets/ship.ron` point into (`humanity_core::spec_sheet`).
//!
//! NOTHING IS TYPED IN HERE. `order` is the ship's order as its file says it, `rules` and `grid` the numbers it was
//! built with, `figures` what the generator worked out. `sums` are the few a person asks for that none of them says
//! outright (a diameter where they hold a radius, the whole weight where they hold its parts), each one line of
//! arithmetic on those. A part this ship doesn't have is null there, so its rows leave themselves out.

use humanity_ship::ship_gen::{generate, GenData, Head, Order, Shape, ShipPlan, Tail};
use serde_json::{json, Value};

use crate::ship_power::{ShipPlant, ShipPowerData};

/// One ship, its plan and its figures.
pub struct ShipSheet {
    pub order: Order,
    pub plan: ShipPlan,
    pub facts: Value,
}

/// Everything there is to say of the ship built from the order `id`. `homes_open`: how many of its homes people can live
/// in today (the world ship's plots), None for a ship nobody lives on.
pub fn ship_sheet(data: &GenData, id: &str, power: &ShipPowerData, homes_open: Option<usize>) -> Result<ShipSheet, String> {
    let order = data.orders.iter().find(|(o, _)| o == id).ok_or_else(|| format!("data/ship/orders/{id}.ron is not there"))?.1.clone();
    let plan = generate(id, &order, &data.rules, &data.bow);
    let facts = facts(data, &order, &plan, power, homes_open);
    Ok(ShipSheet { order, plan, facts })
}

/// The world's own ship: the one people live on (data/ship/drums.ron's `world_ship`).
pub fn world_ship_sheet(data_dir: &std::path::Path) -> Result<ShipSheet, String> {
    let drums = humanity_ship::drums::Drums::load(data_dir)?;
    let open = humanity_ship::ring_plots::world_ship(data_dir)?.plots.iter().filter(|p| p.kind == humanity_ship::ship_structure::PLOT_KIND).count();
    ship_sheet(&GenData::load(data_dir)?, &drums.world_ship, &ShipPowerData::load(), Some(open))
}

fn facts(data: &GenData, order: &Order, plan: &ShipPlan, power: &ShipPowerData, homes_open: Option<usize>) -> Value {
    let (f, rules) = (&plan.figures, &data.rules);
    let m = &f.mass;
    let rings_t = m.hull_t + m.shield_t + m.floor_and_soil_t + m.air_t + m.roof_t;
    let disc_t = m.discs_water_t + m.discs_frame_t;
    let plant = ShipPlant::new(power, f.homes_per_ring as f64, plan.rings.len());
    let spine = rules.spine_for(order, f.radius_m);
    let mast = spine.filter(|_| order.head == Head::Mast).map(|_| &rules.mast);
    // The disc's own edge, from the part as it is laid out.
    let disc_r = plan.parts.iter().filter(|_| order.tail == Tail::Disc).find_map(|p| match p.shape {
        Shape::Ring { r_out, .. } if p.role == "disc_frame" => Some(r_out),
        _ => None,
    });
    let wall = f.hull.as_ref().and_then(|h| h.wall_m);
    json!({
        "order": order,
        "rules": rules,
        "grid": plan.rings.first().map(|r| &r.grid),
        "figures": f,
        "sums": {
            "homes_open": homes_open,
            "weight_t": rings_t + m.spine_t + disc_t,
            "rings_weight_t": rings_t,
            "disc_weight_t": disc_r.map(|_| disc_t),
            "hull_material": f.hull.as_ref().map(|h| &h.material_name_key),
            "floor_across_m": 2.0 * f.radius_m,
            "hull_across_m": wall.map(|w| 2.0 * (f.hull_radius_m + w)),
            "floor_speed_m_s": if f.turn_s > 0.0 { std::f64::consts::TAU * f.radius_m / f.turn_s } else { 0.0 },
            "walking_share": if order.gravity_g > 0.0 { Some(f.walking_push_g / order.gravity_g) } else { None },
            "between_rings_m": plan.rings.windows(2).map(|w| w[1].x0 - w[0].x1).next(),
            "reactors_a_ring": plant.reactors / plan.rings.len().max(1) as u64,
            "reactor_w": plant.watts_each,
            "power_w": plant.watts(),
            "spine_across_m": spine.map(|s| 2.0 * s.radius_m),
            "mast_across_m": mast.map(|m| 2.0 * m.radius_m),
            "mast_long_m": mast.map(|m| m.tip_m),
            // The mirror leans 45 degrees over the axis (mast.rs), so it is the square root of two longer than wide.
            "mirror_across_m": mast.map(|m| 2.0 * m.mirror.radius_m),
            "mirror_long_m": mast.map(|m| 2.0 * m.mirror.radius_m * std::f64::consts::SQRT_2),
            "observatory_across_m": mast.map(|m| 2.0 * m.dome.radius_m),
            "disc_across_m": disc_r.map(|r| 2.0 * r),
        },
    })
}

#[cfg(all(test, feature = "native"))]
#[path = "ship_sheet_tests.rs"]
mod tests;
