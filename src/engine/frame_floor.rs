//! THE DRAW LISTS LAID ON THE RING'S FLOOR (docs/design/ship-generator.md section 11, 2026-12-23). Everything
//! the home holds goes into its lists in ship metres, the floor laid flat. Here, once all of it is in and before anything
//! draws it, each thing that stands on another plate than the eye's is turned and moved to where that plate is
//! (`humanity_ship::home_frame`), so nobody who fills a list has to know that the floor curves. Whatever is drawn from
//! numbers of its own instead of a list has to be put there too: `person` for everybody the pose palette places.
//!
//! A MESH ON SEVERAL PLATES (a street's paving, every home's walls in one material) is drawn plate by plate: `PlateParts`
//! keeps its parts beside it, made when it was. The whole stays, for the Maps page, which draws the floor flat.
//!
//! WHAT IS IN ANOTHER PART OF THE SHIP is also turned by how far that part has turned from yours
//! (`humanity_ship::ring_turns`): everything of the home's, for whoever looks at its ring from outside.
//!
//! COST: a multiplication a thing that is not on your own plate, and nothing for the rest.

use std::collections::HashMap;

use glam::Mat4;
use humanity_core::vertex::Vertex;
use humanity_ship::floor::{Floor, Pose};
use humanity_ship::home_frame::HomeFrame;

use crate::engine::frame_prelude::*;

/// The meshes that lie on more than one plate, in parts, and the slots of parts let go.
#[derive(Default)]
pub(crate) struct PlateParts {
    floor: Option<Floor>,
    of: HashMap<usize, Vec<(i64, usize)>>,
    free: Vec<usize>,
}

/// How far behind a face the thing it belongs to is looked for, metres: past a window frame's 2 cm (BUG-790).
const BEHIND_M: f32 = 0.05;

/// The triangles of a mesh in ship metres, plate by plate, each by its middle, a little way in behind its face: the front of
/// a house that stands on its plot's line, and of a frame 2 cm over it, goes with the house and not with the street, whose
/// plate leans. Nothing when they all lie on one.
fn by_plate(floor: &Floor, verts: &[Vertex], indices: &[u32]) -> Vec<(i64, Vec<Vertex>, Vec<u32>)> {
    // The mesh may have been told of its edges already, which are kept where the direction was (BUG-805).
    let behind = |v: &Vertex| f64::from(v.position[2] - v.direction().z * BEHIND_M);
    let on = |t: &[u32]| floor.plate_at(t.iter().map(|&i| behind(&verts[i as usize])).sum::<f64>() / 3.0);
    let mut plates: Vec<i64> = indices.chunks_exact(3).map(on).collect();
    let all = plates.clone();
    plates.sort_unstable();
    plates.dedup();
    if plates.len() < 2 {
        return Vec::new();
    }
    let mut out: Vec<_> = plates.iter().map(|&p| (p, Vec::new(), Vec::new())).collect();
    let mut at = vec![HashMap::new(); plates.len()];
    for (t, plate) in indices.chunks_exact(3).zip(all) {
        let n = plates.binary_search(&plate).unwrap_or(0);
        let (_, v, i) = &mut out[n];
        i.extend(t.iter().map(|&k| {
            *at[n].entry(k).or_insert_with(|| {
                v.push(verts[k as usize]);
                v.len() as u32 - 1
            })
        }));
    }
    out
}

impl PlateParts {
    /// The floor the meshes from here on lie on.
    pub(crate) fn lie_on(&mut self, floor: Option<Floor>) {
        self.floor = floor;
    }

    /// The slot `mesh` was just filled with `verts` and `indices`, in ship metres.
    pub(crate) fn filled(&mut self, r: &mut crate::renderer::Renderer, mesh: usize, verts: &[Vertex], indices: &[u32]) {
        let parts = Self::cut(&r.device, self.floor.as_ref(), verts, indices);
        self.put(r, mesh, parts);
    }

    /// A mesh of `verts` and `indices` in its parts, plate by plate, none when it lies on one: made on any thread, for `put`.
    pub(crate) fn cut(device: &wgpu::Device, floor: Option<&Floor>, verts: &[Vertex], indices: &[u32]) -> Vec<(i64, Mesh)> {
        let parts = floor.map(|f| by_plate(f, verts, indices)).unwrap_or_default();
        parts.into_iter().map(|(plate, v, i)| (plate, Mesh::from_vertices(device, &v, &i))).collect()
    }

