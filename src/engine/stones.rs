//! THE DRY-STONE WALLS' STONES, ROUND THE EYE (2026-12-24; docs/design/home-grid.md section 13.1). What a
//! stone is made of is crates/humanity-ship/src/stones.rs, how a wall is laid of them stone_wall.rs beside it.
//!
//! HOW THEY ARE DRAWN. Each kind of stone is one mesh for each detail, made once; every stone of it near the
//! eye is a copy of that mesh (renderer/copies.rs), turned, stretched and tinted by its place in the wall, so
//! a wall of thousands is one draw for each kind and detail. Its 8 mm chips within `CHIPS_M` of the eye, its
//! dents out to `DENTS_M`, its breaks to `BREAKS_M`, a block with cut edges to `BLOCK_M`, each dissolving into
//! the next over the last of its reach as the gardens' plants do (`plot_gardens::levels_in`); past that the
//! wall's core, which the home's meshes draw everywhere. The stones on a face turned away from the eye, and
//! those outside the view, are left out.
//!
//! WHERE A WALL STANDS: on its own plate of the ring's floor (`HomeFrame::standing_at`), so a wall down the street
//! climbs away with it.
//!
//! WHICH WALLS: those of the meshes as last built (`HomeDraw::fences`), those of the homes round you and your own, so a
//! gate cut through one or a home finished otherwise takes its stones along.
//!
//! THE BUDGET, stated before it was built (2026-12-24), at the 2.3 ns a triangle measured on the operator's
//! card (docs/design/frame-cost-arc.md): beside a wall that goes on past the reach both ways, looking along it,
//! 293,000 triangles, 0.7 ms a frame, those of the bands where two details share the screen counted twice;
//! twice that between two walls; nothing away from one. The kinds are
//! 2 MB of meshes for each sort; the places at most 5,000 of 48 bytes a frame, chosen in under 0.2 ms of
//! processor time. Nothing of it is simulated, saved or sent. {"stones":"0"} (ipc.rs) leaves them out, to
//! measure them.

use std::cell::RefCell;
use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use humanity_ship::home_fence::{FenceRun, Run};
use humanity_ship::ship_looks::ShipLooks;
use humanity_ship::stone_wall::{inside, lay, tile, LaidStone};
use humanity_ship::stones::{Detail, Stones};

use crate::engine::plot_gardens::{in_look, levels_in};
use crate::engine::state::EngineState;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::mesh::Mesh;
use crate::renderer::Renderer;

/// How far from the eye a stone is drawn to its chips, metres.
const CHIPS_M: f32 = 1.5;
/// To its dents.
const DENTS_M: f32 = 4.0;
/// To its breaks.
const BREAKS_M: f32 = 12.0;
/// As a block; past that the wall's core alone.
const BLOCK_M: f32 = 40.0;
/// How near a wall is laid, so that it is ready before it is drawn.
const LAY_M: f32 = 55.0;
/// A sphere round any stone, for the view.
const STONE_RADIUS_M: f32 = 0.35;
/// A sphere round any tile of the dark in the joints.
const TILE_RADIUS_M: f32 = 1.5;

const REACHES: [(Detail, f32); 4] = [(Detail::Chips, CHIPS_M), (Detail::Dents, DENTS_M), (Detail::Breaks, BREAKS_M), (Detail::Block, BLOCK_M)];

/// A wall as laid: its stones, and the dark between them, in the home's metres.
struct Wall {
    fence: FenceRun,
    stones: Vec<LaidStone>,
    inside: Vec<LaidStone>,
}

/// What is kept from frame to frame.
/// reuse: site: the sorts, their meshes, the looks and the walls as laid: all made again when a file a home is
/// finished from is edited, and every frame with the switch off.
#[derive(Default)]
struct Laid {
    /// The count of edits (`finish_edits`) all of it was made at.
    edits: Option<u64>,
    sorts: Option<Stones>,
    /// Each sort's kinds as meshes, a slot for each detail.
    kinds: BTreeMap<String, Vec<[usize; Detail::ALL.len()]>>,
    /// The slots of the kinds an edit put out of use, taken again before new ones are asked for.
    spare: Vec<usize>,
    tile: Option<usize>,
    /// Each look's material, and whether it is set as of `edits`.
    looks: BTreeMap<String, (usize, bool)>,
    walls: Vec<Wall>,
    off: bool,
    /// How many stones, triangles and draws the last frame had.
    last: (usize, usize, usize),
}

