//! THE LOWEST FLOOR, DRAWN AND WALKED ON (2026-12-31, docs/design/ship-network.md section 4, step 1b): the halls, the strips of pods
//! between them, their fire walls, roads and lanes, 18 m under the homes. What stands there is `humanity_ship::ways`'
//! (lowest.rs: where; halls.rs: what it looks like); this puts the pieces near the eye on the graphics card and into the frame's
//! list, its lamps among the lights, its floor under the feet and its walls in the way.
//!
//! A PIECE is a hall or a strip a block of homes long, one mesh for each thing it is made of. Two pieces that look alike are one
//! (`halls::Key`), so walking or driving on makes a new one only where the plan changes. One is made a frame, the nearest
//! first, and all of them while the lift comes down.
//!
//! BUDGET (stated before it was built, ship-network.md section 2.6): 0.8 ms of graphics time a frame, 0.2 ms of the processor's,
//! 40 draws and 4 MB; nothing sent, nothing saved. `HUMANITY_NO_REUSE=1` makes every piece in sight afresh each frame.

use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use glam::{Quat, Vec3};
use humanity_core::run_materials::srgb_to_linear;
use humanity_ship::home_cells::PlotKey;
use humanity_ship::ship_looks::ShipLooks;
use humanity_ship::wall_collision::WallSegment;
use humanity_ship::ways::carts::Moving;
use humanity_ship::ways::halls::signs::{Says, Signs, Stops};
use humanity_ship::ways::halls::{self, Halls, Key, Made, Space};
use humanity_ship::ways::lowest::{Lowest, Under};
use humanity_ship::ways::sets::{Here, Sets};

use crate::engine::state::EngineState;
use crate::renderer::light::RoomLight;
use crate::renderer::mesh::Mesh;
use crate::renderer::{RenderObject, Renderer};

/// How many blocks each way round the ring the eye's own hall or strip is drawn: past two of them, 480 m off, the floor has
/// curved up out of sight behind the ceiling (the plan, section 2.6).
const OWN_BLOCKS: i64 = 2;
/// And the ones beside it, seen through the yards' doors.
const BESIDE_BLOCKS: i64 = 1;
/// Within this of a lane or a tram line you look along it through the walls, this many halls and strips each way.
const ALONG_M: f64 = 20.0;
const ALONG: i64 = 6;
/// Lamps this near give light of their own, and fade in over the last of it, metres.
const LAMPS_M: f32 = 26.0;
const LAMPS_FADE_M: f32 = 8.0;
/// A thing painted in plain colours: its picture is a row of them and its corners say which (pbr/90-fragment-main.wgsl).
const MATERIAL_TYPE_PAINTED: f32 = 33.0;
/// How far under the middle of a lamp its light begins: just under its glass, metres.
const UNDER_LAMP_M: f32 = 0.03;
/// Over how many metres outside a closed room's door the lamps of the hall take over from its even light.
const ROOM_FADE_M: f32 = 2.0;
/// Walls and rails this near are in the way.
const WALLS_M: f32 = 12.0;
/// How high over the floor the eye sees the halls from: a little under the deck's top.
pub(crate) const SEEN_FROM_M: f32 = 17.0;

/// The pieces on the graphics card (`EngineState::ways`).
#[derive(Default)]
pub(crate) struct WaysLook {
    of: Option<(Arc<Halls>, Arc<Lowest>)>,
    /// A material for each row of `made_of`; the painted things share the first one's.
    materials: Vec<usize>,
    pieces: BTreeMap<Key, Piece>,
    /// The signs of the halls in sight, by the hall and what its boards say, and what they were made from.
    signs: BTreeMap<(usize, Says, Stops), Piece>,
    signs_of: Option<Arc<Moving>>,
    /// The mesh slots of both.
    laid: HashSet<usize>,
    /// The mesh slots let go.
    free: Vec<usize>,
    frame: u64,
}

pub(crate) struct Piece {
    /// Which row of `made_of`, and its mesh.
    pub(crate) meshes: Vec<(usize, usize)>,
    bytes: u64,
    seen: u64,
}

