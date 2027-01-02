//! The 3D home's meshes, built and uploaded: homestead rooms, hull wrap, machines and their
//! pipes, the garden's plants, door and window panels, and room lights.
//! The plants are built on a worker and uploaded within a frame budget. Shared by the first world
//! load and the build editor's live rebuild (`rebuild_homestead`, `rebuild_machine_objects`),
//! which reuses the GPU mesh and material slots in place.
use std::borrow::Cow;
use glam::{Quat, Vec3};
use crate::engine::color::hsv_to_rgb;
use crate::engine::frame_floor::PlateParts;
use crate::engine::home_spawn::spawn_home_machine_entity;
use crate::engine::plot_gardens;
use crate::engine::state::{EngineState, GrowSpot};
use crate::renderer::mesh::Mesh;
use crate::renderer::model_materials::Levels;
use humanity_terrain::tree_registry::ClusterLayer;
use crate::renderer::RenderObject;
use humanity_ship::ship_structure::{zone_body, ShipStructure};
use humanity_ship::zone_finder::{ZoneIndex, Zones};

/// The glass roof's (metallic, roughness, emissive): the roof, and a glass floor slab drawn like
/// it (ship homes increment 7). Its colour and shader type are `home_structure::GLASS_ROOF_RGBA`
/// and `GLASS_ROOF_TYPE`.
pub(crate) const GLASS_ROOF_LOOK: (f32, f32, f32) = (0.0, 0.05, 0.0);

/// The opaque ceiling's (rgba, metallic, roughness, shader type): the roof when it is not glass,
/// and the same look a solid slab's underside is drawn in (`home_structure::OPAQUE_CEILING_RGBA`,
/// uploaded through the floors with the same metallic and roughness).
const OPAQUE_CEILING_LOOK: ([f32; 4], f32, f32, f32) =
    (humanity_ship::home_structure::OPAQUE_CEILING_RGBA, 0.0, 0.8, humanity_ship::home_structure::OPAQUE_CEILING_TYPE as f32);

/// A mesh slot and its material slot, as the renderer numbers them.
pub(crate) type Slot = (usize, usize);
/// What one of the planet's own trees is drawn with: its bark's material, and one for the picture of each kind of its twigs.
type TreeLooks = (usize, Vec<(ClusterLayer, usize)>);

/// How a piece of the shell is drawn: (rgba, metallic, roughness, shader type, emissive).
type Look = ([f32; 4], f32, f32, f32, f32);

/// The two sets of the shell (`EngineState::shells`): the ship itself with your home on it, and the homes standing round you.
pub(crate) const YOURS: usize = 0;
pub(crate) const NEAR: usize = 1;

/// Whether a piece of the shell is of a roof, and so not always shown (`ShellPiece::shown`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Lid {
    No,
    /// An opaque one: only with `show_roof`, off by default so the sky shows.
    Solid,
    /// A clear one, a sealed ceiling you see the stars through, and the bars that carry it: always but in build mode, whose
    /// view from above it would lie over.
    Glass,
}

/// One mesh of the home's shell as the frame draws it: every floor, wall and trim of one look, whichever home it is of, its
/// vertices ship metres.
#[derive(Debug, Clone, Copy)]
pub(crate) struct ShellPiece {
    pub(crate) slot: Slot,
    /// Glass, drawn with the see-through things.
    pub(crate) clear: bool,
    lid: Lid,
}

impl ShellPiece {
    pub(crate) fn of_a_roof(&self) -> bool {
        self.lid != Lid::No
    }

    fn shown(&self, show_roof: bool, building: bool) -> bool {
        match self.lid {
            Lid::No => true,
            Lid::Solid => show_roof,
            Lid::Glass => !building,
        }
    }

    pub(crate) fn at_origin(&self) -> RenderObject {
        RenderObject { fade: 0.0, position: Vec3::ZERO, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh: self.slot.0, material: self.slot.1 }
    }
}

/// The shell's pieces this frame shows, the solid ones or the glass, into `out`.
pub(crate) fn push_shell(state: &EngineState, clear: bool, out: &mut Vec<RenderObject>) {
    let (show_roof, building) = (state.gui_state.world.show_roof, state.gui_state.build.construction_active);
    out.extend(state.shells.iter().flatten().filter(|p| p.clear == clear && p.shown(show_roof, building)).map(ShellPiece::at_origin));
}

/// What the home's drawing keeps between rebuilds (`EngineState::home_draw`; ship homes increment 7
/// review, 2026-10-21).
#[derive(Default)]
pub(crate) struct HomeDraw {
    /// Mesh and material slots the home's shell let go of (a family that needs fewer meshes after a
    /// rebuild: the editor's cut-away taking the upper floor's slabs out, a room removed), each
    /// mesh swapped for a stand-in so its buffers are freed. The next family that needs more takes
    /// one of these before the renderer is asked for a new slot (`assign_slots`), so the slots the
    /// shell holds never pass the most it has needed at once. The renderer only appends: before
    /// this, every toggle of the cut-away added the upper floor's slots again.
    spare: Vec<Slot>,
    /// The mesh and material slot of each machine body, in placement order, from the last world
    /// entry or machine rebuild (`machine_body_slots`). A machine body's material is its own
    /// (a model's shared textured material is used instead, but the slot keeps its own), so a slot
    /// can go to the spares and come back as anything. Before the 2026-10-21 follow-ups the world
    /// entry asked the renderer for a fresh slot per machine every time, orphaning the last entry's.
    machine_slots: Vec<Slot>,
    /// A model's further materials (`machine_models`), each drawn with the machine it is part of: a
    /// machine's first is its entry in `EngineState::machine_objects`, which stays one per machine,
    /// as its label and its pick volume are.
    machine_parts: Vec<MachinePart>,
    /// The cut-aways as last drawn, empty when the whole ship is drawn (the build editor's one, or
    /// one per home of the level the Maps page shows cut open, Maps increment 3): set by every
    /// upload of the home's shell (`apply_homestead_meshes` draws the whole ship, which a world load
    /// does; `rebuild_homestead` then records the cuts it drew). It is THE record of what is drawn,
    /// so `editor::follow_storey_view` redraws when it is not what is wanted
    /// (`view_stale`, `editor::wanted_cuts`). The machines, their screens, the door panels, the
    /// elevator cars, the plants and the grow tents come from the whole ship, so they are left out
    /// where it says (`Cuts::hides`).
    pub(crate) cut: crate::engine::editor::Cuts,
    /// Which door panels stand at an elevator's landing (`footing::lift_landing_open` answers for
    /// them), parallel to `EngineState::door_panels`. Worked out with the doors
    /// (`rebuild_door_panels`), so each frame asks the elevators about these doors only (in the
    /// doors' easing, engine/doors.rs).
    pub(crate) landing_doors: Vec<bool>,
    /// The thick fences on your own home's edges as last drawn.
    pub(crate) own_fences: Vec<humanity_ship::home_fence::FenceRun>,
    /// Those and the homes' round you, each stretch of ground once: what a wall's stones and a hedge's leaves are
    /// laid along near the eye (stones.rs, hedges.rs). `surroundings::gather_fences` puts them together.
    pub(crate) fences: Vec<humanity_ship::home_fence::FenceRun>,
    /// Counts every upload of the home's shell and every rebuild of its machines (Maps increment
    /// 3): the plan tiles (engine/map_tiles.rs) look for what an edit touched only when it moves.
    pub(crate) edits: u64,
    /// When the reuse switch last rebuilt the home (`engine::home_reuse::frame`).
    /// reuse: site: when the home's switch-off schedule last ran: with the switch off the home is
    /// rebuilt every 5 s while aboard (`home_reuse::home_rebuild_due`; a rebuild with every machine
    /// drawn afresh measured 301 to 637 ms, far over a frame).
    pub(crate) reuse_off_at: Option<std::time::Instant>,
}

/// One of a machine's further materials: which machine (its place in `EngineState::machine_objects`),
/// its mesh and material, and whether it is clear glass, drawn with the see-through things.
#[derive(Debug, Clone, Copy)]
struct MachinePart {
    machine: usize,
    slot: Slot,
    clear: bool,
}

impl HomeDraw {
    /// The home's shell was just uploaded whole (`apply_homestead_meshes`: every world load, and
    /// every rebuild before it says which cut it drew).
    pub(crate) fn drew_whole_ship(&mut self) {
        self.cut = Default::default();
    }

    /// The home's shell was just drawn as `cut` (`rebuild_homestead`, after its upload): the
    /// editor's cut-away, a Maps level's, or none for the whole ship.
    pub(crate) fn drew_cut(&mut self, cut: impl Into<crate::engine::editor::Cuts>) {
        self.cut = cut.into();
    }

    /// True when the home drawn is not the view `want` (the cut-away the editor should show, None
    /// for the whole ship), so it must be drawn again (`editor::follow_storey_view`). A world load
    /// draws the whole ship (`apply_homestead_meshes`), so with the editor open on a storey with
    /// another over it the cut-away is stale after it, and is drawn again on the next frame.
    pub(crate) fn view_stale(&self, want: impl Into<crate::engine::editor::Cuts>) -> bool {
        self.cut != want.into()
    }
}

/// THE SLOTS FOR THE HOME'S MACHINE BODIES: `need` of them, for a world entry or a machine
/// rebuild (2026-10-21, the increment 7 follow-ups). The machines' slots from last time are kept
/// first, what is needed beyond them comes from the home's spares (`HomeDraw::spare`, shared with
/// the shell), and only then from `fresh`; what is no longer needed goes to the spares
/// (`assign_slots`, one family). Returns the slots, in placement order, and those let go that
/// nothing took (to park their meshes). The world entry used to ask the renderer for a new slot
/// per machine on every entry, orphaning the old ones: the renderer only appends, so its lists
/// grew by the household's machine count at every entry.
pub(crate) fn machine_body_slots(draw: &mut HomeDraw, need: usize, fresh: impl FnMut() -> Slot) -> (Vec<Slot>, Vec<Slot>) {
    let prior = std::mem::take(&mut draw.machine_slots);
    let (mut got, idle) = assign_slots(&mut draw.spare, vec![(prior, need)], fresh);
    let slots = got.pop().unwrap_or_default();
    draw.machine_slots = slots.clone();
    (slots, idle)
}

/// `machine_body_slots` against the renderer: the slots for `need` machine bodies, a fresh one
/// holding a stand-in until it is filled, and every slot let go parked (its mesh freed).
pub(crate) fn take_machine_slots(state: &mut EngineState, need: usize) -> Vec<Slot> {
    state.home_draw.machine_parts.clear();
    let renderer = &mut gpu!(state).renderer;
    let (slots, idle) = machine_body_slots(&mut state.home_draw, need, || new_slot(renderer));
    for s in idle {
        park_slot(&mut gpu!(state).renderer, &mut state.plate_parts, s);
    }
    slots
}

/// THE SLOTS FOR ONE REBUILD of a set of mesh families (the home's shell: floors, walls, trim,
/// ...). `families`: each family's slots from the last rebuild and how many meshes it needs now. A
/// family keeps its own slots first; what it needs beyond them comes from `spare`, and only then
/// from `fresh` (a new slot from the renderer); what it holds beyond its need goes to `spare`.
/// Every family gives back before any takes, so one shrinking while another grows reuses. Returns
/// each family's slots, in order, and the slots let go that nothing took (to park their meshes).
pub(crate) fn assign_slots(
    spare: &mut Vec<Slot>,
    families: Vec<(Vec<Slot>, usize)>,
    mut fresh: impl FnMut() -> Slot,
) -> (Vec<Vec<Slot>>, Vec<Slot>) {
    let mut freed = Vec::new();
    let mut held: Vec<(Vec<Slot>, usize)> = families
        .into_iter()
        .map(|(mut slots, need)| {
            if slots.len() > need {
                freed.extend(slots.drain(need..));
            }
            (slots, need)
        })
        .collect();
    spare.extend(freed.iter().copied());
    for (slots, need) in held.iter_mut() {
        while slots.len() < *need {
            slots.push(spare.pop().unwrap_or_else(&mut fresh));
        }
    }
    freed.retain(|s| spare.contains(s));
    (held.into_iter().map(|(s, _)| s).collect(), freed)
}

/// One piece of the shell to be: its mesh, how it is drawn, its pattern and what kind of piece it is.
pub(crate) struct ShellPart<'a> {
    verts: Cow<'a, [humanity_core::vertex::Vertex]>,
    indices: Cow<'a, [u32]>,
    look: Look,
    params2: [f32; 4],
    /// How raised a ship look is up close (`ship_looks::Look::shader_relief`).
    relief: humanity_core::surface_fineness::Rows,
    clear: bool,
    /// A floor at the height of the streets, which can be a street's (renderer/pipeline.rs `PAVED`).
    paved: bool,
    lid: Lid,
}

impl ShellPart<'_> {
    /// Another mesh of the same look, drawn with this one from here on.
    fn join(&mut self, verts: &[humanity_core::vertex::Vertex], indices: &[u32]) {
        let past = self.verts.len() as u32;
        self.verts.to_mut().extend_from_slice(verts);
        self.indices.to_mut().extend(indices.iter().map(|i| i + past));
    }
}

/// How far from the height of the streets, which is that of the ship's floor, a floor can be and still carry one, metres (as
/// assets/shaders/pbr/87-path-stones.wgsl has it near by).
const STREET_WITHIN_M: f32 = 0.3;

/// The pieces `m` is drawn as: the opaque floors; the combined walls (the legacy layout's); the wall materials, a pane
/// see-through; the glass floor slabs; the trim, one a look (room finishes rung 1; the neighbours' walls, roofs and fences are
/// among it, in their plots' finishes); the windows; the mirrors; the glass roofs' ceilings (opaque unless `roof_glass`); the
/// opaque roofs'; and the glass roofs' glazing bars.
pub(crate) fn shell_parts(m: &humanity_ship::fibonacci::HomesteadMeshes, roof_glass: bool) -> Vec<ShellPart<'_>> {
    type Buf = (Vec<humanity_core::vertex::Vertex>, Vec<u32>);
    fn part<'a>(verts: &'a [humanity_core::vertex::Vertex], indices: &'a [u32], look: Look) -> ShellPart<'a> {
        ShellPart { verts: verts.into(), indices: indices.into(), look, params2: [0.0; 4], relief: Default::default(), clear: false, paved: false, lid: Lid::No }
    }
    fn whole(b: &Buf, look: Look) -> Option<ShellPart<'_>> {
        (!b.0.is_empty()).then(|| part(&b.0, &b.1, look))
    }
    let (gmet, grough, gemis) = GLASS_ROOF_LOOK;
    let mut out: Vec<ShellPart> = Vec::new();
    // Floors, one mesh a look. (One a room until 2026-12-23, when every column of homes opened round the ring added 36 draws,
    // a piece of street each.) A glass floor slab is not one of them: it goes with the glass walls below, in the glass roof's
    // metallic, roughness and emissive (the colour, a face's share of the roof's opacity, comes with the mesh:
    // `home_structure::glass_slab_face_alpha`).
    let (solid, glass): (Vec<_>, Vec<_>) = m.floors.iter().partition(|f| is_opaque_floor(f.2));
    for (v, i, rgba, ty) in solid {
        let look = (*rgba, 0.0, 0.8, *ty as f32, 0.0);
        // A storey over the streets, or a roof one can stand on, has none on it.
        let paved = v.iter().any(|v| v.position[1].abs() < STREET_WITHIN_M);
        match out.iter_mut().find(|p| p.look == look && p.paved == paved) {
            Some(p) => p.join(v, i),
            None => out.push(ShellPart { paved, ..part(v, i, look) }),
        }
    }
    // The combined walls (the legacy fibonacci ship path).
    out.extend(whole(&m.walls, ([0.5, 0.5, 0.5, 1.0], 0.1, 0.6, 0.0, 0.0)));
    // Per-material home walls (v0.552): one mesh a picked wall material so each wall renders in its own colour. Glass: low
    // roughness; emissive zeroed (v0.780: self-emission made glass GLOW at night).
    for (v, i, rgba) in &m.material_walls {
        let clear = rgba[3] < 0.999;
        let (met, rough, ty) = if clear { (0.0, 0.1, 1.0) } else { (0.1, 0.7, 0.0) };
        out.push(ShellPart { clear, ..part(v, i, (*rgba, met, rough, ty, 0.0)) });
    }
    out.extend(glass.into_iter().map(|(v, i, rgba, ty)| ShellPart { clear: true, ..part(v, i, (*rgba, gmet, grough, *ty as f32, gemis)) }));
    // The trim: each group in its look (room_finishes.rs `TrimMaterial::trim_look`), opaque, never emissive.
    out.extend(m.trim.iter().map(|g| {
        let l = g.look;
        ShellPart { params2: l.params2, relief: l.relief, ..part(&g.verts, &g.indices, (l.rgba, l.metallic, l.roughness, l.material_type, 0.0)) }
    }));
    // Clear glass. NO emissive (v0.780): the old 0.12 self-emission bypassed lighting, so windows GLOWED in the dark (operator
    // field report: "the glass texture is emissive"). Glass now only shows light that actually falls on/through it.
    out.extend(whole(&m.windows, (humanity_ship::home_structure::WINDOW_RGBA, 0.0, 0.08, 1.0, 0.0)).map(|p| ShellPart { clear: true, ..p }));
    out.extend(whole(&m.mirrors, ([0.30, 0.55, 1.0, 1.0], 0.2, 0.15, 1.0, 0.0)));
    // Roofs are PER ZONE (v0.754): `ShipStructure::generate_meshes` routes glass-roof zones' ceilings into `ceilings` and
    // opaque-roof zones' into `ceilings_opaque`. A glass roof is TRANSPARENT (v0.539: you see the stars through the sealed clear
    // roof), its emissive zeroed (v0.780) as the windows'. The fibonacci fallback fills the first with an opaque one.
    let (ocol, omet, orough, otype) = OPAQUE_CEILING_LOOK;
    let opaque_look = (ocol, omet, orough, otype, 0.0);
    let glass_look = (humanity_ship::home_structure::GLASS_ROOF_RGBA, gmet, grough, humanity_ship::home_structure::GLASS_ROOF_TYPE as f32, gemis);
    let lid = if roof_glass { Lid::Glass } else { Lid::Solid };
    out.extend(whole(&m.ceilings, if roof_glass { glass_look } else { opaque_look }).map(|p| ShellPart { clear: roof_glass, lid, ..p }));
    out.extend(whole(&m.ceilings_opaque, opaque_look).map(|p| ShellPart { lid: Lid::Solid, ..p }));
    // The glazing bars (2026-11-14): opaque, in their material's colour (aluminium, wall_materials.ron), a powder-coated finish
    // (not metallic, fairly rough), drawn as the brushed-metal type.
    out.extend(whole(&m.roof_frame, (roof_frame_rgba(), 0.0, 0.55, 1.0, 0.0)).map(|p| ShellPart { lid, ..p }));
    out
}

/// True for a floor drawn in the opaque pass with the others; a GLASS floor slab (ship homes
/// increment 7, see-through: its colour's alpha under 1) goes with the glass walls into the
/// transparent list, in the glass roof's material.
fn is_opaque_floor(rgba: [f32; 4]) -> bool {
    rgba[3] >= 0.999
}

/// A set of the shell on the GPU, not in its slots yet: made on any thread, put in place on the game's (`put_shell`).
#[derive(Default)]
pub(crate) struct MadeShell(Vec<MadePiece>);

struct MadePiece {
    mesh: Mesh,
    /// The same, plate by plate (`PlateParts::cut`).
    parts: Vec<(i64, Mesh)>,
    look: Look,
    params2: [f32; 4],
    relief: humanity_core::surface_fineness::Rows,
    clear: bool,
    paved: bool,
    lid: Lid,
}

/// `m` on the GPU, laid on `floor` (`shell_parts`).
pub(crate) fn make_shell(device: &wgpu::Device, floor: Option<&humanity_ship::floor::Floor>, m: &humanity_ship::fibonacci::HomesteadMeshes, roof_glass: bool) -> MadeShell {
    let made = |mut p: ShellPart| {
        // Glass is drawn see-through, so it is built in panes (renderer/see_through.rs).
        let glass = p.look.0[3] < 0.999;
        // Its hard edges are told before it is cut: a wall that goes on into the next plate has none at the seam.
        if !glass && crate::renderer::soft_edges::takes(p.look.3) {
            let (verts, indices) = crate::renderer::soft_edges::mark(&p.verts, &p.indices);
            (p.verts, p.indices) = (verts.into(), indices.into());
        }
        let build = if glass { Mesh::see_through } else { Mesh::from_vertices };
        MadePiece {
            mesh: build(device, &p.verts, &p.indices),
            parts: PlateParts::cut(device, floor, &p.verts, &p.indices),
            look: p.look,
            params2: p.params2,
            relief: p.relief,
            clear: p.clear,
            paved: p.paved,
            lid: p.lid,
        }
    };
    MadeShell(shell_parts(m, roof_glass).into_iter().map(made).collect())
}

/// Put a set of the shell (`YOURS` or `NEAR`) in its slots. The renderer only appends, so every slot is reused: the set keeps
/// its own (v0.531), and the ones it no longer needs go to the home's spares (`HomeDraw::spare`) for the next that needs more,
/// their meshes freed (the increment 7 review, 2026-10-21; they used to be orphaned). A rebuild each frame of a room's
/// drag, or the editor's cut-away shown and hidden again and again, never grows the renderer's lists (`assign_slots`).
pub(crate) fn put_shell(state: &mut EngineState, set: usize, made: MadeShell) {
    let prior: Vec<Slot> = std::mem::take(&mut state.shells[set]).iter().map(|p| p.slot).collect();
    let renderer = &mut gpu!(state).renderer;
    let (slots, idle) = assign_slots(&mut state.home_draw.spare, vec![(prior, made.0.len())], || new_slot(renderer));
    let (r, plates) = (&mut gpu!(state).renderer, &mut state.plate_parts);
    for s in idle {
        park_slot(r, plates, s);
    }
    let put = |(slot, p): (Slot, MadePiece)| {
        r.replace_mesh(slot.0, p.mesh);
        plates.put(r, slot.0, p.parts);
        let (rgba, metallic, roughness, ty, emissive) = p.look;
        // The slot may have held a finished wall, whose pattern the update keeps.
        r.update_material_params2(slot.1, [0.0; 4]);
        r.update_material_full(slot.1, rgba, metallic, roughness, ty, emissive);
        r.update_material_params2(slot.1, p.params2);
        r.set_paved(slot.1, p.paved);
        if ty == humanity_ship::ship_looks::MATERIAL_TYPE {
            r.set_relief(slot.1, p.relief);
        }
        ShellPiece { slot, clear: p.clear, lid: p.lid }
    };
    state.shells[set] = slots.into_iter().flatten().zip(made.0).map(put).collect();
}

/// A one-triangle stand-in mesh, every corner at the origin so nothing is drawn: what a slot holds
/// while nothing uses it, so the mesh it held is freed at once.
fn stand_in_mesh(device: &wgpu::Device) -> Mesh {
    let v = humanity_core::vertex::Vertex { position: [0.0; 3], normal: [0.0, 1.0, 0.0], uv: [0.0; 2] };
    Mesh::from_vertices(device, &[v; 3], &[0, 1, 2])
}

/// A new mesh and material slot from the renderer, holding a stand-in until it is filled.
pub(crate) fn new_slot(r: &mut crate::renderer::Renderer) -> Slot {
    let mesh = stand_in_mesh(&r.device);
    (r.add_mesh(mesh), r.add_material_full([1.0; 4], 0.0, 1.0, 0.0, 0.0))
}

/// Put a slot nothing uses to rest: its mesh becomes a stand-in (the buffers it held are freed).
pub(crate) fn park_slot(r: &mut crate::renderer::Renderer, parts: &mut PlateParts, (mi, _): Slot) {
    parts.let_go(r, mi);
    let mesh = stand_in_mesh(&r.device);
    r.replace_mesh(mi, mesh);
}

/// Upload the ship's own meshes with your home on it (`ShipMeshes::own`) into the renderer and its slots (v0.455). Shared by
/// the world load and the build editor's live rebuild; the homes round you are drawn beside it (`surroundings::draw`).
pub(crate) fn apply_homestead_meshes(state: &mut EngineState, homestead: &humanity_ship::fibonacci::HomesteadMeshes) {
    // These meshes are the whole ship unless `rebuild_homestead` says otherwise after this. A world
    // load ends here, so the editor's cut-away, if it is open on a storey with another over it, is
    // drawn again on the next frame (`HomeDraw::view_stale`).
    state.home_draw.drew_whole_ship();
    state.home_draw.edits += 1;
    state.home_draw.own_fences = homestead.fences.clone();
    crate::engine::surroundings::gather_fences(state);
    // Every mesh of the shell holds the whole ship's share of one material, whichever plates it lies on.
    let floor = state.ring_floor();
    state.plate_parts.lie_on(floor);
    let roof_glass = state.gui_state.build.ship_structure.as_ref().is_some_and(|s| s.any_glass_roof());
    let made = make_shell(&gpu!(state).renderer.device, floor.as_ref(), homestead, roof_glass);
    put_shell(state, YOURS, made);
}

/// The glazing bars' colour: their material's (the glass roof's `glazing.bar_material`), opaque.
pub(crate) fn roof_frame_rgba() -> [f32; 4] {
    let m = humanity_ship::home_structure::glass_roof_glazing().map_or(5, |g| g.bar_material);
    let c = humanity_ship::home_structure::HomeStructure::material_color(m);
    [c[0], c[1], c[2], 1.0]
}


/// The walls a body meets, set from the ship as it now stands: called wherever the ship or a home on it
/// has changed, so `ship_rev` goes up with them.
pub(crate) fn set_walls(state: &mut EngineState, walls: Vec<humanity_ship::wall_collision::WallSegment>) {
    state.wall_colliders = walls;
    state.gui_state.build.ship_rev += 1;
}

