//! WHAT PEOPLE WALK ON OUT OF DOORS (2026-12-24, BUG-NEW-4): the streets, the front walks from them to the homes and
//! the shared places, and what no room of an open shared place covers, its paths. The ring's streets are laid band by band
//! (streets.rs: sidewalks, planted strips, road), as the far ones are drawn (`plot_floor`), and all the rest in one look
//! (`street_look`: the `floor` of the zone type "street", data/blueprints/zone_types.ron), over the zone's own floor.
//!
//! WHY. A zone's floor is drawn in its shell's material, steel unless its file says otherwise, and a street's body
//! has no file. So the streets were the deck's bare steel: with no joint or grain to see, and at noon white, for steel
//! sends back 0.55 of the light and concrete slabs 0.37.
//!
//! What a garden plan lays (`gardens::GardenPlan::ground_on`) lies in its room, and the rooms are left out here, so
//! nothing is laid twice at one height. Indoors a floor stays its shell's: that is the room's own to choose.

use glam::Vec3;

use crate::home_structure::rect_without;
use crate::lifts::floor_openings;
use crate::neighbours::NeighbourView;
use crate::ring_plots::STREET_PURPOSE;
use crate::ship_structure::{CorridorAxis, ShipStructure, CORRIDOR_SURFACE_EPS, HOME_ZONE_ID};
use crate::streets::{Streets, Way};
use crate::zone_finder::{ZoneIndex, Zones};

/// The look (data/ship/looks.ron's material id) of every way that is no street of a ring; None where the zone type names
/// none, and then they are the deck.
pub fn street_look() -> Option<&'static str> {
    crate::structure::zone_type(STREET_PURPOSE)?.floor.as_deref()
}

/// One piece of them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Paved {
    /// Its low and its high corner, in ship metres, at the height of the floor it lies on.
    pub lo: Vec3,
    pub hi: Vec3,
    /// Which of the streets' looks it is laid in (`Streets::looks`); None is `street_look`.
    pub look: Option<usize>,
}