    /// The slot `mesh` was just filled with the mesh these are the `parts` of (`cut`).
    pub(crate) fn put(&mut self, r: &mut crate::renderer::Renderer, mesh: usize, parts: Vec<(i64, Mesh)>) {
        self.let_go(r, mesh);
        if parts.is_empty() {
            return;
        }
        let slots = parts
            .into_iter()
            .map(|(plate, part)| {
                let slot = match self.free.pop() {
                    Some(s) => {
                        r.replace_mesh(s, part);
                        s
                    }
                    None => r.add_mesh(part),
                };
                (plate, slot)
            })
            .collect();
        self.of.insert(mesh, slots);
    }

    /// The slot `mesh` holds something else now, or nothing.
    pub(crate) fn let_go(&mut self, r: &mut crate::renderer::Renderer, mesh: usize) {
        for (_, slot) in self.of.remove(&mesh).unwrap_or_default() {
            r.replace_mesh(slot, Mesh::placeholder(&r.device));
            self.free.push(slot);
        }
    }
}

/// A plate, and the part of the ship it is on (`RingTurns::part_at`).
type On = (i64, Option<usize>);

/// `HomeFrame::apart_on`, remembering the last plate asked for: neighbours in a list are neighbours on the floor.
struct Apart {
    home: HomeFrame,
    last: Option<(On, Option<Pose>)>,
}

impl Apart {
    fn on(&mut self, on: On) -> Option<Pose> {
        if let Some((_, pose)) = self.last.filter(|(p, _)| *p == on) {
            return pose;
        }
        let pose = self.home.apart_on(on.0, on.1);
        self.last = Some((on, pose));
        pose
    }

    /// A plate of the ring the homes stand on.
    fn plate(&mut self, plate: i64) -> Option<Pose> {
        self.on((plate, Some(0)))
    }

    fn at(&mut self, p: Vec3) -> Option<Pose> {
        let on = self.home.standing_on(p)?;
        self.on(on)
    }
}

fn moved(o: RenderObject, by: Option<Pose>) -> RenderObject {
    let Some(by) = by else { return o };
    RenderObject { position: by.point(o.position.as_dvec3()).as_vec3(), rotation: by.turn.as_quat() * o.rotation, ..o }
}

/// Where somebody stands who is drawn from numbers of their own and not from a list (their hair hair by hair, everybody past
/// `near_m`, their picture in a mirror, their shadow: the pose palette's place): what `run` and the home's frame make of a
/// body in the scene list at `at` (ship metres), to the last digit, so that no part of them stays behind on the flat (BUG-850).
pub(crate) fn person(home: &HomeFrame, at: Vec3, rotation: Quat, scale: f32) -> Mat4 {
    let scale = Vec3::splat(scale);
    let middle = at + rotation * (Vec3::from(crate::renderer::local_shadows::BODY_CENTRE) * scale);
    let o = moved(RenderObject { position: at, rotation, scale, mesh: 0, material: 0, fade: 0.0 }, home.apart(middle));
    Mat4::from_scale_rotation_translation(scale, home.rot * o.rotation, home.rot * o.position + home.off)
}

/// Lay `list` out from the eye's plate, but for `there`, which is already. `middle` is a mesh's own middle. A split mesh's other
/// parts go to the end, so that what is counted by its place in the list stays there; `in_order`, they follow the first: the
/// order see-through things are drawn in is the list's.
fn lay(list: &mut Vec<RenderObject>, there: &std::ops::Range<usize>, in_order: bool, apart: &mut Apart, parts: &PlateParts, middle: &dyn Fn(usize) -> Vec3) {
    let mut more = Vec::new();
    for (i, o) in list.iter_mut().enumerate() {
        if there.contains(&i) {
            continue;
        }
        if let Some(parts) = parts.of.get(&o.mesh) {
            let whole = o.clone();
            for (k, &(plate, mesh)) in parts.iter().enumerate() {
                let part = moved(RenderObject { mesh, ..whole.clone() }, apart.plate(plate));
                if k == 0 {
                    *o = part;
                } else {
                    more.push((i, part));
                }
            }
            continue;
        }
        if let by @ Some(_) = apart.at(o.position + o.rotation * (middle(o.mesh) * o.scale)) {
            *o = moved(o.clone(), by);
        }
    }
    if in_order {
        more.into_iter().rev().for_each(|(i, part)| list.insert(i + 1, part));
    } else {
        list.extend(more.into_iter().map(|(_, part)| part));
    }
}