/// Regenerate the homestead meshes from the live layout (the construction editor's apply).
/// Also refreshes room lights + the sealed-volume bounds, since a height/wall edit changes
/// them. (v0.455)
pub(crate) fn rebuild_homestead(state: &mut EngineState) {
    // Its parts (stutter survey 2, 2026-10-31: a build edit's frame was 23 to 100 ms): each
    // `part` closes the one before it, as a `cpu.home_rebuild.*` stage, and the log line at the
    // end names them.
    let mut parts = RebuildParts::new();
    crate::engine::surroundings::from_here(state);
    // Normalize every corner onto the corner grid (v0.574) so co-located corners are byte-identical
    // -- this self-heals any older home whose snapped corners had sub-tolerance residue (which read
    // as two overlapping orbs that dragged apart). Idempotent: an on-grid corner is unchanged.
    // Runs across EVERY zone (v0.754): all zones render + collide, not just the edited one.
    if let Some(ship) = state.gui_state.build.ship_structure.as_mut() {
        for zone in ship.zones.iter_mut() {
            for wall in zone.body.walls.iter_mut() {
                wall.a = humanity_ship::home_structure::quantize_corner(wall.a);
                wall.b = humanity_ship::home_structure::quantize_corner(wall.b);
            }
        }
    }
    // Dev tool (v0.576): write a machine-readable snapshot of the live home so an AI can READ what
    // the operator is building (the act surface -- a text-command console -- is the next stage).
    // Still the ACTIVE ZONE's body (the zone being edited -- what the operator is building right
    // now); a ship-level introspection surface is a follow-up.
    if let Some(hs) = zone_body(&state.gui_state.build.ship_structure, state.gui_state.build.construction_zone) {
        let json = hs.to_introspection_json();
        let _ = std::fs::create_dir_all("debug");
        let _ = std::fs::write("debug/home_snapshot.json", json);
    }
    parts.part("cpu.home_rebuild.snapshot");
    // v0.534/v0.754: regenerate the WHOLE SHIP (every zone, offset by its origin) when present,
    // else the legacy AABB-room layout.
    let (homestead, near) = if let Some(ship) = state.gui_state.build.ship_structure.as_ref() {
        // The B editor's storey cut-away (ship homes increment 7, engine/editor_storeys.rs
        // `editor_cut_away`): while it works on a storey with others above, the zone it edits is
        // drawn with those storeys taken out, so the storey can be seen and edited from above. The
        // rooms stay the whole ship's (the lights, room GI, the HUD, footing), so choosing a storey
        // changes nothing but the picture. Two mesh builds while a cut is shown, editor only.
        // Maps increment 3: or the level the Maps page shows cut open (`editor::wanted_cut_meshes`).
        let m = match crate::engine::editor::wanted_cut_meshes(state) {
            Some(mut m) => {
                m.own.room_info = ship.meshes_in_two(None).own.room_info;
                m
            }
            None => ship.meshes_in_two(None),
        };
        (m.own, Some(m.near))
    } else if let Some(layout) = state.homestead_layout.clone() {
        (humanity_ship::fibonacci::generate_from_layout(&layout), None)
    } else {
        return;
    };
    let room_info = homestead.room_info.clone();
    parts.part("cpu.home_rebuild.meshes");
    // Rebuild the wall collision segments from the live ship (v0.556; per-zone offsets v0.754)
    // so editing a wall updates what the player walks into. Empty for the legacy AABB layout.
    let walls = state.gui_state.build.ship_structure.as_ref().map(humanity_ship::wall_collision::ship_wall_segments);
    set_walls(state, walls.unwrap_or_default());
    state.sight_colliders = match &state.gui_state.build.ship_structure {
        Some(ship) => humanity_ship::wall_collision::ship_sight_segments(ship),
        None => Vec::new(),
    };
    parts.part("cpu.home_rebuild.colliders");
    apply_homestead_meshes(state, &homestead);
    crate::engine::surroundings::draw(state, near);
    parts.part("cpu.home_rebuild.apply");
    // What else the cut-away leaves out, kept with the meshes it drew (`apply_homestead_meshes`
    // clears it, so a load that draws the whole ship drops it): the machines, their screens, the
    // door panels and the elevator cars, drawn from the whole ship, follow it by where they stand
    // (`HomeDraw::cut`; increment 7 review, 2026-10-21). It is also the record the editor's view
    // follows (`editor::follow_storey_view`).
    let drawn = crate::engine::editor::wanted_cuts(state);
    state.home_draw.drew_cut(drawn);
    // Room GI follows the rooms (engine/room_gi.rs; a no-op when they did not change).
    crate::engine::room_gi::rooms_changed(state, &room_info);
    parts.part("cpu.home_rebuild.room_gi");

    // Refresh lights + sealed bounds from the new room_info (height edits move them).
    let ship = state.gui_state.build.ship_structure.as_ref();
    let auto_lights = || auto_room_lights(ship, room_info.iter().map(|r| (r.center, r.dimensions)));
    // v0.571: placed lights (across ALL zones, v0.754) override the auto synthesis (empty -> auto).
    state.room_lights = home_lights(ship, auto_lights, state.gui_state.world_dev.gi_enabled);
    state.homestead_bounds = room_info.iter().fold(None, |acc, r| {
        let rmin = r.center - r.dimensions * 0.5;
        let rmax = r.center + r.dimensions * 0.5;
        Some(match acc { None => (rmin, rmax), Some((mn, mx)) => (mn.min(rmin), mx.max(rmax)) })
    });
    // Whose air each place breathes and where aboard ends follow the ship (increment 4).
    crate::engine::survival_env::refresh_ship_spaces(state);
    parts.part("cpu.home_rebuild.lights_spaces");
    // Refresh the HUD room volumes (the "you are in <room>" detection + occlusion) so a
    // moved/resized/added/removed room is tracked live, not just on restart. (v0.459)
    // (Machine placement + pipes + hologram/spawn still resolve at load_world; they refresh
    // on the next relaunch -- a follow-up will make them live too.)
    let room_types = humanity_ship::room_types::RoomTypeRegistry::load(&state.data_dir);
    // The function join (rooms.ron) and the boxes the grow rooms' air is published from
    // (RoomTypeRegistry::room_bounds, shared with world entry and the life-support tests).
    state.gui_state.world.room_bounds = room_types.room_bounds(&room_info);
    state.gui_state.homes.private_kinds = room_types.private_kinds();
    parts.part("cpu.home_rebuild.rooms");
    // Room geometry changed, so the machines in those rooms must follow (a moved/resized room
    // carries its machines). Refresh the machine meshes from the new room bounds. (v0.525)
    rebuild_machine_objects(state);
    parts.part("cpu.home_rebuild.machines");
    // Door/window panels follow the structure too (a wall edit can add/move/remove openings).
    rebuild_door_panels(state);
    parts.part("cpu.home_rebuild.doors");
    // When the plot the home stands on changed (a relay's welcome, the Dev Plots panel, an
    // undo of either), what the home holds goes with it and the save's frame follows
    // (engine/home_plot.rs, ship homes 1b; a no-op otherwise).
    crate::engine::home_plot::follow_home_box(state);
    parts.part("cpu.home_rebuild.plot");
    log::info!("Homestead rebuilt: {} rooms in {}", room_info.len(), parts.finish());
}

/// `rebuild_homestead`'s part timers: each `part` records the time since the last as that
/// stage and keeps it for the log line `finish` writes.
struct RebuildParts {
    t0: std::time::Instant,
    last: std::time::Instant,
    done: Vec<(&'static str, f64)>,
}

impl RebuildParts {
    fn new() -> Self {
        let now = std::time::Instant::now();
        Self { t0: now, last: now, done: Vec::new() }
    }

    fn part(&mut self, id: &'static str) {
        let now = std::time::Instant::now();
        let d = now.duration_since(self.last);
        humanity_core::frame_costs::record_cpu(id, d);
        self.done.push((id, d.as_secs_f64() * 1000.0));
        self.last = now;
    }

    /// "23.1 ms (meshes 4.0, apply 3.2, ...)", the whole and each part, and the whole as
    /// `cpu.home_rebuild`.
    fn finish(&self) -> String {
        let whole = self.t0.elapsed();
        humanity_core::frame_costs::record_cpu("cpu.home_rebuild", whole);
        let each: Vec<String> = self.done.iter().map(|(id, ms)| format!("{} {ms:.1}", id.rsplit('.').next().unwrap_or(id))).collect();
        format!("{:.1} ms ({})", whole.as_secs_f64() * 1000.0, each.join(", "))
    }
}

/// How brightly an energy door's field glows, as a share of a lit lamp panel (`light::GLOW_UNITS`):
/// 80 nits, plain to see in a lamp-lit room and faint in daylight. frame_world_passes.rs lights the
/// doorway by what a door of it gives.
const ENERGY_GLOW: f32 = 0.04;

/// The crude one-per-room fill light (`home_lights`' `auto`): a warm point near each room's
/// ceiling, sized by the room. Each room is its (centre, dimensions). The ceiling is the room's
/// own (ship homes increment 7, `ceiling_over`): under a floor slab the light hangs under the
/// slab's underside, not inside the slab at the room box's top.
pub(crate) fn auto_room_lights(
    ship: Option<&ShipStructure>,
    rooms: impl Iterator<Item = (Vec3, Vec3)>,
) -> Vec<crate::renderer::light::RoomLight> {
    let index = ship.map(ZoneIndex::of);
    let ship = ship.zip(index.as_ref()).map(|(s, i)| i.on(s));
    rooms
        .map(|(center, dims)| {
            let top = center.y + dims.y * 0.5;
            let ceiling = ship.map_or(top, |s| ceiling_over(s, center, top));
            let light_pos = Vec3::new(center.x, ceiling - 0.1, center.z);
            let room_size = dims.x.max(dims.z);
            // 100 lumens a square metre: a room lit to live in.
            let lumens = (dims.x * dims.z * 100.0).clamp(600.0, 12_000.0);
            crate::renderer::light::RoomLight::lamp(light_pos, [1.0, 0.95, 0.85], lumens, room_size * 1.5)
        })
        .collect()
}

/// The plots this game may walk into changed (ship homes increment 5b, `ShipStructure::open`, set
/// by engine/household.rs `apply_open`): redo what reads them, and nothing else.
/// - The walking colliders (`wall_collision::ship_wall_segments`): an open plot's corridor and
///   home walls stop this player, and its street or Commons wall lets them through.
/// - The door placements (`door_panels::ship_panel_placements`): an open plot's corridor doors
///   open for this player. The list keeps its length and order whatever is open, but for the doors
///   inside a home shown, which are its last (engine/shown_home.rs), so each door is
///   swapped in place and keeps its open fraction, its manual-open flag and its live lock states.
///   (`rebuild_door_panels` resets the last two, which is right after a structure edit and wrong
///   here: this runs while walking, as the player steps onto or off a plot.)
/// - The room lights (`home_lights`): the lit open plot's design lights, on nobody's meter. The
///   auto fill is redone from the rooms the HUD already holds (`room_bounds`, the same rooms the
///   last rebuild made).
///
/// The meshes, the hull and the sight lines are unchanged: what a neighbour draws, and what the
/// eye meets there, is the same open or not, and the neighbours' view is not made again
/// (`neighbours::neighbour_view_at` finds it by the homes that stand; when a plot opens that stood as a copy,
/// `surroundings::draw_changed` draws them first). Call it once after setting
/// `ship.open` or `ship.shown`, only when it changed.
pub(crate) fn open_plots_changed(state: &mut EngineState) {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else {
        return;
    };
    let round = HomesRound::of(ship);
    let auto = || auto_room_lights(Some(ship), state.gui_state.world.room_bounds.iter().map(|r| ((r.min + r.max) * 0.5, r.max - r.min)));
    state.room_lights = home_lights(Some(ship), auto, state.gui_state.world_dev.gi_enabled);
    set_walls(state, round.walls);
    crate::engine::room_gi::other_home_entered(state);
    put_doors(state, round.doors, round.theirs);
}

/// What the homes round you stop a walk with, and the ship's doors with theirs at the end. Gardens are for everybody to walk through,
/// so every home that stands has walls, and doors that are shut to whoever does not live there.
pub(crate) struct HomesRound {
    walls: Vec<humanity_ship::wall_collision::WallSegment>,
    doors: Vec<humanity_ship::door_panels::PanelPlacement>,
    /// How many of `doors`, the last ones, are those homes'.
    theirs: usize,
}

impl HomesRound {
    pub(crate) fn of(ship: &humanity_ship::ship_structure::ShipStructure) -> Self {
        HomesRound {
            walls: humanity_ship::wall_collision::ship_wall_segments(ship),
            doors: humanity_ship::door_panels::ship_panel_placements(ship),
            theirs: humanity_ship::door_panels::panels_of_homes_round(ship).len(),
        }
    }

    /// Others stand round you now (engine/surroundings.rs): only what the walk meets is new, and no number of the ship's.
    pub(crate) fn put(self, state: &mut EngineState) {
        state.wall_colliders = self.walls;
        state.walls_near = Default::default();
        put_doors(state, self.doors, self.theirs);
        // The light in a home you walk about in comes through its doors by their places in the list.
        let inside = state.gui_state.build.ship_structure.as_ref().is_some_and(|ship| crate::engine::neighbour_rooms::entered(ship).is_some());
        if inside {
            crate::engine::room_gi::other_home_entered(state);
        }
    }
}

/// The ship's doors are these now, the last `theirs` of them of the homes round you. Every door that stands where one stood is as open
/// as it was, and locked as it was; a new one is shut, with its locks as they were set.
fn put_doors(state: &mut EngineState, placements: Vec<humanity_ship::door_panels::PanelPlacement>, theirs: usize) {
    let locks: Vec<Vec<humanity_ship::lock_types::LockState>> = placements.iter().map(|p| p.locks.iter().map(|l| l.state).collect()).collect();
    let Some(was) = swap_door_placements(&mut state.door_panels, placements, theirs) else {
        // Other doors than there were means the structure changed under us: the full rebuild.
        rebuild_door_panels(state);
        return;
    };
    state.door_manual_open = was.iter().map(|i| i.and_then(|i| state.door_manual_open.get(i).copied()).unwrap_or(false)).collect();
    state.door_swing = was.iter().map(|i| i.and_then(|i| state.door_swing.get(i).copied()).unwrap_or_default()).collect();
    state.door_locks = was.iter().zip(locks).map(|(i, new)| i.and_then(|i| state.door_locks.get(i).cloned()).filter(|l| l.len() == new.len()).unwrap_or(new)).collect();
    note_landing_doors(state);
}

/// Put `placements` in place of the doors' placements, each door that stands where one stood keeping its open fraction, and say which
/// of the doors there were each of them is. The last `theirs` of the placements are the doors of the homes round you, which may be
/// others or none; when any before those is another door, None, and nothing changes.
fn swap_door_placements(
    doors: &mut Vec<(humanity_ship::door_panels::PanelPlacement, f32)>,
    placements: Vec<humanity_ship::door_panels::PanelPlacement>,
    theirs: usize,
) -> Option<Vec<Option<usize>>> {
    let fixed = placements.len() - theirs;
    if doors.len() < fixed || doors.iter().zip(&placements[..fixed]).any(|(d, p)| d.0.center != p.center) {
        return None;
    }
    let at = |p: &humanity_ship::door_panels::PanelPlacement| p.center.to_array().map(f32::to_bits);
    let there: std::collections::HashMap<[u32; 3], usize> = doors.iter().enumerate().skip(fixed).map(|(i, d)| (at(&d.0), i)).collect();
    let was: Vec<Option<usize>> = (0..fixed).map(Some).chain(placements[fixed..].iter().map(|p| there.get(&at(p)).copied())).collect();
    *doors = placements.into_iter().zip(&was).map(|(p, i)| (p, i.map_or(0.0, |i| doors[i].1))).collect();
    Some(was)
}

/// Build a machine's primitive mesh from its shape + size. Shared by load_world (initial spawn)
/// and rebuild_machine_objects (the editor's live refresh) so both draw a machine identically.
pub(crate) fn machine_mesh(device: &wgpu::Device, shape: &str, size: (f32, f32, f32)) -> Mesh {
    let (sx, sy, sz) = size;
    match shape {
        // Capped so tanks/cisterns have a visible top + bottom (v0.623: "the tops are missing").
        "cylinder" => Mesh::cylinder_capped(device, sx.max(0.02), sy.max(0.05), 16),
        "sphere" => Mesh::sphere(device, sx.max(0.02), 10, 12),
        "pyramid" => Mesh::pyramid(device, sx.max(0.05), sy.max(0.05)),
        _ => Mesh::soft_box(device, sx.max(0.02), sy.max(0.02), sz.max(0.02)),
    }
}

/// A placed machine's body: open shelving when its grow medium stacks its
/// plots as shelves (a mushroom rack, `stacked` in data/garden/grow_media.ron,
/// 2026-09-27), so the shelves and what grows on them show instead of hiding
/// inside a solid box; otherwise [`machine_mesh`]. `machine_type` is the
/// catalog key (`mushroom_rack`). Both machine paths draw through this: the
/// world load and the editor's rebuild. A grow `tower` is its column, reservoir and cups
/// (`engine::grow_tower`, 2026-12-22). A bed, a tray or a field of soil is the boards round it, as in the gardens
/// (`plot_gardens::bed_frame`, 2026-12-25), and wants their material (`boards_material`).
pub(crate) fn machine_body_mesh(
    device: &wgpu::Device,
    grow_media: &[humanity_systems::grow_machines::GrowMedium],
    tower: Option<crate::engine::grow_tower::Helix>,
    machine_type: &str,
    shape: &str,
    size: (f32, f32, f32),
) -> Mesh {
    if let Some(tower) = tower {
        let (v, ix) = tower.body();
        return Mesh::soft_edged(device, &v, &ix);
    }
    // The first medium that matches, the one the farm divides it by.
    match grow_media.iter().find(|m| m.matches(machine_type)) {
        Some(m) if m.stacked => {
            let (v, ix) = crate::engine::plant_layout::shelf_rack_geometry(size, m.plots.max(1));
            Mesh::soft_edged(device, &v, &ix)
        }
        Some(m) if m.soil => {
            let (v, ix) = plot_gardens::boards_mesh(&plot_gardens::bed_frame(Vec3::ZERO, 0.0, size));
            Mesh::soft_edged(device, &v, &ix)
        }
        _ => machine_mesh(device, shape, size),
    }
}

/// Resolve the home's drone hangar (the "drone_hangar" catalog machine, e.g. `drone_hangar_1`
/// in data/machines/home.ron) to its world DECK position + yaw, so the mining-drone visual
/// (v0.639) can sit exactly where the hangar pad is drawn. Reuses the same tested
/// `MachineHome::placements` the machine meshes themselves are built from, so the drone never
/// drifts from the pad under it even as the home layout is edited live.
///
/// Design choice (v1, documented per the operator's ask): today's home.ron places exactly ONE
/// "drone_hangar" instance, and `DroneSystem` allows only ONE drone in flight at a time (see
/// `systems::mining::DroneSystem::tick`'s "one drone per player" gate -- a second commission
/// while one is flying is refused). So "the hangar" and "the drone" are both singular right
/// now -- this picks the FIRST drone_hangar instance found, and the caller treats hangar
/// occupancy as a simple binary (any drone in flight => pad empty; no drone => docked). That is
/// not a simplifying guess, it is EXACT given today's one-drone rule. If a future change adds
/// multiple hangars or multiple simultaneous drones, this needs real per-drone-per-hangar
/// assignment (e.g. tagging `Drone` with the hangar id it launched from).
pub(crate) fn hangar_placement(state: &EngineState) -> Option<(Vec3, f32)> {
    let gui = &state.gui_state;
    let home = gui.homes.home_machines.as_ref()?;
    // Match by CATALOG TYPE ("drone_hangar"), not by id or label text, so a renamed label or a
    // re-numbered instance id still resolves correctly.
    let hangar = home.instances.iter().find(|i| i.machine == "drone_hangar").cloned();
    // Every other machine is a row's or a copy of these: a home with no hangar in either has none, and its list is not built to say so.
    let in_a_row = || home.arrays.iter().any(|a| a.machine == "drone_hangar");
    let hangar = hangar.or_else(|| in_a_row().then(|| home.all_instances().into_iter().find(|i| i.machine == "drone_hangar")).flatten())?;
    // It alone is placed: this is asked every frame, and a ship has hundreds of machines and, with every column of homes
    // open, 9,000 rooms.
    let rooms = &gui.world.room_bounds;
    let placed = match gui.build.ship_zones() {
        _ if rooms.is_empty() => None,
        Some(by) => home.place(&hangar, None, Some(&by.ship.machine_zone_by(&by, &hangar.zone)?)),
        None => {
            let rb = rooms.iter().find(|rb| rb.id == hangar.room)?;
            let (mid, floor_y, ceiling_y) = ((rb.min + rb.max) * 0.5, rb.min.y, rb.max.y);
            home.place(&hangar, Some(&humanity_ship::machines::RoomGeom { center_x: mid.x, center_z: mid.z, floor_y, ceiling_y }), None)
        }
    };
    placed.map(|p| (Vec3::from(p.pos), p.rotation))
}

/// The current machine placements, resolved the way `rebuild_machine_objects`
/// resolves them (room bounds -> RoomGeom, the ship's zone rects, the live
/// `home_machines`). `None` before the room geometry exists. Used by the
/// world load to build the in-world screens once the machines are placed,
/// without duplicating the resolve at that call site.
pub(crate) fn current_placements(state: &EngineState) -> Option<Vec<humanity_ship::machines::PlacedMachine>> {
    if state.gui_state.world.room_bounds.is_empty() {
        return None;
    }
    placements_now(state)
}

/// `current_placements` without its wait for the room geometry: what the world load places (a
/// zone home places every machine in its zone whatever the rooms; a room layout skips a machine
/// whose room is not there, as `MachineHome::placements` says). None without a machine layout.
pub(crate) fn placements_now(state: &EngineState) -> Option<Vec<humanity_ship::machines::PlacedMachine>> {
    placements_of(&state.gui_state)
}

/// `placements_now` on the GUI state alone (the household's layout, the room boxes and the ship),
/// so the sim side and its test read what the world load draws without a renderer
/// (engine/world_sim.rs).
pub(crate) fn placements_of(gui: &crate::gui::GuiState) -> Option<Vec<humanity_ship::machines::PlacedMachine>> {
    use std::collections::HashMap;
    let home = gui.homes.home_machines.as_ref()?;
    let rooms: HashMap<String, humanity_ship::machines::RoomGeom> = gui
        .world.room_bounds
        .iter()
        .map(|rb| {
            (
                rb.id.clone(),
                humanity_ship::machines::RoomGeom {
                    center_x: (rb.min.x + rb.max.x) * 0.5,
                    center_z: (rb.min.z + rb.max.z) * 0.5,
                    floor_y: rb.min.y,
                    ceiling_y: rb.max.y,
                },
            )
        })
        .collect();
    let zone_rects = gui.build.ship_structure.as_ref().map(|s| s.zone_rects());
    Some(home.placements(&rooms, zone_rects.as_deref()))
}

/// How far over a machine's top (or under its bottom) its port gizmos stand, metres.
const GIZMO_RISE_M: f32 = 0.3;
/// How far a port gizmo is kept inside the inner face of its home's shell (metres): the length
/// of the arrows drawn round it (lib.rs, 0.28 m), so they stay inside too.
const GIZMO_WALL_CLEAR_M: f32 = 0.3;
/// How far a port gizmo is kept under the ceiling over its machine and over its floor (metres).
const GIZMO_CEILING_CLEAR_M: f32 = 0.1;

/// The space a machine's port gizmos keep inside (`port_gizmo_pos`), world metres (increment 7
/// follow-ups, 2026-10-21): inside the shell of the zone its foot stands in, less
/// `GIZMO_WALL_CLEAR_M`, and from just over the floor of its storey to just under the ceiling over
/// it (`lowest_ceiling_above`: the slab over it, else the roof), `GIZMO_CEILING_CLEAR_M` from each.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct GizmoRoom {
    pub(crate) min: Vec3,
    pub(crate) max: Vec3,
}

/// The ceiling over world point `p` in a body whose floor slabs are `slabs`, `height` tall,
/// standing at `origin` (world metres): the underside of the lowest slab over `p` whose underside
/// is above it, else the roof. What a hanger reaches (`RunSite::hanger_top`) and what a port gizmo
/// keeps under (`gizmo_room`). Increment 7 follow-ups, 2026-10-21: in the double-height greenhouse
/// there is no slab, so the ceiling is the roof at 6 m, where the service level of its storey
/// (`service_levels`, one per storey of the whole home) says 2.75.
pub(crate) fn lowest_ceiling_above(slabs: &[humanity_ship::home_structure::FloorSlab], height: f32, origin: Vec3, p: Vec3) -> f32 {
    let (x, y, z) = (p.x - origin.x, p.y - origin.y, p.z - origin.z);
    origin.y
        + slabs
            .iter()
            .filter(|s| s.contains(x, z) && s.underside() > y + humanity_ship::home_structure::STOREY_EPS)
            .map(|s| s.underside())
            .fold(height, f32::min)
}

/// The machine's foot: where it stands (a sphere's placement is its centre, a radius over it).
fn machine_foot(p: &humanity_ship::machines::PlacedMachine) -> Vec3 {
    let foot = if p.shape == "sphere" { p.pos.1 - p.size.0 } else { p.pos.1 };
    Vec3::new(p.pos.0, foot, p.pos.2)
}

/// The `GizmoRoom` of machine `p` aboard `ship`: None when its foot is in no zone (the gizmos
/// then ring it as they always did).
pub(crate) fn gizmo_room(ship: Option<&ShipStructure>, p: &humanity_ship::machines::PlacedMachine) -> Option<GizmoRoom> {
    let foot = machine_foot(p);
    let (o, body) = zone_holding(ship?, foot)?;
    let inset = body.shell_resolved_thickness() * 0.5 + GIZMO_WALL_CLEAR_M;
    let span = |lo: f32, len: f32| {
        let (a, b) = (lo + inset, lo + len - inset);
        if a <= b { (a, b) } else { (lo + len * 0.5, lo + len * 0.5) }
    };
    let ((x0, x1), (z0, z1)) = (span(o.x, body.width), span(o.z, body.depth));
    let floor = storey_floor_at(ship, foot, foot.y) + GIZMO_CEILING_CLEAR_M;
    let ceiling = (lowest_ceiling_above(&body.floors, body.height, o, foot) - GIZMO_CEILING_CLEAR_M).max(floor);
    Some(GizmoRoom { min: Vec3::new(x0, floor, z0), max: Vec3::new(x1, ceiling, z1) })
}

