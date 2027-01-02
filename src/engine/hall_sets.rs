//! WHAT FILLS THE HALLS UNDER THE HOMES (2027-01-01, docs/design/ship-network.md section 4): the racks, pallets, loaders and painted floors
//! of data/ways/sets.ron (crates/humanity-ship/src/ways/sets.rs), each set one shape for each of its materials, drawn from where it can be seen
//! and solid to walk into. Its machines and furniture stand among what stands near you (set_out.rs).

use std::collections::BTreeMap;
use std::sync::Arc;

use glam::{Quat, Vec3};
use humanity_ship::wall_collision::WallSegment;
use humanity_ship::ways::carts::Moving;
use humanity_ship::ways::halls::{self, Halls};

use crate::engine::state::EngineState;
use crate::engine::ways_look::{self, SEEN_FROM_M};
use crate::renderer::RenderObject;

/// From how far a set is drawn, and from how far its shapes stay on the graphics card, metres along the floor.
const SEEN_M: f32 = 140.0;
const KEPT_M: f32 = 220.0;
/// What is this near is in the way.
const WALLS_M: f32 = 3.0;

#[derive(Default)]
pub(crate) struct HallSets {
    /// Each set that is near, and the files it was made from.
    drawn: BTreeMap<String, Drawn>,
    of: Option<(Arc<Moving>, Arc<Halls>)>,
}

struct Drawn {
    /// Its meshes, by which row of `made_of` they wear.
    meshes: Vec<(usize, usize)>,
    /// What of it stands in somebody's way, told from its corner.
    solids: Vec<(Vec3, Vec3)>,
}

/// The sets in sight, into the frame's list (frame_lists_home.rs), after the halls themselves.
pub(crate) fn push(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let eye = state.camera.effective_position();
    let low = ways_look::lowest(state).filter(|l| l.under_the_deck(eye, SEEN_FROM_M)).cloned();
    let (moving, halls) = (state.zone_view.moving(), state.zone_view.halls().map(|(h, _)| h));
    let [kept, seen] = [KEPT_M, SEEN_M].map(|reach| match (&low, &moving) {
        (Some(low), Some(m)) => ways_look::sets_near(state, low, &m.sets, eye, reach),
        _ => Vec::new(),
    });
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (own, ways, r) = (&mut state.hall_sets, &mut state.ways, &mut gpu.renderer);
    let same = match (&own.of, &moving, &halls) {
        (Some((m, h)), Some(moving), Some(halls)) => humanity_core::reuse::enabled() && Arc::ptr_eq(m, moving) && Arc::ptr_eq(h, halls),
        _ => false,
    };
    let gone: Vec<String> = own.drawn.keys().filter(|id| !same || !kept.iter().any(|h| h.set.id == **id)).cloned().collect();
    for (_, slot) in gone.iter().filter_map(|id| own.drawn.remove(id)).flat_map(|d| d.meshes) {
        ways.give_back(r, slot);
    }
    let (Some(moving), Some(halls)) = (moving.clone(), halls) else { return };
    let _cost = humanity_core::frame_costs::stage("cpu.hall_sets");
    for here in seen {
        let set = here.set;
        let fade = here.home.map_or(0.0, |(place, _)| place.seen_m);
        if fade > 0.0 && Vec3::new(here.off.x * 2.0, 0.0, here.off.z).length() > fade {
            continue;
        }
        if !own.drawn.contains_key(&set.id) {
            let meshes = ways.make(r, set.shapes(&halls, &moving.things), &halls).meshes;
            own.drawn.insert(set.id.clone(), Drawn { meshes, solids: set.solids(&moving.things) });
        }
        let rotation = if here.half { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY };
        for &(of, mesh) in &own.drawn[&set.id].meshes {
            let Some(material) = ways.material(of) else { continue };
            out.push(RenderObject { fade, position: here.corner, rotation, scale: Vec3::ONE, mesh, material });
        }
    }
    own.of = Some((moving, halls));
}

/// Their racks and the rest as what stops a body at `p`.
pub(crate) fn walls(state: &EngineState, p: Vec3) -> Vec<WallSegment> {
    let (Some(low), Some(moving)) = (ways_look::lowest(state).filter(|l| l.holds(p)), state.zone_view.moving()) else { return Vec::new() };
    let near = ways_look::sets_near(state, low, &moving.sets, p, WALLS_M);
    near.into_iter()
        .filter_map(|here| Some((state.hall_sets.drawn.get(&here.set.id)?, here)))
        .flat_map(|(d, here)| d.solids.iter().map(move |solid| here.of(*solid)))
        .filter(|(a, b)| p.clamp(*a, *b).distance_squared(p) < WALLS_M * WALLS_M)
        .flat_map(|(a, b)| halls::solid(a, b, (b - a).x.min((b - a).z) > 0.5))
        .collect()
}
