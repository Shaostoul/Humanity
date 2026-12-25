//! WHAT A SPEC SHEET CAN SAY OF A SHIP (docs/design/spec-sheets.md, rungs 1 and 2): every figure of one generated ship
//! by name, as one JSON object the rows of `data/sheets/ship.ron` point into (`humanity_core::spec_sheet`), for the ship
//! as its file has it or as a person has changed it on the sheet.
//!
//! NOTHING IS TYPED IN HERE. `order` is the ship's order as its file says it, `rules` and `grid` the numbers it was
//! built with, `figures` what the generator worked out. `sums` are the few a person asks for that none of them says
//! outright (a diameter where they hold a radius, the whole weight where they hold its parts), each one line of
//! arithmetic on those. A part this ship doesn't have is null there, so its rows leave themselves out.

use std::path::{Path, PathBuf};

use humanity_ship::ship_gen::{generate, mine, GenData, Head, Order, Shape, ShipPlan, Tail};
#[cfg(feature = "native")]
use humanity_ship::ship_gen::{GenRules, Refusal};
use serde_json::{json, Value};

use crate::ship_power::{ShipPlant, ShipPowerData};

/// One ship, its plan and its figures.
pub struct ShipSheet {
    pub order: Order,
    pub plan: ShipPlan,
    pub facts: Value,
}

/// What one ship's sheet is worked out from, read once when the sheet opens: a change then costs only the sums.
pub struct ShipSheets {
    data_dir: PathBuf,
    data: GenData,
    power: ShipPowerData,
    id: String,
    /// The order as its file has it.
    order: Order,
    /// How many of its homes people can live in today: the world ship's plots, None for a ship nobody lives on.
    homes_open: Option<usize>,
}

impl ShipSheets {
    /// For the order `id`, one of data/ship/orders/ or, in the folder `designs`, of the person's own. None: the ship
    /// people live on (data/ship/drums.ron's `world_ship`).
    pub fn load(data_dir: &Path, designs: Option<&Path>, id: Option<&str>) -> Result<ShipSheets, String> {
        let world = humanity_ship::drums::Drums::load(data_dir)?.world_ship;
        let data = GenData::load(data_dir)?;
        let id = id.unwrap_or(&world).to_string();
        let theirs = designs.map(mine::load).unwrap_or_default();
        let order = data.orders.iter().chain(&theirs).find(|(o, _)| *o == id).ok_or_else(|| format!("there is no ship {id}"))?.1.clone();
        let homes_open = if id == world {
            Some(humanity_ship::ring_plots::world_ship(data_dir)?.plots.iter().filter(|p| p.kind == humanity_ship::ring_plots::PLOT_KIND).count())
        } else {
            None
        };
        Ok(ShipSheets { data_dir: data_dir.to_path_buf(), data, power: ShipPowerData::load(), id, order, homes_open })
    }

    /// Everything there is to say of it, as its file has it or with the order `own` a person has made of it.
    pub fn sheet(&self, own: Option<&Value>) -> Result<ShipSheet, String> {
        let order: Order = match own {
            Some(own) => serde_json::from_value(own.clone()).map_err(|e| e.to_string())?,
            None => self.order.clone(),
        };
        let plan = generate(&self.id, &order, &self.data.rules, &self.data.bow);
        // Nobody lives on a ship that is only being thought of.
        let homes_open = self.homes_open.filter(|_| order == self.order);
        let facts = facts(&self.data, &order, &plan, &self.power, homes_open);
        Ok(ShipSheet { order, plan, facts })
    }

    /// Its small model, a .glb.
    pub fn model(&self, ship: &ShipSheet) -> Result<Vec<u8>, String> {
        humanity_ship::ship_model::load_glb(&self.data_dir, &ship.plan, &ship.order.hull_material)
    }

    /// Why it can't be built as ordered, in words. Nothing when it can.
    #[cfg(feature = "native")]
    pub fn refused(&self, ship: &ShipSheet) -> Vec<String> {
        ship.plan.refusals.iter().map(|r| refusal_words(r, &self.data.rules)).collect()
    }
}

/// Why some of an order can't be built, in the person's language, with the numbers it fails by.
#[cfg(feature = "native")]
pub fn refusal_words(r: &Refusal, rules: &GenRules) -> String {
    use humanity_core::i18n::{t, t_dyn, tf};
    use humanity_core::spec_sheet::{number, words, Answer, Unit};
    let whole = |n: f64| number(n, 0);
    match r {
        Refusal::UnknownMaterial { id } => tf("ship_gen.refusals.unknown_material", &[("id", id)]),
        Refusal::HullCannotHoldItself { material, own_mpa, working_mpa, widest_m } => {
            let name = rules.material(material).map(|m| t_dyn(&m.name_key)).unwrap_or(material.as_str());
            tf("ship_gen.refusals.hull_cannot_hold_itself", &[("material", &name), ("own", &whole(*own_mpa)), ("working", &whole(*working_mpa)), ("widest", &whole(2.0 * widest_m))])
        }
        Refusal::NoRadiusHoldsHomes { homes, max_radius_m } => tf("ship_gen.refusals.no_radius", &[("max", &whole(max_radius_m / 500.0)), ("homes", &whole(*homes as f64))]),
        Refusal::NoEndCapsToBerthIn => t("ship_gen.refusals.no_end_caps").to_string(),
        Refusal::MastNeedsASpine { from_radius_m } => {
            let across = words(Unit::Metres, &Answer::Number(2.0 * from_radius_m)).unwrap_or_default();
            tf("ship_gen.refusals.mast_needs_a_spine", &[("across", &across)])
        }
        Refusal::RoofRibsTooThin { diameter_m, mpa, working_mpa, needs_m } => tf(
            "ship_gen.refusals.roof_ribs_too_thin",
            &[("across", &whole(diameter_m * 100.0)), ("mpa", &whole(*mpa)), ("working", &whole(*working_mpa)), ("needs", &whole((needs_m * 100.0).ceil()))],
        ),
    }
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
