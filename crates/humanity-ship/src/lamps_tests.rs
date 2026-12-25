//! WHO PAYS FOR A LAMP, AND WHICH ROOMS ARE LIT (2026-12-22): the switched-on lights of the shipped ship
//! (`HomeStructure::lights`), against the light types the game draws them by
//! (data/lighting/light_types.ron, which the engine's `renderer::light` reads; read here as plain data).

use crate::ring_plots::SharedPlaces;
use crate::ship_structure::{ShipStructure, HOME_ZONE_ID};
use glam::Vec3;

/// What these tests need of a light type.
#[derive(serde::Deserialize)]
struct Lamp {
    id: String,
    watts: f32,
    lumens: f32,
    range: f32,
    /// The side of a flat panel; 0: a round bulb.
    #[serde(default)]
    panel_m: f32,
}

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn light_types() -> Vec<Lamp> {
    let text = std::fs::read_to_string(data_dir().join("lighting/light_types.ron")).expect("light_types.ron");
    ron::from_str(&text).expect("light_types.ron parses")
}

fn light_type<'a>(types: &'a [Lamp], id: &str) -> &'a Lamp {
    types.iter().find(|t| t.id == id).unwrap_or_else(|| panic!("light_types.ron has no {id}"))
}

/// A HOME PAYS FOR ITS OWN LAMPS (BUG-663). The lighting meter (`ShipStructure::lighting_watts`,
/// what the house lighting consumer draws from the home's batteries) is the watts of the home's own
/// switched-on lights and its pod's, and of nothing else on the ship: not the Commons', the town
/// hall's or the mall's, nor a neighbour's pod's.
/// Seen red 2026-12-22 with every zone's lights summed, as they were: "the home's lamps draw 254 W and
/// it is billed 1900 W".
#[test]
fn a_home_pays_for_its_own_lamps_and_nobody_else_s() {
    let types = light_types();
    let watts_of = |id: &str| light_type(&types, id).watts;
    let s = ShipStructure::load_and_assemble_shipped(&data_dir(), Some("r0-32-0")).expect("the shipped ship assembles");
    let of = |i: usize| -> f32 { s.zones[i].body.lights.iter().filter(|l| l.on).map(|l| watts_of(&l.type_id)).sum() };
    let home = s.zone_index(HOME_ZONE_ID).expect("the home");
    let pod = s.home_pod_index().expect("the home's pod");
    let own = of(home) + of(pod);
    let all: f32 = (0..s.zones.len()).map(of).sum();
    assert!(own > 0.0 && all > own + 1000.0, "the ship's other places have lamps of their own: {own} W of {all} W");
    let billed = s.lighting_watts(watts_of);
    assert!((billed - own).abs() < 0.01, "the home's lamps draw {own} W and it is billed {billed} W");
}

/// NO LAMP FLOATS (BUG-NEW-25): a round lamp of a home, a park or a shared place stands on a post, hangs from the roof or the beams over it, or is on
/// a wall. (A flat panel hangs in the air of a tall greenhouse: greenhouse.rs draws what it hangs from.)
/// Seen red 2026-12-25 on the gardens as they were: "28 lamp(s) held by nothing", the first of them "homestead: a warm_lamp at
/// (17.0, 2.4, 36.5)".
#[test]
fn every_round_lamp_is_held_by_something() {
    use crate::home_structure::HomeStructure;
    let types = light_types();
    let homes = humanity_core::embedded_data::SHIPPED_HOMES.iter().map(|(kind, _)| {
        (kind.to_string(), crate::ship_structure::HomeDesign::built_in(kind).unwrap_or_else(|| panic!("{kind} reads")).body)
    });
    let places = SharedPlaces::load(&data_dir()).expect("data/ship/shared_places.ron").places.into_iter().map(|p| (p.zone.id, p.zone.body));
    let held = |b: &HomeStructure, at: Vec3| {
        let wall = b.walls.iter().any(|w| {
            let (a, to) = (Vec3::new(w.a.0, at.y, w.a.1), Vec3::new(w.b.0, at.y, w.b.1));
            let s = ((at - a).dot(to - a) / (to - a).length_squared().max(1e-6)).clamp(0.0, 1.0);
            let off = (at - a - (to - a) * s).length();
            let post = (to - a).length() < 0.3 && off < 0.05 && (w.top() - at.y + 0.1).abs() < 0.05;
            post || (off < w.resolved_thickness() * 0.5 + 0.15 && (w.base..w.top()).contains(&at.y))
        });
        wall || b.floors.iter().any(|s| s.contains(at.x, at.z) && (0.0..0.3).contains(&(s.underside() - at.y)))
    };
    let (mut round, mut floats) = (0, Vec::new());
    for (id, body) in homes.chain(places) {
        for l in body.lights.iter().filter(|l| light_type(&types, &l.type_id).panel_m == 0.0) {
            round += 1;
            if !held(&body, Vec3::new(l.pos.0, l.pos.1, l.pos.2)) {
                floats.push(format!("{id}: a {} at {:?}", l.type_id, l.pos));
            }
        }
    }
    assert!(round > 60, "the round lamps are read: {round}");
    assert!(floats.is_empty(), "{} lamp(s) held by nothing:\n{}", floats.len(), floats.join("\n"));
}