/// The lowest floor of the ship the player is aboard.
pub(crate) fn lowest(state: &EngineState) -> Option<&Arc<Lowest>> {
    state.gui_state.build.ship_structure.as_ref().filter(|_| state.aboard_station)?.lowest.as_ref()
}

/// The pods of the ship's own zones, which are drawn and walked in as rooms: (row, plate).
fn real_pods(state: &EngineState, low: &Lowest) -> HashSet<(usize, i64)> {
    let zones = state.gui_state.build.ship_structure.as_ref().map(|s| s.zones.as_slice()).unwrap_or_default();
    let of = |id: &str| {
        let key = PlotKey::of(humanity_ship::ring_plots::pod_plot(id)?)?;
        (key.ring == 0).then_some(())?;
        Some((key.row as usize, low.floor.plate_of(key.column(low.cols())?)))
    };
    zones.iter().filter_map(|z| of(&z.id)).collect()
}

/// The sets that stand within `reach` of `p`, but for what the player's own berth and yard are left free of: those are theirs to fill.
pub(crate) fn sets_near<'a>(state: &EngineState, low: &'a Lowest, sets: &'a Sets, p: Vec3, reach: f32) -> Vec<Here<'a>> {
    let own = state.gui_state.build.ship_structure.as_ref().and_then(|s| s.home_plot()).and_then(|p| PlotKey::of(&p.id)).filter(|k| k.ring == 0);
    let own = own.and_then(|k| Some((k.row as usize, k.column(low.cols())?)));
    sets.near(low, p, reach).filter(|h| h.home.is_none_or(|(place, cell)| place.own || Some(cell) != own)).collect()
}

/// Which pieces are in sight of `eye`, the nearest first.
fn in_sight(low: &Lowest, eye: Vec3) -> Vec<(Space, i64)> {
    let (x, z) = (f64::from(eye.x), f64::from(eye.z));
    let plate = low.floor.plate_at(z);
    let block = halls::block_of(low, plate);
    let (at, own) = match (low.strip_at(x), low.hall_at(x)) {
        (Some(s), _) => (s as i64 * 2 + 1, Space::Strip(s)),
        (_, Some(h)) => (h as i64 * 2, Space::Hall(h)),
        _ => return Vec::new(),
    };
    // Halls and strips by turns along the ship.
    let space = |n: i64| (0..=low.strips.len() as i64 * 2).contains(&n).then(|| if n % 2 == 0 { Space::Hall(n as usize / 2) } else { Space::Strip(n as usize / 2) });
    let mut out = vec![(own, block)];
    for k in 1..=OWN_BLOCKS {
        out.extend([(own, block + k), (own, block - k)]);
    }
    for by in [-1, 1] {
        out.extend(space(at + by).into_iter().flat_map(|s| (-BESIDE_BLOCKS..=BESIDE_BLOCKS).map(move |k| (s, block + k))));
    }
    // The nearest avenue, and the homes' cells on both sides of it.
    let per = low.floor.per();
    let avenue = [block, block + 1].into_iter().map(|b| (b, low.floor.plate(b * per))).find(|(_, p)| z > p.z[0] - ALONG_M && z < p.z[1] + ALONG_M);
    if let Some((b, _)) = avenue.filter(|(b, _)| !matches!(low.under(b * per), Under::Cell(_))) {
        for n in 2..=ALONG {
            out.extend([at - n, at + n].into_iter().filter_map(space).flat_map(|s| [(s, b), (s, b - 1)]));
        }
    }
    let mut had = HashSet::new();
    out.retain(|p| had.insert(*p));
    out
}

/// A colour of halls.ron as light: linear, as bright as white.
fn light_colour(h: &Halls) -> [f32; 3] {
    [h.light.0, h.light.1, h.light.2].map(srgb_to_linear)
}