thread_local! {
    static LAID: RefCell<Laid> = RefCell::new(Laid::default());
}

/// Leave the stones out, or lay them again (the `stones` pin). Says what the last frame drew.
pub(crate) fn set_off(off: bool) -> String {
    LAID.with(|l| {
        let mut l = l.borrow_mut();
        l.off = off;
        let (stones, triangles, draws) = l.last;
        format!("the last frame had {stones} stones, {triangles} triangles in {draws} draws")
    })
}

/// Make what the walls near the eye need and lay them: one kind of stone or one wall a frame, so that walking up
/// to one never holds a frame up. A wall is drawn once all its kinds are made; until then its core is.
pub(crate) fn prepare(state: &mut EngineState) {
    let (home, eye) = (state.home_frame(), state.camera.effective_position());
    let fences = std::mem::take(&mut state.home_draw.fences);
    LAID.with(|l| l.borrow_mut().make(&mut gpu!(state).renderer, &fences, eye, &|p| home.standing_at(p)));
    state.home_draw.fences = fences;
}

/// This frame's stones into the copies `placed` and `draws` (`plot_copies::place`): the `eye` and whether a sphere is
/// in view, in render space, and how what stands where on the ring is put there (`HomeFrame::standing_at`).
pub(crate) fn place(eye: Vec3, stands: Stands, in_view: &dyn Fn(Vec3, f32) -> bool, renderer: &Renderer, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
    LAID.with(|l| {
        let mut l = l.borrow_mut();
        let groups = l.groups(eye, stands, in_view);
        l.last = (0, 0, 0);
        for ((detail, mesh, material), group) in groups {
            let first = placed.len() as u32;
            placed.extend_from_slice(&group);
            draws.push(CopyDraw { mesh, material, at: first..placed.len() as u32, see_through: false });
            let each = renderer.meshes.get(mesh).map_or(0, |m| m.index_count as usize / 3);
            l.last = (l.last.0 + if detail < DARK { group.len() } else { 0 }, l.last.1 + each * group.len(), l.last.2 + 1);
        }
    });
}

/// What one draw is of: which of `Detail::ALL` it is, or `DARK`, its mesh and its material. In this order the
/// nearest are drawn first, and hide what is behind them.
type Group = (usize, usize, usize);

/// The turn and the step to render space of what stands at a place in ship metres: a ring's floor is flat plates, each
/// turned a little from the next, and the rings turn against each other.
type Stands<'a> = &'a dyn Fn(Vec3) -> (Quat, Vec3);

/// Those of the plate a run of fence stands on, and `eye` in ship metres as if that plate went on flat to it.
fn stood(run: &Run, eye: Vec3, stands: Stands) -> (Quat, Vec3, Vec3) {
    let (turn, off) = stands(run.from + run.along * run.len * 0.5);
    (turn, off, turn.inverse() * (eye - off))
}

/// The dark in the joints, behind every stone.
const DARK: usize = Detail::ALL.len();

impl Laid {
    fn make(&mut self, renderer: &mut Renderer, fences: &[FenceRun], eye: Vec3, stands: Stands) {
        self.walls.retain(|w| fences.contains(&w.fence));
        let near: Vec<&FenceRun> = fences.iter().filter(|f| f.shape.stones.is_some() && f.run.distance(stood(&f.run, eye, stands).2) < LAY_M).collect();
        if self.off || near.is_empty() {
            return;
        }
        let (edits, reuse) = (humanity_ship::home_variety::finish_edits(), humanity_core::reuse::enabled());
        if self.edits != Some(edits) || !reuse {
            let old = std::mem::take(&mut self.kinds);
            self.spare.extend(old.into_values().flatten().flatten());
            self.looks.values_mut().for_each(|(_, set)| *set = false);
            self.walls.clear();
            self.sorts = Stones::load(&humanity_core::storage::data_dir()).map_err(|e| log::warn!("stones: the walls stand without theirs: {e}")).ok();
            self.edits = Some(edits);
        }
        let Some(sorts) = self.sorts.take() else { return };
        for f in near {
            let Some(wall) = &f.shape.stones else { continue };
            let Some(sort) = sorts.sort(&wall.of) else { continue };
            self.set_look(renderer, &f.look);
            self.set_look(renderer, &wall.inside);
            // With reuse off all of it is made in the frame that draws it.
            let at_once = if reuse { 1 } else { usize::MAX };
            let mut made = self.kinds.remove(&sort.id).unwrap_or_default();
            let mut did = false;
            if made.len() < sort.count() {
                for kind in sort.kinds().iter().skip(made.len()).take(at_once) {
                    made.push(Detail::ALL.map(|d| self.upload(renderer, &kind.mesh(d))));
                }
                did = true;
            }
            self.kinds.insert(sort.id.clone(), made);
            if !(did && reuse) && !self.walls.iter().any(|w| w.fence == *f) {
                self.walls.push(Wall { fence: f.clone(), stones: lay(&f.run, f.shape.thick_m, wall, sort), inside: inside(&f.run, f.shape.thick_m) });
                did = true;
            }
            if did && reuse {
                break;
            }
        }
        self.sorts = Some(sorts);
        if self.tile.is_none() {
            self.tile = Some(self.upload(renderer, &tile()));
        }
    }

