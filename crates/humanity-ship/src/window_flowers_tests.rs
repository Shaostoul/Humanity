//! The boxes of flowers under a house's windows and the tubs beside its doors (window_flowers.rs), on every shipped
//! home and every hall of the ring.

use super::*;
use crate::home_structure::Zone;
use crate::home_variety::Finishes;
use crate::ring_plots::SharedPlaces;
use crate::ship_structure::HomeDesign;

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

fn rows() -> Vec<FlowerRow> {
    Finishes::load(&data()).expect("data/homes/finishes.ron").flowers
}

fn home(id: &str) -> &'static HomeStructure {
    &HomeDesign::built_in_ref(id).unwrap_or_else(|| panic!("no design {id}")).body
}

/// A planter's corners at its rim, and its middle.
fn corners(p: &Planter) -> [Vec3; 5] {
    [(-0.5, 0.0), (0.5, 0.0), (-0.5, 1.0), (0.5, 1.0), (0.0, 0.5)].map(|(along, out)| p.point(p.size.x * along, 0.0, p.size.z * out))
}

/// FLOWERS STAND OUT OF DOORS, WHERE THERE IS ROOM. Each house has the boxes and tubs its front has windows and doors
/// for; none stands under a roof, among the hens or over the line into the next plot, a box hangs right under a window,
/// and no tub stands before a door.
#[test]
fn flowers_stand_out_of_doors_and_in_nobodys_way() {
    // The front of the house: two windows and a door; the barn has two windows and its wide door more, the tower three
    // windows upstairs and one down.
    for (id, stand) in [("homestead", 4), ("homestead_barn", 8), ("homestead_courtyard", 4), ("homestead_long", 4), ("homestead_tower", 6)] {
        assert_eq!(home(id).planters().len(), stand, "{id}");
    }
    let places = SharedPlaces::load(&data()).expect("data/ship/shared_places.ron");
    let mut bodies: Vec<(String, &HomeStructure)> = HomeDesign::built_in_of("homestead").chain(["commons"]).map(|id| (id.to_string(), home(id))).collect();
    bodies.extend(places.places.iter().map(|p| (p.zone.id.clone(), &p.zone.body)));
    let mut seen = 0;
    for (id, body) in &bodies {
        let a_home = body.width <= body.depth;
        for p in body.planters().into_iter().filter(|p| !p.round) {
            seen += 1;
            let hens = |z: &Zone, q: Vec3| z.room_type.as_deref() == Some("ranch") && q.x > z.origin.0 && q.x < z.origin.0 + z.size.0 && q.z > z.origin.2 && q.z < z.origin.2 + z.size.2;
            for q in corners(&p) {
                assert!(!body.floors.iter().any(|s| s.roof_eaves.is_some() && s.contains(q.x, q.z)), "{id}: {p:?} stands under a roof");
                assert!(!body.zones.iter().any(|z| hens(z, q)), "{id}: {p:?} stands among the hens");
                assert!(q.z <= body.depth, "{id}: {p:?} stands on the next plot");
                assert!(!a_home || (q.x >= 0.0 && q.x <= body.width && q.z >= 0.0), "{id}: {p:?} leaves its plot");
            }
            // The openings of the wall behind it: how far along it each is from the planter's middle, and its sides.
            let mut windows = 0;
            for w in &body.walls {
                let (a, along, len, half) = line(w);
                let (s, off) = ((p.at - a).dot(along), Vec3::new(p.at.x - a.x, 0.0, p.at.z - a.z));
                if along.dot(p.along).abs() < 0.99 || !(0.0..=len).contains(&s) || (off - along * s).length() > half + 0.05 {
                    continue;
                }
                for o in &w.openings {
                    let (from, to, sill) = (o.at, o.at + o.width, w.base + o.sill);
                    let across = s + p.size.x * 0.5 > from && s - p.size.x * 0.5 < to;
                    if across && o.kind == OpeningKind::Door {
                        assert!(w.base > p.at.y || w.base + o.height < p.at.y - p.size.y, "{id}: {p:?} stands before a door");
                    }
                    windows += (o.kind == OpeningKind::Window && s > from && s < to && sill > p.at.y && sill - p.at.y < 0.12) as usize;
                }
            }
            let tub = p.size.z == TUB_M.0;
            assert!(tub || windows == 1, "{id}: {p:?} hangs under {windows} windows");
            assert!(!tub || (p.at.y - p.size.y).abs() < 1e-4, "{id}: {p:?} does not stand on the ground");
        }
    }
    assert!(seen > 150, "the town hall, the mall and the commons have them too, not {seen} in all");
}