/// World position of a machine's port gizmo (v0.625, the viewport drag-to-connect handles). Ports
/// carry no authored anchor (they default to 0,0,0), so spread a machine's N ports in a ring just
/// ABOVE the body, so each reads as its own grab-able handle that never overlaps the machine mesh.
/// Kept inside `room` (`gizmo_room`; increment 7 follow-ups, 2026-10-21): a ring that would reach
/// past the home's shell is pulled inside it (the study's uplink, router and server and the shower
/// room's WC and basin, against the east wall, had gizmos at x 55.02 to 55.15 on a 55 m house, so
/// their risers ran outside the shell), and a unit hung under a ceiling with no room over it for
/// the ring (the plant room's and the court's air handlers top out 1 cm under the slab, the
/// mushroom room's fan stood 2.91 m up under 2.75) has its ring under it instead, where it was
/// drawn on the floor above.
/// A run ends at its machine's gizmo (`conduit_runs`), so the runs follow.
pub(crate) fn port_gizmo_pos(p: &humanity_ship::machines::PlacedMachine, i: usize, n: usize, room: Option<GizmoRoom>) -> Vec3 {
    let mut at = if n <= 1 {
        Vec3::new(p.pos.0, p.top_y + GIZMO_RISE_M, p.pos.2)
    } else {
        let r = (p.size.0.max(p.size.2)) * 0.5 + GIZMO_RISE_M;
        let a = (i as f32 / n as f32) * std::f32::consts::TAU;
        Vec3::new(p.pos.0 + r * a.cos(), p.top_y + GIZMO_RISE_M, p.pos.2 + r * a.sin())
    };
    let Some(room) = room else { return at };
    if at.y > room.max.y {
        let under = machine_foot(p).y - GIZMO_RISE_M;
        at.y = if under >= room.min.y { under } else { room.max.y };
    }
    at.clamp(room.min, room.max)
}

/// Keep the live machine ECS in sync with the editor placements (v0.730).
/// Spawns entities for newly-placed machines (with their power/water/
/// AutoRefine/Container roles), despawns removed ones, and updates the
/// Transform of survivors so behaviors anchored to the machine's pose
/// (the assembler's factory pad) follow a move. Idempotent + cheap.
pub(crate) fn sync_machine_entities(state: &mut EngineState, placements: &[humanity_ship::machines::PlacedMachine]) {
    use humanity_core::ecs::components::{MachineInstanceId, Transform};
    let Some(home) = state.gui_state.homes.home_machines.as_ref() else { return };
    let all = home.all_instances();
    let power_islands = home.electrical_islands(&all);
    let water_islands = home.water_islands(&all);
    let inst_by_id: std::collections::HashMap<&str, &humanity_ship::machines::MachineInstance> =
        all.iter().map(|i| (i.id.as_str(), i)).collect();
    let placed_ids: std::collections::HashSet<&str> =
        placements.iter().map(|p| p.id.as_str()).collect();
    // Snapshot the existing machine entities (id -> entity) in one scope so
    // the query borrow ends before we mutate the world.
    let existing: std::collections::HashMap<String, hecs::Entity> = state
        .game_world
        .world
        .query::<(hecs::Entity, &MachineInstanceId)>()
        // The ship's own are in no home's layout, so no edit of one takes them away.
        .without::<&humanity_core::ecs::components::SharedMachine>()
        .iter()
        .map(|(e, mid)| (mid.0.clone(), e))
        .collect();
    // Despawn entities whose machine no longer exists in the editor state.
    let mut removed: Vec<String> = Vec::new();
    for (id, e) in &existing {
        if !placed_ids.contains(id.as_str()) {
            let _ = state.game_world.world.despawn(*e);
            log::info!("[Machines] despawned removed machine entity {id}");
            removed.push(id.clone());
        }
    }
    // A removed machine's settings go with it (companion play rung 2's review): the next machine of
    // its type is given the lowest free id, which may be this one's, and must not inherit them. Only
    // one gone from the layout itself: a placement can skip a machine still in the layout (its room's
    // geometry missing), and that one keeps its settings for when it comes back.
    removed.retain(|id| !inst_by_id.contains_key(id.as_str()));
    humanity_systems::home_actions::forget(&state.data_store, &removed);
    let containers = state
        .data_store
        .get::<humanity_systems::inventory::containers::ContainerRegistry>("container_registry");
    for p in placements {
        let pos = Vec3::new(p.pos.0, p.pos.1, p.pos.2);
        if let Some(&e) = existing.get(&p.id) {
            // Keep the pose current (moves are count-unchanged edits).
            if let Ok(mut t) = state.game_world.world.get::<&mut Transform>(e) {
                t.position = pos;
                t.rotation = Quat::from_rotation_y(p.rotation.to_radians());
            }
        } else if let Some(inst) = inst_by_id.get(p.id.as_str()) {
            if let Some(def) = home.catalog.get(&inst.machine) {
                // A machine with no live role (a tower, a chair) gets no entity, and so is never
                // found here: it was logged as spawned on every rebuild, about 80 lines a build
                // edit (stutter survey 2, 2026-10-31). Said only when one was.
                let before = state.game_world.world.len();
                spawn_home_machine_entity(
                    &mut state.game_world.world,
                    inst,
                    def,
                    &power_islands,
                    &water_islands,
                    Some((pos, p.rotation)),
                    containers,
                );
                if state.game_world.world.len() > before {
                    log::info!("[Machines] spawned live entity for placed machine {}", p.id);
                }
            }
        }
    }
    // A bead pipe drawn or cut takes effect at once, for the machines that were there as well.
    crate::engine::home_spawn::mark_the_bead_pipe(&mut state.game_world.world, home, &all);
}

pub(crate) fn rebuild_machine_objects(state: &mut EngineState) {
    use std::collections::HashMap;
    state.home_draw.edits += 1; // the plan tiles look for what moved (engine/map_tiles.rs)
    let rooms: HashMap<String, humanity_ship::machines::RoomGeom> = state
        .gui_state
        .world.room_bounds
        .iter()
        .map(|rb| {
            (
                rb.id.clone(),
                humanity_ship::machines::RoomGeom {
                    center_x: (rb.min.x + rb.max.x) * 0.5,
                    center_z: (rb.min.z + rb.max.z) * 0.5,
                    floor_y: rb.min.y,
                    ceiling_y: rb.max.y,
                },
            )
        })
        .collect();
    // Guard: if there is no room geometry yet (room_bounds not populated), do NOT wipe the
    // machines load_world already placed -- otherwise an edit before bounds are ready blanks
    // the whole home. (v0.528)
    if rooms.is_empty() {
        return;
    }
    // v0.538: a box home positions machines by ABSOLUTE world coords (not room-center-relative)
    // so they survive flood-fill room-id churn. v0.754: clamped per machine into ITS ship
    // zone's footprint at that zone's origin.
    let zone_rects = state.gui_state.build.ship_structure.as_ref().map(|s| s.zone_rects());
    let placements = match &state.gui_state.homes.home_machines {
        Some(h) => h.placements(&rooms, zone_rects.as_deref()),
        None => return,
    };
    // Port pick volumes (v0.625): every machine's derived ports -> a grab-able world gizmo, so the
    // viewport can DRAG a port onto another machine to wire them. Keyed by id (placements may skip a
    // machine whose catalog/room is missing), so zip-by-index is unsafe -- look the type up by id.
    state.port_pick = port_picks(state.gui_state.homes.home_machines.as_ref().unwrap(), &placements, state.gui_state.build.ship_structure.as_ref());
    // ── Live ECS sync (v0.730, operator field report): the editor previously
    // rebuilt VISUALS only, so a machine placed in the construction editor had
    // NO entity until the next Enter World — no AutoRefine (a placed vehicle
    // assembler never assembled and showed no recipe selector), no Container
    // (a placed silo's card stayed on the static RON stats), no power/water
    // roles. Diff the placements against the live entities by machine id:
    // spawn missing, despawn removed, keep Transforms current so a moved
    // assembler's factory pad follows. Runs on every editor commit (and per
    // frame during drags) — one small map + query, cheap at homestead scale.
    // NOTE: electrical/plumbing ISLANDS for pre-existing entities are not
    // recomputed here (a new connection re-islands on the next world entry,
    // same as before).
    sync_machine_entities(state, &placements);

    // Fast path: the machine COUNT is unchanged (an offset drag / room move, not add/remove).
    // Reuse the existing meshes + materials and only update positions, so a per-frame drag does
    // NOT leak a fresh mesh per machine every frame (the v0.527 regression). placements() is
    // deterministically ordered (instances then array cells), so index i is the same machine.
    if placements.len() == state.machine_objects.len()
        && placements.len() == state.gui_state.build.machine_labels.len()
        && placements.len() == state.machine_pick.len()
    {
        for (i, p) in placements.iter().enumerate() {
            state.machine_objects[i].2 = Vec3::new(p.pos.0, p.pos.1, p.pos.2);
            state.machine_objects[i].3 = p.rotation; // keep the yaw in sync on a position-only update
            state.gui_state.build.machine_labels[i].pos = p.label_at();
            state.gui_state.build.machine_labels[i].foot_y = p.pos.1;
            // Keep the pick volume in sync (v0.553) -- else a move WITHOUT a count change (a room
            // drag, a clamp-on-resize) leaves the click ray-test + the highlight ring at the OLD
            // position. Same math as the slow-path build below.
            let half_h = ((p.top_y - p.pos.1) * 0.5).max(0.2);
            let half_w = p.size.0.max(p.size.1).max(p.size.2) * 0.5;
            state.machine_pick[i] = (
                p.id.clone(),
                Vec3::new(p.pos.0, (p.pos.1 + p.top_y) * 0.5, p.pos.2),
                half_h.max(half_w) + 0.35,
            );
        }
        // Grow machines follow a move too (2026-09-27, critic review: a moved
        // rack's tent, plants and published plot stayed where it had stood
        // until the next world entry). Only when one actually moved, and the
        // plant pass then rebuilds just the moved machines, because its
        // per-machine signature covers where each stands.
        let mut grow_moved = false;
        for p in &placements {
            if let Some(g) = state.grow_positions.iter_mut().find(|g| g.id == p.id) {
                let pos = Vec3::new(p.pos.0, p.pos.1, p.pos.2);
                if g.pos != pos || g.yaw != p.rotation || g.top_y != p.top_y || g.size != p.size {
                    g.pos = pos;
                    g.yaw = p.rotation;
                    g.top_y = p.top_y;
                    g.size = p.size;
                    grow_moved = true;
                }
            }
        }
        if grow_moved {
            publish_grow_plots(state);
            state.plant_mesh_sig = 0;
        }
        // In-world screens follow their bodies on a move: geometry only, no
        // surface or renderer slot is touched (a drag must not recreate the
        // page's context and lose its scroll state). A screen resized or given
        // a new source in the build editor (2026-11-06) also gets its body
        // mesh, its quad and its surface rebuilt (`follow_placements`).
        crate::engine::screens::follow_placements(state, &placements);
        // The mirrors' glass follows its bodies the same way (engine/mirrors.rs).
        crate::engine::mirrors::update_poses(&mut state.mirrors, &placements);
        rebuild_connection_objects(state);
        return;
    }
    // Count changed (add / remove) or first build.
    build_machine_bodies(state, &placements);
    publish_grow_plots(state);
    // In-world screens (rung 2): a surface + display quad per placed machine
    // with a `screen` def. Reuses surfaces by instance id (a count change
    // that keeps a screen keeps its page state), drops the ones whose
    // machine is gone. Same prior-slot reuse discipline as the bodies above.
    crate::engine::screens::sync_screens(state, &placements);
    // The mirrors' glass (2026-11-21, engine/mirrors.rs), the same way.
    crate::engine::mirrors::sync(state, &placements);
    state.plant_mesh_sig = 0; // machine layout may have moved: replant visuals
    rebuild_connection_objects(state);
}

/// Every placed machine's body (its model or primitive mesh and its material), its floating label,
/// its pick volume and, for a grow machine, its grow anchor, in placement order: ONE builder for the
/// world load and the editor's rebuild (stutter survey 2, 2026-10-31).
///
/// The world load had a copy of its own that parsed each model WITHOUT its texture and recorded no
/// pick volumes, so the first rebuild after a load (opening the build editor, the first edit) never
/// found the lists the length of the placements, took this whole path again, re-parsed every model
/// from its file, and swapped every furniture model's flat colour for its texture: the operator's
/// home drew differently the first time anything rebuilt it (v0.1324.1 named the two paths), and
/// that frame cost about 100 ms against the 23 of a later edit. Built here by both, the first
/// rebuild finds the lists in step and takes the move path, and the home looks the same before and
/// after an edit.
pub(crate) fn build_machine_bodies(state: &mut EngineState, placements: &[humanity_ship::machines::PlacedMachine]) {
    use crate::engine::machine_models::{part_key, Bodies};
    use std::collections::{HashMap, HashSet};
    state.machine_objects.clear();
    state.gui_state.build.machine_labels.clear();
    state.machine_pick.clear();
    // Catalog type by instance id (placements carry no catalog key): the
    // body mesh and the grow anchors below both need it.
    let type_by_id: HashMap<String, String> = state
        .gui_state
        .homes.home_machines
        .as_ref()
        .map(|home| home.all_instances().into_iter().map(|i| (i.id, i.machine)).collect())
        .unwrap_or_default();
    let tower_designs = crate::gui::load_tower_configs(state.asset_manager.data_dir());
    let mut objs = Vec::with_capacity(placements.len());
    // Settings > Graphics > Furniture detail (gui/furniture_detail.rs): 1 draws each model's
    // texture as it ships, 2 halves each side, 0 draws the plain boxes. The model textures and
    // meshes this build uploads, and the time it takes, are measured for the Settings page's memory
    // figures, its hardware notice and the game.log line a budget check reads.
    let started = std::time::Instant::now();
    let divisor = crate::gui::furniture_detail::texture_divisor(
        &state.gui_state.prefs.settings.furniture_detail,
        crate::renderer::bounced_light_detail::adapter_memory(),
    );
    // A tank you can look into takes the model with the clear wall (clear_vessels.rs).
    let mut placements = placements.to_vec();
    crate::engine::clear_vessels::clear_models(state, &type_by_id, &mut placements, divisor > 0);
    crate::engine::machine_models::take_finer(state, &type_by_id, &mut placements);
    let placements = &placements[..];
    // One read of each model file per build: the workshop's eight tool chests, four shelves and three
    // benches are three files (2026-11-09: 45 SimReady instances, 31 files), and each read decodes up
    // to three 1,024-pixel pictures, so they are read several at a time (engine/machine_models.rs).
    // Local to this call and dropped with it, so nothing is kept between builds. Every instance keeps a
    // mesh slot of its own, and equal bodies are one upload (`Bodies`).
    let wanted: HashSet<&str> = placements.iter().filter(|_| divisor > 0).filter_map(|p| p.model.as_deref()).collect();
    let reuse = humanity_core::reuse::enabled();
    let kept: HashSet<&str> = wanted
        .iter()
        .copied()
        .filter(|m| state.machine_model_materials.get(*m).is_some_and(|k| crate::engine::home_reuse::model_material_kept(k.drawn_at, divisor, reuse)))
        .collect();
    let read = crate::engine::machine_models::read_models(&state.asset_manager, &wanted, &kept, divisor);
    // Each model's shared material, so the slot-reuse path never repaints it. After a change of Furniture detail
    // level every sibling, rebuilt in this same pass (`furniture_detail::before_scene` forces the full
    // rebuild), draws the new size.
    crate::engine::machine_models::keep_materials(state, &read, divisor);
    let texture_bytes: u64 = read
        .iter()
        .flat_map(|(path, model)| (0..model.as_ref().map_or(0, |m| m.parts.len())).map(move |i| part_key(path, i)))
        .filter_map(|key| state.machine_model_materials.get(&key))
        .map(|k| k.bytes)
        .sum();
    // The model each placement draws, when it has one and it reads.
    let model_of = |p: &humanity_ship::machines::PlacedMachine| p.model.as_ref().filter(|_| divisor > 0).and_then(|m| read[m].as_ref().ok());
    // Reuse the machines' mesh/material SLOTS
    // (replace in place) instead of clear()+re-add, so a single add/remove doesn't orphan the
    // whole ~100-mesh home (v0.531 -- the renderer free path). Since the 2026-10-21 follow-ups
    // a shrink gives its tail to the home's spares (`machine_body_slots`), where it was orphaned.
    // One each, then one for every further material a model has.
    let further: usize = placements.iter().filter_map(model_of).map(|m| m.parts.len() - 1).sum();
    let slots = take_machine_slots(state, placements.len() + further);
    let mut spare_slots = slots[placements.len()..].iter().copied();
    let mut machine_parts = Vec::with_capacity(further);
    let mut bodies = Bodies::default();
    // Each model's maker is credited, and one that did not read is told, once.
    let mut credited: HashMap<&str, bool> = HashMap::new();
    let mut told: HashSet<&str> = HashSet::new();
    // The download packs (data/models/packs.ron), read once per build: a piece whose model is in a
    // pack not installed says so on its card (below).
    let packs = crate::model_packs::catalog::ModelPackCatalog::load(state.asset_manager.data_dir()).ok();
    for (i, p) in placements.iter().enumerate() {
        // GLB model when the def declares one (v0.734). Each instance owns its mesh slot, so the
        // replace/reuse slot logic below stays safe. Primitive fallback on any load error, so a bad
        // file never blanks it.
        let mut model_path: Option<&str> = None;
        let mesh = p
            .model
            .as_deref()
            .filter(|_| divisor > 0)
            .and_then(|m| match &read[m] {
                Ok(model) => {
                    // Fitted to the def SIZE height (v0.1324): the pack is authored at
                    // about half real scale, so an unfitted model put a 0.46 m chair
                    // next to a player whose eyes are at 1.7 m. Turned inside its box first by the
                    // def's model_yaw, and centred on the placement (`fit_for_machine`).
                    let meshes = bodies.of_model(&gpu_ref!(state).renderer.device, m, model, p.size.1, p.model_yaw);
                    model_path = Some(m);
                    for (n, part) in model.parts.iter().enumerate().skip(1) {
                        let Some((mi, own_ma)) = spare_slots.next() else { break };
                        gpu!(state).renderer.replace_mesh(mi, meshes[n].clone());
                        let ma = match state.machine_model_materials.get(&part_key(m, n)) {
                            Some(k) => k.slot,
                            // Its picture did not decode (the log says so): the row's flat colour.
                            None => {
                                gpu!(state).renderer.update_material_typed(own_ma, [p.color.0, p.color.1, p.color.2, 1.0], 0.1, 0.7, 0.0);
                                own_ma
                            }
                        };
                        machine_parts.push(MachinePart { machine: i, slot: (mi, ma), clear: part.clear });
                    }
                    Some(meshes[0].clone())
                }
                Err(e) => {
                    if told.insert(m) {
                        log::warn!("machine {} model '{m}' failed: {e}; primitive fallback", p.id);
                    }
                    None
                }
            })
            .unwrap_or_else(|| {
                let ty = type_by_id.get(&p.id).map_or("", String::as_str);
                let tower = crate::engine::grow_tower::Helix::of_machine(&tower_designs, ty);
                bodies.of_shape(ty, &p.shape, p.size, || machine_body_mesh(&gpu_ref!(state).renderer.device, &state.gui_state.homes.grow_media, tower, ty, &p.shape, p.size))
            });
        // The model's shared material, made above, or that of a bed's boards; none for a file with no picture, which draws in its
        // row's flat colour.
        let textured_mat: Option<usize> = match model_path {
            Some(m) => state.machine_model_materials.get(m).map(|k| k.slot),
            None if plot_gardens::is_boards(&state.gui_state.homes.grow_media, type_by_id.get(&p.id).map_or("", String::as_str)) => plot_gardens::boards_material(&mut gpu!(state).renderer),
            None => None,
        };
        // A model with a `physics.ron` beside it from NVIDIA SimReady (assets/model_physics.rs) says
        // on its walk-up card whose model it is: CC BY 4.0 asks for the credit "in any reasonable
        // manner", and the card is where the object is met. Its mass is NOT shown: NVIDIA's authored
        // masses include solid-volume estimates no one has checked (a 503 kg steel shelf, a 2,035 kg
        // medicine cabinet), and the card must not teach a wrong number as a fact
        // (docs/design/simready-props.md, section 6).
        let mut stats = p.stats.clone();
        let simready = model_path.is_some_and(|mp| {
            *credited.entry(mp).or_insert_with(|| match crate::assets::model_physics::ModelPhysics::beside(&state.asset_manager.resolve_model_path(mp)) {
                Some(Ok(phys)) => phys.package_id.starts_with("simready."),
                Some(Err(e)) => {
                    log::warn!("machine {}: {e}", p.id);
                    false
                }
                None => false,
            })
        });
        if simready {
            stats.push(humanity_ship::machines::MachineStat {
                kind: "credit".to_string(),
                value: humanity_core::i18n::t("model_physics.credit_simready").to_string(),
                status: "ok".to_string(),
            });
        }
        // A model that was asked for and not drawn (the furniture fixes, 2026-11-15): the card says
        // why it is a plain box where the piece is met. A download pack not installed names its
        // pack, its size and where it is downloaded (Settings > Graphics > Furniture models); any
        // other model that could not be read says so. The Boxes level (divisor 0) is a choice and
        // says nothing.
        if let (Some(m), None, true) = (p.model.as_deref(), &model_path, divisor > 0) {
            let pack = packs.as_ref().and_then(|c| c.packs.iter().find(|k| m.starts_with(&format!("models/packs/{}/", k.id))));
            let value = match pack {
                Some(k) => humanity_core::i18n::tf("model_packs.card_not_installed", &[("pack", &humanity_core::i18n::t_dyn(&k.words)), ("mb", &format!("{:.1}", k.bytes as f64 / 1e6))]),
                None => humanity_core::i18n::t("model_packs.card_model_unread").to_string(),
            };
            stats.push(humanity_ship::machines::MachineStat { kind: "model".to_string(), value, status: "off".to_string() });
        }
        let color = [p.color.0, p.color.1, p.color.2, 1.0];
        let pos = Vec3::new(p.pos.0, p.pos.1, p.pos.2);
        // The machine's own slot (`machine_body_slots`): its mesh replaced in place, and its own
        // material painted unless the model's shared textured material draws it. A slot's own
        // material is never a shared one, so painting it can never repaint a sibling.
        let (mi, own_ma) = slots[i];
        gpu!(state).renderer.replace_mesh(mi, mesh);
        let use_ma = match textured_mat {
            Some(tm) => tm,
            None => {
                gpu!(state).renderer.update_material_typed(own_ma, color, 0.1, 0.7, 0.0);
                own_ma
            }
        };
        objs.push((mi, use_ma, pos, p.rotation));
        // What E does at it (the home's bed sleeps you, first-hour audit F5).
        let on_use = type_by_id
            .get(&p.id)
            .and_then(|ty| state.gui_state.homes.home_machines.as_ref().and_then(|h| h.catalog.get(ty)))
            .and_then(crate::engine::built_uses::machine_use);
        state.gui_state.build.machine_labels.push(crate::gui::MachineLabel {
            pos: p.label_at(),
            foot_y: p.pos.1,
            name: p.label.clone(),
            stats,
            room: p.room.clone(),
            machine_id: p.id.clone(),
            on_use,
        });
        // Pick volume for viewport selection: a sphere covering the machine body. Center at its
        // mid-height; radius the larger of half-height / half-width plus a click margin.
        let half_h = ((p.top_y - p.pos.1) * 0.5).max(0.2);
        let half_w = p.size.0.max(p.size.1).max(p.size.2) * 0.5;
        state.machine_pick.push((
            p.id.clone(),
            Vec3::new(p.pos.0, (p.pos.1 + p.top_y) * 0.5, p.pos.2),
            half_h.max(half_w) + 0.35,
        ));
    }
    state.machine_objects = objs;
    state.home_draw.machine_parts = machine_parts;
    // Boxes draws no model, so no model's picture is in use: each one shrinks to a single pixel,
    // freeing its memory, and is put back at its level's size the next time a model is drawn.
    if divisor == 0 {
        let pixel = crate::renderer::model_materials::ModelLook::pixel();
        for k in state.machine_model_materials.values_mut() {
            if k.drawn_at != 0 {
                gpu!(state).renderer.set_model_material(Some(k.slot), &pixel);
                (k.drawn_at, k.bytes) = (0, pixel.bytes());
            }
        }
    }
    crate::gui::furniture_detail::note_model_memory(texture_bytes, bodies.model_bytes, divisor, started.elapsed());
    crate::gui::furniture_detail::note_built(divisor);
    // Record grow anchors for the procedural plant pass (v0.862/0.863):
    // EVERY placed machine, with its catalog type, footprint and top
    // height, so the plant pass can dress towers (helix) and beds/fields
    // (grid across the footprint at top_y). Type looked up by instance id
    // (placements carry no catalog key).
    state.grow_positions.clear();
    let typed = placements.iter().filter_map(|p| Some((p, type_by_id.get(&p.id)?)));
    state.grow_positions.extend(typed.map(|(p, ty)| grow_spot(p, ty, &p.id, &tower_designs)));
}

/// Where the plants of machine `p`, a `ty` of the catalog, stand; known as `id`.
pub(crate) fn grow_spot(p: &humanity_ship::machines::PlacedMachine, ty: &str, id: &str, towers: &[crate::gui::TowerConfig]) -> GrowSpot {
    GrowSpot {
        ty: ty.to_string(),
        id: id.to_string(),
        pos: p.pos.into(),
        yaw: p.rotation,
        top_y: p.top_y,
        size: p.size,
        helix: crate::engine::grow_tower::Helix::of_machine(towers, ty),
    }
}

/// The floor one plot of a grow machine of `size` has, m2: a share of its own, or all of it where its plots stand on shelves.
pub(crate) fn plot_m2(size: (f32, f32, f32), medium: &humanity_systems::grow_machines::GrowMedium) -> f32 {
    let footprint = (size.0 * size.2).max(0.0);
    if medium.stacked { footprint } else { footprint / medium.plots.max(1) as f32 }
}

