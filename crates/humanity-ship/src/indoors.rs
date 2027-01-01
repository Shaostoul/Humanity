//! WHERE A HOME'S HOUSE IS on its plot (docs/design/who-may-come-in.md, section 4). Gardens are for everybody to walk through; the
//! house is its household's. The server asks it about every step (src/relay/handlers/home_doors.rs), the game about its doors
//! (neighbours.rs), so it is worked out in one place.
//!
//! Indoors is what nobody reaches from the plot's edge without going through a wall, or through a door or an arch in one: its
//! rooms, its greenhouses, the hens' run, a court with the house round it. A garden gate with the garden on both its sides leads
//! nowhere private. A porch or a balcony with an open side is outdoors. Roofs are not asked about, for the ring is over them all.
//! Upstairs is the house as far as the walls below it go.

use crate::door_panels::{panel_placements, PanelPlacement};
use crate::home_structure::{perimeter_pieces, wall_divides_storey, HomeStructure, InteriorWall, ROOM_DIVIDER_MIN_M};
use crate::ship_structure::HomeDesign;
use glam::Vec3;
use std::collections::HashMap;
use std::sync::OnceLock;

/// The house is found in squares this large, metres: the trunk, the smallest room there is, is 0.7 m wide.
const CELL_M: f32 = 0.25;
/// So many squares beside a room are its walls, half a metre.
const WALL_CELLS: usize = 2;
/// Two lengths nearer than this are one, metres.
const E: f32 = 1e-3;
/// How far from the middle of a door what it leads to is asked about, metres: past the squares its wall takes.
const BESIDE_M: f32 = 1.1;
/// The most boxes a house is told in: the largest shipped one takes a handful.
pub const MOST_BOXES: usize = 256;

/// The house of one home, as boxes on the floor: (x0, z0, x1, z1), metres from its plot's corner. What no box holds is garden.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Indoors {
    boxes: Vec<[f32; 4]>,
}

impl Indoors {
    /// The house of `body`, as the body stands.
    pub fn of(body: &HomeStructure) -> Indoors {
        let (w, d) = (body.width.max(1.0), body.depth.max(1.0));
        let (nx, nz) = ((w / CELL_M).ceil() as usize, (d / CELL_M).ceil() as usize);
        let middle = |x: usize, z: usize| ((x as f32 + 0.5) * CELL_M, (z as f32 + 0.5) * CELL_M);
        let storeys = body.storeys();
        let walls: Vec<&InteriorWall> = body.walls.iter().filter(|wall| wall_divides_storey(&storeys, wall, 0)).collect();
        let mut wall = vec![false; nx * nz];
        for it in &walls {
            let near = (it.resolved_thickness() + CELL_M) * 0.5;
            let along = |a: f32, b: f32, most: usize| ((a.min(b) - near) / CELL_M).floor().max(0.0) as usize..(((a.max(b) + near) / CELL_M).ceil().max(0.0) as usize).min(most);
            for z in along(it.a.1, it.b.1, nz) {
                for x in along(it.a.0, it.b.0, nx) {
                    wall[z * nx + x] |= off_line(middle(x, z), it.a, it.b) < near;
                }
            }
        }

        // In from the plot's edge, wherever nothing as high as a wall stands on it.
        let mut out = vec![false; nx * nz];
        let mut todo: Vec<(usize, usize)> = (0..nx * nz).map(|i| (i % nx, i / nx)).filter(|&(x, z)| open_to_the_edge(body, (x, z), (nx, nz), middle(x, z))).collect();
        while let Some((x, z)) = todo.pop() {
            if out[z * nx + x] || wall[z * nx + x] {
                continue;
            }
            out[z * nx + x] = true;
            todo.extend([(x.wrapping_sub(1), z), (x + 1, z), (x, z.wrapping_sub(1)), (x, z + 1)].into_iter().filter(|&(x, z)| x < nx && z < nz));
        }

        // The rooms, and the walls round them: a garden wall with the garden on both its sides is no part of the house.
        let room = |x: usize, z: usize| !wall[z * nx + x] && !out[z * nx + x];
        let round = |i: usize, most: usize| i.saturating_sub(WALL_CELLS)..(i + WALL_CELLS + 1).min(most);
        let beside_room = |x: usize, z: usize| round(z, nz).any(|z| round(x, nx).any(|x| room(x, z)));
        let house: Vec<bool> = (0..nx * nz).map(|i| !out[i] && beside_room(i % nx, i / nx)).collect();
        Indoors { boxes: boxes_of(&house, nx, (w, d)) }
    }