/// Every piece of the ways people walk out of doors on `ship`, `view` its neighbours. `streets`: what lies across a
/// ring's streets; without it, or on a ship with no ring's floor, they are laid in one look too. A front walk's floor is
/// drawn a centimetre over the zones' it joins, and so is its paving.
pub fn paved_ways(ship: &ShipStructure, view: &NeighbourView, streets: Option<&Streets>) -> Vec<Paved> {
    let index = ZoneIndex::of(ship);
    let zones: Zones = index.on(ship);
    let bands = ship.floor.as_ref().zip(streets);
    let mut out = Vec::new();
    for (zi, z) in ship.zones.iter().enumerate().filter(|(_, z)| z.body.open_roof && z.id != HOME_ZONE_ID) {
        let o = z.origin_vec();
        let mut holes = floor_openings(zones, zi);
        if let Some((floor, streets)) = bands.filter(|_| z.purpose == STREET_PURPOSE) {
            for s in streets.near(floor, z) {
                let whole = (s.from.0 as f32 - o.x, s.from.1 as f32 - o.z, s.to.0 as f32 - o.x, s.to.1 as f32 - o.z);
                let pieces = rect_without(whole, &holes);
                out.extend(pieces.into_iter().map(|(x0, z0, x1, z1)| Paved { lo: o + Vec3::new(x0, 0.0, z0), hi: o + Vec3::new(x1, 0.0, z1), look: Some(s.look) }));
            }
            continue;
        }
        let on_the_floor = z.body.zones.iter().filter(|r| r.origin.1.abs() < 1e-3);
        holes.extend(on_the_floor.map(|r| (r.origin.0, r.origin.2, r.origin.0 + r.size.0, r.origin.2 + r.size.2)));
        let pieces = rect_without((0.0, 0.0, z.body.width, z.body.depth), &holes);
        out.extend(pieces.into_iter().map(|(x0, z0, x1, z1)| Paved { lo: o + Vec3::new(x0, 0.0, z0), hi: o + Vec3::new(x1, 0.0, z1), look: None }));
    }
    // A walk onto a path along the ring lies on the path's sidewalk, and is laid as it is.
    let sidewalk = bands.and_then(|(_, s)| s.laid(Way::Avenue, f64::INFINITY).first().and_then(|b| b.look));
    let own = ship.corridors.iter().filter_map(|c| ship.corridor_geometry_by(&zones, c).ok());
    let theirs = view.neighbours.iter().filter_map(|n| n.tube.clone());
    for g in own.chain(theirs).filter(|g| g.ground.is_some()) {
        let y = g.floor_y + CORRIDOR_SURFACE_EPS;
        let (a, b) = g.footprint();
        out.push(Paved { lo: Vec3::new(a.0, y, a.1), hi: Vec3::new(b.0, y, b.1), look: sidewalk.filter(|_| g.axis == CorridorAxis::Z) });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::neighbours::neighbour_view;
    use crate::ring_plots::world_ship;
    use crate::ship_looks::ShipLooks;

    fn data_dir() -> std::path::PathBuf {
        std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data")
    }


    /// NOBODY WALKS ON THE BARE DECK OUT OF DOORS (BUG-NEW-4): every street is paved all over but for the ways up
    /// through it, and so is all of an open shared place that no room of it covers; every front walk over open ground is
    /// paved from end to end; no two pieces lie over one another at one height; and the looks they are laid in are ones
    /// data/ship/looks.ron has.
    #[test]
    fn nobody_walks_on_the_bare_deck_out_of_doors() {
        let look = street_look().expect("zone_types.ron says what a street is laid in");
        let looks = ShipLooks::load(&data_dir()).expect("looks.ron");
        assert_eq!(looks.of(look).material, look, "looks.ron has no {look}");

        let ship = world_ship(&data_dir()).expect("the world ship reads");
        let view = neighbour_view(&ship);
        let bands = Streets::load(&data_dir()).expect("streets.ron");
        let ways = paved_ways(&ship, &view, Some(&bands));
        let zones: Zones = (&ship).into();
        let mut streets = 0;
        for (zi, z) in ship.zones.iter().enumerate().filter(|(_, z)| z.purpose == STREET_PURPOSE) {
            let o = z.origin_vec();
            // How much of the street a piece covers: a path's goes on past the edge of its zone.
            let on = |w: &Paved| {
                let (x, d) = (w.hi.x.min(o.x + z.body.width) - w.lo.x.max(o.x), w.hi.z.min(o.z + z.body.depth) - w.lo.z.max(o.z));
                f64::from(x.max(0.0)) * f64::from(d.max(0.0))
            };
            let paved: f64 = ways.iter().filter(|w| (w.lo.y - o.y).abs() < 1e-4).map(on).sum();
            let open: f64 = floor_openings(zones, zi).iter().map(|h| f64::from(h.2 - h.0) * f64::from(h.3 - h.1)).sum();
            let whole = f64::from(z.body.width) * f64::from(z.body.depth);
            assert!((paved + open - whole).abs() < whole * 1e-3, "{}: {paved} m2 are paved and {open} open of {whole}", z.id);
            streets += 1;
        }
        assert!(streets > 6, "only {streets} streets");

        // Wherever a person stands in an open shared place, they stand in a room of it or on a paved way.
        let mut places = 0;
        for (zi, z) in ship.zones.iter().enumerate().filter(|(_, z)| z.purpose != STREET_PURPOSE && z.body.open_roof) {
            let o = z.origin_vec();
            let openings = floor_openings(zones, zi);
            for i in 0..400u32 {
                let (x, d) = ((i % 20) as f32 + 0.5, (i / 20) as f32 + 0.5);
                let (x, d) = (x / 20.0 * z.body.width, d / 20.0 * z.body.depth);
                let within = |(x0, z0, x1, z1): (f32, f32, f32, f32)| x >= x0 && x <= x1 && d >= z0 && d <= z1;
                let in_a_room = z.body.zones.iter().any(|r| within((r.origin.0, r.origin.2, r.origin.0 + r.size.0, r.origin.2 + r.size.2)));
                let paved = ways.iter().any(|&Paved { lo, hi, .. }| (lo.y - o.y).abs() < 1e-4 && within((lo.x - o.x, lo.z - o.z, hi.x - o.x, hi.z - o.z)));
                assert!(in_a_room || paved || openings.iter().any(|h| within(*h)), "{}: bare deck at ({x}, {d})", z.id);
            }
            places += 1;
        }
        assert!(places > 2, "only {places} open shared places");

        let walks = ways.iter().filter(|w| (w.lo.y - CORRIDOR_SURFACE_EPS).abs() < 1e-4).count();
        assert!(walks >= view.neighbours.iter().filter(|n| n.tube.as_ref().is_some_and(|g| g.ground.is_some())).count() && walks > 10, "only {walks} front walks");
        for (i, &Paved { lo: alo, hi: ahi, .. }) in ways.iter().enumerate() {
            for &Paved { lo: blo, hi: bhi, .. } in &ways[i + 1..] {
                let over = (ahi.x.min(bhi.x) - alo.x.max(blo.x)).max(0.0) * (ahi.z.min(bhi.z) - alo.z.max(blo.z)).max(0.0);
                assert!((alo.y - blo.y).abs() > 1e-3 || over < 0.01, "{alo}..{ahi} and {blo}..{bhi} lie over one another");
            }
        }
    }
}