/// Publish the home's grow machines for the farming system (2026-09-26),
/// from the grow anchors just recorded, in placement order:
/// - "grow_plots" (`Vec<lighting::GrowPlot>`): where each stands, its
///   footprint and a tower's cups, for the grow lights (farming::lighting);
/// - "grow_instances" (type -> [(instance id, plots)]): the machines a bed
///   Plant button for a TYPE sows, one crop per plot;
/// - "grow_plot_area_m2" (instance id and type id -> m2 of one plot): the
///   floor one crop in that machine has.
/// A grow machine is one a grow medium (data/garden/grow_media.ron) matches;
/// a medium's `plots` divides a bed, tray, rack or field into plots.
pub(crate) fn publish_grow_plots(state: &mut EngineState) {
    use humanity_systems::farming::lighting::GrowPlot;
    use std::collections::HashMap;
    let tower_cfgs = crate::gui::load_tower_configs(&humanity_core::storage::data_dir());
    let mut plots: Vec<GrowPlot> = Vec::new();
    let mut instances: HashMap<String, Vec<(String, u32)>> = HashMap::new();
    let mut plot_area: HashMap<String, f32> = HashMap::new();
    // And the enclosures the garden draws around them (2026-09-27), each fitted to its
    // machine's frame (the fitted cover, 2026-11-13).
    let mut tents: Vec<TentDraw> = Vec::new();
    for g in &state.grow_positions {
        let Some(medium) = state.gui_state.homes.grow_media.iter().find(|m| m.matches(&g.ty)) else { continue };
        if let Some(e) = &medium.enclosure {
            tents.push(TentDraw {
                id: g.id.clone(),
                pos: g.pos,
                yaw: g.yaw,
                size: e.size,
                frame: crate::engine::fruiting_tent::RackFrame::of(g.size, medium.plots, medium.stacked),
                cover: e.cover.clone(),
            });
        }
        let footprint = (g.size.0 * g.size.2).max(0.0);
        let tower_cfg = g.ty.strip_prefix("aeroponic_tower_").and_then(|k| tower_cfgs.iter().find(|t| t.id == k));
        plots.push(GrowPlot {
            id: g.id.clone(),
            aliases: tower_cfg.map(|t| vec![t.id.clone()]).unwrap_or_default(),
            pos: g.pos.to_array(),
            footprint_m2: footprint,
            cups: tower_cfg.map_or(0, |t| t.slots),
            outdoors: humanity_systems::farming::is_field_area(&g.ty) || humanity_systems::farming::is_field_area(&g.id),
            enclosure: medium.enclosure.clone(),
        });
        if tower_cfg.is_none() {
            let per_plot = plot_m2(g.size, medium);
            instances.entry(g.ty.clone()).or_default().push((g.id.clone(), medium.plots.max(1)));
            plot_area.insert(g.id.clone(), per_plot);
            plot_area.entry(g.ty.clone()).or_insert(per_plot);
        }
    }
    state.data_store.insert("grow_plots", plots);
    state.data_store.insert("grow_instances", instances);
    state.data_store.insert("grow_plot_area_m2", plot_area);
    state.garden_draw.tents = tents;
}

/// Procedural plants (v0.862): merged world-space plant meshes built from the
/// live CropInstances, each drawn as one RenderObject.
///
/// - Towers: one mesh per planted tower, a plant per net cup up the helix.
///   Crops bound to a tower CONFIG id ("nutrition", the GUI Plant button)
///   dress the first placed column of that type; a tower INSTANCE id dresses
///   that column.
/// - Beds, trays, racks and fields (2026-09-26): each crop is one plot of its
///   machine and draws the plants that plot really holds, the count the farm
///   harvests, feeds and waters (`farming::units::plants_in_plot`), laid out
///   at the crop's spacing by `engine::plant_layout`. Above the per-plot cap
///   in data/plants_visual.ron (`plot_visual_cap`) a plot draws that many
///   clumps instead, each as wide as the plants it stands for.
/// - A species with converted stage models (assets/models/plants/<set>_1..4)
///   bakes one merged mesh per machine and model, so a plot of 128 wheat
///   clumps is one draw, not 128. Procedural plants share one mesh per machine.
///
/// Cheap change-signature gate: rebuilds only when growth actually moves, and
/// then only the machines whose crops changed (2026-09-26).
///
/// OFF THE FRAME (2026-09-27). The frame only works out which machines need
/// new plants ([`plan_plant_groups`]); a worker thread builds their geometry
/// (`engine::plant_pass`, the same code that used to run here) and the frame
/// uploads what is finished a few milliseconds at a time
/// ([`drain_plant_work`]). A machine keeps its old plants until its new ones
/// are up, so nothing blinks. Measured on the photograph-home rig before the
/// move (game.log's "rebuild breakdown" and "frame times" lines): entering
/// the world built the garden in ONE frame of 1,804 ms (1,314 ms of it
/// loading the stage models, 306 ms geometry, 184 ms upload, 3.21 million
/// vertices); a whole-garden change took a 313 ms pass inside a 466 ms frame
/// against 51 ms typical; and a crop changing stage every few seconds cost
/// 36 to 166 ms frames on its own. After, same rig and garden, two runs:
/// the world entry build took at most 5.8 and 7.4 ms of any one frame (397
/// and 443 ms on the worker), a whole-garden change at most 4.6 ms of a
/// frame, and in the quieter run every rebuild's worst frame was 3.3 to
/// 6.7 ms. In the other, with other compiles sharing the machine, 6 of 26
/// rebuilds reached 8 to 30 ms, each in one step that usually costs a few
/// milliseconds (a 56,000-vertex upload, a plan); game.log's "slow
/// plant-pass frame" lines name the step whenever that happens.
pub(crate) fn rebuild_plant_meshes(state: &mut EngineState) {
    use std::hash::{Hash, Hasher};
    // The plants as they are now (2026-10-31, docs/design/farm-clock.md rung 2): the farm
    // advances each grow area on its own turn, so while aboard (on a planet or in space the home
    // is out of sight) the grow areas IN SIGHT are kept within a second of now, and a stage or a
    // wilt shows when it happens: one coming into sight is brought up this frame, before the
    // signature below reads it (`farming::settle_areas`). The rest follow the Garden updates
    // setting (until the same day every area was kept so whenever aboard, which made every
    // setting behave like every second there). Inside a home-storage window of its own
    // (stock_piles::settle_farm_areas, the seam review's A).
    //
    // Seen other than through the player's own eyes (the critic's F2, 2026-10-31): a camera post's
    // screen shows the world wherever the post stands and looks, and the Maps page draws the
    // ship's world or its plan from above, plants and all. While a camera screen's picture is live
    // (`seen_from_elsewhere`) or the Maps page draws the world, the whole farm is looked at, as aboard
    // was before the areas in sight: a camera renders later in the frame than this (frame_surfaces)
    // and at most one a frame, and the plan shows every plant of a level at once, so one rule
    // covers both without a second visibility test.
    //
    // The view is last frame's: this runs early in the frame (lib.rs, the hot-reload gates), before
    // the frame's camera move. A crop coming into sight on this frame's turn is settled next frame;
    // what this frame draws is the plant meshes already built either way, and a new mesh is built
    // off the frame on a worker and lands frames later, so a settle a frame sooner would show no
    // sooner.
    if state.aboard_station {
        if seen_from_elsewhere(state) {
            crate::engine::stock_piles::settle_farm(
                &mut state.game_world.world,
                &mut state.data_store,
                &mut state.gui_state.build.placed_items,
                &mut state.gui_state.homes.home_stock,
                humanity_systems::farming::clock::LOOK_FRESH_S,
            );
        } else {
            let frustum = humanity_terrain::planet_chunks::FrustumPlanes::from_view_proj(&state.camera.view_projection_matrix().as_dmat4());
            let in_sight = areas_in_sight(&state.grow_positions, &frustum);
            crate::engine::stock_piles::settle_farm_areas(
                &mut state.game_world.world,
                &mut state.data_store,
                &mut state.gui_state.build.placed_items,
                &mut state.gui_state.homes.home_stock,
                &in_sight,
                humanity_systems::farming::clock::LOOK_FRESH_S,
            );
        }
    }
    // Signature over everything that changes a plant's look.
    let mut h = std::collections::hash_map::DefaultHasher::new();
    for c in state
        .game_world
        .world
        .query::<&humanity_core::ecs::components::CropInstance>()
        .iter()
    {
        c.crop_def_id.hash(&mut h);
        c.growth_stage.hash(&mut h);
        c.tower_id.hash(&mut h);
        c.tower_slot.hash(&mut h);
        ((c.health / 10.0) as u32).hash(&mut h);
    }
    state.grow_positions.len().hash(&mut h);
    crate::engine::shown_home::number(state).hash(&mut h);
    // The plots' planned gardens are planned with the rest: a ship loaded after the first plan, a
    // bed placed in the own garden, a plot dealt another garden, and the showcase switch that turns
    // them off, plan again (`plot_gardens::jobs`). `prepare` works out each plot's garden first.
    crate::engine::plot_gardens::prepare(state);
    crate::engine::stones::prepare(state);
    crate::engine::lawns::prepare(state);
    crate::engine::leaf_kinds::prepare(state);
    crate::engine::hedges::prepare(state);
    crate::engine::plot_gardens::planted_gardens_now(state).hash(&mut h);
    crate::engine::plot_gardens::far_gardens(state).hash(&mut h);
    gpu!(state).renderer.room_gi.neighbours_off.hash(&mut h);
    let sig = h.finish().max(1);
    // The reuse switch off (2026-11-13): on its schedule the whole garden is built again, every
    // machine's plants, the data files read again and the models found missing tried again, as
    // when the world loads (`engine::home_reuse`).
    let since_full_s = state.garden_draw.plants.full_at.map_or(f32::MAX, |t| t.elapsed().as_secs_f32());
    if crate::engine::home_reuse::garden_full_rebuild_due(humanity_core::reuse::enabled(), state.garden_draw.plants.idle(), since_full_s) {
        state.plant_mesh_sig = 0;
        state.hero_plant_missing.clear();
        state.garden_draw.plants.forget_signatures();
        state.garden_draw.plants.full_at = Some(std::time::Instant::now());
    }
    let frame_ms = hitch_probe_frame();
    let changed = sig != state.plant_mesh_sig;
    if !changed && state.garden_draw.plants.idle() {
        hitch_probe_pass(frame_ms, 0.0, false, 0, 0);
        return;
    }
    // The pass's main-thread milliseconds show on the Performance page
    // (cpu.plant_rebuild, in the vegetation slice); the worker's do not
    // cost the frame and are summarised in game.log by `note_plant_rebuild`.
    let _cost = humanity_core::frame_costs::stage("cpu.plant_rebuild");
    let t0 = std::time::Instant::now();
    let mut pass = std::mem::take(&mut state.garden_draw.plants);
    if changed {
        // A zeroed signature (world load, a plants_visual.ron hot reload) is
        // a forced rebuild: re-read the data files whatever their stamps.
        let forced = state.plant_mesh_sig == 0;
        state.plant_mesh_sig = sig;
        plan_plant_groups(state, &mut pass, forced);
    }
    let plan_ms = t0.elapsed().as_secs_f64() * 1000.0;
    let (files_ms, split) = if changed { (pass.inputs_ms, pass.plan_split) } else { (0.0, [0.0; 3]) };
    let drained = drain_plant_work(state, &mut pass, t0);
    let (groups, verts) = (drained.groups, drained.verts);
    let ms = t0.elapsed().as_secs_f64() * 1000.0;
    if ms > SLOW_PLANT_FRAME_MS {
        note_slow_plant_frame(ms, plan_ms, files_ms, split, &drained);
    }
    let busy = !pass.idle() || groups > 0;
    if pass.batch.active {
        pass.batch.main_ms += ms;
        pass.batch.worst_ms = pass.batch.worst_ms.max(ms);
        pass.batch.frames += 1;
    }
    if pass.batch.active && pass.idle() {
        finish_plant_batch(state, &mut pass);
    }
    state.garden_draw.plants = pass;
    hitch_probe_pass(frame_ms, ms as f32, busy, groups, verts);
}

/// How long after its last render a camera screen's picture counts as watched: a camera screen
/// renders the world at most every `screens::camera::CAMERA_INTERVAL` (10 Hz), and only while it is
/// framed (near and in front of the player, or under the pointer), so a picture rendered within a
/// second is one being looked at.
const CAMERA_FEED_LIVE: std::time::Duration = std::time::Duration::from_secs(1);

/// Is the ship's world seen this frame other than through the player's own camera (2026-10-31, the
/// critic's F2): a camera screen's picture live, or the Maps page drawing the ship's world (its
/// world layer or a level's plan tiles, both of which draw the plants)?
pub(crate) fn seen_from_elsewhere(state: &EngineState) -> bool {
    use crate::gui::pages::maps::world_layer::{world_layer_want, WorldLayerWant};
    let maps = state.gui_state.shell.active_page == crate::gui::GuiPage::Maps
        && matches!(world_layer_want(&state.gui_state.tools.maps), WorldLayerWant::Draw | WorldLayerWant::Plan);
    let renders = state.screens.surfaces.iter().filter_map(|s| s.world_render()).map(|r| r.last);
    seen_whole(renders, std::time::Instant::now(), maps)
}

/// `seen_from_elsewhere`'s rule on its parts (pure, so it is tested): the Maps page drawing the world,
/// or any camera screen whose last render is under `CAMERA_FEED_LIVE` old.
pub(crate) fn seen_whole(camera_renders: impl IntoIterator<Item = Option<std::time::Instant>>, now: std::time::Instant, maps_drawn: bool) -> bool {
    maps_drawn || camera_renders.into_iter().flatten().any(|t| now.saturating_duration_since(t) < CAMERA_FEED_LIVE)
}

/// How far a grow area's plants may reach beyond its machine's box (a tower's helix, a tall crop),
/// and so how early before its machine enters the view the area is brought up to now, metres.
const SIGHT_MARGIN_M: f32 = 3.0;

/// The grow areas whose plants are in sight (2026-10-31, docs/design/farm-clock.md, the readers):
/// each grow machine whose box, as a sphere `SIGHT_MARGIN_M` larger, is not wholly outside one of
/// the camera's frustum planes (the plant meshes are world-space geometry drawn at the origin, so
/// nothing else culls them on the CPU, and walls between rooms are not counted: a plant behind one
/// counts as in sight). By the machine's instance id, which its crops carry, and, for the first
/// placed column of each tower design, the design's id too: crops planted by the design (the
/// Garden page's Plant button) dress that column (`plan_plant_groups`).
pub(crate) fn areas_in_sight(spots: &[GrowSpot], frustum: &humanity_terrain::planet_chunks::FrustumPlanes) -> Vec<String> {
    let mut out = Vec::new();
    let mut seen_type: std::collections::HashSet<&str> = std::collections::HashSet::new();
    for g in spots {
        let first_of_type = seen_type.insert(g.ty.as_str());
        let (w, h, d) = g.size;
        let tall = (g.top_y - g.pos.y).max(h).max(0.0);
        let center = g.pos + Vec3::Y * (tall * 0.5);
        let radius = 0.5 * (w * w + tall * tall + d * d).sqrt() + SIGHT_MARGIN_M;
        if !frustum.sphere_visible(center.as_dvec3(), f64::from(radius)) {
            continue;
        }
        out.push(g.id.clone());
        if first_of_type {
            if let Some(design) = g.ty.strip_prefix("aeroponic_tower_") {
                out.push(design.to_string());
            }
        }
    }
    out
}

