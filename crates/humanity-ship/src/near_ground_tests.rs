//! The ground round you where nothing stands (near_ground.rs), on the world ship's own cells.

use super::*;
use crate::drums::Drums;
use crate::home_variety::Recipe;
use crate::plot_floor::{Deal, Picture};
use crate::ring_plots::{cell_designs, world_ship, SharedPlaces};
use crate::ship_gen::{generate, GenData};
use crate::ship_looks::ShipLooks;
use crate::ship_structure::HomeDesign;
use crate::streets::Streets;

fn data_dir() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
}

/// The world ship, and its first ring's cells laid as the game lays them, but that every home has its kind's usual garden.
fn aboard() -> (ShipStructure, NearGround) {
    let dir = data_dir();
    let d = GenData::load(&dir).expect("the generator's data loads");
    let drums = Drums::load(&dir).expect("drums.ron loads");
    let order = &d.orders.iter().find(|(id, _)| *id == drums.world_ship).expect("the world ship's order").1;
    let plan = generate(&drums.world_ship, order, &d.rules, &d.bow);
    let shared = SharedPlaces::load(&dir).expect("shared_places.ron");
    let (streets, looks) = (Streets::load(&dir).expect("kinds.ron"), ShipLooks::load(&dir).expect("looks.ron"));
    let mut pictures: Vec<Picture> = Vec::new();
    let ring = &plan.rings[0];
    let deal = Deal {
        rules: &d.rules,
        ship: &plan.order_id,
        ring: 0,
        designs: &cell_designs(&d.rules),
        places: &shared.pictures(),
        models: &|k| Recipe::load(&dir, k).map(|r| r.models),
        far: drums.far_plots,
        streets: &streets,
        looks: &looks,
    };
    let floor = PlotFloor::new(&ring.grid, ring.x0, &deal, &mut pictures);
    let plans = |found: Vec<(String, GardenPlan)>| found.into_iter().map(|(_, p)| p).collect::<Vec<_>>();
    let cover = |p: &Picture| match shared.of_picture(&p.0) {
        Some(place) => Cover::Place(laid(&plans(GardenPlan::for_place(&dir, &place.zone.id)), &place.zone.body.zones), p.1.expect("its half")),
        None => Cover::Home(laid(&plans(GardenPlan::for_plot(&dir, &p.0, &p.0, None)), &HomeDesign::built_in_ref(&p.0).unwrap_or_else(|| panic!("{} is built in", p.0)).body.zones)),
    };
    let covers = pictures.iter().map(cover).collect();
    (world_ship(&dir).expect("the world ship"), NearGround::new(ring, &d.rules, &floor, covers))
}

/// From where to where a piece lies, ship metres: its low x and z, and its high ones.
fn lies(p: &Piece) -> (f32, f32, f32, f32) {
    let (a, b) = (p.at(p.area.from), p.at(p.area.to));
    (a.x.min(b.x), a.z.min(b.z), a.x.max(b.x), a.z.max(b.z))
}

