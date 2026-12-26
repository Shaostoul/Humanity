//! THE TREES ALONG THE TOWNS' STREETS (2026-12-25, crates/humanity-ship/src/street_trees.rs): they stand on every stretch of
//! them, in the planted strips, drawn as a garden's trees are, and nobody walks or drives into a branch.

use super::tests::ship_on_p1;
use super::*;
use crate::renderer::tree_mesh::grown_tree;
use crate::renderer::tree_mesh::Detail;
use humanity_ship::street_lamps::StreetLamps;
use humanity_ship::streets::Way;

const CHERRIES: &str = "street_cherries";

fn data() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The lone plants of garden plan `id`, as the game reads them.
fn trees_of(id: &str) -> Vec<LonePlant> {
    let beds = plan_beds(&data(), id, &[]);
    lone_plants(id, &beds, &|bed| Some((bed.crop.clone()?, None)), &|_| 1)
}

/// MAIN STREET HAS ITS TREES FROM END TO END, AND SO HAS EVERY TOWN'S STREET: eight of them, each planted from the ring's first
/// street to its last without a gap, the towns taking the plans in turn; and in Main Street every tree stands on a strip that is
/// laid there.
#[test]
fn every_towns_street_is_planted() {
    let ship = ship_on_p1();
    let floor = ship.floor.as_ref().expect("the steel ship's floor");
    let (first, pitch) = floor.streets_x();
    let plans = plot_plans(&ship, &data());
    let all = stretches(floor);
    let towns: BTreeSet<usize> = all.iter().map(|(town, _)| *town).collect();
    assert_eq!(towns.len(), 8, "a street with a town centre for each of the eight towns: {towns:?}");
    let mut stand = 0;
    for town in &towns {
        let of: Vec<Stretch> = all.iter().filter(|(t, _)| t == town).map(|(_, s)| *s).collect();
        for (k, s) in of.iter().enumerate() {
            assert!((f64::from(s.corner.0) - (first + k as f64 * pitch)).abs() < 1e-2, "town {town}: stretch {k} begins at {}", s.corner.0);
            let here = plans.get(&format!("{STREET}{}", s.name())).and_then(|l| l.first()).unwrap_or_else(|| panic!("town {town}: nothing stands on stretch {k}"));
            assert_eq!(here.0, if town % 2 == 0 { CHERRIES } else { "street_maples" }, "town {town}");
            assert_eq!(Stretch::of_name(floor, &s.name()), Some(*s));
        }
        assert!(floor.ends_x[1] - (first + of.len() as f64 * pitch) < pitch, "town {town}'s trees end {} stretches along", of.len());
        stand += of.len();
    }
    assert_eq!(stand, plans.keys().filter(|k| k.starts_with(STREET)).count());
    // Main Street, round the home: on the ground that is laid there.
    let view = humanity_ship::neighbours::neighbour_view(&ship);
    let streets = Streets::load(&data()).expect("streets.ron");
    let strip = streets.looks().iter().position(|l| *l == "street_strip").expect("streets.ron lays a strip");
    let strips: Vec<_> = humanity_ship::paved_ways::paved_ways(&ship, &view, Some(&streets)).into_iter().filter(|w| w.look == Some(strip)).collect();
    let main = all.iter().filter(|(town, s)| *town == 0 && s.corner.0 > -100.0 && s.corner.0 < 60.0).map(|(_, s)| Vec3::from(s.corner));
    let mut seen = 0;
    for corner in main {
        for tree in trees_of(CHERRIES) {
            let at = corner + tree.pos;
            seen += 1;
            assert!(strips.iter().any(|w| at.x > w.lo.x && at.x < w.hi.x && at.z > w.lo.z && at.z < w.hi.z && (at.y - w.hi.y).abs() < 0.03), "the {} at {at:?} stands on no strip", tree.crop);
        }
    }
    assert!(seen >= 16, "{seen} trees along Main Street by the home");
}