/// Work out which machines need new plants and hand them to a worker
/// (2026-09-27; the per-machine signature is the 2026-09-26 one, unchanged).
/// A machine whose crops, place and recipes are what its drawn plants were
/// built from keeps them; so does one whose rebuild is already finished and
/// waiting to upload. A job still building is replaced: whatever it had not
/// finished is in the new one.
fn plan_plant_groups(state: &mut EngineState, pass: &mut PlantPass, forced: bool) {
    use crate::engine::plant_layout::plot_rects;
    use crate::engine::grow_tower::Helix;
    use crate::engine::plant_pass::{CropDraw, GroupJob, GroupLayout, Job, WorkerMsg};
    use humanity_systems::farming::units;
    use std::collections::{HashMap, HashSet};
    use std::hash::{Hash, Hasher};

    // Per species its stage names; per (species, machine) the plants one
    // plot of it holds, counted exactly as the farm counts them (the plot
    // areas `publish_grow_plots` put in the DataStore).
    let t0 = std::time::Instant::now();
    // And what grows in the open home near you, as its owner's app sent it.
    let theirs = crate::engine::shown_home::grown(state);
    let (stage_map, plot_plant_count) = {
        let plant_reg = state
            .data_store
            .get::<humanity_systems::farming::PlantRegistry>("plant_registry");
        let plot_areas = state.data_store.get::<HashMap<String, f32>>(units::PLOT_AREA_KEY);
        let mut stages: HashMap<String, Vec<String>> = HashMap::new();
        let mut counts: HashMap<(String, String), u32> = HashMap::new();
        let names = |def: Option<&humanity_systems::farming::PlantDef>| -> Vec<String> {
            match def {
                Some(d) => d.stages().iter().map(|s| s.to_string()).collect(),
                None => humanity_core::ecs::components::DEFAULT_GROWTH_STAGES.iter().map(|s| s.to_string()).collect(),
            }
        };
        for c in state
            .game_world
            .world
            .query::<&humanity_core::ecs::components::CropInstance>()
            .iter()
        {
            let def = plant_reg.and_then(|r| r.get(&c.crop_def_id));
            if !stages.contains_key(&c.crop_def_id) {
                stages.insert(c.crop_def_id.clone(), names(def));
            }
            if let Some(tid) = &c.tower_id {
                counts.entry((c.crop_def_id.clone(), tid.clone())).or_insert_with(|| {
                    def.map_or(1, |d| units::plants_in_plot(d, units::plot_area(plot_areas, Some(tid))))
                });
            }
        }
        for (g, c) in theirs.iter().flat_map(|g| g.crops.iter().map(move |c| (g, c))) {
            let def = plant_reg.and_then(|r| r.get(&c.crop));
            stages.entry(c.crop.clone()).or_insert_with(|| names(def));
            counts.entry((c.crop.clone(), g.spot.id.clone())).or_insert_with(|| def.map_or(1, |d| units::plants_in_plot(d, g.plot_m2)));
        }
        (stages, counts)
    };
    // The visual recipes (data/plants_visual.ron, the committed file the
    // only source, no embedded fallback yet) and the tower configs, re-read
    // only when a file changed on disk, so live editing still works while a
    // crop changing stage no longer opens and parses two files on the frame.
    let inputs = pass.inputs(forced);
    let visuals = inputs.visuals.clone();
    let vis_hash = inputs.vis_hash;
    let tower_cfgs = inputs.towers.clone();
    let default_stages: Vec<String> =
        humanity_core::ecs::components::DEFAULT_GROWTH_STAGES.iter().map(|s| s.to_string()).collect();

    // Group crops by tower config id / grow machine instance id.
    let mut by_tower: HashMap<String, Vec<(String, String, u32, f32)>> = HashMap::new();
    for c in state
        .game_world
        .world
        .query::<&humanity_core::ecs::components::CropInstance>()
        .iter()
    {
        let (Some(tid), Some(slot)) = (c.tower_id.clone(), c.tower_slot) else { continue };
        by_tower.entry(tid).or_default().push((c.crop_def_id.clone(), c.growth_stage.clone(), slot, c.health));
    }
    for g in theirs.iter() {
        // Watered and healthy, as a copy of a home is shown.
        by_tower.insert(g.spot.id.clone(), g.crops.iter().map(|c| (c.crop.clone(), c.stage.clone(), c.slot, 100.0)).collect());
    }
    for crops in by_tower.values_mut() {
        crops.sort_by(|x, y| x.2.cmp(&y.2).then_with(|| x.0.cmp(&y.0)));
    }
    if pass.material.is_none() {
        // Type 20 (v0.1063): albedo comes from the packed per-face UV
        // colors, same as type 12, but plants get their OWN type so they
        // (a) stop inheriting type 12's planet terminator gate, which read
        // base_color as a planet centre and switched direct sun off across
        // half of every garden, and (b) have somewhere to grow close-range
        // leaf/fruit detail. See assets/shaders/pbr/90-fragment-main.wgsl.
        pass.material = Some(gpu!(state).renderer.add_material_typed([1.0, 1.0, 1.0, 1.0], 0.0, 0.9, 20.0));
    }
    if pass.rigid_material.is_none() {
        // The same type-20 look, flagged RIGID (2026-09-27): a mushroom
        // rack's blocks, beds and fruit stand in the still air of their
        // tent and must not sway with the wind the way leaves do.
        pass.rigid_material = Some(gpu!(state).renderer.add_material_full(
            [1.0, 1.0, 1.0, 1.0],
            0.0,
            0.9,
            20.0,
            humanity_terrain::plant_mesh::PLANT_RIGID_FLAG,
        ));
    }
    // Everything the worker has already sent is in hand before deciding
    // what to build again.
    pass.pull();

    let t_snapshot = std::time::Instant::now();
    let mut jobs: Vec<GroupJob> = Vec::new();
    let mut live: HashSet<String> = HashSet::new();
    for (cfg_id, crops) in &by_tower {
        // Resolve the crop group's world layout. Three key shapes:
        // - legacy tower CONFIG id ("nutrition", from the GUI Plant button):
        //   dress the first placed column of that type;
        // - tower INSTANCE id ("ntower_5", from the showcase auto-seed):
        //   dress that exact column;
        // - bed/field/rack INSTANCE id: its plots across the machine.
        let (helix_cfg, base, grid_spot) = if let Some(cfg) = tower_cfgs.iter().find(|t| t.id == *cfg_id) {
            let cat_key = format!("aeroponic_tower_{cfg_id}");
            match state.grow_positions.iter().find(|g| g.ty == cat_key) {
                Some(g) => (Some(cfg), g.pos, None),
                None => continue,
            }
        } else if let Some(g) = state.grow_positions.iter().chain(theirs.iter().map(|g| &g.spot)).find(|g| g.id == *cfg_id).cloned() {
            if let Some(cfg_key) = g.ty.strip_prefix("aeroponic_tower_") {
                match tower_cfgs.iter().find(|t| t.id == cfg_key) {
                    Some(cfg) => (Some(cfg), g.pos, None),
                    None => continue,
                }
            } else {
                let pos = g.pos;
                (None, pos, Some(g))
            }
        } else {
            continue;
        };
        let grid_spot = grid_spot.as_ref();
        // The machine's signature covers its crops, where it stands, the
        // visual recipes and the plants each plot holds.
        let group_sig = {
            let mut gh = std::collections::hash_map::DefaultHasher::new();
            vis_hash.hash(&mut gh);
            base.to_array().map(f32::to_bits).hash(&mut gh);
            if let Some(g) = grid_spot {
                g.ty.hash(&mut gh);
                [g.size.0, g.size.1, g.size.2, g.yaw].map(f32::to_bits).hash(&mut gh);
            }
            if let Some(cfg) = helix_cfg {
                cfg.slots.hash(&mut gh);
                [cfg.height_m, cfg.helix_turns, cfg.diameter_m, cfg.cup_m].map(f32::to_bits).hash(&mut gh);
            }
            for (def_id, stage, slot, health) in crops {
                def_id.hash(&mut gh);
                stage.hash(&mut gh);
                slot.hash(&mut gh);
                ((health / 10.0) as u32).hash(&mut gh);
                plot_plant_count.get(&(def_id.clone(), cfg_id.clone())).hash(&mut gh);
            }
            gh.finish()
        };
        live.insert(cfg_id.clone());
        pass.wanted.insert(cfg_id.clone(), group_sig);
        // Where its machine stands, which the build editor's cut-away hides its plants by
        // (`plant_draws`). A move changes the signature too, so its plants are rebuilt anyway; a
        // changed foot recollects the draw list either way.
        if pass.feet.insert(cfg_id.clone(), base) != Some(base) {
            pass.objects_dirty = true;
        }
        if pass.groups.get(cfg_id).is_some_and(|g| g.sig == group_sig) || pass.queued(cfg_id, group_sig) {
            continue;
        }
        let layout = match (helix_cfg, grid_spot) {
            (Some(cfg), _) => GroupLayout::Tower { helix: Helix::of(cfg), base },
            (None, Some(g)) => {
                // A bed/tray/field's plots (data/garden/grow_media.ron): the
                // medium's count, shelves when stacked. The farm gives every
                // crop in the machine one plot's floor, and a crop is sown
                // into plot `slot`.
                let (n, stacked) = state
                    .gui_state
                    .homes.grow_media
                    .iter()
                    .find(|m| m.matches(&g.ty))
                    .map_or((1, false), |m| (m.plots.max(1), m.stacked));
                GroupLayout::Plots { pos: g.pos, yaw_deg: g.yaw, rects: plot_rects(g.size, n, stacked) }
            }
            (None, None) => continue,
        };
        let crops = crops
            .iter()
            .map(|(def_id, stage, slot, health)| {
                // Stage index -> growth t (same bucketing the GUI shows).
                let stages: &Vec<String> = stage_map.get(def_id).unwrap_or(&default_stages);
                let dead = stage.as_str() == humanity_core::ecs::components::STAGE_DEAD;
                let t = if dead {
                    0.6
                } else {
                    stages
                        .iter()
                        .position(|s| *s == stage.as_str())
                        .map(|i| (i as f32 + 1.0) / stages.len().max(1) as f32)
                        .unwrap_or(0.1)
                };
                let wilt = if dead { 1.0 } else { (1.0 - health / 100.0).clamp(0.0, 1.0) };
                let holds = plot_plant_count.get(&(def_id.clone(), cfg_id.clone())).copied().unwrap_or(1);
                CropDraw { def_id: def_id.clone(), slot: *slot, t, wilt, dead, holds, apart: false }
            })
            .collect();
        jobs.push(GroupJob { key: cfg_id.clone(), sig: group_sig, layout, crops, cap_share: 1.0 });
    }
    // The plots' planned gardens (2026-11-14 for the neighbours, from the garden plans since
    // 2026-12-20): each design's garden as one job a level, built by the same worker, drawn at each
    // plot near the eye (`plot_gardens::push_draws`), never at the origin where it is built.
    for nj in crate::engine::plot_gardens::jobs(state, &visuals, vis_hash) {
        live.insert(nj.key.clone());
        pass.wanted.insert(nj.key.clone(), nj.sig);
        if pass.groups.get(&nj.key).is_some_and(|g| g.sig == nj.sig) || pass.queued(&nj.key, nj.sig) {
            continue;
        }
        jobs.push(nj);
    }
    let t_groups = std::time::Instant::now();
    // Where the plan's time went, for the slow-frame line: the crop
    // snapshot (with the data files), the per-machine signatures and jobs,
    // and the rest (parking slots, starting the worker).
    let ms = |a: std::time::Instant, b: std::time::Instant| (b - a).as_secs_f64() * 1000.0;
    pass.plan_split = [ms(t0, t_snapshot), ms(t_snapshot, t_groups), 0.0];
    // Machines with no crops left give their slots to the spare list.
    let gone: Vec<String> = pass.groups.keys().filter(|k| !live.contains(k.as_str())).cloned().collect();
    for key in gone {
        if let Some(g) = pass.groups.remove(&key) {
            for (mi, _) in g.slots {
                release_plant_slot(state, pass, mi);
            }
            pass.objects_dirty = true;
        }
    }
    pass.wanted.retain(|k, _| live.contains(k.as_str()));
    pass.feet.retain(|k, _| live.contains(k.as_str()));
    if let Some((_, cancel)) = pass.in_flight.take() {
        cancel.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if jobs.is_empty() {
        pass.plan_split[2] = ms(t_groups, std::time::Instant::now());
        return;
    }
    // The worker starts from every stage model already loaded or already
    // on its way in, and every one known not to exist.
    let mut models: HashMap<String, std::sync::Arc<crate::assets::GltfCpuMesh>> =
        pass.models.iter().map(|(k, (m, _))| (k.clone(), m.clone())).collect();
    let mut missing = state.hero_plant_missing.clone();
    for msg in &pass.inbox {
        match msg {
            WorkerMsg::Model { name, cpu, .. } => {
                models.insert(name.clone(), cpu.clone());
            }
            WorkerMsg::Missing(name) => {
                missing.insert(name.clone());
            }
            _ => {}
        }
    }
    if !pass.batch.active {
        pass.batch = PlantBatch { active: true, ..PlantBatch::default() };
    }
    pass.generation += 1;
    let cancel = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let job = Job {
        generation: pass.generation,
        groups: jobs,
        visuals,
        models,
        missing,
        data_dir: state.asset_manager.data_path(""),
        cancel: cancel.clone(),
        checksum: std::env::var("HUMANITY_PLANT_CHECKSUM").is_ok_and(|v| v == "1"),
    };
    crate::engine::plant_pass::spawn(job, pass.sender());
    pass.plan_split[2] = ms(t_groups, std::time::Instant::now());
    pass.in_flight = Some((pass.generation, cancel));
}

/// A frame's share of uploading the worker's plants (2026-09-27): about
/// this many milliseconds of the frame, counting the plan before it, and
/// never less than one message so the garden always finishes.
const PLANT_UPLOAD_BUDGET_MS: f64 = 3.0;

/// Take what the worker has finished, in order, until this frame's budget
/// is spent: a newly loaded stage model gets its material, a model found
/// missing is remembered, a machine whose plants are still wanted is
/// uploaded into its own mesh slots (then spare ones), and the job's end
/// clears the pass to go idle. Returns the machines uploaded and their
/// vertices.
fn drain_plant_work(state: &mut EngineState, pass: &mut PlantPass, t0: std::time::Instant) -> DrainStats {
    use crate::engine::plant_pass::WorkerMsg;
    pass.pull();
    let mut out = DrainStats::default();
    let mut spent = false;
    while !pass.inbox.is_empty() {
        if spent && t0.elapsed().as_secs_f64() * 1000.0 >= PLANT_UPLOAD_BUDGET_MS {
            break;
        }
        let Some(msg) = pass.inbox.pop_front() else { break };
        let m0 = std::time::Instant::now();
        let what = match msg {
            WorkerMsg::Model { name, cpu, texture } => {
                let size = texture.as_ref().map_or((0, 0), |t| (t.w, t.h));
                if !pass.models.contains_key(&name) {
                    let material = stage_model_material(state, texture);
                    pass.models.insert(name.clone(), (cpu, material));
                    spent = true;
                }
                format!("stage model {name} ({} x {} texture)", size.0, size.1)
            }
            WorkerMsg::Missing(name) => {
                let what = format!("missing model {name}");
                state.hero_plant_missing.insert(name);
                what
            }
            WorkerMsg::Group(g) => {
                let wanted = pass.wanted.get(&g.key) == Some(&g.sig);
                let drawn = pass.groups.get(&g.key).is_some_and(|d| d.sig == g.sig);
                let (key, n) = (g.key.clone(), g.vertex_count());
                if wanted && !drawn {
                    out.verts += upload_plant_group(state, pass, g);
                    out.groups += 1;
                    spent = true;
                    format!("upload of {key} ({n} vertices)")
                } else {
                    format!("stale {key} dropped ({n} vertices)")
                }
            }
            WorkerMsg::Done { generation, worker_ms } => {
                pass.batch.worker_ms += worker_ms;
                if pass.in_flight.as_ref().is_some_and(|(g, _)| *g == generation) {
                    pass.in_flight = None;
                }
                "end of a job".to_string()
            }
        };
        out.taken += 1;
        let ms = m0.elapsed().as_secs_f64() * 1000.0;
        if ms > out.slowest_ms {
            out.slowest_ms = ms;
            out.slowest = what;
        }
    }
    let r0 = std::time::Instant::now();
    if pass.objects_dirty {
        // Each mesh with the foot of the machine it grows on (`PlantPass::feet`).
        let feet = &pass.feet;
        state.plant_objects = pass
            .groups
            .iter()
            // A plot's planned garden is built at the origin and drawn at its plots instead.
            .filter(|(key, _)| !key.starts_with(crate::engine::plot_gardens::GROUP_PREFIX))
            .flat_map(|(key, g)| {
                let foot = feet.get(key).copied().unwrap_or(Vec3::ZERO);
                g.slots.iter().map(move |&(mesh, material)| (mesh, material, foot))
            })
            .collect();
        pass.objects_dirty = false;
    }
    out.collect_ms = r0.elapsed().as_secs_f64() * 1000.0;
    pass.batch.machines += out.groups;
    pass.batch.verts += out.verts;
    out
}

/// One frame's [`drain_plant_work`]: machines uploaded and their vertices,
/// and for the slow-frame line the messages taken and the slowest of them.
#[derive(Default)]
struct DrainStats {
    groups: usize,
    verts: usize,
    taken: usize,
    slowest: String,
    slowest_ms: f64,
    collect_ms: f64,
}

/// A plant-pass frame this slow (main thread, ms) is written to game.log
/// with where its time went, so a hitch the pass still causes can be traced
/// rather than guessed at (2026-09-27).
const SLOW_PLANT_FRAME_MS: f64 = 8.0;

fn note_slow_plant_frame(ms: f64, plan_ms: f64, files_ms: f64, split: [f64; 3], d: &DrainStats) {
    static LINES: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
    // The first 40 of a session: enough to see a pattern, never a flood.
    if LINES.fetch_add(1, std::sync::atomic::Ordering::Relaxed) >= 40 {
        return;
    }
    log::info!(
        "[Plants] slow plant-pass frame: {ms:.2} ms = plan {plan_ms:.2} ms (crop snapshot {:.2}, {files_ms:.2} of \
         it on the data files; signatures and jobs {:.2}; the rest {:.2}) + {} message(s) taken, the slowest the \
         {} in {:.2} ms, then {:.2} ms collecting the draw list",
        split[0],
        split[1],
        split[2],
        d.taken,
        if d.slowest.is_empty() { "none" } else { d.slowest.as_str() },
        d.slowest_ms,
        d.collect_ms
    );
}

/// Put one machine's finished plants on the GPU (2026-09-27, the upload the
/// 2026-09-26 rebuild did inline): its meshes go into the machine's own
/// slots first, then spare ones, adding a slot only past both, and a slot
/// it no longer needs is parked. Returns its vertices.
fn upload_plant_group(
    state: &mut EngineState,
    pass: &mut PlantPass,
    g: crate::engine::plant_pass::BuiltGroup,
) -> usize {
    let Some(plant_material) = pass.material else { return 0 };
    // Each finished mesh with its material: the shared procedural plant
    // material, or a stage model's textured one.
    let mut built: Vec<(&humanity_terrain::plant_mesh::PlantMeshBuilder, usize)> = Vec::new();
    if !g.procedural.vertices.is_empty() {
        built.push((&g.procedural, plant_material));
    }
    if !g.rigid.vertices.is_empty() {
        built.push((&g.rigid, pass.rigid_material.unwrap_or(plant_material)));
    }
    for (name, m) in &g.models {
        match pass.models.get(name) {
            Some(&(_, material)) => built.push((m, material)),
            None => log::warn!("[Plants] stage model {name} arrived without its material; its plants are skipped"),
        }
    }
    for trees in &g.trees {
        let (bark, pictures) = pass.tree_looks(&mut gpu!(state).renderer, trees.species);
        built.push((&trees.wood, bark));
        built.extend(trees.twigs.iter().filter_map(|(layer, twigs)| Some((twigs, picture_of(&pictures, *layer)?))));
    }
    built.retain(|(mesh, _)| !mesh.vertices.is_empty());
    let mut old_slots = pass.groups.remove(&g.key).map(|p| p.slots).unwrap_or_default();
    let mut slots_now = Vec::with_capacity(built.len());
    let (mut verts, mut bytes) = (0usize, 0u64);
    for (mesh_b, material) in built {
        verts += mesh_b.vertices.len();
        bytes += (std::mem::size_of_val(mesh_b.vertices.as_slice()) + std::mem::size_of_val(mesh_b.indices.as_slice()))
            as u64;
        let mut mesh = Mesh::from_vertices(&gpu!(state).renderer.device, &mesh_b.vertices, &mesh_b.indices);
        mesh.patches.clone_from(&mesh_b.patches);
        let mi = match old_slots.pop().map(|(mi, _)| mi).or_else(|| pass.spare.pop()) {
            Some(mi) => {
                gpu!(state).renderer.replace_mesh(mi, mesh);
                mi
            }
            None => gpu!(state).renderer.add_mesh(mesh),
        };
        slots_now.push((mi, material));
    }
    for (mi, _) in old_slots {
        release_plant_slot(state, pass, mi);
    }
    pass.groups.insert(
        g.key.clone(),
        PlantGroupMeshes { sig: g.sig, slots: slots_now, drawn: g.drawn, meant: g.meant, verts, bytes, checksum: g.checksum },
    );
    pass.objects_dirty = true;
    verts
}

/// The material of the picture of a `layer`'s twigs among a species' `pictures`.
pub(crate) fn picture_of(pictures: &[(ClusterLayer, usize)], layer: ClusterLayer) -> Option<usize> {
    pictures.iter().find(|(l, _)| *l == layer).map(|(_, material)| *material)
}

/// The rebuild that just went idle, into game.log (`note_plant_rebuild`).
fn finish_plant_batch(state: &EngineState, pass: &mut PlantPass) {
    let b = std::mem::take(&mut pass.batch);
    let checksum = pass
        .groups
        .values()
        .map(|g| g.checksum)
        .try_fold(0u64, |acc, c| c.map(|c| acc.wrapping_add(c)));
    note_plant_rebuild(PlantRebuild {
        ms: b.main_ms,
        worst_ms: b.worst_ms,
        frames: b.frames,
        worker_ms: b.worker_ms,
        machines: pass.groups.len(),
        machines_rebuilt: b.machines,
        draws: state.plant_objects.len(),
        spare: pass.spare.len(),
        drawn: pass.groups.values().map(|g| g.drawn).sum(),
        meant: pass.groups.values().map(|g| g.meant).sum(),
        verts_built: b.verts,
        verts_held: pass.groups.values().map(|g| g.verts).sum(),
        bytes_held: pass.groups.values().map(|g| g.bytes).sum(),
        checksum: checksum.filter(|_| !pass.groups.is_empty()),
    });
}

/// Park a plant mesh slot the pass no longer draws (2026-09-26): its
/// buffers are swapped for a one-triangle stand-in, so the geometry is freed
/// at once, and the slot waits in `spare` for the next mesh that needs one.
/// Without the swap a slot let go kept its last vertices until it was reused
/// (one rice tray plot at its last stage is about 4 MB).
fn release_plant_slot(state: &mut EngineState, pass: &mut PlantPass, mi: usize) {
    let stub = stand_in_mesh(&gpu!(state).renderer.device);
    gpu!(state).renderer.replace_mesh(mi, stub);
    pass.spare.push(mi);
}

/// The garden's drawing state between frames (2026-09-27): the plant pass
/// and the grow enclosures. On `EngineState::garden_draw`.
#[derive(Default)]
pub(crate) struct GardenDraw {
    /// The plant pass ([`rebuild_plant_meshes`]).
    pub(crate) plants: PlantPass,
    /// Every grow enclosure to draw, from [`publish_grow_plots`].
    tents: Vec<TentDraw>,
    /// Each tent's door, by its machine's id: where its roll is going and since when.
    tent_rolls: std::collections::HashMap<String, TentRoll>,
    /// Each tent's three meshes, by its machine's id, and what they were built from.
    /// reuse: site: a fruiting tent's cover, built again when the tent or its door's roll step
    /// changes, and every frame with the switch off.
    tent_meshes: std::collections::HashMap<String, TentMeshes>,
    /// The materials the covers' parts are drawn in (`fruiting_tent::film_material` and its
    /// siblings), each with what it was made from.
    /// reuse: site: the tent cover's materials, written again from what they are made of every
    /// frame with the switch off.
    tent_materials: Vec<(crate::engine::fruiting_tent::PartMaterial, usize)>,
    /// Every tent door held up (1) or down (0) by the dev IPC's showcase "tent_door" verb; None:
    /// each follows its rack's tending (`fruiting_tent::tended`).
    pub(crate) door_pin: Option<f32>,
}

/// One grow enclosure to draw (a mushroom rack's fruiting tent): its machine's id, floor
/// position (world metres) and yaw (degrees), the enclosure's size, the frame it is fitted to
/// and how its cover is made (`engine::fruiting_tent`, 2026-11-13).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct TentDraw {
    pub(crate) id: String,
    pub(crate) pos: Vec3,
    pub(crate) yaw: f32,
    pub(crate) size: (f32, f32, f32),
    pub(crate) frame: crate::engine::fruiting_tent::RackFrame,
    pub(crate) cover: humanity_systems::grow_machines::Cover,
}

/// A tent door's roll: from where, toward where (0 down, 1 rolled up), since when.
#[derive(Debug, Clone, Copy)]
pub(crate) struct TentRoll {
    from: f32,
    target: f32,
    since: std::time::Instant,
}

/// A tent's meshes (film, seams, fittings; None for a part with no triangles), the tent and
/// the roll step they were built for. They are built again when either changes, and every
/// frame with reuse switched off (`humanity_core::reuse`).
pub(crate) struct TentMeshes {
    /// The renderer's mesh slot of each part, once it has one (`Renderer::replace_mesh` rebuilds
    /// in place), and whether the part has triangles to draw.
    slots: [Option<usize>; 3],
    drawn: [bool; 3],
    built: TentDraw,
    step: u32,
}

/// What the plant pass keeps between frames (2026-09-26 as a cache in the
/// DataStore; on EngineState since it got a worker thread, 2026-09-27).
#[derive(Default)]
pub(crate) struct PlantPass {
    /// The type-20 material every procedural plant mesh draws with.
    material: Option<usize>,
    /// The same material flagged rigid (`plant_mesh::PLANT_RIGID_FLAG`), for
    /// geometry that must not sway: mushroom blocks, beds and their fruit.
    rigid_material: Option<usize>,
    /// Mesh slots no machine needs now, reused before adding more.
    spare: Vec<usize>,
    /// Stage models by name ("wheat_3"): the geometry baked per plant (the
    /// worker reads it) and the model's textured material.
    models: std::collections::HashMap<String, (std::sync::Arc<crate::assets::GltfCpuMesh>, usize)>,
    /// What the planet's own trees that stand aboard are drawn with, by species (`tree_looks`): made from the code and
    /// data/vegetation/trees.ron, which is read once a session.
    tree_looks: std::collections::HashMap<String, TreeLooks>,
    /// Each machine's drawn meshes, by crop group key.
    groups: std::collections::HashMap<String, PlantGroupMeshes>,
    /// The signature each machine's plants should be built from (the last
    /// plan); a finished build with any other is stale and dropped.
    wanted: std::collections::HashMap<String, u64>,
    /// Where each machine with plants stands (its placement, world metres),
    /// by crop group key, from the last plan: the build editor's cut-away
    /// hides a machine's plants by it, as it hides the machine
    /// (`plant_draws`; increment 7 follow-ups, 2026-10-21).
    feet: std::collections::HashMap<String, Vec3>,
    /// The job building now: its generation and its cancel flag.
    in_flight: Option<(u64, std::sync::Arc<std::sync::atomic::AtomicBool>)>,
    generation: u64,
    /// Worker to frame. One channel for the session, so a cancelled job's
    /// last messages still arrive (its stage models are kept).
    chan: Option<(
        std::sync::mpsc::Sender<crate::engine::plant_pass::WorkerMsg>,
        std::sync::mpsc::Receiver<crate::engine::plant_pass::WorkerMsg>,
    )>,
    /// Received, not yet taken (the upload budget ran out).
    inbox: std::collections::VecDeque<crate::engine::plant_pass::WorkerMsg>,
    /// `EngineState::plant_objects` needs recollecting.
    // reuse: asks for the draw list to be gathered again from the groups, whose own reuse obeys
    // the switch (`home_reuse::garden_full_rebuild_due`).
    objects_dirty: bool,
    /// Totals of the rebuild in progress, for game.log.
    batch: PlantBatch,
    /// The data files a plan reads, parsed, and how long the last plan
    /// spent re-reading them (0 when they were unchanged).
    inputs: Option<PlanInputs>,
    inputs_ms: f64,
    /// The last plan's milliseconds: crop snapshot, signatures and jobs,
    /// the rest.
    plan_split: [f64; 3],
    /// When the reuse switch's last full rebuild started (`home_reuse::garden_full_rebuild_due`).
    /// reuse: site: when the garden's last full rebuild ran: with the switch off the whole garden
    /// is built again every 2 s once the last one has finished
    /// (`home_reuse::garden_full_rebuild_due`, about 400 ms of the worker).
    full_at: Option<std::time::Instant>,
}

/// The data files a plan reads (2026-09-27): the visual recipes and the
/// tower configs, parsed, with the stamps of the files they came from.
struct PlanInputs {
    stamps: [FileStamp; 2],
    visuals: std::sync::Arc<humanity_terrain::plant_mesh::PlantVisualRegistry>,
    /// Hash of the recipes' text: part of every machine's signature, so an
    /// edit to the file replants the whole garden.
    vis_hash: u64,
    towers: Vec<crate::gui::TowerConfig>,
}

/// A file's modified time and length: a changed file changes it, and
/// reading it is a stat, not an open (opening a file is what a virus
/// scanner watches, and what cost the plan milliseconds).
type FileStamp = Option<(std::time::SystemTime, u64)>;

fn file_stamp(path: &std::path::Path) -> FileStamp {
    let m = std::fs::metadata(path).ok()?;
    Some((m.modified().ok()?, m.len()))
}

fn read_plan_inputs(dir: &std::path::Path, stamps: [FileStamp; 2]) -> PlanInputs {
    use std::hash::{Hash, Hasher};
    let vis_text = std::fs::read_to_string(dir.join("plants_visual.ron")).unwrap_or_default();
    let visuals = humanity_terrain::plant_mesh::PlantVisualRegistry::from_ron(&vis_text).unwrap_or_default();
    let mut vh = std::collections::hash_map::DefaultHasher::new();
    vis_text.hash(&mut vh);
    PlanInputs {
        stamps,
        visuals: std::sync::Arc::new(visuals),
        vis_hash: vh.finish(),
        towers: crate::gui::load_tower_configs(dir),
    }
}

impl PlantPass {
    /// The plan's data files, re-read when `forced` or when either file's
    /// stamp moved since they were last read.
    fn inputs(&mut self, forced: bool) -> &PlanInputs {
        // Timed from the stamps on: `inputs_ms` is the plan's file work.
        let t0 = std::time::Instant::now();
        let dir = humanity_core::storage::data_dir();
        let stamps = [file_stamp(&dir.join("plants_visual.ron")), file_stamp(&dir.join("towers/aeroponic_configs.ron"))];
        if forced || self.inputs.as_ref().map_or(true, |i| i.stamps != stamps) {
            self.inputs = Some(read_plan_inputs(&dir, stamps));
        }
        self.inputs_ms = t0.elapsed().as_secs_f64() * 1000.0;
        self.inputs.get_or_insert_with(|| read_plan_inputs(&dir, stamps))
    }

    /// Nothing building and nothing waiting to upload.
    fn idle(&self) -> bool {
        self.in_flight.is_none() && self.inbox.is_empty()
    }

    /// Every plant that is wanted is to be seen, a near garden if only by its plain one (`plot_gardens::all_stand`).
    pub(crate) fn all_stand(&self) -> bool {
        self.idle() || crate::engine::plot_gardens::all_stand(self.wanted.keys(), &|k| self.groups.contains_key(k))
    }

    /// A sender for a new job's worker.
    fn sender(&mut self) -> std::sync::mpsc::Sender<crate::engine::plant_pass::WorkerMsg> {
        self.chan.get_or_insert_with(std::sync::mpsc::channel).0.clone()
    }

    /// Move everything the worker has sent into the inbox.
    fn pull(&mut self) {
        if let Some((_, rx)) = &self.chan {
            while let Ok(msg) = rx.try_recv() {
                self.inbox.push_back(msg);
            }
        }
    }

    /// Forget what every machine's plants were built from, so the next plan builds them all
    /// again (each keeps drawing its old plants until the new ones are up).
    fn forget_signatures(&mut self) {
        for g in self.groups.values_mut() {
            g.sig = 0;
        }
    }

    /// Is `key`'s plants at `sig` already built and waiting to upload?
    fn queued(&self, key: &str, sig: u64) -> bool {
        self.inbox.iter().any(|m| {
            matches!(m, crate::engine::plant_pass::WorkerMsg::Group(g) if g.key == key && g.sig == sig)
        })
    }

    /// The meshes uploaded for `key` (mesh, material), if any: a design's planned garden
    /// (`plot_gardens::push_draws` draws them at each plot).
    pub(crate) fn slots_of(&self, key: &str) -> Option<Vec<(usize, usize)>> {
        self.groups.get(key).map(|g| g.slots.clone())
    }

    /// The plant recipes a plan reads and their text's hash, once read: the far gardens' pictures
    /// build each plant from them exactly as its garden does (`plot_gardens::prepare_pictures`).
    pub(crate) fn picture_inputs(&self) -> Option<(std::sync::Arc<humanity_terrain::plant_mesh::PlantVisualRegistry>, u64)> {
        self.inputs.as_ref().map(|i| (i.visuals.clone(), i.vis_hash))
    }

    /// What one of the planet's own trees is drawn with aboard: its bark, and the pictures of its twigs (`renderer/tree_garden.rs`). Made
    /// the first time a tree of its kind arrives, once a session; the frame waits for the pictures, 90 ms for every species of the
    /// planet's when that was measured, so one kind a small part of it.
    pub(crate) fn tree_looks(&mut self, r: &mut crate::renderer::Renderer, species: &humanity_terrain::tree_registry::TreeDef) -> TreeLooks {
        if let Some(made) = self.tree_looks.get(&species.id) {
            return made.clone();
        }
        let bark = r.bark_material(species);
        let sprites = r.bake_cluster_sprites(None, Some(&species.id));
        let looks: TreeLooks = (bark, sprites.iter().map(|s| (s.layer, r.cluster_sprite_material(s))).collect());
        self.tree_looks.insert(species.id.clone(), looks.clone());
        looks
    }

    /// The materials that draw plants built from their parts, those there are so far.
    pub(crate) fn materials(&self) -> impl Iterator<Item = usize> {
        [self.material, self.rigid_material].into_iter().flatten()
    }

    /// A stage model loaded so far ("fig_4"), with its material.
    pub(crate) fn model(&self, name: &str) -> Option<(std::sync::Arc<crate::assets::GltfCpuMesh>, usize)> {
        self.models.get(name).cloned()
    }
}

/// One machine's plant meshes and what they were built from.
struct PlantGroupMeshes {
    /// Signature of everything that shaped them; equal means reuse as is.
    sig: u64,
    /// (mesh, material) per draw.
    slots: Vec<(usize, usize)>,
    /// Plants and clumps drawn, and the plants the crops really hold.
    drawn: usize,
    meant: u64,
    /// Vertices in these meshes, and their vertex and index bytes.
    verts: usize,
    bytes: u64,
    /// `plant_pass::geometry_checksum` of them, when asked for.
    checksum: Option<u64>,
}

/// Totals of one rebuild, from the plan that starts it until the pass is
/// idle again.
#[derive(Default)]
struct PlantBatch {
    active: bool,
    /// Main-thread milliseconds in all, the worst frame's, and the frames.
    main_ms: f64,
    worst_ms: f64,
    frames: u32,
    /// Worker milliseconds (every job the rebuild started).
    worker_ms: f64,
    /// Machines uploaded and their vertices.
    machines: usize,
    verts: usize,
}

/// Running totals behind the plant-rebuild line in game.log.
struct PlantRebuildLog {
    since: std::time::Instant,
    rebuilds: u32,
    sum_ms: f64,
    max_ms: f64,
    /// Whether a rebuild that built geometry has been logged yet.
    built_logged: bool,
}

/// What one plant rebuild did, for [`note_plant_rebuild`].
struct PlantRebuild {
    /// Main-thread milliseconds in all, in the worst frame, and the frames
    /// it was spread over.
    ms: f64,
    worst_ms: f64,
    frames: u32,
    /// Milliseconds the worker spent building (off the frame).
    worker_ms: f64,
    /// Planted machines (towers, beds, fields), and how many were rebuilt.
    machines: usize,
    machines_rebuilt: usize,
    /// Plant draw calls, the plants and clumps in them, and the plants the
    /// crops really hold (more than `drawn` where a plot is over the cap).
    draws: usize,
    /// Mesh slots parked for reuse (their geometry already freed).
    spare: usize,
    drawn: usize,
    meant: u64,
    /// Vertices generated this rebuild (the rebuilt machines only), and in
    /// all the plant meshes drawn after it.
    verts_built: usize,
    verts_held: usize,
    /// GPU bytes of the plant meshes drawn (vertex + index buffers).
    bytes_held: u64,
    /// Sum of every drawn machine's geometry checksum, with
    /// `HUMANITY_PLANT_CHECKSUM=1`: equal before and after a change to the
    /// pass means it draws exactly the same garden.
    checksum: Option<u64>,
}

/// Summarise the garden plant rebuilds in game.log (2026-09-26): the first
/// rebuild and the first that builds any geometry (the full build after the
/// garden is sown, the expensive one) at once, then one line per ten seconds
/// at most. A fresh world's clock runs fast, so some crop changes stage every
/// few seconds and a line per rebuild would bury the log.
fn note_plant_rebuild(r: PlantRebuild) {
    static LOG: std::sync::Mutex<Option<PlantRebuildLog>> = std::sync::Mutex::new(None);
    let Ok(mut guard) = LOG.lock() else { return };
    let first = guard.is_none();
    let s = guard.get_or_insert_with(|| PlantRebuildLog {
        since: std::time::Instant::now(),
        rebuilds: 0,
        sum_ms: 0.0,
        max_ms: 0.0,
        built_logged: false,
    });
    s.rebuilds += 1;
    s.sum_ms += r.ms;
    s.max_ms = s.max_ms.max(r.worst_ms);
    let secs = s.since.elapsed().as_secs_f64();
    if first || secs >= 10.0 || (!s.built_logged && r.verts_built > 0) {
        let checksum = r.checksum.map_or(String::new(), |c| format!(", geometry checksum {c:016x}"));
        log::info!(
            "[Plants] {} mesh rebuild(s) in {:.1} s: last {:.2} ms on the frame over {} frames (worst frame {:.2} ms) \
             + {:.1} ms on the worker ({} of {} machines, {} vertices), worst frame of all {:.2} ms; now {} draws \
             ({} spare slots), {} plants drawn for {} grown, {} vertices, {:.1} MB{checksum}",
            s.rebuilds,
            secs,
            r.ms,
            r.frames,
            r.worst_ms,
            r.worker_ms,
            r.machines_rebuilt,
            r.machines,
            r.verts_built,
            s.max_ms,
            r.draws,
            r.spare,
            r.drawn,
            r.meant,
            r.verts_held,
            r.bytes_held as f64 / 1_048_576.0
        );
        *s = PlantRebuildLog {
            since: std::time::Instant::now(),
            rebuilds: 0,
            sum_ms: 0.0,
            max_ms: 0.0,
            built_logged: s.built_logged || r.verts_built > 0,
        };
    }
}

