//! THE SIGNS OF THE TRAM STOP YOU ARE IN (2027-01-01, docs/design/ship-network.md section 4): the map of the line, on which the trams go
//! along as they do outside, and the boards that lead to them, to the lifts and to the hall (data/ways/signs.ron `stops`,
//! crates/humanity-ship/src/ways/halls/signs/stops.rs). One stop's alone is on the graphics card: the next one is hundreds of metres off.
//!
//! COST: one draw for all of a stop's signs and one for each tram on each of its maps, of which a stop has three. Nothing is sent: the trams
//! on the map are where the timetable says they are.

use std::sync::Arc;

use glam::{Quat, Vec3};
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::tram::{foot_id, platform_id, station_id, Track};
use humanity_ship::ways::carts::Moving;
use humanity_ship::ways::halls::signs::stops::{Corners, OnMap};
use humanity_ship::ways::halls::Halls;
use humanity_ship::ways::lowest::{Lowest, Side};

use crate::engine::state::EngineState;
use crate::engine::ways_look::{self, SEEN_FROM_M};
use crate::renderer::RenderObject;

/// From how far a stop's signs are drawn, metres: seen from the hall too, in at its doors.
const SEEN_M: f32 = 60.0;

#[derive(Default)]
pub(crate) struct StopSigns(Option<Hung>);

/// A stop's signs.
struct Hung {
    of: (Arc<Moving>, Arc<Halls>),
    stop: String,
    /// Where the line calls: another ship's map is another.
    stops_m: Vec<f64>,
    corner: Vec3,
    /// By which row of `made_of` they wear, as `ways.make` gives them: its signs, and a tram on its maps.
    meshes: Vec<(usize, usize)>,
    car: Vec<(usize, usize)>,
    maps: Vec<OnMap>,
}

/// Where the rooms of a stop are.
fn corners(ship: &ShipStructure, stop: &str) -> Option<Corners> {
    let at = |id: String| ship.zones.iter().rev().find(|z| z.id == id).map(|z| z.origin_vec());
    Some(Corners { hall: at(station_id(stop))?, platform: at(platform_id(stop))?, foot: at(foot_id(stop))? })
}

/// The hall the door at the stop's foot opens into.
fn hall_behind(low: &Lowest, foot: Vec3) -> Option<usize> {
    let strip = low.strip_at(f64::from(foot.x))?;
    let near = |z: [f64; 2]| ((z[0] + z[1]) * 0.5 - f64::from(foot.z)).abs() < 30.0;
    low.through.iter().find(|t| t.strip == strip && near(t.opening.z)).map(|t| if t.side == Side::Fore { strip } else { strip + 1 })
}

/// The stop nearest the eye, if it is near.
fn stop_at<'a>(tracks: &'a [Track<'a>], eye: Vec3) -> Option<(&'a Track<'a>, usize)> {
    let far = |t: &Track<'_>, n: usize| (t.from + Vec3::X * t.stops_m[n] as f32).distance(eye);
    let all = tracks.iter().flat_map(|t| (0..t.stops_m.len()).map(move |n| (t, n)));
    all.map(|(t, n)| (far(t, n), t, n)).filter(|s| s.0 < SEEN_M).min_by(|a, b| a.0.total_cmp(&b.0)).map(|(_, t, n)| (t, n))
}

/// The signs and the trams on the maps, into the frame's list (frame_lists_home.rs), after the halls themselves.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let eye = state.camera.effective_position();
    let now = state.trams.now_s();
    let low = ways_look::lowest(state).filter(|l| l.under_the_deck(eye, SEEN_FROM_M)).cloned();
    let (moving, halls) = (state.zone_view.moving(), state.zone_view.halls().map(|(h, _)| h));
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (own, ways, r) = (&mut state.stop_signs.0, &mut state.ways, &mut gpu.renderer);
    let tracks = match (&low, &state.gui_state.build.ship_structure) {
        (Some(_), Some(ship)) => ship.tram_tracks(),
        _ => Vec::new(),
    };
    let here = stop_at(&tracks, eye);
    let stays = own.as_ref().is_some_and(|h| {
        let of = moving.as_ref().zip(halls.as_ref()).is_some_and(|(m, l)| Arc::ptr_eq(m, &h.of.0) && Arc::ptr_eq(l, &h.of.1));
        humanity_core::reuse::enabled() && of && here.is_some_and(|(t, n)| t.line.calls_at[n] == h.stop && t.stops_m == h.stops_m)
    });
    if !stays {
        for (_, slot) in own.take().into_iter().flat_map(|h| h.meshes.into_iter().chain(h.car)) {
            ways.give_back(r, slot);
        }
    }
    let (Some((track, n)), Some(low), Some(moving), Some(halls), Some(ship)) = (here, low, moving, halls, &state.gui_state.build.ship_structure) else { return };
    if own.is_none() {
        let stop = track.line.calls_at[n].clone();
        let Some(c) = corners(ship, &stop) else { return };
        let signs = &moving.signs;
        let meshes = ways.make(r, signs.of_stop(&halls, &low, track, n, &c, hall_behind(&low, c.foot)), &halls).meshes;
        let car = ways.make(r, signs.car_on_a_map(&halls, &low), &halls).meshes;
        *own = Some(Hung { stop, stops_m: track.stops_m.clone(), corner: c.hall, meshes, car, maps: signs.maps(track, &c), of: (moving.clone(), halls.clone()) });
    }
    let Some(hung) = own else { return };
    let mut show = |meshes: &[(usize, usize)], position: Vec3, rotation: Quat| {
        let drawn = meshes.iter().filter_map(|&(of, mesh)| Some((ways.material(of)?, mesh)));
        out.extend(drawn.map(|(material, mesh)| RenderObject { fade: 0.0, position, rotation, scale: Vec3::ONE, mesh, material }));
    };
    show(&hung.meshes, hung.corner, Quat::IDENTITY);
    for map in &hung.maps {
        for (at, _) in track.cars(now) {
            show(&hung.car, hung.corner + map.first + map.per_m * (at.x - track.from.x), Quat::from_rotation_y(map.turned));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// EVERY STOP HAS ITS SIGNS: its rooms are found by name, and the door at its foot opens into a hall with a number.
    #[test]
    fn every_stop_of_every_line_has_rooms_for_its_signs_and_a_hall_behind_its_door() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = humanity_ship::ring_plots::world_ship(&data).expect("the ship");
        let low = ship.lowest.as_ref().expect("the lowest floor");
        let tracks = ship.tram_tracks();
        assert!(!tracks.is_empty());
        for t in &tracks {
            for (n, stop) in t.line.calls_at.iter().enumerate() {
                let c = corners(&ship, stop).unwrap_or_else(|| panic!("{stop} has no rooms"));
                assert!(hall_behind(low, c.foot).is_some(), "{stop}: no hall behind its door");
                let eye = c.hall + Vec3::new(2.0, 1.6, 12.0);
                let (near, k) = stop_at(&tracks, eye).unwrap_or_else(|| panic!("{stop}: nobody in its hall sees its signs"));
                assert_eq!(near.line.calls_at[k], *stop, "{n}");
            }
        }
    }
}