    /// `mesh` into a slot put out of use, or a new one.
    fn upload(&mut self, renderer: &mut Renderer, (verts, indices): &(Vec<humanity_core::vertex::Vertex>, Vec<u32>)) -> usize {
        let mesh = Mesh::from_vertices(&renderer.device, verts, indices);
        match self.spare.pop() {
            Some(slot) => {
                renderer.replace_mesh(slot, mesh);
                slot
            }
            None => renderer.add_mesh(mesh),
        }
    }

    /// Set the material that draws `look`, unless it is.
    fn set_look(&mut self, renderer: &mut Renderer, look: &str) {
        let have = self.looks.get(look).copied();
        if have.is_some_and(|(_, set)| set) {
            return;
        }
        let Ok(looks) = ShipLooks::load(&humanity_core::storage::data_dir()).map_err(|e| log::warn!("stones: not drawn: {e}")) else { return };
        let material = in_look(renderer, have.map(|(m, _)| m), looks.of(look), false);
        self.looks.insert(look.to_string(), (material, true));
    }

    /// The stones to draw for an eye at `from` in render space, by what draws them.
    fn groups(&self, from: Vec3, stands: Stands, in_view: &dyn Fn(Vec3, f32) -> bool) -> BTreeMap<Group, Vec<CopyInstance>> {
        let mut groups: BTreeMap<Group, Vec<CopyInstance>> = BTreeMap::new();
        if self.off {
            return groups;
        }
        for w in &self.walls {
            let (turn, off, eye) = stood(&w.fence.run, from, stands);
            if w.fence.run.distance(eye) >= BLOCK_M + 0.5 {
                continue;
            }
            let Some(wall) = &w.fence.shape.stones else { continue };
            let slots = (self.kinds.get(&wall.of), self.looks.get(&w.fence.look), self.looks.get(&wall.inside), self.tile);
            let (Some(kinds), Some(&(look, _)), Some(&(dark, _)), Some(tile)) = slots else { continue };
            let copy = |s: &LaidStone, fade: f32| CopyInstance::new(turn * s.at + off, turn * s.turn, s.tint, fade).stretched(s.stretch);
            for s in w.stones.iter().filter(|s| shows(s, eye) && in_view(turn * s.at + off, STONE_RADIUS_M)) {
                for (detail, fade) in levels_in((s.at - eye).length(), &REACHES).into_iter().flatten() {
                    let Some(mesh) = kinds.get(s.kind).map(|k| k[detail as usize]) else { continue };
                    groups.entry((detail as usize, mesh, look)).or_default().push(copy(s, fade));
                }
            }
            for s in &w.inside {
                let middle = s.at + s.turn * (Vec3::new(0.5, 0.5, 0.0) * s.stretch);
                // It dissolves with the blocks.
                let fade = levels_in((middle - eye).length(), &REACHES[3..])[0].map(|(_, fade)| fade);
                if let Some(fade) = fade.filter(|_| shows(s, eye) && in_view(turn * middle + off, TILE_RADIUS_M)) {
                    groups.entry((DARK, tile, dark)).or_default().push(copy(s, fade));
                }
            }
        }
        groups
    }
}

/// Whether the face of `s` can be seen from `eye`: a stone's stands out of the wall by a few centimetres, so one
/// is seen a little from behind.
fn shows(s: &LaidStone, eye: Vec3) -> bool {
    s.out == Vec3::ZERO || (eye - s.at).dot(s.out) > -0.1
}

#[cfg(test)]
#[path = "stones_tests.rs"]
mod tests;