/// Frame times around a garden rebuild (2026-09-27). The plant pass runs
/// once a frame (`hot_reload_gates::poll_and_apply`), so the time between two of
/// its calls is one whole frame. The probe keeps the last 30 of them and,
/// from the frame the pass starts building geometry until five frames after
/// it has none left to do, the worst and the mean frame, and the plant
/// pass's own main-thread milliseconds. A rebuild big enough to matter (a
/// quarter of a million vertices, or any frame over twice the typical one)
/// is written to game.log as one line, so a hitch is a reading, not a guess.
struct HitchProbe {
    last: Option<std::time::Instant>,
    recent: std::collections::VecDeque<f32>,
    window: Option<HitchWindow>,
}

/// One rebuild's frames, for [`HitchProbe`].
#[derive(Default)]
struct HitchWindow {
    /// Median frame of the 30 before the rebuild began, ms.
    typical_ms: f32,
    frames: u32,
    worst_frame_ms: f32,
    sum_frame_ms: f32,
    /// The plant pass's main-thread time: its worst single frame and total.
    worst_pass_ms: f32,
    sum_pass_ms: f32,
    /// Frames since the pass last had work.
    quiet: u32,
    machines: usize,
    verts: usize,
}

static HITCH_PROBE: std::sync::Mutex<HitchProbe> =
    std::sync::Mutex::new(HitchProbe { last: None, recent: std::collections::VecDeque::new(), window: None });

/// Stamp the start of this frame's plant pass; the milliseconds since the
/// last stamp (one whole frame) or 0 on the first call.
fn hitch_probe_frame() -> f32 {
    let Ok(mut p) = HITCH_PROBE.lock() else { return 0.0 };
    let now = std::time::Instant::now();
    let ms = p.last.map_or(0.0, |t| (now - t).as_secs_f32() * 1000.0);
    p.last = Some(now);
    if ms > 0.0 {
        p.recent.push_back(ms);
        while p.recent.len() > 30 {
            p.recent.pop_front();
        }
    }
    ms
}

/// Record this frame's plant pass: `frame_ms` from [`hitch_probe_frame`],
/// the pass's own main-thread `pass_ms`, whether it had work, and what it
/// built. Opens a window on the first busy frame and closes it (logging it
/// when it matters) five quiet frames later.
fn hitch_probe_pass(frame_ms: f32, pass_ms: f32, busy: bool, machines: usize, verts: usize) {
    let Ok(mut p) = HITCH_PROBE.lock() else { return };
    let p = &mut *p;
    if let Some(w) = p.window.as_mut() {
        // This frame's interval is the frame that followed the previous
        // pass, so it belongs to the window already open.
        w.frames += 1;
        w.worst_frame_ms = w.worst_frame_ms.max(frame_ms);
        w.sum_frame_ms += frame_ms;
    }
    if busy && p.window.is_none() {
        let mut sorted: Vec<f32> = p.recent.iter().copied().collect();
        // The interval that ends at this frame came BEFORE the work.
        sorted.sort_by(f32::total_cmp);
        let typical_ms = sorted.get(sorted.len() / 2).copied().unwrap_or(0.0);
        p.window = Some(HitchWindow { typical_ms, ..HitchWindow::default() });
    }
    let Some(w) = p.window.as_mut() else { return };
    w.worst_pass_ms = w.worst_pass_ms.max(pass_ms);
    w.sum_pass_ms += pass_ms;
    w.machines += machines;
    w.verts += verts;
    if busy {
        w.quiet = 0;
        return;
    }
    w.quiet += 1;
    if w.quiet < 5 {
        return;
    }
    let w = p.window.take().unwrap_or_default();
    if w.verts >= 250_000 || (w.typical_ms > 0.0 && w.worst_frame_ms > 2.0 * w.typical_ms) {
        log::info!(
            "[Plants] frame times around a garden rebuild: typical {:.1} ms before; over the {} frames \
             it took, worst {:.1} ms, mean {:.1} ms. The plant pass on the main thread: worst {:.2} ms \
             in one frame, {:.1} ms in all ({} machines, {} vertices)",
            w.typical_ms,
            w.frames,
            w.worst_frame_ms,
            w.sum_frame_ms / w.frames.max(1) as f32,
            w.worst_pass_ms,
            w.sum_pass_ms,
            w.machines,
            w.verts
        );
    }
}

/// The material a hero crop stage model draws with (v0.992): its textured
/// type-19 material, or a plain green one when the model carries no texture.
/// `CROP_LEAF_LIGHT` in params.w (2026-09-29) turns on the type-19 foliage
/// transmission, the sunlight a leaf lets through when the sun is behind it
/// (shadow-gated, the same term the near trees' leaves use), and, being
/// negative, leaves the wind off: crops indoors stand in still air. It does
/// not light leaf backs: opaque draws cull back faces, so a leaf's back is
/// never drawn. (The black tower sprouts this was first blamed on were the
/// palettes' colour space, fixed in the models on 2026-10-03.)
/// Made once per model, when the worker first sends it (2026-09-27; the
/// model's geometry used to load right here, on the frame).
const CROP_LEAF_LIGHT: f32 = -2.0;

fn stage_model_material(state: &mut EngineState, texture: Option<Levels>) -> usize {
    match texture {
        Some(p) => gpu!(state).renderer.add_picture_material(&p, CROP_LEAF_LIGHT),
        None => gpu!(state).renderer.add_material_full([0.35, 0.5, 0.3, 1.0], 0.0, 0.9, 0.0, 0.0),
    }
}

/// The plant meshes to draw: each of `plants` (mesh, material, the foot of the machine it grows on,
/// world metres; `EngineState::plant_objects`) but those the build editor's cut-away leaves out,
/// by that foot, as it leaves out the machine (`CutAway::hides`, `push_home_machines`). A plant
/// mesh's geometry is in world coordinates, so each is drawn at the origin. Increment 7 follow-ups
/// (2026-10-21): the plants and the grow tents ignored the cut-away, so a grow machine upstairs
/// would have left its plants in the air over the cut. Nothing grows upstairs in the homestead
/// today; a player can put a bed anywhere.
pub(crate) fn plant_draws(plants: &[(usize, usize, Vec3)], cut: impl Into<crate::engine::editor::Cuts>) -> Vec<RenderObject> {
    let cut = cut.into();
    plants
        .iter()
        .filter(|(_, _, foot)| !cut.hides(*foot))
        .map(|&(mesh, material, _)| RenderObject {
            fade: 0.0,
            position: Vec3::ZERO,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
            mesh,
            material,
        })
        .collect()
}

/// The grow tents to draw: the indices of those of `tents` (`GardenDraw::tents`) the build
/// editor's cut-away does not leave out, by their machine's foot (`plant_draws`).
pub(crate) fn tents_shown(tents: &[TentDraw], cut: impl Into<crate::engine::editor::Cuts>) -> Vec<usize> {
    let cut = cut.into();
    tents.iter().enumerate().filter(|(_, t)| !cut.hides(t.pos)).map(|(i, _)| i).collect()
}

/// Tell the shadow maps which of the gardens' meshes have a plainer one that is drawn farther off (renderer/plainer_shapes.rs).
pub(crate) fn tell_plainer_shapes(state: &mut EngineState) {
    let Some(gpu) = state.gpu.as_mut() else { return };
    let (r, groups) = (&mut *gpu.renderer, &state.garden_draw.plants.groups);
    r.local_shadows.plainer.clear();
    for (key, fine) in groups {
        if let Some(plain) = crate::engine::plot_gardens::plainer(key).and_then(|k| groups.get(&k)) {
            r.local_shadows.plainer.pair(&r.meshes, &fine.slots, &plain.slots);
        }
    }
}

/// Push this frame's garden plants (v0.862: one merged world-space mesh per planted machine and
/// stage model) and the photoscanned decoration plants (v0.909) into `out` (the render loop,
/// lib.rs), but those the build editor's cut-away leaves out (`HomeDraw::cut`): a plant by the
/// foot of its machine (`plant_draws`), a decoration by where it stands.
pub(crate) fn push_home_plants(state: &EngineState, out: &mut Vec<RenderObject>) {
    let cut = &state.home_draw.cut;
    out.extend(plant_draws(&state.plant_objects, cut.clone()));
    crate::engine::plot_gardens::push_draws(state, out);
    crate::engine::hedges::push_draws(out);
    for &(mesh, material, pos, yaw, scl, _anchor) in &state.decoration_objects {
        if !cut.hides(pos) {
            out.push(RenderObject {
                fade: 0.0,
                position: pos,
                rotation: Quat::from_rotation_y(yaw.to_radians()),
                scale: Vec3::splat(scl),
                mesh,
                material,
            });
        }
    }
}

/// Draw every grow enclosure (a fruiting tent around each mushroom rack, 2026-09-27; the fitted
/// cover since 2026-11-13, `engine::fruiting_tent`): its film and its seams into the transparent
/// list, its fittings (zipper tapes, ties, grommet) into the opaque one, placed on its machine
/// with the machine's yaw. The enclosures come from the grow media (`enclosure` in
/// data/garden/grow_media.ron), recorded by [`publish_grow_plots`]; the frame draws them with the
/// machines, so they hide with them, and the build editor's cut-away leaves them out with their
/// machines (`tents_shown`, 2026-10-21).
///
/// The door rolls up while someone tends the rack (`fruiting_tent::tended`: its card pinned open
/// and the player standing at it) and back down after, over the cover's `roll_s`. A tent's
/// meshes are built again when the tent or its roll step changes, and every frame with reuse
/// switched off (CLAUDE.md's no-caches rule, `humanity_core::reuse`).
pub(crate) fn push_grow_enclosures(state: &mut EngineState, opaque: &mut Vec<RenderObject>, transparent: &mut Vec<RenderObject>) {
    use crate::engine::fruiting_tent as tent;
    if state.garden_draw.tents.is_empty() {
        return;
    }
    let reuse = humanity_core::reuse::enabled();
    let now = std::time::Instant::now();
    let pinned = state.gui_state.build.selected_machine.and_then(|i| state.gui_state.build.machine_labels.get(i)).map(|l| l.machine_id.clone());
    let eye = state.camera.position;
    let pin = state.garden_draw.door_pin;
    // Those the build editor's cut-away leaves out are not drawn (`tents_shown`).
    for i in tents_shown(&state.garden_draw.tents, state.home_draw.cut.clone()) {
        let t = &state.garden_draw.tents[i];
        let door = &t.cover.door;
        let tending = tent::tended(pinned.as_deref(), &t.id, eye, t.pos, door.tend_reach_m);
        let target = pin.unwrap_or(if tending { 1.0 } else { 0.0 });
        let roll = state.garden_draw.tent_rolls.entry(t.id.clone()).or_insert(TentRoll { from: 0.0, target: 0.0, since: now });
        let rolled = tent::roll_at(roll.from, roll.target, (now - roll.since).as_secs_f32(), door.roll_s);
        if target != roll.target {
            *roll = TentRoll { from: rolled, target, since: now };
        }
        let step = tent::roll_step(rolled);
        let specs = [tent::film_material(&t.cover.film), tent::seam_material(&t.cover), tent::fittings_material(&t.cover)];
        let materials = specs.map(|spec| tent_part_material(&mut gpu!(state).renderer, &mut state.garden_draw.tent_materials, spec, reuse));
        let fresh = reuse && state.garden_draw.tent_meshes.get(&t.id).is_some_and(|m| m.step == step && m.built == *t);
        if !fresh {
            let g = tent::cover_geometry(t.size, &t.frame, &t.cover, step as f32 / 64.0);
            let entry = state.garden_draw.tent_meshes.entry(t.id.clone()).or_insert_with(|| TentMeshes { slots: [None; 3], drawn: [false; 3], built: t.clone(), step });
            for (k, (v, ix)) in [g.film, g.seams, g.fittings].into_iter().enumerate() {
                entry.drawn[k] = !v.is_empty() && !ix.is_empty();
                if !entry.drawn[k] {
                    continue;
                }
                // The film and its seams are see-through; the fittings are not.
                let build = if k < 2 { Mesh::see_through } else { Mesh::from_vertices };
                let mesh = build(&gpu!(state).renderer.device, &v, &ix);
                match entry.slots[k] {
                    Some(slot) => gpu!(state).renderer.replace_mesh(slot, mesh),
                    None => entry.slots[k] = Some(gpu!(state).renderer.add_mesh(mesh)),
                }
            }
            entry.built = t.clone();
            entry.step = step;
        }
        let Some(m) = state.garden_draw.tent_meshes.get(&t.id) else { continue };
        let rotation = Quat::from_rotation_y(t.yaw.to_radians());
        for k in 0..3 {
            let (Some(mesh), true) = (m.slots[k], m.drawn[k]) else { continue };
            let obj = RenderObject { fade: 0.0, position: t.pos, rotation, scale: Vec3::ONE, mesh, material: materials[k] };
            if k == 2 {
                opaque.push(obj);
            } else {
                transparent.push(obj);
            }
        }
    }
}

/// The material a cover's part is drawn in: the one already made from `spec`, else a new one.
/// With reuse switched off its buffer is written again from `spec` every frame, so a stale GPU
/// copy cannot hide behind the lookup.
fn tent_part_material(
    renderer: &mut crate::renderer::Renderer,
    made: &mut Vec<(crate::engine::fruiting_tent::PartMaterial, usize)>,
    spec: crate::engine::fruiting_tent::PartMaterial,
    reuse: bool,
) -> usize {
    if let Some(&(_, m)) = made.iter().find(|(s, _)| *s == spec) {
        if !reuse {
            renderer.update_material_full(m, spec.base_color, spec.metallic, spec.roughness, spec.material_type, 0.0);
            renderer.update_material_params2(m, spec.params2);
        }
        return m;
    }
    let m = renderer.add_material_full(spec.base_color, spec.metallic, spec.roughness, spec.material_type, 0.0);
    renderer.update_material_params2(m, spec.params2);
    made.push((spec, m));
    m
}

/// Each storey's SERVICE LEVEL in a body standing at `origin` (world metres), bottom up: (its floor,
/// the ceiling its pipes hang from: the underside of the floor slabs over it, or the roof for the
/// top storey). Ship homes increment 7: pipes run under their own storey's ceiling, never through
/// the floor above. A body with no slab has the one level it always had, floor to roof.
pub(crate) fn service_levels(body: &humanity_ship::home_structure::HomeStructure, origin: Vec3) -> Vec<(f32, f32)> {
    let storeys = body.storeys();
    storeys
        .iter()
        .enumerate()
        .map(|(k, s)| {
            let lid = storeys
                .get(k + 1)
                .map_or(0.0, |above| body.floors.iter().filter(|f| f.is_floor_of(above)).map(|f| f.thickness.max(0.0)).fold(0.0, f32::max));
            (origin.y + s.floor, origin.y + s.top - lid)
        })
        .collect()
}

/// Where a run between ends standing on floors `foot_a` and `foot_b` (world metres: a machine's
/// storey floor, `storey_floor_at`) hangs: (its service height, the ceiling its hangers reach), on
/// the LOWER of the two ends' levels (`service_levels`). A run crosses under the ceiling of the
/// storey it starts in, and a run to a machine upstairs rises through the floor only under that
/// machine, as a real riser does (`route_run`). Until the increment 7 review (2026-10-21) it took
/// the higher level, so every run from a machine downstairs to one upstairs rose at the downstairs
/// end, through the upper floor, and crossed the upper storey under its glass roof, through rooms
/// like the bedroom that have nothing to do with it. The service height is 0.3 m under the
/// ceiling, never under 0.6 m over the floor. An end between two levels is on the nearer: the pod is
/// 15 m under the home's ground floor, and a sill a hand lower than that floor is still the home's.
pub(crate) fn run_level(levels: &[(f32, f32)], foot_a: f32, foot_b: f32) -> (f32, f32) {
    let on = |y: f32| {
        let k = levels.iter().rposition(|(floor, _)| *floor <= y + humanity_ship::home_structure::STOREY_EPS).unwrap_or(0);
        match (levels.get(k), levels.get(k + 1)) {
            (Some(under), Some(over)) if y - under.1 > over.0 - y => k + 1,
            _ => k,
        }
    };
    let (floor, ceiling) = levels.get(on(foot_a).min(on(foot_b))).copied().unwrap_or((0.0, 3.0));
    ((ceiling - 0.3).max(floor + 0.6), ceiling)
}

/// One run to route (`conduit_runs`): its two ends (world metres: a machine's port of the run's
/// utility, else its low anchor, or a conduit node), what it carries, the ids it joins ("node:<id>"
/// for a node; the flow markers match them), and the floor each end stands on (a machine's storey
/// floor, `storey_floor_at`; a node's own height), which picks the run's level (`run_level`), unless it
/// goes under them (`under_floor`).
#[derive(Debug, Clone)]
pub(crate) struct ConduitRun {
    pub(crate) a: Vec3,
    pub(crate) b: Vec3,
    pub(crate) kind: String,
    pub(crate) from: String,
    pub(crate) to: String,
    pub(crate) foot_a: f32,
    pub(crate) foot_b: f32,
    pub(crate) under_floor: bool,
}

/// Every run of the home's machine layout `home`, its machines placed at `placements` with their
/// port gizmos `port_pick` (`port_picks`): the point-to-point connections, then the conduit node
/// graph's edges (v0.581), one routing list for both. A wire ends on the machine's body where its row
/// says that utility goes in or out (`Port::anchor`: a printer's hopper), else at its PORT of the
/// utility (v0.627, the gizmo above the machine), else at the machine's low anchor 0.35 m over the
/// floor of the storey it stands on; a node (it carries no zone) is clamped into the ship's box.
/// (The bead pipe ran down through the printers and out under their beds until their rows said where
/// it goes in: a plain box hid it, a real model with a glass door does not. 2026-12-23.)
pub(crate) fn conduit_runs(
    ship: Option<&ShipStructure>,
    home: &humanity_ship::machines::MachineHome,
    placements: &[humanity_ship::machines::PlacedMachine],
    port_pick: &[(String, usize, humanity_core::utilities::Port, Vec3)],
) -> Vec<ConduitRun> {
    use std::collections::HashMap;
    let node_bounds = match ship {
        Some(ship) => {
            let (mn, mx) = ship.world_bounds();
            ((mn.x, mn.y, mn.z), (mx.x, mx.y, mx.z))
        }
        None => ((0.0, 0.0, 0.0), (0.0, 0.0, 0.0)),
    };
    // The floor of the storey each machine stands on (ship homes increment 7): its placement's
    // floor is its zone's, which upstairs is the storey below. A sphere's position is its centre,
    // so its foot is a radius under it.
    let storey_floor: HashMap<&str, f32> = placements
        .iter()
        .map(|p| {
            let foot = if p.shape == "sphere" { p.pos.1 - p.size.0 } else { p.pos.1 };
            (p.id.as_str(), storey_floor_at(ship, Vec3::new(p.pos.0, foot, p.pos.2), p.floor_y))
        })
        .collect();
    let anchors: HashMap<&str, Vec3> =
        placements.iter().map(|p| (p.id.as_str(), Vec3::new(p.pos.0, storey_floor[p.id.as_str()] + 0.35, p.pos.2))).collect();
    let types = home.instance_types();
    // A machine with a way in and a way out of the same thing (a purifier, a tank) takes each pipe at its own.
    let on_body = |id: &str, kind: &str, leaves: bool| -> Option<Vec3> {
        let other_way = if leaves { humanity_core::utilities::PortDir::In } else { humanity_core::utilities::PortDir::Out };
        let spots = home.catalog.get(types.get(id)?)?.ports.iter().filter(|p| p.utility.id() == kind && p.anchor != (0.0, 0.0, 0.0));
        let port = spots.min_by_key(|p| p.dir == other_way)?;
        let p = placements.iter().find(|p| p.id == id)?;
        Some(Vec3::from(p.pos) + glam::Quat::from_rotation_y(p.rotation.to_radians()) * Vec3::from(port.anchor))
    };
    let port_pos = |id: &str, kind: &str, leaves: bool| -> Option<Vec3> {
        on_body(id, kind, leaves)
            .or_else(|| port_pick.iter().find(|(mid, _, port, _)| mid == id && port.utility.id() == kind).map(|(_, _, _, wp)| *wp))
    };
    let foot = |id: &str, at: Vec3| storey_floor.get(id).copied().unwrap_or(at.y);
    let mut runs: Vec<ConduitRun> = home
        .all_connections()
        .iter()
        .filter_map(|c| {
            let a = port_pos(&c.from, &c.kind, true).or_else(|| anchors.get(c.from.as_str()).copied())?;
            let b = port_pos(&c.to, &c.kind, false).or_else(|| anchors.get(c.to.as_str()).copied())?;
            let (foot_a, foot_b) = (foot(&c.from, a), foot(&c.to, b));
            Some(ConduitRun { a, b, kind: c.kind.clone(), from: c.from.clone(), to: c.to.clone(), foot_a, foot_b, under_floor: c.under_floor })
        })
        .collect();
    let placement_tuples: Vec<(String, (f32, f32, f32), f32)> =
        placements.iter().map(|p| (p.id.clone(), p.pos, storey_floor[p.id.as_str()])).collect();
    let end_id = |e: &humanity_ship::machines::ConduitEnd| match e {
        humanity_ship::machines::ConduitEnd::Machine(id) => id.clone(),
        humanity_ship::machines::ConduitEnd::Node(id) => format!("node:{id}"),
    };
    for e in &home.conduit_edges {
        if let (Some(a), Some(b)) =
            (home.conduit_anchor(&e.from, &placement_tuples, node_bounds), home.conduit_anchor(&e.to, &placement_tuples, node_bounds))
        {
            let (a, b) = (Vec3::new(a.0, a.1, a.2), Vec3::new(b.0, b.1, b.2));
            let (from, to) = (end_id(&e.from), end_id(&e.to));
            let (foot_a, foot_b) = (foot(&from, a), foot(&to, b));
            runs.push(ConduitRun { a, b, kind: e.kind.clone(), from, to, foot_a, foot_b, under_floor: false });
        }
    }
    runs
}

/// What the runs are routed against (`route_run`): the levels of the pod under the home and of the
/// home's own storeys, bottom up (`service_levels`; every other zone shares them, as since v0.754),
/// where the home stands, its floor
/// slabs (a riser's sleeves) and shell material, and EVERY zone's walls moved to the world, heights
/// included, so a run gaskets only through the walls it passes at its own height. Without a ship,
/// the one level a legacy home had.
pub(crate) struct RunSite {
    levels: Vec<(f32, f32)>,
    origin: Vec3,
    /// The home zone's box: (width, height, depth), metres.
    size: (f32, f32, f32),
    slabs: Vec<humanity_ship::home_structure::FloorSlab>,
    shell_mat: u32,
    walls: Vec<humanity_ship::home_structure::InteriorWall>,
}

impl RunSite {
    /// The ceiling a run's hanger at `at` reaches up to (world metres): the ceiling really over it
    /// in the home (`lowest_ceiling_above`: the slab over it, else the roof), or `level_ceiling`,
    /// the ceiling of the run's level (`run_level`), outside the home's box. Increment 7 follow-ups,
    /// 2026-10-21: the levels are per storey of the whole home, so in the double-height greenhouse,
    /// which has no slab, every hanger on a ground run stopped at the 2.75 m of the slab elsewhere,
    /// in mid-air; it reaches the greenhouse's roof at 6 m now.
    pub(crate) fn hanger_top(&self, at: Vec3, level_ceiling: f32) -> f32 {
        let (w, h, d) = self.size;
        let o = self.origin;
        let in_home = at.x >= o.x && at.x <= o.x + w && at.z >= o.z && at.z <= o.z + d && at.y >= o.y && at.y <= o.y + h;
        if !in_home {
            return level_ceiling;
        }
        lowest_ceiling_above(&self.slabs, h, o, at)
    }

    /// The ceiling a run's END at `p` is kept under (`route_run`; the increment 7 follow-ups,
    /// 2026-10-22): the ceiling really over it from the floor it stands on, `foot` (world metres:
    /// the underside of the first slab over that floor there, else the roof), as a hanger reaches
    /// (`hanger_top`); outside the home's box, its level's ceiling, `level_ceiling`. Measured from
    /// the floor, not from the end, so an end that came to be over a slab (a port gizmo over a unit
    /// hung under it) is still held under that slab.
    pub(crate) fn end_ceiling(&self, p: Vec3, foot: f32, level_ceiling: f32) -> f32 {
        self.hanger_top(Vec3::new(p.x, foot, p.z), level_ceiling)
    }
}

/// The `RunSite` of `ship`.
pub(crate) fn run_site(ship: Option<&ShipStructure>) -> RunSite {
    let Some(ship) = ship else {
        return RunSite {
            levels: vec![(0.0, 3.0)],
            origin: Vec3::ZERO,
            size: (0.0, 0.0, 0.0),
            slabs: Vec::new(),
            shell_mat: 1,
            walls: Vec::new(),
        };
    };
    let home = &ship.zones[ship.home_zone_index()];
    let mut walls: Vec<humanity_ship::home_structure::InteriorWall> = Vec::new();
    for z in &ship.zones {
        let (ox, oy, oz) = z.origin;
        walls.extend(z.body.walls.iter().cloned().map(|mut w| {
            w.a = (w.a.0 + ox, w.a.1 + oz);
            w.b = (w.b.0 + ox, w.b.1 + oz);
            w.base += oy;
            w
        }));
    }
    let o = home.origin_vec();
    // The pod's level first: with the home's alone, a pipe between two printers down there rose 18 m,
    // through the living room and the wet room, to cross under the home's ceiling (2026-12-23).
    let mut levels = ship.home_pod_index().map_or_else(Vec::new, |i| service_levels(&ship.zones[i].body, ship.zones[i].origin_vec()));
    levels.extend(service_levels(&home.body, o));
    RunSite {
        levels,
        origin: o,
        size: (home.body.width, home.body.height, home.body.depth),
        slabs: home.body.floors.clone(),
        shell_mat: home.body.shell_material,
        walls,
    }
}

