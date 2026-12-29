//! THE HEDGES' LEAVES, LAID ROUND THE EYE (2026-12-24; docs/design/home-grid.md section 13.1). What a
//! piece of hedge is made of, and why it is made so, is crates/humanity-ship/src/hedge_leaves.rs.
//!
//! WHICH ARE DRAWN. Every leaf within `EACH_M` of the eye, fewer and larger ones out to `FEWER_M`, each
//! dissolving into the next over the last of its reach as the gardens' plants do (`plot_gardens::levels_in`);
//! past that the hedge's own body, which the home's meshes draw everywhere. The hedges are those of the
//! meshes as last built (`HomeDraw::fences`), the neighbours' and your own, so a gate cut through one
//! or a home finished otherwise takes its leaves along.
//!
//! THE BUDGET, stated before it was built (2026-12-24): 0.5 ms a frame beside a hedge, nothing away from
//! one. Close by it is at most some twenty pieces of 32,000 triangles and thirty of 8,500, two draws a
//! piece, for a hedge 0.9 m tall, and a quarter more for one of 1.2 m; 11 and 14 MB for each height a hedge has. Nothing of it is simulated or sent. {"hedge_leaves":"0"} (ipc.rs) leaves
//! them out, to measure it.

use std::cell::{Cell, RefCell};
use std::collections::BTreeMap;

use glam::{Quat, Vec3};
use humanity_ship::hedge_leaves::{end_piece, laid_near, piece, Detail, Laid};
use humanity_ship::home_fence::FenceRun;
use humanity_ship::ship_looks::ShipLooks;

use crate::engine::plot_gardens::{in_look, levels_in};
use crate::engine::state::EngineState;
use crate::renderer::RenderObject;

/// How far from the eye every leaf is drawn, metres.
const EACH_M: f32 = 5.0;
/// How far the fewer, larger ones are.
const FEWER_M: f32 = 14.0;

/// Which meshes a piece is drawn with: its hedge's shape, how tall it is in millimetres, which of the kinds
/// (None is an end), and how finely.
type PieceKey = (String, u32, Option<u32>, Detail);

/// A piece as made: its leaves' and its inside's mesh, and the count of the finishes' edits it was made at.
#[derive(Debug, Clone, Copy)]
struct Made {
    leaves: usize,
    inside: usize,
    edits: u64,
}

/// What is kept from frame to frame.
#[derive(Default)]
struct Hedges {
    /// The pieces made so far, made again when the finishes are edited, and every frame with reuse
    /// switched off.
    pieces: BTreeMap<PieceKey, Made>,
    /// Each look's material, and the edits it was set at.
    looks: BTreeMap<String, (usize, u64)>,
    /// This frame's draws.
    draws: Vec<RenderObject>,
}

thread_local! {
    static HEDGES: RefCell<Hedges> = RefCell::new(Hedges::default());
    static OFF: Cell<bool> = const { Cell::new(false) };
}

/// Leave the leaves out, or lay them again (the `hedge_leaves` pin).
pub(crate) fn set_off(off: bool) {
    OFF.with(|o| o.set(off));
}

/// One piece to draw: its hedge, where it lies, how finely, and its `RenderObject::fade`.
type Wanted<'a> = (&'a FenceRun, Laid, Detail, f32);

/// The pieces to draw for an eye at `eye`, nearest first.
fn wanted(fences: &[FenceRun], eye: Vec3) -> Vec<Wanted<'_>> {
    let reaches = [(Detail::Each, EACH_M), (Detail::Fewer, FEWER_M)];
    let mut near = laid_near(fences, eye, FEWER_M);
    near.sort_by(|a, b| a.2.total_cmp(&b.2));
    near.into_iter().flat_map(|(fence, laid, d)| levels_in(d, &reaches).into_iter().flatten().map(move |(detail, fade)| (fence, laid, detail, fade))).collect()
}

/// The turn that lays a piece's +x along `along`, level.
fn turned(along: Vec3) -> Quat {
    Quat::from_rotation_y((-along.z).atan2(along.x))
}

/// Work out this frame's pieces and make those not made yet: one a frame, so that walking up to a hedge
/// never holds a frame up; a piece not made yet is not drawn, and the body under it is.
pub(crate) fn prepare(state: &mut EngineState) {
    let eye = state.home_frame().to_home(state.camera.effective_position());
    let fences = std::mem::take(&mut state.home_draw.fences);
    HEDGES.with(|h| h.borrow_mut().draws.clear());
    if !OFF.with(Cell::get) {
        let wanted = wanted(&fences, eye);
        if !wanted.is_empty() {
            HEDGES.with(|h| h.borrow_mut().lay(&mut gpu!(state).renderer, &wanted));
        }
    }
    state.home_draw.fences = fences;
}

/// This frame's draws (`home_meshes::push_home_plants`).
pub(crate) fn push_draws(out: &mut Vec<RenderObject>) {
    HEDGES.with(|h| out.extend(h.borrow().draws.iter().cloned()));
}