/// A placed lamp's own strength is written in lumens. A name the reader does not know is passed over in
/// silence, and the lamp shines as its type does: five of the Commons' did (2026-12-22), three at a tenth
/// to a third of what they were set to, after the rename.
#[test]
fn no_placed_lamp_uses_the_old_word_for_its_strength() {
    let mut read = 0;
    for folder in ["ship", "homes", "homes/shipped"] {
        for entry in std::fs::read_dir(data_dir().join(folder)).expect("the folder of placed lamps") {
            let path = entry.expect("its files").path();
            if path.extension().is_some_and(|e| e == "ron") {
                let text = std::fs::read_to_string(&path).expect("a data file reads");
                let old: Vec<usize> = text.lines().enumerate().filter(|(_, l)| l.contains("intensity:")).map(|(i, _)| i + 1).collect();
                assert!(old.is_empty(), "{}: `intensity` on lines {old:?}; a lamp takes `lumens`", path.display());
                read += 1;
            }
        }
    }
    assert!(read > 10, "only {read} files were read");
}

/// NO DARK ROOMS IN A SHARED PLACE (the town hall and the mall, home-grid.md rung 6). In every room
/// of a shared place that has a slab over its floor (a glasshouse has the ring's own light), the light its own lamps throw on the floor, by the
/// shader's falloff (assets/shaders/pbr/80-fragment-shared.wgsl, `attenuation`), is at least 5 lux half
/// a metre from every wall, the darkest a corner may be. What bounces off the walls comes on top.
/// Seen red 2026-12-22 on the one lamp a room it began with: "17 dark room(s)", from "gs-medbay has 0.00
/// at (0.5, 0.5) from 1 lamp(s)" to "provisions-market has 0.00 at (38.5, 18.5) from 4 lamp(s)".
#[test]
fn every_roofed_room_of_a_shared_place_is_lit() {
    const LEAST: f32 = 5.0;
    let types = light_types();
    let shared = SharedPlaces::load(&data_dir()).expect("data/ship/shared_places.ron");
    let (mut rooms, mut dark) = (0, Vec::new());
    for place in &shared.places {
        let body = &place.zone.body;
        for room in &body.zones {
            let (x0, z0) = (room.origin.0, room.origin.2);
            let (x1, z1) = (x0 + room.size.0, z0 + room.size.2);
            let mid = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
            let inside = |(x, z): (f32, f32), a: (f32, f32), b: (f32, f32)| x >= a.0 && x <= b.0 && z >= a.1 && z <= b.1;
            // The slab over its floor, if there is one: what stands on that is another room's.
            let floor = room.origin.1;
            let over = body.floors.iter().filter(|f| f.top > floor + 2.0 && !f.passes_light() && inside(mid, f.a, f.b)).map(|f| f.top);
            let Some(over) = over.min_by(f32::total_cmp) else {
                continue; // open to the ring's own light, or under glass
            };
            rooms += 1;
            let lamps: Vec<_> = body.lights.iter().filter(|l| l.on && l.pos.1 > floor && l.pos.1 < over && inside((l.pos.0, l.pos.2), (x0, z0), (x1, z1))).collect();
            let lit = |x: f32, z: f32| -> f32 {
                lamps
                    .iter()
                    .map(|l| {
                        let t = light_type(&types, &l.type_id);
                        let (lumens, range) = (l.lumens.unwrap_or(t.lumens), l.range.unwrap_or(t.range));
                        let d = Vec3::new(l.pos.0 - x, l.pos.1 - floor, l.pos.2 - z);
                        let dist = d.length();
                        let left = (1.0 - (dist / range).powi(4)).max(0.0);
                        lumens / (4.0 * std::f32::consts::PI) / (1.0 + dist * dist) * left * left * (d.y / dist)
                    })
                    .sum()
            };
            let mut least = (f32::MAX, (0.0, 0.0));
            let (nx, nz) = (room.size.0.ceil() as usize, room.size.2.ceil() as usize);
            for i in 0..=nx {
                for k in 0..=nz {
                    let x = x0 + 0.5 + (room.size.0 - 1.0) * i as f32 / nx as f32;
                    let z = z0 + 0.5 + (room.size.2 - 1.0) * k as f32 / nz as f32;
                    let e = lit(x, z);
                    if e < least.0 {
                        least = (e, (x, z));
                    }
                }
            }
            if least.0 < LEAST {
                dark.push(format!("{} has {:.2} at ({:.1}, {:.1}) from {} lamp(s)", room.id, least.0, least.1 .0, least.1 .1, lamps.len()));
            }
        }
    }
    assert!(rooms >= 15, "the town hall's and the mall's rooms have roofs: {rooms}");
    assert!(dark.is_empty(), "{} dark room(s), less than {LEAST} lux on the floor:\n{}", dark.len(), dark.join("\n"));
}