    /// The house somebody says stands on their plot, `size` metres (x, z). None when it is none: too many boxes, a number that is
    /// none, or a box that is not on the plot.
    pub fn read(boxes: &[[f32; 4]], size: (f32, f32)) -> Option<Indoors> {
        let on_it = |b: &[f32; 4]| b.iter().all(|v| v.is_finite()) && -E <= b[0] && b[0] < b[2] && b[2] <= size.0 + E && -E <= b[1] && b[1] < b[3] && b[3] <= size.1 + E;
        (boxes.len() <= MOST_BOXES && boxes.iter().all(on_it)).then(|| Indoors { boxes: boxes.to_vec() })
    }

    pub fn boxes(&self) -> &[[f32; 4]] {
        &self.boxes
    }

    /// Whether the spot (x, z), metres from the plot's corner, is in the house.
    pub fn holds(&self, x: f32, z: f32) -> bool {
        self.boxes.iter().any(|b| b[0] - E <= x && x <= b[2] + E && b[1] - E <= z && z <= b[3] + E)
    }

    /// Whether it is in the house and no nearer than `edge_m` to its outside.
    pub fn holds_well(&self, x: f32, z: f32, edge_m: f32) -> bool {
        [(-edge_m, -edge_m), (edge_m, -edge_m), (-edge_m, edge_m), (edge_m, edge_m)].iter().all(|(dx, dz)| self.holds(x + dx, z + dz))
    }

    /// How far the spot (x, z) is from the house, metres: 0 in it, and far off when there is none.
    pub fn off(&self, x: f32, z: f32) -> f32 {
        self.boxes.iter().map(|b| crate::det_math::hypot((b[0] - x).max(x - b[2]).max(0.0), (b[1] - z).max(z - b[3]).max(0.0))).fold(f32::MAX, f32::min)
    }

    /// What door `p` of this home leads to, the home standing with its corner at `o`.
    pub fn way(&self, p: &PanelPlacement, o: Vec3) -> Way {
        let (at, across) = (p.center - o, p.rotation * Vec3::Z);
        let house = |off: f32| self.holds(at.x + across.x * off, at.z + across.z * off);
        match (house(BESIDE_M), house(-BESIDE_M)) {
            (true, true) => Way::Within,
            (true, false) => Way::In(across),
            (false, true) => Way::In(-across),
            (false, false) => Way::Garden,
        }
    }
}

/// What a door in a home's wall leads to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Way {
    /// From one room to the next.
    Within,
    /// From the garden into the house, which is this way.
    In(Vec3),
    /// From one part of the garden to another: a gate.
    Garden,
}

/// A shipped home's house, and the doors a passer-by meets there: those into it, and its garden gates.
pub struct ShippedHouse {
    pub indoors: Indoors,
    /// Home-local, as the home stands. They open by themselves and hang on no lock: whom they open to is said where they are placed.
    pub doors: Vec<PanelPlacement>,
}

impl ShippedHouse {
    pub fn of(body: &HomeStructure) -> ShippedHouse {
        let indoors = Indoors::of(body);
        let doors = panel_placements(body).into_iter().filter(|p| !p.is_window);
        let doors = doors.filter_map(|p| {
            let into = match indoors.way(&p, Vec3::ZERO) {
                Way::Within => return None,
                Way::In(way) => Some(way),
                Way::Garden => None,
            };
            Some(PanelPlacement { into, locks: Vec::new(), locked: false, control_panel: false, auto_open: true, ..p })
        });
        ShippedHouse { doors: doors.collect(), indoors }
    }