impl Hedges {
    fn lay(&mut self, renderer: &mut crate::renderer::Renderer, wanted: &[Wanted]) {
        use crate::renderer::mesh::Mesh;
        let edits = humanity_ship::home_variety::finish_edits();
        let reuse = humanity_core::reuse::enabled();
        let mut made_one = false;
        // What was made again this frame with reuse switched off, so that no piece is made twice in it.
        let mut fresh = std::collections::BTreeSet::new();
        for (fence, laid, detail, fade) in wanted {
            let (shape, height) = (&fence.shape, fence.run.height);
            let Some(leaves) = shape.leaves.as_ref() else { continue };
            let key: PieceKey = (shape.id.clone(), (height * 1000.0).round() as u32, laid.kind, *detail);
            let have = self.pieces.get(&key).copied();
            let stale = have.is_none_or(|m| m.edits != edits) || (!reuse && !fresh.contains(&key));
            if stale && (!reuse || !made_one) {
                let p = match laid.kind {
                    Some(kind) => piece(shape, leaves, height, kind, *detail),
                    None => end_piece(shape, leaves, height, *detail),
                };
                let meshes = [&p.leaves, &p.inside].map(|(v, i)| Mesh::from_vertices(&renderer.device, v, i));
                let old = have.map(|m| [m.leaves, m.inside]);
                let mut slots = [0; 2];
                for (k, mesh) in meshes.into_iter().enumerate() {
                    slots[k] = match old {
                        Some(o) => {
                            renderer.replace_mesh(o[k], mesh);
                            o[k]
                        }
                        None => renderer.add_mesh(mesh),
                    };
                }
                self.pieces.insert(key.clone(), Made { leaves: slots[0], inside: slots[1], edits });
                made_one = true;
                fresh.insert(key.clone());
            }
            let Some(made) = self.pieces.get(&key).copied() else { continue };
            for (mesh, look) in [(made.leaves, &fence.look), (made.inside, &leaves.inside)] {
                let Some(material) = self.material(renderer, look, edits) else { continue };
                self.draws.push(RenderObject { fade: *fade, position: laid.at, rotation: turned(laid.along), scale: Vec3::new(laid.stretch, 1.0, 1.0), mesh, material });
            }
        }
    }

    /// The material that draws `look`, set again when the looks are edited. None while looks.ron does not read.
    fn material(&mut self, renderer: &mut crate::renderer::Renderer, look: &str, edits: u64) -> Option<usize> {
        let have = self.looks.get(look).copied();
        if let Some((m, _)) = have.filter(|(_, at)| *at == edits && humanity_core::reuse::enabled()) {
            return Some(m);
        }
        let looks = ShipLooks::load(&humanity_core::storage::data_dir()).map_err(|e| log::warn!("hedges: their leaves are not drawn: {e}")).ok()?;
        let m = in_look(renderer, have.map(|(m, _)| m), looks.of(look), false);
        self.looks.insert(look.to_string(), (m, edits));
        Some(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::home_fence::{End, Run};
    use humanity_ship::home_variety::Finishes;

    /// EVERY LEAF CLOSE BY, FEWER FARTHER OFF, NONE PAST THAT, and where one gives way to the other the
    /// two share the screen between them. Along a hedge 34 m long that starts beside the eye.
    #[test]
    fn a_hedge_has_every_leaf_close_by_and_none_far_off() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let shape = Finishes::load(&data).expect("data/homes/finishes.ron").fence_shapes.into_iter().find(|s| s.leaves.is_some()).expect("a hedge");
        let run = Run { from: Vec3::ZERO, along: Vec3::Z, len: 34.0, height: 0.9, ends: (End::Open, End::Open), colour: [1.0; 3] };
        let run = FenceRun { run, shape, look: "clipped_hedge".into() };
        let drawn = wanted(std::slice::from_ref(&run), Vec3::new(1.0, 0.9, 0.0));
        // Each piece's nearest point is where it starts: the first is 0.75 m off, half the hedge's thickness less than a metre.
        let at = |z: f32| drawn.iter().filter(|(_, l, ..)| l.kind.is_some() && (l.at.z - z).abs() < 0.01).map(|(_, _, d, f)| (*d, *f)).collect::<Vec<_>>();
        assert_eq!(at(0.0), [(Detail::Each, 0.0)]);
        assert_eq!(at(8.0), [(Detail::Fewer, 0.0)]);
        assert!(at(16.0).is_empty(), "{:?}", at(16.0));
        // Walking away from it, a piece's two details always share the screen between them.
        for step in 0..160 {
            let eye = Vec3::new(1.0 + step as f32 * 0.1, 0.9, 1.0);
            let fades: Vec<(Detail, f32)> = wanted(std::slice::from_ref(&run), eye).into_iter().filter(|(_, l, ..)| l.kind.is_some() && l.at.z == 0.0).map(|(_, _, d, f)| (d, f)).collect();
            let off = eye.x - 0.25;
            match fades.as_slice() {
                [] => assert!(off >= FEWER_M - 1e-3, "nothing {off} m off"),
                [(_, f)] => assert!(*f == 0.0 || off > FEWER_M * 0.5, "one detail {off} m off, faded {f}"),
                [(Detail::Each, out), (Detail::Fewer, into)] => assert!(*out < 0.0 && *into == -*out && off < EACH_M, "{off} m off: {out} and {into}"),
                more => panic!("{off} m off: {more:?}"),
            }
        }
    }

    /// A piece's length lies along its hedge whichever way that goes, and it stands upright.
    #[test]
    fn a_piece_is_turned_along_its_hedge() {
        for along in [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z] {
            assert!((turned(along) * Vec3::X - along).length() < 1e-5, "{along:?}");
            assert!((turned(along) * Vec3::Y - Vec3::Y).length() < 1e-5, "{along:?}");
        }
    }
}