/// How far out of the closed rooms down there (a tram stop, a home's pod) the eye is, 0 inside one to 1 from `ROOM_FADE_M` on.
/// From inside a room its walls hide the halls' lamps, and each costs as much there as in the hall: 6.5 ms of an RTX 4070's
/// picture in the town's station (2027-01-01). So in there the halls have their even light alone.
fn out_of_rooms(rooms: impl Iterator<Item = (Vec3, Vec3)>, eye: Vec3) -> f32 {
    rooms.map(|(lo, hi)| eye.distance(eye.clamp(lo, hi)) / ROOM_FADE_M).fold(1.0, f32::min)
}

/// The closed rooms under the deck, from corner to corner.
fn rooms_down_there(state: &EngineState) -> impl Iterator<Item = (Vec3, Vec3)> + '_ {
    let zones = state.gui_state.build.ship_structure.as_ref().map(|s| s.zones.as_slice()).unwrap_or_default();
    zones.iter().map(|z| (z.origin_vec(), Vec3::new(z.body.width, z.body.height, z.body.depth))).filter(|(at, _)| at.y < -3.0).map(|(at, size)| (at, at + size))
}

/// The share of the halls' light that the lamps near the eye give themselves.
fn near_share(state: &EngineState, halls: &Halls) -> f32 {
    halls.near * out_of_rooms(rooms_down_there(state), state.camera.effective_position())
}

/// WHAT LIGHTS THE WHOLE OF IT (renderer/ring_shade.rs `hall`): the lamps' light as it falls on the floor of any hall, but for the
/// share the lamps near the eye give themselves (`near_share`), and how far from the ring's axis the halls begin. Zeros on a ring without them.
pub(crate) fn even_light(state: &EngineState, floor_radius_m: f64) -> [f32; 4] {
    let (Some(low), Some((halls, _))) = (lowest(state), state.zone_view.halls()) else { return [0.0; 4] };
    let colour = light_colour(&halls);
    let on = crate::renderer::light::units(halls.lux(low) * (1.0 - near_share(state, &halls)) * std::f32::consts::FRAC_1_PI, colour);
    [colour[0] * on, colour[1] * on, colour[2] * on, (floor_radius_m - low.y) as f32 - halls.wall.top_m - 0.2]
}

/// The lamps near the eye (frame_world_passes.rs).
pub(crate) fn lamps(state: &EngineState) -> Vec<RoomLight> {
    let eye = state.camera.effective_position();
    let (Some(low), Some((halls, _))) = (lowest(state).filter(|l| l.holds(eye)), state.zone_view.halls()) else { return Vec::new() };
    let (colour, share) = (light_colour(&halls), near_share(state, &halls));
    if share < 0.01 {
        return Vec::new();
    }
    halls
        .lamps_near(low, eye, LAMPS_M)
        .into_iter()
        .map(|l| {
            let off = eye.distance((l.a + l.b) * 0.5);
            let in_ = ((LAMPS_M - off) / LAMPS_FADE_M).clamp(0.0, 1.0);
            // A sheet that faces down: none of it goes up past the lamp's own housing, and its shade is one picture, not six.
            let sends = crate::renderer::light::units(l.lumens * share * in_ / std::f32::consts::PI, colour);
            RoomLight::sheet((l.a + l.b) * 0.5 - Vec3::Y * UNDER_LAMP_M, colour, sends, LAMPS_M, Vec3::NEG_Y, (l.a.distance(l.b) * 0.5, 0.15))
        })
        .collect()
}

/// The floor under somebody down there, as a box (frame_walk_aboard.rs).
pub(crate) fn floor(state: &EngineState, p: Vec3) -> Option<(Vec3, Vec3)> {
    const ROUND_M: f32 = 300.0;
    let low = lowest(state).filter(|l| l.holds(p))?;
    let (from, to, y) = (low.halls.first()?[0] as f32, low.halls.last()?[1] as f32, low.y as f32);
    Some((Vec3::new(from, y - 0.5, p.z - ROUND_M), Vec3::new(to, y, p.z + ROUND_M)))
}