/// How far under its storey's ceiling a run's end is kept (metres; `route_run`).
const END_UNDER_CEILING_M: f32 = 0.05;

/// THE ROUTE OF ONE RUN (`run`, at `site`): (its path and fittings, its service height, the
/// ceiling its hangers reach). It hangs on the lower end's level (`run_level`): up from each end to
/// the service height, across in Manhattan legs (`conduits::route_conduit`: never a diagonal
/// through a room), down to the other end. Ship homes increment 7 review, 2026-10-21:
/// - an end ABOVE the service height, a machine upstairs, is reached by a riser straight up from
///   under it, through the floor (sleeved, `conduits::add_slab_passthroughs`), so no run between
///   storeys crosses the storey above;
/// - an end is kept under the ceiling of the storey its machine stands on (`END_UNDER_CEILING_M`):
///   a port gizmo stood 0.3 m over its machine (`port_gizmo_pos`), which over a unit hung under
///   the ceiling (the air handlers, 2.5 m up) was in or over the floor above, and a run to it used
///   to rise through that floor and cross the upper storey. Since the 2026-10-21 follow-ups the
///   gizmos keep under the ceiling over their machine themselves (`gizmo_room`); this still holds
///   every end, a conduit node's too, under the ceiling over it.
/// - that ceiling is the one REALLY over the end from its floor (`RunSite::end_ceiling`: the
///   slab's underside, else the roof; the increment 7 follow-ups, 2026-10-22), not its storey's
///   service level: in the double-height greenhouse, open to its 6 m roof, the runs to the air
///   handlers g1 and g2 (hung 2.7 m up) ended at the level's 2.70 m, at the bottom of the unit,
///   short of its port; they rise to the port now, by a riser from the service height.
/// A run laid under the floor (`ConduitRun::under_floor`) does none of that: down, across, up.
pub(crate) fn route_run(site: &RunSite, run: &ConduitRun) -> (humanity_ship::conduits::ConduitRoute, f32, f32) {
    use humanity_ship::conduits::{add_slab_passthroughs, route_conduit, route_under_floor, ConduitKind};
    let kind = ConduitKind::for_resource(&run.kind);
    if run.under_floor {
        let floor = run.foot_a.min(run.foot_b);
        return (route_under_floor(run.a, run.b, kind, floor), floor, floor);
    }
    let (service_y, ceiling) = run_level(&site.levels, run.foot_a, run.foot_b);
    // Each end, kept under the ceiling over it from its floor.
    let keep = |p: Vec3, foot: f32| {
        let top = site.end_ceiling(p, foot, run_level(&site.levels, foot, foot).1) - END_UNDER_CEILING_M;
        if p.y > top { Vec3::new(p.x, top.max(foot), p.z) } else { p }
    };
    let (a, b) = (keep(run.a, run.foot_a), keep(run.b, run.foot_b));
    // The point under an end above the service height, where its riser leaves the run.
    let under = |p: Vec3| if p.y > service_y { Vec3::new(p.x, service_y, p.z) } else { p };
    let (ua, ub) = (under(a), under(b));
    let mut route = route_conduit(ua, ub, kind, service_y, site.shell_mat, &site.walls);
    if ua != a {
        route.points.insert(0, a);
    }
    if ub != b {
        route.points.push(b);
    }
    add_slab_passthroughs(&mut route, &site.slabs, site.origin);
    (route, service_y, ceiling)
}

/// The parts of a run's path `points` the build editor's cut-away draws (`cut`, ship homes
/// increment 7 review): what stands over the cut, in the cut zone (`CutAway::hides`), is left out
/// with the machines up there, and a leg passing out of that (a riser through the cut) is cut where
/// it does. Each part is a path of its own; with no cut, the whole path.
pub(crate) fn parts_under_cut(points: &[Vec3], cut: impl Into<crate::engine::editor::Cuts>) -> Vec<Vec<Vec3>> {
    let c = cut.into();
    if c.is_empty() {
        return vec![points.to_vec()];
    }
    // Where along p->q the drawn and the hidden meet (p and q on either side): halved to a
    // millimetre on a metre-long leg, which is all the eye can see.
    let edge = |p: Vec3, q: Vec3| {
        let (mut shown, mut hidden) = if c.hides(p) { (q, p) } else { (p, q) };
        for _ in 0..24 {
            let m = (shown + hidden) * 0.5;
            if c.hides(m) {
                hidden = m;
            } else {
                shown = m;
            }
        }
        shown
    };
    let mut parts = Vec::new();
    let mut part: Vec<Vec3> = Vec::new();
    for w in points.windows(2) {
        let (p, q) = (w[0], w[1]);
        match (c.hides(p), c.hides(q)) {
            (false, false) => {
                if part.is_empty() {
                    part.push(p);
                }
                part.push(q);
            }
            (false, true) => {
                if part.is_empty() {
                    part.push(p);
                }
                part.push(edge(p, q));
                parts.push(std::mem::take(&mut part));
            }
            (true, false) => part = vec![edge(p, q), q],
            (true, true) => {}
        }
    }
    if part.len() >= 2 {
        parts.push(part);
    }
    parts.retain(|p| p.len() >= 2);
    parts
}

/// Every machine's port gizmos (v0.625): (machine id, port index, the port, its world position,
/// `port_gizmo_pos`, kept inside the machine's home and storey aboard `ship`, `gizmo_room`), for
/// the viewport's drag-to-connect and the runs' ends (`conduit_runs`). Keyed by id (placements
/// may skip a machine whose catalog entry is missing), the type looked up by id.
pub(crate) fn port_picks(
    home: &humanity_ship::machines::MachineHome,
    placements: &[humanity_ship::machines::PlacedMachine],
    ship: Option<&ShipStructure>,
) -> Vec<(String, usize, humanity_core::utilities::Port, Vec3)> {
    let type_by_id: std::collections::HashMap<String, String> = home.all_instances().into_iter().map(|i| (i.id, i.machine)).collect();
    let mut pp = Vec::new();
    for p in placements {
        let Some(ty) = type_by_id.get(&p.id) else { continue };
        let Some(def) = home.catalog.get(ty) else { continue };
        let ports = def.derive_ports();
        let n = ports.len();
        let room = gizmo_room(ship, p);
        for (i, port) in ports.into_iter().enumerate() {
            pp.push((p.id.clone(), i, port, port_gizmo_pos(p, i, n, room)));
        }
    }
    pp
}

/// The zone of `ship` whose box holds `p` (world metres): its origin and its body. A home put away
/// holds nothing aboard.
fn zone_holding<'a>(ship: impl Into<Zones<'a>>, p: Vec3) -> Option<(Vec3, &'a humanity_ship::home_structure::HomeStructure)> {
    ship.into().over(p.x, p.z).find_map(|(_, z)| {
        let (o, b) = (z.origin_vec(), &z.body);
        let inside = p.x >= o.x
            && p.x <= o.x + b.width
            && p.z >= o.z
            && p.z <= o.z + b.depth
            && p.y >= o.y - humanity_ship::home_structure::STOREY_EPS
            && p.y <= o.y + b.height.max(1.0);
        inside.then_some((o, b))
    })
}

/// The floor of the storey `p` stands on (world metres, ship homes increment 7): in the zone whose
/// box holds it, the highest of that zone's storey floors at or under it. `fallback` (the
/// placement's own floor, its zone's) outside every zone. A machine's pipes leave from here.
pub(crate) fn storey_floor_at(ship: Option<&ShipStructure>, p: Vec3, fallback: f32) -> f32 {
    let Some((o, body)) = ship.and_then(|s| zone_holding(s, p)) else {
        return fallback;
    };
    let storeys = body.storeys();
    o.y + storeys[humanity_ship::home_structure::storey_index(&storeys, p.y - o.y)].floor
}

/// The ceiling over a room centred at `center` whose box tops out at `top` (world metres, ship homes
/// increment 7): the underside of a floor slab of its zone over the centre whose top is that height
/// (a room under a floor ends at the floor's top, `detect_rooms`, but its ceiling is the floor's
/// underside), else `top`.
pub(crate) fn ceiling_over<'a>(ship: impl Into<Zones<'a>>, center: Vec3, top: f32) -> f32 {
    let Some((o, body)) = zone_holding(ship, center) else {
        return top;
    };
    body.floors
        .iter()
        .filter(|s| (o.y + s.top - top).abs() < humanity_ship::home_structure::STOREY_EPS && s.contains(center.x - o.x, center.z - o.z))
        .map(|s| o.y + s.underside())
        .fold(top, f32::min)
}

/// Rebuild the home connection cylinders from the live machine layout (gui_state.home_machines
/// + room_bounds): one routed run per connection, between the two machines' pipe anchors. Uses
/// a cached unit cylinder + a material cached per material, so a per-frame rebuild never leaks.
/// Replaces the old static routed pipes -- connections now follow rooms. (v0.530)
///
/// Since 2026-10-04 a run's BODY is drawn in its real material (copper, rubber hose, a cord's
/// jacket; data/piping/pipe_materials.ron) and what it carries is said by MARKER BANDS from the
/// ship's marking scheme (ISO 14726; data/piping/marking_schemes.ron), at each end, past each
/// bend and every 6 m (engine::pipe_markers). The utility colour no longer paints the run.
pub(crate) fn rebuild_connection_objects(state: &mut EngineState) {
    use std::collections::HashMap;
    state.connection_objects.clear();
    state.connection_flow_paths.clear();
    state.clear_vessels.pipes.clear();
    // Record the marking mode this build uses FIRST, before any early return, so a home with no
    // pipes is not rebuilt every frame by `pipe_markers::rebuild_if_mode_changed`.
    let marking_mode = crate::engine::pipe_markers::wanted_mode(state);
    state.pipe_markers.built_mode = Some(marking_mode);
    let rooms: HashMap<String, humanity_ship::machines::RoomGeom> = state
        .gui_state
        .world.room_bounds
        .iter()
        .map(|rb| {
            (
                rb.id.clone(),
                humanity_ship::machines::RoomGeom {
                    center_x: (rb.min.x + rb.max.x) * 0.5,
                    center_z: (rb.min.z + rb.max.z) * 0.5,
                    floor_y: rb.min.y,
                    ceiling_y: rb.max.y,
                },
            )
        })
        .collect();
    if rooms.is_empty() {
        return;
    }
    // v0.538: box-mode absolute positioning when a ship home is active (mirrors
    // rebuild_machine_objects so the conduit anchors match the machine meshes). v0.754:
    // per-zone footprints; conduit NODES clamp into the whole ship's AABB (they carry no zone).
    // Every run of the layout, and what each CARRIES, for its marker bands (2026-10-04 review):
    // what the machine it leaves puts out (water leaving the purifier is potable water, leaving an
    // air handler condensate), else its connection kind, whose marker names only the group.
    let zone_rects = state.gui_state.build.ship_structure.as_ref().map(|s| s.zone_rects());
    let (runs, contents): (Vec<ConduitRun>, Vec<String>) = match &state.gui_state.homes.home_machines {
        Some(h) => {
            let placements = h.placements(&rooms, zone_rects.as_deref());
            let runs = conduit_runs(state.gui_state.build.ship_structure.as_ref(), h, &placements, &state.port_pick);
            let types = h.instance_types();
            let contents = runs.iter().map(|r| h.line_content(&types, &r.from, &r.kind).to_string()).collect();
            (runs, contents)
        }
        None => return,
    };

    // Rainbow emissive materials for the selected line's flow markers (v0.623), created once.
    // Moderate emissive (1.4) + some roughness so the little beads still READ AS SPHERES (a
    // gradient across the curve) instead of flat-bright discs -- the v0.622 markers were emissive
    // 3.0, which washed out the shading and looked inside-out ("inverted normals", operator).
    // They also WERE inside out, then and until 2026-10-03: `Mesh::sphere` was wound so the
    // opaque pipeline drew each bead's far inside (BUG-128). The emissive change stays (it is a
    // brightness choice, not a flip); the winding is fixed in the mesh itself.
    if state.flow_rgb_mats.is_empty() {
        for k in 0..16u32 {
            let h = k as f32 / 16.0;
            let (r, g, b) = hsv_to_rgb(h, 0.85, 1.0);
            let m = gpu!(state).renderer.add_material_full([r, g, b, 1.0], 0.0, 0.55, 0.0, crate::renderer::light::mark(1.4));
            state.flow_rgb_mats.push(m);
        }
    }
    if runs.is_empty() {
        return;
    }
    // Cached unit cylinder mesh (+Y, base at origin, radius 0.05, height 1) -- reused for every
    // conduit segment + fitting, scaled/rotated, so a rebuild never leaks.
    let cyl = match state.connection_cyl {
        Some(m) => m,
        None => {
            let gpu = gpu!(state);
            let m = gpu
                .renderer
                .add_mesh(Mesh::cylinder(&gpu.renderer.device, 0.05, 1.0, 16));
            state.connection_cyl = Some(m);
            m
        }
    };
    // Home geometry for routing (v0.536): run conduits UP to a service height near the ceiling
    // and ACROSS in Manhattan legs (never a straight diagonal through the room -- the operator's
    // "the straight lines that pass through everything is wrong"), placing material-aware
    // passthroughs where a run crosses an interior wall. v0.754 (multi-zone): the service
    // height + shell material come from the HOME zone (one shared service level), and the
    // wall-passthrough list is EVERY zone's walls shifted to WORLD coords so a run through any
    // zone gaskets where it crosses that zone's walls (`run_site`).
    // Ship homes increment 7: the service level is per STOREY of the home zone (`service_levels`,
    // `run_level`): a run hangs under the ceiling of the lower storey its ends stand on, the
    // underside of the floor above, and reaches a machine upstairs by a riser through that floor
    // under it (sleeved; `route_run`). With no slab there is the one level there always was.
    let site = run_site(state.gui_state.build.ship_structure.as_ref());
    // The build editor's cut-away (`HomeDraw::cut`, set before this rebuild): the parts of a run
    // over its cut are left out with the machines up there (`parts_under_cut`).
    let cut = state.home_draw.cut.clone();
    const CYL_R: f32 = 0.05; // the unit cylinder's modeled radius
    // The pipes you can look into (clear_pipes.rs): water's and the bead pipe, as Settings has it.
    let clear = crate::engine::clear_vessels::clear_kinds(state);
    // Dedup the support fittings ACROSS all connections (v0.626): many pipes share the same service-
    // height run, so without this their ceiling hangers + wall gaskets stack at the SAME spot --
    // invisible overlap that still costs polygons (the operator's "brackets overlap, more polys than
    // we should"). Key by rounded position so one bracket serves all pipes passing that point.
    let mut placed_fittings: HashMap<(i32, i32, i32), ()> = HashMap::new();
    // The marker bands of every run, gathered per colour and uploaded once after the loop.
    let mut bands = crate::engine::pipe_markers::BandBatch::default();
    for (run, content) in runs.iter().zip(&contents) {
        let (from_id, to_id, kind_str) = (&run.from, &run.to, &run.kind);
        let kind = humanity_ship::conduits::ConduitKind::for_resource(kind_str);
        let (route, service_y, ceiling) = route_run(&site, run);
        let parts = parts_under_cut(&route.points, cut.clone());
        // Stash the routed path + the from/to ids, so the SELECTED machine's connections animate
        // their flow markers (v0.623) while every other pipe stays a quiet static line.
        for part in parts.iter().filter(|p| p.len() >= 2) {
            if state.connection_flow_sphere.is_none() {
                let gpu = gpu!(state);
                let s = gpu.renderer.add_mesh(Mesh::sphere(&gpu.renderer.device, 0.10, 10, 10));
                state.connection_flow_sphere = Some(s);
            }
            state.connection_flow_paths.push((part.clone(), from_id.clone(), to_id.clone()));
        }

        // Pipe BODY: its real material (2026-10-04, data/piping/pipe_materials.ron): copper tube,
        // rubber hose, a cord's or a data cable's jacket. No marking standard colours the wall
        // material (findings F28); what the run carries is said by its marker bands below. Until
        // then (v0.623) the whole run was painted, faintly glowing, in its utility colour.
        // `body_look` is the one place that choice is made, so its test checks what is drawn.
        let body = humanity_ship::pipe_materials::pipe_materials().body_look(kind_str);
        let pipe_mat = match state.connection_mats.get(&body.key) {
            Some(&m) => m,
            None => {
                let m = gpu!(state).renderer.add_material_full(body.linear, body.metallic, body.roughness, 0.0, 0.0);
                state.connection_mats.insert(body.key.clone(), m);
                m
            }
        };
        // The run's marker bands: generated from what it carries, never typed by anyone. A run under the
        // floor has none: nobody sees it.
        for part in parts.iter().filter(|_| !run.under_floor) {
            bands.add_run(part, content, kind.radius(), marking_mode);
        }
        let rscale = kind.radius() / CYL_R;
        let look = clear.iter().find(|p| !run.under_floor && &p.kind == kind_str);
        if let Some(look) = look {
            crate::engine::clear_pipes::lay(state, look, run, &parts, cut.is_empty(), kind.radius(), pipe_mat);
        }
        // The routed pipe: one cylinder per leg (up, across, across, down).
        for seg in parts.iter().filter(|_| look.is_none()).flat_map(|part| part.windows(2)) {
            let (p, q) = (seg[0], seg[1]);
            let diff = q - p;
            let len = diff.length();
            if len < 1e-4 {
                continue;
            }
            let rot = Quat::from_rotation_arc(Vec3::Y, diff / len);
            state
                .connection_objects
                .push((cyl, pipe_mat, p, rot, Vec3::new(rscale, len, rscale)));
        }
        // Procedural support structures: a ceiling hanger at each service-height bracket + a
        // material-aware gasket collar at each wall passthrough. The fitting colour comes from the
        // material it attaches to, so a steel vs wood wall reads differently.
        for f in route.fittings.iter().filter(|f| !cut.hides(f.at)) {
            // Skip a fitting whose spot is already bracketed by another pipe's run (v0.626 dedup).
            let pos_key = ((f.at.x * 5.0) as i32, (f.at.y * 5.0) as i32, (f.at.z * 5.0) as i32);
            if placed_fittings.insert(pos_key, ()).is_some() {
                continue;
            }
            let fkey = format!("fitting:{}", f.material);
            let fmat = match state.connection_mats.get(&fkey) {
                Some(&m) => m,
                None => {
                    let col = match f.material {
                        1 => [0.58, 0.60, 0.65, 1.0], // steel
                        2 => [0.64, 0.64, 0.62, 1.0], // concrete
                        3 => [0.52, 0.37, 0.22, 1.0], // wood
                        _ => [0.50, 0.52, 0.56, 1.0],
                    };
                    let m = gpu!(state).renderer.add_material_typed(col, 0.6, 0.4, f.material as f32);
                    state.connection_mats.insert(fkey.clone(), m);
                    m
                }
            };
            match f.kind {
                humanity_ship::conduits::FittingKind::Bracket => {
                    // Ceiling hanger (a thin post up to the ceiling) for the horizontal service
                    // runs, which hang at the service height; the vertical drops and risers are
                    // held at their ends, so skip them (a riser to a machine upstairs climbs past
                    // the service height, and a bracket on it is no hanger's). Up to the ceiling
                    // really over it (`RunSite::hanger_top`): the greenhouse's roof at 6 m.
                    if (f.at.y - service_y).abs() <= 0.1 {
                        let drop = (site.hanger_top(f.at, ceiling) - f.at.y).max(0.05);
                        state.connection_objects.push((
                            cyl,
                            fmat,
                            f.at,
                            Quat::IDENTITY,
                            Vec3::new(0.5, drop, 0.5),
                        ));
                    }
                }
                humanity_ship::conduits::FittingKind::Passthrough => {
                    // A short gasket collar straddling the wall at the crossing.
                    state.connection_objects.push((
                        cyl,
                        fmat,
                        f.at - Vec3::new(0.0, 0.12, 0.0),
                        Quat::IDENTITY,
                        Vec3::new(2.4, 0.24, 2.4),
                    ));
                }
                humanity_ship::conduits::FittingKind::Elbow => {}
            }
        }
    }
    // One merged mesh per band colour, each in its own slot (replaced in place next time).
    bands.flush(state);
}

/// Recompute the door/window panel placements from the live HomeStructure (v0.537). Called after
/// a structure rebuild + on load. Preserves the per-panel open fraction when the panel COUNT is
/// unchanged (so editing a far wall does not slam every door shut); otherwise resets to closed.
/// Corridor-mouth door pairs (v0.795) are part of the same list -- `ship_panel_placements`
/// appends them -- so a corridor add/move/remove in the editor re-derives its doors right here,
/// and their open fractions live in the same `door_panels` Vec as every other door's.
pub(crate) fn rebuild_door_panels(state: &mut EngineState) {
    // v0.754: every zone's doors, at world positions (per-zone origin offsets).
    let placements = match &state.gui_state.build.ship_structure {
        Some(ship) => humanity_ship::door_panels::ship_panel_placements(ship),
        None => Vec::new(),
    };
    if placements.len() == state.door_panels.len() {
        for (i, p) in placements.into_iter().enumerate() {
            state.door_panels[i].0 = p;
        }
    } else {
        state.door_panels = placements.into_iter().map(|p| (p, 0.0)).collect();
    }
    // Reset every manual door to CLOSED on a structural rebuild (v0.567). This runs only on a
    // structure edit / world load (build mode, orbit cam), never while walking, so we deliberately
    // do NOT trust positional parallelism across an edit -- an open-flag must never land on the
    // wrong door just because the opening count happened to stay equal.
    state.door_manual_open = vec![false; state.door_panels.len()];
    // Reset live lock state to each door's AUTHORED states on a rebuild (v0.570), parallel to
    // door_panels. Same reasoning as the manual-open reset above.
    state.door_locks = state
        .door_panels
        .iter()
        .map(|(p, _)| p.locks.iter().map(|l| l.state).collect())
        .collect();
    // Each door's swing (rung 2b's follow-up) stays beside its open fraction, which the rebuild
    // keeps while the door count holds; a new door swings the way its hinge turns until opened.
    state.door_swing.resize(state.door_panels.len(), Default::default());
    note_landing_doors(state);
}

/// Mark which doors stand at an elevator's landing (`HomeDraw::landing_doors`), from the doors and
/// elevators the ship has now: `footing::lift_landing_open` answers Some for those whatever the car
/// does. Called wherever the doors are placed, so the frame asks the elevators about these only.
fn note_landing_doors(state: &mut EngineState) {
    let no_cars = crate::engine::footing::ElevatorCars::new();
    state.home_draw.landing_doors = match state.gui_state.build.ship_structure.as_ref() {
        Some(ship) => {
            let index = humanity_ship::zone_finder::ZoneIndex::of(ship);
            let at_a_lift = |p: &humanity_ship::door_panels::PanelPlacement| crate::engine::footing::lift_landing_open(index.on(ship), &no_cars, p.center).is_some();
            state.door_panels.iter().map(|(p, _)| at_a_lift(p)).collect()
        }
        None => Vec::new(),
    };
}

/// Where door `p` is heading this frame, 0 shut to 1 open (`open` is where it is now). A window,
/// a door styled "fixed" or a locked door stays shut. An elevator's LANDING door whose car is not
/// at its landing (`landing` Some(false), `footing::lift_landing_open`; ship homes increment 7
/// review) stays shut, so it never opens onto an empty shaft: the shaft is gated whatever the door
/// does (`footing::elevator_gates`), and before this the upper lobby's door (U11) slid open at a
/// player's approach with the car at the bottom. Otherwise a manual door opens while toggled at its
/// panel (`manual_open`), and an auto door by its nearest actor's distance `dist`
/// (`door_anim::auto_open_target`). A door at no landing (`landing` None) or at one with the car
/// there opens as it always has.
pub(crate) fn door_target(
    p: &humanity_ship::door_panels::PanelPlacement,
    open: f32,
    locked_now: bool,
    manual_open: bool,
    landing: Option<bool>,
    dist: f32,
) -> f32 {
    let operable = !p.is_window && humanity_systems::door_anim::is_operable(&p.style);
    if !operable || locked_now || landing == Some(false) {
        0.0
    } else if !p.auto_open {
        // A MANUAL door (v0.564) opens only when toggled at its control panel (v0.567).
        if manual_open { 1.0 } else { 0.0 }
    } else {
        // Proximity + hysteresis (v0.540, pure + tested in door_anim since v0.795).
        humanity_systems::door_anim::auto_open_target(dist, p.open_dist, open)
    }
}

/// THE ELEVATOR CARS' running clearance (metres a side, ship homes increment 7 review): each car is
/// drawn this much inside its footprint, which is what the landing gates close round and what a
/// rider stands on (`footing::elevator_gates`, `Footing`). It keeps the car's ends off the shaft
/// frame's posts, whose outer faces are the footprint's edge, so the two never share a face and
/// flicker. 2 cm, about the gap a real car keeps from a landing's sill. The car used to be drawn at
/// 0.85 of its footprint, a 13 cm gap a side round a floor that is solid to its edge.
pub(crate) const CAR_CLEARANCE_M: f32 = 0.02;
/// The elevator car's floor slab's thickness (metres); its top is the floor a rider stands on.
const CAR_THICK_M: f32 = 0.15;

/// Every elevator car to draw (v0.590; moved here from lib.rs in the increment 7 review): (where,
/// its turn, its scale for the unit box), one per elevator of the ship (`ship::lifts::lifts`, the same
/// list the cars ride on and the gates stand round), its floor's top at the car's height (`cars`),
/// the slab its footprint less `CAR_CLEARANCE_M` a side. A car the editor's cut-away hides (`cut`:
/// at or over the cut, standing on the floor above) is left out.
pub(crate) fn elevator_car_poses<'a>(
    ship: impl Into<humanity_ship::zone_finder::Zones<'a>>,
    cars: &crate::engine::footing::ElevatorCars,
    cut: impl Into<crate::engine::editor::Cuts>,
) -> Vec<(Vec3, Quat, Vec3)> {
    let cut = cut.into();
    humanity_ship::lifts::lifts(ship)
        .into_iter()
        .filter_map(|lift| {
            let top = lift.base.y + cars.get(&lift.key).map_or(0.0, |e| e.0);
            if cut.hides(Vec3::new(lift.base.x, top, lift.base.z)) {
                return None;
            }
            let (w, _, d) = lift.ty.size;
            // box_xyz is y-bottom-origin + XZ-centred: the slab's TOP sits at the car's floor.
            let pos = Vec3::new(lift.base.x, top - CAR_THICK_M, lift.base.z);
            let scale = Vec3::new(w - 2.0 * CAR_CLEARANCE_M, CAR_THICK_M, d - 2.0 * CAR_CLEARANCE_M);
            Some((pos, Quat::from_rotation_y(lift.yaw), scale))
        })
        .collect()
}

