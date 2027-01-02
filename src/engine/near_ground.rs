//! THE GROUND ROUND YOU WHERE NOTHING STANDS, in the gardens' own meshes, and so with the grass on it (2027-01-01;
//! crates/humanity-ship/src/near_ground.rs says what it is and why). The worker that draws the far homes' pictures
//! (far_plots.rs) tells what each picture's cell is laid in (`covers`); the thread that lays the gardens' ground
//! (plot_gardens.rs `work_out`) lays it where you are (`lay`); engine/surroundings.rs asks for it again as you walk.

use std::collections::BTreeMap;
use std::path::Path;

use humanity_core::vertex::Vertex;
use humanity_ship::gardens::GardenPlan;
use humanity_ship::home_variety::Finishing;
use humanity_ship::near_ground::{laid, Cover, NearGround};
use humanity_ship::plot_floor::Picture;
use humanity_ship::ring_plots::SharedPlaces;
use humanity_ship::ship_structure::ShipStructure;

use crate::engine::far_plots::{garden, house};
use crate::engine::lawns::Heap;
use crate::engine::plot_gardens::lay_area_of;

/// What the cells of each of the pictures `names` are laid in, as the pictures themselves have it (`far_plots::picture`).
pub(crate) fn covers(names: &[Picture], finishing: Option<&Finishing>, shared: &SharedPlaces, data_dir: &Path) -> Vec<Cover> {
    let plans = |found: Vec<(String, GardenPlan)>| found.into_iter().map(|(_, p)| p).collect::<Vec<_>>();
    names
        .iter()
        .map(|name| match shared.of_picture(&name.0) {
            Some(place) => Cover::Place(laid(&plans(GardenPlan::for_place(data_dir, &place.zone.id)), &place.zone.body.zones), name.1.unwrap_or_default()),
            None => Cover::Home(house(finishing, name).map_or_else(Vec::new, |(id, design)| {
                laid(&plans(GardenPlan::for_plot(data_dir, &name.0, id, garden(finishing, name))), &design.body.zones)
            })),
        })
        .collect()
}

/// Lay it round where the homes of `ship` stand round (`ShipStructure::stands_round`), beside what `plot_gardens::ground_meshes` laid.
pub(crate) fn lay(near: &NearGround, ship: &ShipStructure, ground: &mut BTreeMap<String, (Vec<Vertex>, Vec<u32>)>, heaps: &mut Vec<Heap>) {
    for piece in near.round(ship, ship.stands_round()) {
        lay_area_of(ground, heaps, &piece.area, &[], |at| piece.at(at));
    }
}