/// WHAT GROWS ON A PLANTED ROOF HANGS OVER ITS EDGE (home-grid.md 11.11): round the town hall, more than half of its outside
/// walls' length and with gaps between; outside its roof, not over the next plot, and over every window and door in
/// the wall below, for every kind of flower. No home and no other hall has a planted roof yet, and nothing hangs there.
#[test]
fn a_planted_roof_hangs_over_its_edge() {
    let places = SharedPlaces::load(&data()).expect("data/ship/shared_places.ron");
    for p in places.places.iter().filter(|p| p.zone.id != "town-centre") {
        assert!(p.zone.body.hanging().is_empty(), "{}", p.zone.id);
    }
    for id in HomeDesign::built_in_of("homestead") {
        assert!(home(id).hanging().is_empty(), "{id}");
    }
    let hall = &places.places.iter().find(|p| p.zone.id == "town-centre").expect("the town centre").zone.body;
    let hung = hall.hanging();
    // Every side but the one toward the next plot.
    let edges = 34.0 + 55.0 + 48.0 + 18.0 - 1.6 - 1.8 + 7.0;
    let long: f32 = hung.iter().map(|p| p.size.x).sum();
    assert!(long > 0.55 * edges && long < 0.9 * edges, "{long} m of the {edges} m of its edge");
    for p in &hung {
        for x in [-0.5, 0.0, 0.5] {
            let (inner, outer) = (p.point(p.size.x * x, 0.0, -0.05), p.point(p.size.x * x, 0.0, p.size.z + 0.05));
            let roof = |q: Vec3| hall.floors.iter().any(|s| s.roof_eaves.is_some() && s.contains(q.x, q.z));
            assert!(roof(inner) && !roof(outer) && outer.z < hall.depth, "{p:?}");
        }
    }
    for row in rows().iter().filter(|r| !r.colours.is_empty()) {
        // Its lowest leaf, and the top of the highest opening in the walls it hangs down.
        let on_it = |q: Vec3| hung.iter().any(|p| (q - p.at).dot(p.along).abs() < p.size.x * 0.5 + 0.2 && (-0.1..0.6).contains(&(q - p.at).dot(p.out)) && (q.y - p.at.y).abs() < 1.2 && q.y > 2.5);
        let low = hall.bake_flowers(row, true).iter().flat_map(|g| &g.vertices).map(|v| Vec3::from(v.position)).filter(|q| on_it(*q)).fold(f32::MAX, |l, q| l.min(q.y));
        let high = hall.walls.iter().filter(|w| w.part == ShellPart::Walls && w.base == 0.0).flat_map(|w| &w.openings).map(|o| if o.kind == OpeningKind::Door { o.height } else { o.sill + o.height }).fold(0.0, f32::max);
        assert!(low > high && low < 3.4, "{}: it hangs down to {low} m, and a window's top is at {high}", row.id);
        // Leaves all the way down it, not only along its top, where they left a bare dark sheet under them.
        let green = hall.bake_flowers(row, true);
        let leaves = green.iter().filter(|g| g.part == ShellPart::Flowers).nth(1).expect("the leaves");
        let up = |q: Vec3| hung.iter().find(|p| (q - p.at).dot(p.along).abs() < p.size.x * 0.5 && (0.0..0.4).contains(&(q - p.at).dot(p.out))).map(|p| q.y - p.at.y);
        let on: Vec<f32> = leaves.vertices.iter().map(|v| Vec3::from(v.position)).filter(|q| q.y > 2.5).filter_map(up).collect();
        let below = on.iter().filter(|h| **h < -0.1).count();
        assert!(below * 3 > on.len(), "{}: {below} of {} leaf corners on what hangs", row.id, on.len());
    }
}