/// NOBODY WALKS OR DRIVES INTO A BRANCH (the orchestrator, for the operator: "branches stay clear of the roads, the lamps and
/// people's windows"). Every tree of every street's plan, as it is grown, turned and drawn, near and farther off: its trunk in a
/// strip that is not open there; over the road nothing of it lower than an ambulance is tall, over a sidewalk nothing lower than a
/// tall person reaches; no twig past the street's edge, where the homes and the halls begin; and none in a lamp.
///
/// Seen red 2026-12-25 with the trees as they stand in a wood: "14 of 16 trees in the way", their branches from 1.89 m up over the road,
/// from 1.82 m over a sidewalk and up to 1.08 m past the street's edge.
#[test]
fn a_streets_trees_leave_the_way_clear() {
    /// An ambulance with its lights, metres, with a hand's breadth to spare.
    const OVER_ROAD_M: f32 = 2.9;
    /// A person of two metres with an arm half up.
    const OVER_WALK_M: f32 = 2.2;
    /// From a twig to a lamp's pole: the shade's half and a hand's breadth.
    const OFF_LAMP_M: f32 = 0.5;
    /// The trunk's foot from the strip's edge.
    const TRUNK_M: f64 = 0.15;
    let ship = ship_on_p1();
    let (town, s) = stretches(ship.floor.as_ref().expect("a floor"))[0];
    assert_eq!(town, 0);
    let streets = Streets::load(&data()).expect("streets.ron");
    let lamps = StreetLamps::load(&data()).expect("street_lamps.ron");
    let posts: Vec<glam::Vec2> = lamps.avenues.iter().flat_map(|r| (0..=r.count).map(move |k| glam::Vec2::new((r.first_m + f64::from(k) * f64::from(s.size.0) / f64::from(r.count)) as f32, r.in_town_m as f32))).collect();
    let bands = streets.laid(Way::TownAvenue, f64::from(s.size.1));
    let looks = streets.looks();
    let look_at = |z: f64| bands.iter().find(|b| (b.from..b.to).contains(&z)).and_then(|b| b.look).map(|l| looks[l]);
    let text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
    let visuals = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
    let (mut said, mut wrong, mut plans) = (Vec::new(), Vec::new(), 0);
    for (id, _) in GardenPlan::load_all(&data()).into_iter().filter(|(_, p)| p.place.as_deref() == Some(TOWN_STREET)) {
        plans += 1;
        let trees = trees_of(&id);
        assert!(trees.len() >= 8, "{id}: {} trees to a stretch", trees.len());
        for tree in trees {
            let (spot, yaw, tall) = far_placement(&tree, true);
            let foot = tree.pos + spot;
            let (x, z) = (f64::from(foot.x), f64::from(foot.z));
            let planted = [-TRUNK_M, TRUNK_M].iter().all(|d| look_at(z + d) == Some("street_strip") && !streets.open_at(x + d));
            let def = visuals.get(&tree.crop).unwrap_or_else(|| panic!("{id}: {} has no recipe", tree.crop));
            // Lowest over the road and over a sidewalk; the nearest to the street's edge, and to a lamp.
            let mut least = [f32::MAX; 4];
            for detail in [Detail::Full, Detail::Plain] {
                let grown = grown_tree(&tree.crop, def, garden_tree_stage(tree.t), 0.0, detail).expect("it stands as a tree");
                let parts = std::iter::once(&grown.packed).chain(grown.planet.iter().flat_map(|p| p.meshes()));
                for v in parts.flat_map(|m| &m.vertices) {
                    let p = foot + Quat::from_rotation_y(yaw) * (Vec3::from(v.position) * Vec3::new(1.0, tall, 1.0));
                    match look_at(f64::from(p.z)) {
                        Some("street_strip") => {}
                        Some("street_sidewalk") => least[1] = least[1].min(p.y),
                        _ => least[0] = least[0].min(p.y),
                    }
                    least[2] = least[2].min(p.z).min(s.size.1 - p.z);
                    least[3] = posts.iter().map(|l| l.distance(glam::Vec2::new(p.x, p.z))).fold(least[3], f32::min);
                }
            }
            let what = format!("{id}: the {} at ({x:.2}, {z:.2}): over the road {:.2} m up, over the sidewalk {:.2} m, {:.2} m from the edge, {:.2} m from a lamp, in a strip: {planted}", tree.crop, least[0], least[1], least[2], least[3]);
            if !planted || least[0] < OVER_ROAD_M || least[1] < OVER_WALK_M || least[2] < 0.0 || least[3] < OFF_LAMP_M {
                wrong.push(what.clone());
            }
            said.push(what);
        }
    }
    println!("{}", said.join("\n"));
    assert!(plans >= 2, "{plans} plans for the streets");
    assert!(wrong.is_empty(), "{} of {} trees in the way:\n{}", wrong.len(), said.len(), wrong.join("\n"));
}

/// THEY ARE DRAWN AS A GARDEN'S TREES ARE: from the middle of Main Street each tree of the stretch you stand on once, by itself, on
/// the paving's level; and from far down the street the stretch's as pictures.
#[test]
fn main_streets_trees_are_drawn() {
    let ship = ship_on_p1();
    let floor = ship.floor.as_ref().expect("a floor");
    let s = stretches(floor).into_iter().map(|(_, s)| s).find(|s| s.corner.0 > -20.0).expect("a stretch by the home");
    let corner = Vec3::from(s.corner);
    let view = humanity_ship::neighbours::neighbour_view(&ship);
    let plans = plot_plans(&ship, &data());
    let text = std::fs::read_to_string(data().join("plants_visual.ron")).expect("data/plants_visual.ron");
    let visuals = PlantVisualRegistry::from_ron(&text).expect("data/plants_visual.ron parses");
    let lone = BTreeMap::from([(CHERRIES.to_string(), trees_of(CHERRIES))]);
    let slots = |k: &str| k.contains("tree:cherry_blossom").then(|| vec![(7, 1)]);
    let eye = corner + Vec3::new(s.size.0 * 0.5, 1.7, s.size.1 * 0.5);
    let mut out = Vec::new();
    tree_draws(&ship, &view, &plans, None, eye, &lone, &visuals, &slots, &mut out);
    let here: Vec<Vec3> = out.iter().map(|r| r.position).filter(|p| p.x > corner.x && p.x < corner.x + s.size.0 && p.z > corner.z && p.z < corner.z + s.size.1).collect();
    for tree in &lone[CHERRIES] {
        let at = corner + tree.pos;
        let drawn = here.iter().filter(|p| (**p - at).length() < 0.3).count();
        assert!((1..=2).contains(&drawn), "the tree at {at:?} is drawn {drawn} times of {here:?}");
        assert!((at.y - floor.ground_y(f64::from(at.x), f64::from(at.z)).expect("on the ring") as f32).abs() < 1e-3, "it stands on the street");
    }
    let mut out = Vec::new();
    let pictured = draws(&ship, &view, &plans, None, eye + Vec3::new(300.0, 0.0, 0.0), true, &|_| None, &mut out);
    assert!(pictured.iter().any(|p| p.garden == CHERRIES && p.origin == corner), "from 300 m down the street they are pictures");
    assert!(planted_gardens(&ship, &view, None, &plans).contains(CHERRIES), "they are built");
}