/// WHEREVER YOU STAND, WHAT IS BARE HAS ITS GROUND (2027-01-01, the walk through every place): in the second town's middle, in the
/// pasture, on the rows kept free behind the glass front and between homes nobody can have yet, where the floor was one flat green; each
/// piece lies in its own cell or on that cell's verge, no two pieces of one cell's lie over each other, and no plot that stands has any.
#[test]
fn near_ground_covers_every_cell_nothing_stands_on() {
    let (mut ship, near) = aboard();
    let lawns = crate::lawns::Lawns::load(&data_dir()).expect("lawns.ron");
    // How much of what lies round you has a ground, and how much of it grass, at the least: in the second town's middle the paved
    // square and the homes that stand beside it are more than half, half the pasture's round is the Hub Green, and a home not open yet
    // has its picture's house on it, which brings its own floor.
    let places = [("the second town", (115.0, 1850.0), 0.8, 0.35), ("the pasture", (1408.0, 20.0), 0.8, 0.4), ("the free rows", (-1150.0, 27.0), 0.8, 0.5), ("homes not open yet", (71.0, 2500.0), 0.5, 0.25)];
    for (what, at, ground, green) in places {
        ship.around = Some(at);
        let pieces = near.round(&ship, at);
        let stands: Vec<(f32, f32, f32, f32)> = ship.standing_plots().iter().map(|p| (p.origin.0, p.origin.2, p.origin.0 + p.size.0, p.origin.2 + p.size.2)).collect();
        let round = ship.floor.as_ref().expect("its floor").round_m() as f32;
        let holds = |r: &(f32, f32, f32, f32), (x, z): (f32, f32)| [-round, 0.0, round].iter().any(|w| r.0 <= x && x <= r.2 && r.1 <= z + w && z + w <= r.3);
        // Every two metres for 30 m round: how much of it has a ground, or a plot that stands.
        let spots: Vec<(f32, f32)> = (-15..=15).flat_map(|i| (-15..=15).map(move |k| (at.0 + 2.0 * i as f32, at.1 + 2.0 * k as f32))).collect();
        let shared = ship.zones.iter().filter(|z| z.id != HOME_ZONE_ID && z.origin.1.abs() < 1.0).map(|z| (z.origin.0, z.origin.2, z.origin.0 + z.body.width, z.origin.2 + z.body.depth));
        let grounds: Vec<(f32, f32, f32, f32)> = pieces.iter().map(lies).chain(stands.iter().copied()).chain(shared).collect();
        let covered = spots.iter().filter(|s| grounds.iter().any(|r| holds(r, **s))).count();
        let grows = spots.iter().filter(|s| pieces.iter().any(|p| lawns.on(&p.area.look).is_some() && holds(&lies(p), **s))).count();
        println!("{what}: {} pieces, {covered} of {} spots have a ground and {grows} grow", pieces.len(), spots.len());
        assert!(!pieces.is_empty(), "{what} has no ground told at all");
        // The rest is streets.
        assert!(covered as f32 > ground * spots.len() as f32, "{what}: {covered} of {} spots have a ground", spots.len());
        assert!(grows as f32 > green * spots.len() as f32, "{what}: grass grows at {grows} of {} spots", spots.len());
        for (i, p) in pieces.iter().enumerate() {
            let r = lies(p);
            assert!(r.2 > r.0 && r.3 > r.1, "{what}: {p:?} has no size");
            assert!(stands.iter().all(|s| r.0.max(s.0) + 0.05 >= r.2.min(s.2) || r.1.max(s.1) + 0.05 >= r.3.min(s.3)), "{what}: {p:?} lies on a plot that stands");
            let over = |q: &&Piece| {
                let o = lies(q);
                let both = [p, q].iter().all(|k| k.area.look == PASTURE || k.area.look == VERGE);
                both && r.0.max(o.0) + 0.05 < r.2.min(o.2) && r.1.max(o.1) + 0.05 < r.3.min(o.3)
            };
            if let Some(q) = pieces[..i].iter().find(over) {
                panic!("{what}: {p:?} lies over {q:?}");
            }
        }
    }
}

/// A place of a town still to come lies as its picture has it: its plan's own ground, and grass on all the rest of its two cells.
#[test]
fn near_ground_lays_a_town_to_come_in_both_its_rows() {
    let (mut ship, near) = aboard();
    let (along, around) = (near.along_m, near.around_m);
    let (cell, laid) = near
        .what
        .iter()
        .enumerate()
        .find_map(|(n, w)| match near.covers.get(w.as_ref()?.0)? {
            Cover::Place(laid, 0) if n as u64 % near.columns > 24 && n as u64 % near.columns + 24 < near.columns && !laid.is_empty() => Some((n as u64, laid.clone())),
            _ => None,
        })
        .expect("a town's place with a plan, far from Main Street");
    let (row, col) = (cell / near.columns, cell % near.columns);
    let floor = ship.floor.clone().expect("its floor");
    let corner = floor.cell_corner(near.rows[row as usize], col).as_vec3();
    let at = (corner.x + along, corner.z + around / 2.0);
    ship.around = Some(at);
    let here: Vec<Piece> = near.round(&ship, at).into_iter().filter(|p| p.area.look != VERGE).collect();
    for (area, _) in &laid {
        assert!(here.iter().any(|p| &p.area == area && (p.corner - corner).length() < 1e-3), "{} is laid", area.look);
    }
    let all = (corner.x, corner.z, corner.x + 2.0 * along, corner.z + around);
    let rects: Vec<_> = here.iter().map(lies).collect();
    let left: f32 = rect_without(all, &rects).iter().map(|r| (r.2 - r.0) * (r.3 - r.1)).sum();
    assert!(left < 0.01 * 2.0 * along * around, "{left} m2 of it is bare");
}

/// The pasture's ground is the ring's own floor to look at, or an edge would go along with you where it ends.
#[test]
fn near_ground_has_the_colours_of_the_rings_floor() {
    let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
    let (a, b) = (looks.of(PASTURE), looks.of("soil_on_steel_deck"));
    assert_eq!((a.colour, a.second, a.size_m, a.roughness), (b.colour, b.second, b.size_m, b.roughness));
    assert!(crate::lawns::Lawns::load(&data_dir()).expect("lawns.ron").on(PASTURE).is_some(), "nothing grows on it");
}