/// EVERY LAMP POST OUT OF DOORS HAS ITS RING, over people's heads: one round each post with a `post_lamp` at its head in every
/// shared place, right over the post, and nothing of it lower than 1.95 m.
#[test]
fn every_lamp_post_has_a_ring_of_flowers() {
    let places = SharedPlaces::load(&data()).expect("data/ship/shared_places.ron");
    let mut seen = 0;
    for (id, body) in places.places.iter().map(|p| (&p.zone.id, &p.zone.body)) {
        let rings: Vec<Planter> = body.planters().into_iter().filter(|p| p.round).collect();
        let lamps = body.lights.iter().filter(|l| l.type_id == "post_lamp").count();
        assert_eq!(rings.len(), lamps, "{id}: a ring for each lamp post");
        seen += rings.len();
        for row in rows().iter().filter(|r| !r.colours.is_empty()) {
            for near in [true, false] {
                let round = |q: Vec3| rings.iter().find(|p| Vec3::new(q.x - p.at.x, 0.0, q.z - p.at.z).length() < 0.5 && (q.y - p.at.y).abs() < 0.6);
                let on: Vec<Vec3> = body.bake_flowers(row, near).iter().flat_map(|g| g.vertices.iter().map(|v| Vec3::from(v.position))).filter(|q| round(*q).is_some()).collect();
                assert!(rings.is_empty() || on.len() > 200 * rings.len(), "{id}: {} near {near}: {} corners on {} rings", row.id, on.len(), rings.len());
                let low = on.iter().fold(f32::MAX, |l, q| l.min(q.y));
                assert!(low > 1.95, "{id}: {} near {near} hangs down to {low} m", row.id);
            }
        }
    }
    assert!(seen > 40, "the places' lamp posts: {seen}");
}

/// A BOX IS FULL OF WHAT ITS ROW SAYS. Every kind of flower in every house: its leaves and flowers keep to their box
/// and over the ground, each of its colours is there, near by and on a copy, at no more triangles than its header says,
/// a copy at a third of them; and a row with no flowers draws nothing.
#[test]
fn a_box_holds_its_flowers_near_and_far() {
    for row in rows() {
        for id in HomeDesign::built_in_of("homestead") {
            let body = home(id);
            let planters = body.planters();
            let metres: f32 = planters.iter().map(|p| p.size.x).sum();
            let mut cost = [0; 2];
            for (near, cost) in [true, false].into_iter().zip(&mut cost) {
                let groups = body.bake_flowers(&row, near);
                if row.colours.is_empty() {
                    assert!(groups.is_empty(), "{id}: {} draws something", row.id);
                    continue;
                }
                // The boxes, the mound's inside, the leaves, a mesh a colour, and the middles near by.
                let middles = (near && row.middle.is_some()) as usize;
                assert_eq!(groups.len(), 3 + row.colours.len() + middles, "{id}: {} near {near}", row.id);
                assert_eq!(groups.iter().filter(|g| g.part == ShellPart::Trim).count(), 1);
                *cost = groups.iter().map(|g| g.indices.len() / 3).sum();
                for v in groups.iter().flat_map(|g| &g.vertices) {
                    let q = Vec3::from(v.position);
                    let its = |p: &Planter| {
                        let (along, out) = ((q - p.at).dot(p.along).abs(), (q - p.at).dot(p.out));
                        along < p.size.x * 0.5 + 0.2 && out > -0.12 && out < p.size.z + 0.25 && (q.y - p.at.y).abs() < 0.45
                    };
                    assert!(q.y > -0.01 && planters.iter().any(its), "{id}: {} near {near}: {q} is in no box", row.id);
                    assert!((Vec3::from(v.normal).length() - 1.0).abs() < 1e-3, "{id}: {} near {near}: a normal {:?}", row.id, v.normal);
                }
            }
            if !row.colours.is_empty() {
                eprintln!("{id}, {}: {:.0} and {:.0} triangles a metre of {metres:.1}", row.id, cost[0] as f32 / metres, cost[1] as f32 / metres);
                assert!(cost[0] as f32 / metres < 2300.0 && cost[1] * 5 < cost[0] * 3, "{id}: {} costs {cost:?} over {metres:.1} m", row.id);
            }
        }
    }
}