/// What stands in the way down there: fire walls, rails and posts, other homes' pods. And there and up on the grass, the ring's ends.
pub(crate) fn walls(state: &EngineState, p: Vec3) -> Vec<WallSegment> {
    let Some(low) = lowest(state) else { return Vec::new() };
    let mut out = low.ends_near(p, WALLS_M);
    if low.holds(p) {
        let real = real_pods(state, low);
        out.extend(match state.zone_view.halls() {
            Some((halls, _)) => halls.walls_near(low, p, WALLS_M, |row, n| real.contains(&(row, low.floor.nearest(n)))),
            None => low.walls_near(p, WALLS_M),
        });
    }
    out
}

/// The pieces in sight, into the frame's list (frame_lists_home.rs).
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let eye = state.camera.effective_position();
    let Some(low) = lowest(state).filter(|l| l.under_the_deck(eye, SEEN_FROM_M)).cloned() else { return };
    let real = real_pods(state, &low);
    let Some((halls, looks)) = state.zone_view.halls() else { return };
    let moving = state.zone_view.moving();
    let leads = moving.as_ref().map(|m| Signs::leads(&low, m.cargo.corner(&low) + Vec3::new(m.cargo.enter.0, 0.0, m.cargo.enter.1)));
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (r, ways) = (&mut gpu.renderer, &mut state.ways);
    ways.frame += 1;
    ways.made_for(r, &halls, &low, looks);
    if !humanity_core::reuse::enabled() || ways.signs_of.as_ref().map(Arc::as_ptr) != moving.as_ref().map(Arc::as_ptr) {
        ways.let_go(r, |_| true);
        ways.signs_of.clone_from(&moving);
    }
    let mut may_make = if humanity_core::reuse::enabled() { 1 } else { usize::MAX };
    for (space, block) in in_sight(&low, eye) {
        let key = halls.key(&low, space, block, |row, n| real.contains(&(row, low.floor.nearest(n))));
        if !ways.pieces.contains_key(&key) {
            if may_make == 0 {
                continue;
            }
            may_make -= 1;
            let piece = ways.make(r, halls.shapes(&low, space, block, &key), &halls);
            ways.laid.extend(piece.meshes.iter().map(|m| m.1));
            ways.pieces.insert(key.clone(), piece);
        }
        let Some(piece) = ways.pieces.get_mut(&key) else { continue };
        piece.seen = ways.frame;
        let position = halls::origin(&low, space, block).as_vec3();
        out.extend(piece.meshes.iter().map(|&(of, mesh)| RenderObject { fade: 0.0, position, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material: ways.materials[of] }));
        let (Space::Hall(hall), Some(m), Some(leads)) = (space, &moving, &leads) else { continue };
        let key = (hall, Signs::says(&low, leads, hall, block), Signs::stops(&low, hall, block));
        if !ways.signs.contains_key(&key) {
            if may_make == 0 {
                continue;
            }
            may_make -= 1;
            let piece = ways.make(r, m.signs.shapes(&halls, &low, hall, block, &key.1, &key.2), &halls);
            ways.laid.extend(piece.meshes.iter().map(|m| m.1));
            ways.signs.insert(key.clone(), piece);
        }
        let Some(piece) = ways.signs.get_mut(&key) else { continue };
        piece.seen = ways.frame;
        out.extend(piece.meshes.iter().map(|&(of, mesh)| RenderObject { fade: 0.0, position, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh, material: ways.materials[of] }));
    }
    // What has not been in sight for ten seconds goes.
    let old = ways.frame.saturating_sub(600);
    ways.let_go(r, |p| p.seen < old);
    humanity_core::frame_costs::set_vram("vram.halls", ways.pieces.values().chain(ways.signs.values()).map(|p| p.bytes).sum());
}

impl WaysLook {
    /// Whether `mesh` is a piece of a hall, a strip or their signs: five plates in the frame of one, which is the one its place is on.
    pub(crate) fn is_laid(&self, mesh: usize) -> bool {
        self.laid.contains(&mesh)
    }

    /// The material of the row `of` of halls.ron's `made_of`.
    pub(crate) fn material(&self, of: usize) -> Option<usize> {
        self.materials.get(of).copied()
    }