/// The chairs that are not where they were put: one pulled out to sit on, being pushed back in, or left
/// out is drawn where it is (`interact::InteractRuntime::chairs`, BUG-298). Each machine's number, and
/// how far it is off.
pub(crate) fn slid_chairs(state: &EngineState) -> Vec<(usize, Vec3)> {
    let labels = &state.gui_state.build.machine_labels;
    state.interact.chairs.iter().filter_map(|c| labels.iter().position(|l| l.machine_id == c.machine_id).map(|i| (i, c.offset()))).collect()
}

/// Machine `i` where it stands, in home metres, drawn with `slot`.
fn machine_placed(state: &EngineState, i: usize, (mesh, material): Slot, slid: &[(usize, Vec3)]) -> Option<RenderObject> {
    let &(_, _, pos, yaw) = state.machine_objects.get(i)?;
    let off = slid.iter().find(|s| s.0 == i).map_or(Vec3::ZERO, |s| s.1);
    // v0.633 machine yaw
    Some(RenderObject { fade: 0.0, position: pos + off, rotation: Quat::from_rotation_y(yaw.to_radians()), scale: Vec3::ONE, mesh, material })
}

/// All that machine `i` is drawn as, in home metres: each material its model has.
pub(crate) fn machine_whole(state: &EngineState, i: usize, slid: &[(usize, Vec3)]) -> Vec<RenderObject> {
    let first = state.machine_objects.get(i).map(|&(mesh, material, ..)| (mesh, material));
    let more = state.home_draw.machine_parts.iter().filter(|p| p.machine == i).map(|p| p.slot);
    first.into_iter().chain(more).filter_map(|slot| machine_placed(state, i, slot, slid)).collect()
}

/// Push this frame's home machines and their screens into `out` (the render loop, lib.rs), but
/// those the build editor's cut-away leaves out (`HomeDraw::cut`, ship homes increment 7 review):
/// each by where it stands, its placement (a sphere's centre), which its screen's quad shares
/// (`screens::Screens::push_render_objects`). Before this the upper floor's furniture and screens
/// drew in the air over the cut.
/// A model's clear glass goes to `clear`, the list drawn over the solid things.
pub(crate) fn push_home_machines(state: &EngineState, out: &mut Vec<RenderObject>, clear: &mut Vec<RenderObject>) {
    let cut = &state.home_draw.cut;
    let shown = |at: Vec3| !cut.hides(at);
    let slid = slid_chairs(state);
    let placed = |i: usize, slot: Slot| machine_placed(state, i, slot, &slid).filter(|o| shown(o.position));
    out.extend(state.machine_objects.iter().enumerate().filter_map(|(i, &(mesh, material, ..))| placed(i, (mesh, material))));
    // And what its model has besides (`HomeDraw::machine_parts`).
    for part in &state.home_draw.machine_parts {
        let list = if part.clear { &mut *clear } else { &mut *out };
        list.extend(placed(part.machine, part.slot));
    }
    // In-world screens (rung 2): the display quad of every placed machine with a `screen` def,
    // drawn with the body's own position + yaw. Hidden with the machines, since each sits on one.
    let first = out.len();
    // Dark while a copy of a home is pictured for others: a screen shows the pages of whoever stands there.
    if !state.gui_state.homes.look.screens_dark() {
        state.screens.push_render_objects(out);
    }
    // And each mirror's glass (2026-11-21, engine/mirrors.rs), cut away with the machines too.
    crate::engine::mirrors::push_render_objects(&state.mirrors, out);
    if !cut.is_empty() {
        let screens: Vec<RenderObject> = out.drain(first..).filter(|o| shown(o.position)).collect();
        out.extend(screens);
    }
}

/// Is door `panel` currently locked, using its LIVE lock states when present (v0.570)? A door with
/// locks is locked iff any live lock is not open; an empty lock list falls back to the legacy
/// `panel.locked` bool, so v0.567 doors are unchanged. `live` is `door_locks[i]`.
pub(crate) fn door_locked_now(
    panel: &humanity_ship::door_panels::PanelPlacement,
    live: Option<&Vec<humanity_ship::lock_types::LockState>>,
) -> bool {
    if panel.locks.is_empty() {
        return panel.locked;
    }
    match live {
        Some(states) if states.len() == panel.locks.len() => states.iter().any(|s| !s.is_open()),
        _ => panel.locks.iter().any(|l| !l.state.is_open()), // fall back to authored
    }
}

/// The room point-lights to upload (v0.571, refined v0.572). A home's PLACED lights (resolved from
/// light_types.ron + per-instance overrides) take over once ANY are placed; otherwise the crude
/// `auto` one-per-room fill is used, and ONLY when GI is on. Rationale (operator v0.572 feedback):
/// the auto fill is a single bright point light at room centre that reads as an ugly "sun spotlight"
/// pool -- so once the operator places their own lights, we drop it entirely (their lights ARE the
/// room lighting; the directional SUN, gated separately by GI, still provides the even base when GI
/// is on). With NO placed lights the old behaviour is unchanged (auto fill when GI on, dark when off).
///
/// OPEN PLOTS (ship homes increment 5b): when `ship.open.lit` names an open plot drawn as a
/// neighbour's, that plot's design lights are added at it (`open_plot_lights`), whatever else is
/// lit. They light the neighbour's plot only, so they never decide whether this ship's own rooms
/// get the auto fill; and they are no zone's lights, so no meter counts them
/// (`ShipStructure::lighting_watts`, the house lighting consumer in lib.rs).
pub(crate) fn home_lights(
    ship: Option<&ShipStructure>,
    auto: impl FnOnce() -> Vec<crate::renderer::light::RoomLight>,
    gi_on: bool,
) -> Vec<crate::renderer::light::RoomLight> {
    use crate::renderer::light::RoomLight;
    // v0.754: EVERY zone's placed lights, each offset by its zone's world origin; none of a home
    // put away (ship homes increment 2, `ShipStructure::put_home_away`): it lights nothing aboard.
    let placed: Vec<RoomLight> = ship
        .map(|s| {
            s.zones
                .iter()
                .enumerate()
                .filter(|(zi, _)| !s.is_away_home(*zi))
                .flat_map(|(_, z)| placed_room_lights(&z.body.lights, z.origin_vec()))
                .collect()
        })
        .unwrap_or_default();
    // Any placed lights -> the home is manually lit, no auto centre-spot. Else auto fill if GI on.
    let mut lights = if !placed.is_empty() {
        placed
    } else if gi_on {
        auto()
    } else {
        Vec::new()
    };
    if let Some(s) = ship {
        lights.extend(open_plot_lights(s));
    }
    lights
}

/// The lit open plot's own design lights, at its plot (ship homes increment 5b, `home_lights`):
/// none unless `ship.open.lit` names a plot that is in `ship.open.plots` and drawn as a
/// neighbour's (`NeighbourView::design_lights_of`, the shipped design of its kind, about 35
/// lights for the homestead). The neighbours' view is asked for only when a plot is lit.
pub(crate) fn open_plot_lights(ship: &ShipStructure) -> Vec<crate::renderer::light::RoomLight> {
    let Some(lit) = ship.open.lit.as_deref().filter(|p| ship.open.plots.contains(*p)) else {
        return Vec::new();
    };
    let view = humanity_ship::neighbours::neighbour_view(ship);
    match view.design_lights_of(lit) {
        Some((lights, origin)) => placed_room_lights(lights, origin),
        None => Vec::new(),
    }
}

/// Every switched-on light of `lights` (placed in a body's own metres) as the lights the renderer
/// draws, offset by `o`, the body's origin: a point, a spot, or a strip's line segments, each
/// resolved through light_types.ron with its per-instance overrides. A light of an unknown type
/// is left out. `home_lights` for each zone, `open_plot_lights` for an open plot's design, and
/// `engine::neighbour_rooms` for the lamps of the neighbours whose rooms are lit in your game.
pub(crate) fn placed_room_lights(lights: &[humanity_ship::home_structure::PlacedLight], o: Vec3) -> Vec<crate::renderer::light::RoomLight> {
    use crate::renderer::light::{LightKind, RoomLight};
    lights.iter().filter(|l| l.on).filter_map(move |l| {
        let t = crate::renderer::light::light_type(&l.type_id)?;
        let c = l.color.unwrap_or(t.color);
        let pos = Vec3::new(l.pos.0, l.pos.1, l.pos.2) + o;
        let color = [c.0, c.1, c.2];
        let intensity = t.intensity(l.lumens.unwrap_or(t.lumens), color);
        let range = l.range.unwrap_or(t.range);
        Some(match t.kind {
            LightKind::Spot => {
                let dir = Vec3::new(l.dir.0, l.dir.1, l.dir.2);
                vec![RoomLight::spot(pos, color, intensity, range, dir, t.cone_inner_deg, t.cone_outer_deg)]
            }
            // A strip is a LINE LIGHT (v0.786, operator: "make the
            // full length of the bar emit light onto surfaces"):
            // one segment light per sampled leg, each lit from its
            // closest point in the shader. Intensity is split
            // across segments by length so the strip's total
            // output matches its dial (energy conservation).
            // Emission follows the SAME subdivided curve as the
            // rendered tube (v0.792) -- it used to follow the
            // straight CONTROL polyline, so a curved strip's
            // rounded sections glowed without lighting anything
            // (operator screenshot). strip_emission_segments caps
            // the per-strip segment count so a 100-subdivision
            // strip can't flood the (uncapped, v0.782) light
            // buffer with useless segments.
            LightKind::Bar => {
                let (pts, sub): (Vec<Vec3>, u32) = if l.path.is_empty() {
                    // Pathless: the classic straight bar of the
                    // type's length along the horizontal dir. A
                    // straight segment has nothing to subdivide.
                    let flat = Vec3::new(l.dir.0, 0.0, l.dir.2);
                    let axis = if flat.length_squared() > 1e-4 {
                        flat.normalize()
                    } else {
                        Vec3::X
                    };
                    let half = t.length_m.max(0.3) * 0.5;
                    (vec![pos - axis * half, pos + axis * half], 0)
                } else {
                    (
                        std::iter::once(pos)
                            .chain(l.path.iter().map(|p| Vec3::new(p.0, p.1, p.2) + o))
                            .collect(),
                        l.subdivision,
                    )
                };
                crate::renderer::light::strip_emission_segments(&pts, sub)
                    .into_iter()
                    .map(|(a, b, share)| {
                        RoomLight::line(a, b, color, intensity * share, range)
                    })
                    .collect()
            }
            _ => vec![RoomLight::point(pos, color, intensity, range).panel(t.panel_m)],
        })
    })
    .flatten()
    .collect()
}

/// How near a door is drawn of its boxes, metres.
const LEAF_NEAR_M: f32 = 20.0;

/// Per-frame: emit the door/window panels (v0.537), each where its easing left it this frame. A
/// door eases open as an actor approaches (v0.795: the nearest of local player / remote players /
/// creatures) by its data-driven style via systems::door_anim, in engine/doors.rs `tick`, the
/// frame's doors stage, since the headless sim runner's increment 3 (2026-11-15; it ran here, so
/// it paused whenever the home was not drawn); a window is a fixed glass pane. Corridor-mouth
/// door pairs (v0.795) are ordinary entries in the same list, so they animate + collide with zero
/// extra machinery here. Reuses one cached unit-box mesh + a slab + a glass material
/// (scaled/rotated/animated per frame), so nothing leaks. Doors go to the opaque pass, glass to
/// the transparent pass.
pub(crate) fn render_door_panels(
    state: &mut EngineState,
    opaque: &mut Vec<RenderObject>,
    transparent: &mut Vec<RenderObject>,
    ring_lines: &mut Vec<crate::renderer::line::LineVertex>,
    dt: f32,
) {
    if state.door_panels.is_empty() {
        return;
    }
    let mesh = match state.door_panel_mesh {
        Some(m) => m,
        None => {
            let gpu = gpu!(state);
            let m = gpu.renderer.add_mesh(Mesh::soft_box(&gpu.renderer.device, 1.0, 1.0, 1.0));
            state.door_panel_mesh = Some(m);
            m
        }
    };
    let slab_mat = match state.door_slab_mat {
        Some(m) => m,
        None => {
            // theme-exempt: world-object material, not a themed UI surface.
            let m = gpu!(state).renderer.add_material_typed([0.36, 0.38, 0.43, 1.0], 0.3, 0.5, 1.0);
            state.door_slab_mat = Some(m);
            m
        }
    };
    let glass_mat = match state.door_glass_mat {
        Some(m) => m,
        None => {
            // Clear, as the glass walls it stands in, and with no light of its own.
            let m = gpu!(state).renderer.add_material_full(humanity_ship::home_structure::GLASS_ROOF_RGBA, 0.0, 0.08, 1.0, 0.0);
            state.door_glass_mat = Some(m);
            m
        }
    };
    // Energy + nanowall door materials (v0.554), all rendered in the transparent pass: an ENERGY
    // door is a glowing FIELD -- green while operable, red while LOCKED; a NANOWALL is a metallic
    // semi-transparent surface you see through as it dissolves open.
    let energy_open_mat = match state.door_energy_open_mat {
        Some(m) => m,
        None => {
            // theme-exempt: glowing green energy field.
            let m = gpu!(state).renderer.add_material_full([0.20, 1.0, 0.40, 0.42], 0.0, 0.3, 1.0, ENERGY_GLOW);
            state.door_energy_open_mat = Some(m);
            m
        }
    };
    let energy_locked_mat = match state.door_energy_locked_mat {
        Some(m) => m,
        None => {
            // theme-exempt: glowing red energy field (locked).
            let m = gpu!(state).renderer.add_material_full([1.0, 0.18, 0.20, 0.50], 0.0, 0.3, 1.0, ENERGY_GLOW);
            state.door_energy_locked_mat = Some(m);
            m
        }
    };
    let nanowall_mat = match state.door_nanowall_mat {
        Some(m) => m,
        None => {
            // theme-exempt: metallic gray nanowall, semi-transparent.
            let m = gpu!(state).renderer.add_material_full([0.62, 0.64, 0.70, 0.60], 0.85, 0.15, 1.0, 0.008);
            state.door_nanowall_mat = Some(m);
            m
        }
    };
    // Nanowall shimmer (v0.554): drift the metallic gray + emissive over time so the surface reads
    // as a live, shifting "water" field rather than a static slab. One shared-material write/frame.
    state.door_anim_time += dt.max(0.0);
    let shimmer = 0.5 + 0.5 * (state.door_anim_time * 1.6).sin();
    let g = 0.58 + 0.10 * shimmer;
    gpu!(state).renderer.update_material_full(nanowall_mat, [g * 0.94, g, g * 1.06, 0.60], 0.85, 0.10 + 0.08 * shimmer, 1.0, 0.004 + 0.008 * shimmer);
    // v0.547: per-door open distance. The interaction ring shows it in build mode / dev overlay.
    // The ring is a constant-width LINE circle now (v0.568), so there is no polygon-ring mesh.
    let show_widgets = state.gui_state.build.construction_active || state.gui_state.build.construction_dev_overlay;
    let locks_live = state.door_locks.clone();
    // The editor's cut-away leaves out the doors over its cut (they still open and close: only
    // their drawing goes), with their rings, panels and locks.
    let cut = state.home_draw.cut.clone();
    // Drawn where the doors' easing left them this frame (engine/doors.rs `tick`, the frame's doors
    // stage, before this draw list): the open fraction and the side each hand-opened door swings to.
    for (di, (p, open)) in state.door_panels.iter().enumerate() {
        let open = *open;
        // An operable DOOR opens on approach; a window or a "fixed"-styled opening stays shut
        // (v0.538: consult door_anim::is_operable so a door explicitly styled "fixed" does not
        // chase an open target it can never animate to).
        let operable = !p.is_window && humanity_systems::door_anim::is_operable(&p.style);
        // Is the door LOCKED right now (v0.570)? Live lock states if present, else the legacy bool.
        let locked_now = door_locked_now(p, locks_live.get(di));
        let drawn = !cut.hides(p.center);
        // Interaction-distance ring on the floor at the door (v0.547), drawn as a LINE circle
        // (v0.565, operator's idea -- like the orbit paths) so its width is CONSTANT regardless of
        // radius, instead of a polygon strip that thickened as open_dist grew.
        if drawn && show_widgets && operable && p.auto_open {
            const RING_COL: [f32; 4] = [0.35, 0.85, 1.0, 0.9]; // cyan
            // On the door's own floor (ship homes increment 7: an upstairs door's ring upstairs).
            crate::renderer::line::push_circle(
                ring_lines, [p.center.x, p.center.y + 0.04, p.center.z], p.open_dist, RING_COL, 72,
            );
        }
        // Wall-mounted CONTROL PANEL beside a manual/controlled door (v0.567): a glowing tech panel
        // the player walks up to and presses E. Green while openable, red while LOCKED. Routed to the
        // transparent pass since it glows. Drawn before the door's hidden-check so it always shows.
        // Only on a MANUAL door -- an auto door opens by itself, so its panel would be a dead control.
        // A pressure door has its wheel instead, and its gauge beside it.
        let clamped = humanity_systems::door_anim::leaf_of(&p.style).and_then(|l| l.clamped.as_ref());
        if drawn && p.control_panel && !p.auto_open && clamped.is_none() {
            let cp = p.control_panel_pos;
            let mat = if locked_now { energy_locked_mat } else { energy_open_mat };
            transparent.push(RenderObject { fade: 0.0,
                position: Vec3::new(cp.x, cp.y - 0.14, cp.z),
                rotation: p.rotation,
                scale: Vec3::new(0.18, 0.28, 0.06),
                mesh,
                material: mat,
            });
        }
        // Lock indicators (v0.570): a small box per lock on the door face -- RED locked, GREEN
        // unlocked, GREY broken. Shows whether (and how) a door is secured even without a panel.
        // Doors only -- a window is a fixed pane (locks on a hand-authored window are inert).
        if drawn && !p.is_window {
            for (li, lock) in p.locks.iter().enumerate() {
                let st = locks_live.get(di).and_then(|v| v.get(li)).copied().unwrap_or(lock.state);
                let lm = match st {
                    humanity_ship::lock_types::LockState::Locked => energy_locked_mat,
                    humanity_ship::lock_types::LockState::Unlocked => energy_open_mat,
                    humanity_ship::lock_types::LockState::Broken => slab_mat,
                };
                transparent.push(RenderObject { fade: 0.0,
                    position: Vec3::new(lock.pos.x, lock.pos.y - 0.05, lock.pos.z),
                    rotation: p.rotation,
                    scale: Vec3::new(0.1, 0.1, 0.05),
                    mesh,
                    material: lm,
                });
            }
        }
        let m = humanity_systems::door_anim::panel_motion(&p.style, open, p.size.x, p.size.y);
        // A leaf that slides away is gone once open, into its wall; a greenhouse's hangs in front of the
        // glass and is still there to see.
        if (m.hidden && !p.glazed.is_some_and(|g| g.hangs)) || !drawn {
            continue;
        }
        let hinge_rot = Quat::from_rotation_y(m.hinge * state.door_swing.get(di).map_or(1.0, |s| s.side));
        let world_off = p.rotation * Vec3::new(m.offset.0, m.offset.1, m.offset.2);
        let c = p.center + world_off;
        let pos = p.hinge + hinge_rot * (c - p.hinge);
        let rot = hinge_rot * p.rotation;
        let scale = Vec3::new(p.size.x * m.scale.0, p.size.y * m.scale.1, p.size.z * m.scale.2);
        // A GREENHOUSE'S DOOR: a pane in a metal frame over a kick board (`PanelPlacement::pieces`).
        if let (Some(g), Some(pieces)) = (p.glazed, p.pieces()) {
            // Its pane as clear as the wall's beside it, and drawn as that is (`homestead_material_walls`).
            let pane_mat = match state.door_pane_mats.get(&g.glass) {
                Some(m) => *m,
                None => {
                    let m = gpu!(state).renderer.add_material_full(humanity_ship::home_structure::HomeStructure::material_color(g.glass), 0.0, 0.1, 1.0, 0.0);
                    state.door_pane_mats.insert(g.glass, m);
                    m
                }
            };
            for piece in pieces {
                let at = Vec3::new(piece.foot.x * m.scale.0, piece.foot.y * m.scale.1, piece.foot.z);
                let obj = RenderObject {
                    fade: 0.0,
                    position: pos + rot * at,
                    rotation: rot,
                    scale: Vec3::new(piece.size.x * m.scale.0, piece.size.y * m.scale.1, piece.size.z),
                    mesh,
                    material: if piece.glass { pane_mat } else { slab_mat },
                };
                if piece.glass { &mut *transparent } else { &mut *opaque }.push(obj);
            }
            continue;
        }
        // WHAT ITS LEAF IS MADE OF (`door_anim::leaf_of`): its boxes near the camera, one slab in its colour from farther off.
        if let Some(leaf) = humanity_systems::door_anim::leaf_of(&p.style).filter(|_| !p.is_window) {
            let material = match state.door_leaf_mats.get(&p.style) {
                Some(m) => *m,
                None => {
                    let (r, g, b) = leaf.color;
                    // theme-exempt: world-object material, not a themed UI surface.
                    let m = gpu!(state).renderer.add_material_full([r, g, b, 1.0], leaf.metallic, leaf.roughness, if leaf.metallic > 0.1 { 1.0 } else { 0.0 }, 0.0);
                    state.door_leaf_mats.insert(p.style.clone(), m);
                    m
                }
            };
            if (p.center - state.camera.position).length_squared() > LEAF_NEAR_M * LEAF_NEAR_M {
                opaque.push(RenderObject { fade: 0.0, position: pos, rotation: rot, scale, mesh, material });
                continue;
            }
            // A shutter's slats go up as they are; any other leaf moves whole.
            let rolls = leaf.slat_m > 0.0;
            let from = if rolls { p.center } else { pos };
            for piece in humanity_systems::door_leaf::pieces(p.size, leaf) {
                let Some(piece) = (if rolls { humanity_systems::door_leaf::rolled_up(piece, open * p.size.y, p.size.y) } else { Some(piece) }) else { continue };
                opaque.push(RenderObject {
                    fade: 0.0,
                    position: from + rot * piece.foot,
                    rotation: rot * glam::Quat::from_rotation_z(piece.tilt),
                    scale: piece.size,
                    mesh,
                    material: if piece.of == humanity_systems::door_leaf::Of::Leaf { material } else { slab_mat },
                });
            }
            if let Some(c) = clamped {
                pressure_door_parts(state.gpu.as_mut().map(|g| &mut *g.renderer), &mut state.door_leaf_mats, &mut state.door_wheel_meshes, (p, open, c), (pos, rot), (mesh, slab_mat), opaque);
            }
            continue;
        }
        // Pick the panel material by style + lock state, and route glowing / glassy panels through
        // the transparent pass so they blend (v0.554).
        let (material, is_transparent) = if p.is_window {
            (glass_mat, true)
        } else if p.style == "energy" {
            // v0.570: lock-list aware (was `p.locked`), so an energy door driven by a lock list
            // glows red while actually impassable instead of a misleading green.
            (if locked_now { energy_locked_mat } else { energy_open_mat }, true)
        } else if p.style == "nanowall" {
            (nanowall_mat, true)
        } else {
            (slab_mat, false)
        };
        let obj = RenderObject { fade: 0.0, position: pos, rotation: rot, scale, mesh, material };
        if is_transparent {
            transparent.push(obj);
        } else {
            opaque.push(obj);
        }
    }
}

/// A PRESSURE DOOR'S OWN PARTS (`door_leaf::Clamped`): its frame, which stays where it is, and on the leaf its clamps and a handwheel on
/// each side, as far as the door has come (`door_anim::Wheel`). `at`: the leaf's place and turn. Both wheels sit on one shaft, so they
/// turn together.
fn pressure_door_parts(
    renderer: Option<&mut crate::renderer::Renderer>,
    mats: &mut std::collections::BTreeMap<String, usize>,
    wheels: &mut std::collections::BTreeMap<u32, usize>,
    (p, open, c): (&humanity_ship::door_panels::PanelPlacement, f32, &humanity_systems::door_leaf::Clamped),
    (pos, rot): (Vec3, Quat),
    (mesh, metal): (usize, usize),
    opaque: &mut Vec<RenderObject>,
) {
    use humanity_systems::door_anim::{wheel_of, Wheel};
    use humanity_systems::door_leaf::{clamp_pieces, frame_pieces, wheel_mesh, wheels as both, Of};
    let Some(r) = renderer else { return };
    // theme-exempt: world-object materials, not a themed UI surface.
    let rubber = *mats.entry("rubber".into()).or_insert_with(|| r.add_material_full([0.022, 0.022, 0.024, 1.0], 0.0, 0.85, 0.0, 0.0));
    let (red, green, blue) = c.wheel_color;
    let paint = *mats.entry(format!("{} wheel", p.style)).or_insert_with(|| r.add_material_full([red, green, blue, 1.0], 0.0, 0.38, 0.0, 0.0));
    let wheel = *wheels.entry((c.wheel_m * 1000.0).round() as u32).or_insert_with(|| {
        let (v, t) = wheel_mesh(c.wheel_m);
        let v: Vec<_> = v.iter().map(|(at, n)| humanity_core::vertex::Vertex { position: at.to_array(), normal: n.to_array(), uv: [at.x, at.y] }).collect();
        r.add_mesh(crate::renderer::mesh::Mesh::from_vertices(&r.device, &v, &t))
    });
    let parts = frame_pieces(p.size, c).into_iter().map(|b| (b, p.center, p.rotation));
    let parts = parts.chain(clamp_pieces(p.size, c, Wheel::drawn_back(open)).into_iter().map(|b| (b, pos, rot)));
    opaque.extend(parts.map(|(b, from, turn)| RenderObject {
        fade: 0.0,
        position: from + turn * b.foot,
        rotation: turn,
        scale: b.size,
        mesh,
        material: if b.of == Of::Rubber { rubber } else { metal },
    }));
    let turned = Quat::from_rotation_z(wheel_of(&p.style).map_or(0.0, |w| w.turned(open)));
    opaque.extend(both(p.size, c).map(|(at, face)| RenderObject {
        fade: 0.0,
        position: pos + rot * at,
        rotation: rot * turned * if face < 0.0 { Quat::from_rotation_y(std::f32::consts::PI) } else { Quat::IDENTITY },
        scale: Vec3::ONE,
        mesh: wheel,
        material: paint,
    }));
}

#[cfg(test)]
#[path = "home_meshes_tests.rs"]
mod tests;