/// Every list of the home's, laid out from the eye's plate.
pub(crate) fn run(state: &mut EngineState, f: &mut FrameVars) {
    // The Characters screen's stage is no part of the ship, and all there is while it is open.
    if f.showroom {
        return crate::engine::showroom_stage::draw(state, f);
    }
    let home = state.home_frame();
    if home.on.is_none() || !crate::engine::world_prep::drawn(state) {
        return;
    }
    let meshes = &gpu_ref!(state).renderer.meshes;
    let ways = &state.ways;
    // (What is laid over several plates already goes by the one its place is on, wherever its own middle is: BUG-NEW-3.)
    let middle = |m: usize| meshes.get(m).filter(|_| !ways.is_laid(m)).map_or(Vec3::ZERO, |m| Vec3::new(m.bounds[0], m.bounds[1], m.bounds[2]));
    let mut apart = Apart { home, last: None };
    let parts = &state.plate_parts;
    lay(&mut f.all_objects, &f.ship_solids, false, &mut apart, parts, &middle);
    lay(&mut f.transparent_objects, &f.ship_glass, true, &mut apart, parts, &middle);
    lay(&mut f.overlay_objects, &(0..0), true, &mut apart, parts, &middle);
    for v in f.ring_lines.iter_mut() {
        if let Some(by) = apart.at(Vec3::from(v.position)) {
            v.position = by.point(Vec3::from(v.position).as_dvec3()).as_vec3().to_array();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A STREET OVER A JOINT IS DRAWN IN TWO (section 11): every triangle is in the part of the plate its middle is on,
    /// once, with its own corners; a mesh on one plate is left whole.
    #[test]
    fn frame_floor_a_mesh_is_split_where_the_plates_meet() {
        let (_, _, floor) = humanity_ship::ring_plots::world_plan(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))).expect("the world ship");
        let at = |x: f32, z: f32| Vertex { position: [x, 0.0, z], normal: [0.0, 1.0, 0.0], uv: [0.0; 2] };
        let square = |z0: f32, z1: f32| [at(0.0, z0), at(1.0, z0), at(1.0, z1), at(0.0, z1)];
        let [near, far] = floor.plate(0).z.map(|z| z as f32);
        let verts: Vec<Vertex> = [square(near - 50.0, near), square(near, far), square(far, far + 55.0), square(3.0, 9.0)].concat();
        let indices: Vec<u32> = (0..4u32).flat_map(|q| [0, 2, 1, 0, 3, 2].map(|k| q * 4 + k)).collect();
        let parts = by_plate(&floor, &verts, &indices);
        assert_eq!(parts.iter().map(|(p, v, i)| (*p, v.len(), i.len())).collect::<Vec<_>>(), [(-1, 4, 6), (0, 4, 6), (1, 8, 12)]);
        for (plate, v, i) in &parts {
            let [lo, hi] = floor.plate(*plate).z;
            assert!(i.iter().all(|k| (lo..=hi).contains(&f64::from(v[*k as usize].position[2]))), "plate {plate}");
        }
        assert!(by_plate(&floor, &verts[8..], &indices[..12]).is_empty(), "all on r0-32-0's plate");
    }

    /// A HOUSE'S FRONT GOES WITH THE HOUSE (BUG-790): the front of a window frame, 2 cm over the plot's line, and the walls
    /// on both of its lines are on the plot's own plate, and what stands in the street is on the street's.
    #[test]
    fn frame_floor_a_face_goes_with_what_is_behind_it() {
        let (_, _, floor) = humanity_ship::ring_plots::world_plan(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))).expect("the world ship");
        let face = |z: f32, out: f32| [(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (0.0, 2.0)].map(|(x, y)| Vertex { position: [x, y, z], normal: [0.0, 0.0, out], uv: [0.0; 2] });
        let on = |z: f32, out: f32| {
            let verts = [face(27.0, 1.0), face(-4.0, 1.0), face(z, out)].concat();
            let indices: Vec<u32> = (0..3u32).flat_map(|q| [0, 1, 2, 0, 2, 3].map(|k| q * 4 + k)).collect();
            let parts = by_plate(&floor, &verts, &indices);
            parts.iter().find(|(_, v, _)| v.iter().any(|v| v.position[2] == z)).expect("it is drawn").0
        };
        assert_eq!((on(-0.02, -1.0), on(0.0, -1.0), on(55.0, 1.0), on(55.02, 1.0)), (1, 1, 1, 1), "the plot's own");
        assert_eq!((on(-0.02, 1.0), on(-0.2, -1.0)), (0, 0), "the street's: the back of a box before the window, and its front");
    }

    /// SOFT EDGES MOVE NO WALL (BUG-805): a house on its plot's line, and a kerb in the street before it, go to the same
    /// plates once their corners are told how far the edges are.
    #[test]
    fn frame_floor_a_house_told_of_its_edges_stays_where_it_is() {
        let (_, _, floor) = humanity_ship::ring_plots::world_plan(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))).expect("the world ship");
        let (mut verts, mut indices) = (Vec::new(), Vec::new());
        for (lo, hi) in [(Vec3::new(4.0, 0.0, 0.0), Vec3::new(12.0, 3.0, 9.0)), (Vec3::new(0.0, 0.0, -0.4), Vec3::new(40.0, 0.1, -0.1))] {
            let (v, i) = Mesh::cube_data();
            let from = verts.len() as u32;
            let put = |v: Vertex| Vertex { position: (lo + (Vec3::from(v.position) + 0.5) * (hi - lo)).into(), ..v };
            verts.extend(v.into_iter().map(put));
            indices.extend(i.into_iter().map(|k| k + from));
        }
        let (told, turned) = crate::renderer::soft_edges::mark(&verts, &indices);
        assert!(told.iter().any(|v| v.normal[0] > 1.5), "it was told");
        let places = |v: &[Vertex], i: &[u32]| {
            let parts = by_plate(&floor, v, i);
            parts.iter().map(|(plate, v, i)| (*plate, i.iter().map(|&k| v[k as usize].position).collect::<Vec<_>>())).collect::<Vec<_>>()
        };
        let plain = places(&verts, &indices);
        assert_eq!(plain.iter().map(|(plate, c)| (*plate, c.len())).collect::<Vec<_>>(), [(0, 36), (1, 36)], "the kerb is the street's, the house its plot's");
        assert_eq!(places(&told, &turned), plain);
    }

    /// WHAT STANDS ACROSS MAIN STREET IS DRAWN UP THE RING: from r0-32-0's plate a thing over there goes up and leans, one on
    /// the eye's own plate and the ship's own patches stay, and a split mesh's parts each go to their plate.
    #[test]
    fn frame_floor_lays_the_lists_out_from_the_eyes_plate() {
        let (_, _, floor) = humanity_ship::ring_plots::world_plan(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))).expect("the world ship");
        let home = HomeFrame { on: Some((floor, 1)), ..HomeFrame::at(Vec3::ZERO) };
        let thing = |z: f32, mesh: usize| RenderObject { position: Vec3::new(4.0, 0.0, z), rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material: 0, fade: 0.0 };
        let mut list = vec![thing(20.0, 0), thing(-40.0, 0), thing(-40.0, 0), RenderObject { position: Vec3::ZERO, ..thing(0.0, 7) }];
        let parts = PlateParts { of: HashMap::from([(7, vec![(-1, 8), (1, 9)])]), ..Default::default() };
        let mut glass = [list[3].clone(), list[0].clone()].to_vec();
        lay(&mut glass, &(0..0), true, &mut Apart { home, last: None }, &parts, &|_| Vec3::ZERO);
        assert_eq!(glass.iter().map(|o| o.mesh).collect::<Vec<_>>(), [8, 9, 0], "see-through things stay in their order");
        lay(&mut list, &(2..3), false, &mut Apart { home, last: None }, &parts, &|_| Vec3::ZERO);
        assert_eq!((list[0].position, list[2].position), (Vec3::new(4.0, 0.0, 20.0), Vec3::new(4.0, 0.0, -40.0)), "yours, and the ship's own");
        assert_eq!(list[1].position, home.to_render(Vec3::new(4.0, 0.0, -40.0)));
        assert!(list[1].position.y > 0.3 && (list[1].rotation * Vec3::Y).z > 0.02, "{:?} leans toward you", list[1].position);
        assert_eq!((list.len(), list[3].mesh, list[4].mesh), (5, 8, 9));
        assert_eq!((list[3].rotation, list[4].rotation), (list[1].rotation, Quat::IDENTITY));
    }

    /// A PIECE OF THE HALLS LIES ON THE PLATE IT WAS MADE FOR (BUG-NEW-3): five plates in one mesh, whose own middle is over the next
    /// plate in some blocks. By its middle it leaned a plate too far and stood 2 m too low where the next piece began.
    #[test]
    fn frame_floor_a_piece_of_the_halls_lies_where_it_was_made_for() {
        use humanity_ship::ways::halls::{middle, origin, Space};
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let low = humanity_ship::ring_plots::world_ship(&data).expect("the world ship").lowest.expect("its lowest floor");
        let home = HomeFrame { on: Some((low.floor, 1)), ..HomeFrame::at(Vec3::ZERO) };
        for (space, block) in (-3..=3).flat_map(|b| [(Space::Hall(16), b), (Space::Strip(16), b)]) {
            let place = origin(&low, space, block).as_vec3();
            let laid = |middle: Vec3| {
                let piece = RenderObject { position: place, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh: 0, material: 0, fade: 0.0 };
                let mut list = vec![piece];
                lay(&mut list, &(0..0), false, &mut Apart { home, last: None }, &PlateParts::default(), &|_| middle);
                list[0].position
            };
            let right = low.floor.seen_from(1, middle(&low, block)).point(place.as_dvec3()).as_vec3();
            assert!(laid(Vec3::ZERO).distance(right) < 0.01, "{space:?} block {block}: {} and not {right}", laid(Vec3::ZERO));
            // By a middle of its own 31 m from its place, as the pieces behind Main Street had.
            assert!(laid(Vec3::Z * -31.0).distance(right) > 0.5, "{space:?} block {block}");
        }
    }

    /// NOBODY'S HAIR STAYS BEHIND (BUG-850): what is drawn by the pose palette's place stands where the body in the list does,
    /// on the eye's plate, a step over the joint, across the street and up the ring, whichever way they face, and with the
    /// ship away and turned.
    #[test]
    fn frame_floor_hair_stands_where_the_body_does() {
        let (_, _, floor) = humanity_ship::ring_plots::world_plan(std::path::Path::new(concat!(env!("HUMANITY_REPO_ROOT"), "/data"))).expect("the world ship");
        let away = HomeFrame { rot: Quat::from_rotation_x(0.7), off: Vec3::new(3.0, -20.0, 9.0), on: Some((floor, 1)), ..HomeFrame::at(Vec3::ZERO) };
        let mut moved_by = 0.0_f32;
        for home in [HomeFrame { on: Some((floor, 1)), ..HomeFrame::at(Vec3::ZERO) }, away] {
            for z in [20.0, 0.0, -0.746, -40.0, 140.0] {
                for (turn, scale) in [(0.0, 1.0), (2.62, 0.93), (-1.1, 1.08)] {
                    let (at, rotation) = (Vec3::new(110.0, 0.02, z), Quat::from_rotation_y(turn));
                    let mut list = vec![RenderObject { position: at, rotation, scale: Vec3::splat(scale), mesh: 0, material: 0, fade: 0.0 }];
                    let middle = Vec3::from(crate::renderer::local_shadows::BODY_CENTRE);
                    lay(&mut list, &(0..0), false, &mut Apart { home, last: None }, &PlateParts::default(), &|_| middle);
                    let body = home.matrix() * Mat4::from_scale_rotation_translation(list[0].scale, list[0].rotation, list[0].position);
                    let hair = person(&home, at, rotation, scale);
                    // The back of the head and the crown.
                    for p in [Vec3::new(0.0, 1.6, -0.1), Vec3::new(0.02, 1.75, 0.0)] {
                        let (b, h) = (body.transform_point3(p), hair.transform_point3(p));
                        assert!(b.distance(h) < 1.0e-4, "{z} m, turned {turn}: body {b:?}, hair {h:?}");
                        moved_by = moved_by.max((home.matrix() * Mat4::from_scale_rotation_translation(Vec3::splat(scale), rotation, at)).transform_point3(p).distance(h));
                    }
                }
            }
        }
        assert!(moved_by > 0.3, "the places tried must not all be on the eye's plate: {moved_by}");
    }
}