    /// Start again when the file or the ship is another.
    pub(crate) fn made_for(&mut self, r: &mut Renderer, halls: &Arc<Halls>, low: &Arc<Lowest>, looks: &ShipLooks) {
        if self.of.as_ref().is_some_and(|(h, l)| Arc::ptr_eq(h, halls) && Arc::ptr_eq(l, low)) {
            return;
        }
        self.let_go(r, |_| true);
        let had = std::mem::take(&mut self.materials);
        let first_paint = halls.made_of.iter().position(|m| matches!(m.is, Made::Paint(..)));
        for (n, m) in halls.made_of.iter().enumerate() {
            // A look's material is set again; what shines and the painted things' picture are made anew only when the file is.
            let material = match &m.is {
                Made::Look(l) => crate::engine::plot_gardens::in_look(r, had.get(n).copied().filter(|_| self.same_kinds(halls)), looks.of(l), false),
                Made::Paint(..) if first_paint != Some(n) => self.materials[first_paint.unwrap_or(0)],
                Made::Paint(..) => {
                    let (w, h, rgba) = halls.picture();
                    r.add_textured_material([1.0; 4], 0.0, 0.5, MATERIAL_TYPE_PAINTED, 0.0, &rgba, w, h)
                }
                Made::Glow(red, green, blue, times) => {
                    let c = [*red, *green, *blue].map(srgb_to_linear);
                    r.add_material_full([c[0], c[1], c[2], 1.0], 0.0, 0.4, 0.0, *times)
                }
                Made::Lamp(times) => {
                    let c = light_colour(halls);
                    r.add_material_full([c[0], c[1], c[2], 1.0], 0.0, 0.4, 0.0, *times)
                }
            };
            self.materials.push(material);
        }
        self.of = Some((halls.clone(), low.clone()));
    }

    /// Whether the rows of `made_of` are of the same kinds as before, so that a material can be set again where it stands.
    fn same_kinds(&self, halls: &Halls) -> bool {
        let kind = |m: &Made| std::mem::discriminant(m);
        self.of.as_ref().is_some_and(|(h, _)| h.made_of.iter().map(|m| kind(&m.is)).eq(halls.made_of.iter().map(|m| kind(&m.is))))
    }

    pub(crate) fn make(&mut self, r: &mut Renderer, shapes: halls::Shapes, halls: &Halls) -> Piece {
        let mut bytes = 0;
        let meshes = shapes
            .into_iter()
            .map(|(of, (v, i))| {
                bytes += (v.len() * std::mem::size_of::<humanity_core::vertex::Vertex>() + i.len() * 4) as u64;
                let mesh = if matches!(halls.made_of[of].is, Made::Paint(..)) { Mesh::soft_edged(&r.device, &v, &i) } else { Mesh::from_vertices(&r.device, &v, &i) };
                let slot = match self.free.pop() {
                    Some(s) => {
                        r.replace_mesh(s, mesh);
                        s
                    }
                    None => r.add_mesh(mesh),
                };
                (of, slot)
            })
            .collect();
        Piece { meshes, bytes, seen: 0 }
    }

    /// A mesh somebody made with `make` and needs no more.
    pub(crate) fn give_back(&mut self, r: &mut Renderer, slot: usize) {
        r.replace_mesh(slot, Mesh::placeholder(&r.device));
        self.free.push(slot);
    }

    fn let_go(&mut self, r: &mut Renderer, which: impl Fn(&Piece) -> bool) {
        let (free, laid) = (&mut self.free, &mut self.laid);
        let mut stays = |p: &mut Piece| {
            let goes = which(p);
            if goes {
                for (_, slot) in &p.meshes {
                    laid.remove(slot);
                    r.replace_mesh(*slot, Mesh::placeholder(&r.device));
                    free.push(*slot);
                }
            }
            !goes
        };
        self.pieces.retain(|_, p| stays(p));
        self.signs.retain(|_, p| stays(p));
    }
}

#[cfg(test)]
#[path = "ways_look_tests.rs"]
mod tests;
