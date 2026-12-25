//! WHERE THE HOMES ARE ON A SHIP (2026-12-23): is somebody at a home, whosever it is? A server asks it before one person's blow
//! takes anything from another (crates/humanity-systems/src/people_blows.rs). It knows every plot, and nothing of the walls and
//! doors people have on them.
//!
//! A home is its plot, from edge to edge, with the garden, and all that is under it: the lift's shaft and the room at its foot
//! (`ring_plots::HomePod`). A park or a commons is nobody's home, though it has a plot.

use glam::Vec3;

use crate::build_frames::box_holds;
use crate::ring_plots::shared_cell_plot;
use crate::ship_structure::ShipStructure;
use crate::zone_finder::Near;

/// The box of every home, its corner and its size, and which stand where: the whole ring has 16,000.
#[derive(Debug, Clone, Default)]
pub struct Homes {
    boxes: Vec<(Vec3, Vec3)>,
    near: Near,
}

impl Homes {
    pub fn of(ship: &ShipStructure) -> Homes {
        let homes = ship.plots.iter().filter(|p| shared_cell_plot(&p.id).is_none());
        // How far under a home its pod's floor is: the same under every one, though a ship builds only your own.
        let down = ship.pod.as_ref().map_or(0.0, |pod| pod.at.1.min(0.0));
        let boxes: Vec<(Vec3, Vec3)> = homes
            .map(|p| {
                let (low, high) = p.aabb();
                let low = low + Vec3::Y * down;
                (low, high - low)
            })
            .collect();
        Homes { near: Near::of(boxes.iter().map(|(low, size)| [low.x, low.z, low.x + size.x, low.z + size.z])), boxes }
    }

    /// Is somebody whose feet are at `feet` at a home?
    pub fn hold(&self, feet: Vec3) -> bool {
        self.near.around([feet.x, feet.z, feet.x, feet.z]).into_iter().any(|i| box_holds(self.boxes[i].0, self.boxes[i].1, feet))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// On the ship as it is: in the middle of a plot, at its edge, on its upper floor and in the room at the foot of its lift
    /// somebody is at a home. On the street in front of it, in a park and in the mall they are not.
    ///
    /// RED 2026-12-23 with each of: the room below is no home; a park is a home.
    #[test]
    fn a_home_is_its_plot_and_what_is_under_it() {
        let ship = ShipStructure::ship_for_relay(&humanity_core::storage::data_dir()).unwrap();
        let homes = Homes::of(&ship);
        let (mut of_people, mut shared) = (0, 0);
        for p in &ship.plots {
            let (low, high) = p.aabb();
            let middle = Vec3::new((low.x + high.x) * 0.5, low.y, (low.z + high.z) * 0.5);
            if shared_cell_plot(&p.id).is_some() {
                assert!(!homes.hold(middle), "{} is everybody's", p.id);
                shared += 1;
                continue;
            }
            of_people += 1;
            for at in [middle, middle + Vec3::Y * 3.0, low + Vec3::new(0.2, 0.0, 0.2), high - Vec3::new(0.2, high.y - low.y, 0.2)] {
                assert!(homes.hold(at), "{at} is on {}", p.id);
            }
            let pod = ship.pod.as_ref().expect("every home has a room at the foot of its lift").under(p);
            let foot = pod.origin_vec() + Vec3::new(4.0, 0.0, 4.0);
            assert!(foot.y < low.y - 10.0 && homes.hold(foot), "{foot} is under {}", p.id);
            for (out, d) in [(Vec3::NEG_X, low), (Vec3::X, high), (Vec3::NEG_Z, low), (Vec3::Z, high)] {
                let past = Vec3::new(d.x, low.y, d.z) + out * 0.5;
                let next = ship.plots.iter().any(|q| q.id != p.id && { let (a, b) = q.aabb(); (a.x..=b.x).contains(&past.x) && (a.z..=b.z).contains(&past.z) });
                assert!(next || !homes.hold(past), "{past} is past the edge of {}", p.id);
            }
        }
        assert!(of_people > 10 && shared > 0, "{of_people} homes and {shared} shared plots");
        let mall = ship.zones.iter().find(|z| z.id == "mall").unwrap().origin_vec();
        assert!(!homes.hold(mall + Vec3::new(50.0, 0.0, 30.0)));
    }
}