    /// That of the shipped design `id` the way it stands on a plot, `turned` half round or not (`Plot::turned`), worked out once for all
    /// the plots that have it.
    pub fn on(id: &str, turned: bool) -> Option<&'static ShippedHouse> {
        static HOUSES: OnceLock<HashMap<(&'static str, bool), ShippedHouse>> = OnceLock::new();
        let houses = HOUSES.get_or_init(|| {
            HomeDesign::shipped().flat_map(|(id, d)| [((id, false), ShippedHouse::of(&d.body)), ((id, true), ShippedHouse::of(&d.body.half_turned()))]).collect()
        });
        houses.iter().find(|((of, way), _)| *of == id && *way == turned).map(|(_, house)| house)
    }
}

/// How far `p` is from the line from `a` to `b`, metres.
fn off_line(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (dx, dz) = (b.0 - a.0, b.1 - a.1);
    let long = (dx * dx + dz * dz).max(1e-9);
    let t = (((p.0 - a.0) * dx + (p.1 - a.1) * dz) / long).clamp(0.0, 1.0);
    crate::det_math::hypot(p.0 - a.0 - t * dx, p.1 - a.1 - t * dz)
}

/// Whether the square (x, z) lies on the plot's edge with nothing beside it there as high as a wall. Where a room shared with the
/// home behind goes on past the edge (joined.rs), the edge is open and the room is still a room.
fn open_to_the_edge(body: &HomeStructure, (x, z): (usize, usize), (nx, nz): (usize, usize), (px, pz): (f32, f32)) -> bool {
    let (w, d) = (body.width, body.depth);
    if body.zones.iter().any(|zone| zone.id == crate::joined::ROOM && zone.contains_xz(px, pz)) {
        return false;
    }
    let sides = [(z == 0, w, px), (x + 1 == nx, d, pz), (z + 1 == nz, w, w - px), (x == 0, d, d - pz)];
    sides.into_iter().enumerate().filter(|(_, side)| side.0).any(|(edge, (_, long, at))| {
        let at = at.clamp(0.0, long);
        perimeter_pieces(&body.open_shell, w, d, edge, long).iter().any(|(from, to, span)| *from <= at && at <= *to && span.is_some_and(|s| s.height < ROOM_DIVIDER_MIN_M))
    })
}

/// The squares that are `house`, `nx` to a row, as boxes no larger than the plot, `size`: rows that are alike go together.
fn boxes_of(house: &[bool], nx: usize, size: (f32, f32)) -> Vec<[f32; 4]> {
    let rows = house.len() / nx.max(1);
    let (mut out, mut open) = (Vec::new(), Vec::<(usize, usize, usize)>::new());
    for z in 0..=rows {
        let mut runs: Vec<(usize, usize)> = Vec::new();
        for x in (0..nx).filter(|x| z < rows && house[z * nx + x]) {
            match runs.last_mut() {
                Some(run) if run.1 == x => run.1 = x + 1,
                _ => runs.push((x, x + 1)),
            }
        }
        let (on, done): (Vec<_>, Vec<_>) = open.into_iter().partition(|(a, b, _)| runs.contains(&(*a, *b)));
        out.extend(done.into_iter().map(|(a, b, from)| [a as f32 * CELL_M, from as f32 * CELL_M, (b as f32 * CELL_M).min(size.0), (z as f32 * CELL_M).min(size.1)]));
        open = runs.into_iter().map(|(a, b)| (a, b, on.iter().find(|o| (o.0, o.1) == (a, b)).map_or(z, |o| o.2))).collect();
    }
    out
}

#[cfg(test)]
#[path = "indoors_tests.rs"]
mod tests;
