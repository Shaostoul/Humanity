//! A PERSON'S OWN MESH, MADE OFF THE FRAME (operator, 2027-01-01, in the look editor: "It seems to take a few seconds while in the
//! character editor to change thing. I click, wait, then it updates. Can we speed that up?").
//!
//! Who is looked at while their look changes (you, the figure on a page) is shown a QUICK mesh first: the same person on the points
//! the body is made of, which takes a small part of the time. The WHOLE one, with the finer skin and cloth, comes in its place as
//! soon as they are left alone for a moment. A quick one is always waited for, so a slider that is held moves the body all the
//! while; a whole one for a look they no longer have is given up where it stands. Everybody else gets the whole one at once.
//!
//! And the last few whole ones are kept: the figure on the page and you are one person, and who tries a shirt puts the old one on
//! again. (Kept by everything they are built from, `look_key`, so what is kept is what would be built; with the reuse switch off
//! nothing is, and each is built on the frame it is drawn in.)

use std::collections::{BTreeMap, VecDeque};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use glam::Vec3;
use humanity_animation::{steps, CharacterLibrary, PersonInputs, PersonMesh};

/// How many whole meshes are kept (one is about 5 MB).
const KEPT: usize = 6;

/// What a person's mesh is built from, of its own, for a worker thread.
#[derive(Clone)]
pub(crate) struct Job {
    pub lib: Arc<CharacterLibrary>,
    pub body: usize,
    pub shape: Vec<(usize, f32)>,
    pub detail: BTreeMap<String, f32>,
    pub garments: Vec<usize>,
    pub plates: Vec<(usize, usize)>,
    pub covers: bool,
    pub soles: bool,
    pub finer: humanity_animation::finer::Asked,
    /// The mesh they have now, whose light a quick one takes over.
    pub last: Option<Arc<PersonMesh>>,
}

impl Job {
    pub fn inputs(&self) -> PersonInputs<'_> {
        PersonInputs { shape: &self.shape, detail: &self.detail, garments: &self.garments, plates: &self.plates, covers: self.covers, soles: self.soles, finer: self.finer }
    }

    /// The version of the look it makes (`look_key`).
    pub fn key(&self) -> u64 {
        humanity_animation::look::look_key(self.body, &self.inputs())
    }

    /// The same person on fewer points, in a small part of the time.
    pub fn quick(&self) -> Self {
        Self { finer: self.finer.quick(), ..self.clone() }
    }

    /// The mesh, or None where there is no look or `stop` said so.
    pub fn make(&self, stop: &dyn Fn() -> bool) -> Option<PersonMesh> {
        let body = self.lib.bodies.get(self.body)?;
        person_mesh(body, body.base.as_ref()?, self.lib.look.as_ref()?, &self.lib.humanoid, &self.inputs(), self.key(), self.last.as_deref(), stop)
    }

    /// The mesh made here and now, which nobody stops.
    pub fn here(&self) -> Option<Made> {
        let from = std::time::Instant::now();
        Some(Made { mesh: Arc::new(self.make(&|| false)?), ms: from.elapsed().as_secs_f32() * 1000.0, how: "on the frame" })
    }

    /// Begin it on a worker thread.
    pub fn start(&self, whole: bool) -> std::io::Result<Building> {
        let (tx, rx) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        let (key, stopped, job) = (self.key(), Arc::clone(&stop), self.clone());
        std::thread::Builder::new().name("look-build".into()).spawn(move || {
            let from = std::time::Instant::now();
            if let Some(mesh) = job.make(&|| stopped.load(Ordering::Relaxed)) {
                let how = if whole { "on a worker" } else { "quickly on a worker" };
                let _ = tx.send(Made { mesh: Arc::new(mesh), ms: from.elapsed().as_secs_f32() * 1000.0, how });
            }
        })?;
        Ok(Building { rx, stop, key, whole })
    }
}

/// A finished mesh: what it took (milliseconds) and where it was made.
pub(crate) struct Made {
    pub mesh: Arc<PersonMesh>,
    pub ms: f32,
    pub how: &'static str,
}

/// A mesh in the making on a worker thread. Let go, it ends at its next step: nobody waits for it any more.
pub(crate) struct Building {
    rx: Receiver<Made>,
    stop: Arc<AtomicBool>,
    pub key: u64,
    pub whole: bool,
}

impl Building {
    /// It, once it is there; Err where its thread ended without one.
    pub fn arrived(&self) -> Result<Option<Made>, ()> {
        match self.rx.try_recv() {
            Ok(made) => Ok(Some(made)),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(()),
        }
    }
}

impl Drop for Building {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

/// What to do about somebody's mesh this frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) enum Next {
    /// Nothing: it is the one they should have, or one they wait for is in the making.
    Wait,
    Quick,
    Whole,
    /// The whole one, on this very frame: the reuse switch is off, so nothing drawn is older than this frame's look.
    Here,
}

/// Whether what is `running` (its key, and whether it is a whole one) is no longer wanted by somebody who has the mesh `have` and should
/// have `whole`: a whole one of a look they no longer have, and any, once they have the one they should.
pub(crate) fn stale(have: Option<u64>, whole: u64, running: (u64, bool)) -> bool {
    have == Some(whole) || (running.1 && running.0 != whole)
}

/// What comes next for them (`quick` is the same look's quick one; `running` is not `stale`). `watched`: they are looked at while their
/// look changes. `reuse`: the switch. `too_big`: one there is no room for, which is not made again; the quick one may have room.
pub(crate) fn next(have: Option<u64>, quick: u64, whole: u64, running: Option<(u64, bool)>, watched: bool, too_big: Option<u64>, reuse: bool) -> Next {
    if !reuse {
        return Next::Here;
    }
    // (A quick one is waited for whatever they have chosen since: it is newer than what they have, or who drags a slider would see nothing.)
    if running.is_some() || have == Some(whole) || too_big == Some(quick) {
        return Next::Wait;
    }
    match (have == Some(quick), too_big == Some(whole)) {
        (true, true) => Next::Wait,
        (true, false) => Next::Whole,
        (false, true) => Next::Quick,
        (false, false) => if watched { Next::Quick } else { Next::Whole },
    }
}

/// The last few whole meshes, the newest last.
#[derive(Default)]
pub(crate) struct Kept(VecDeque<Arc<PersonMesh>>);

impl Kept {
    pub fn keep(&mut self, mesh: &Arc<PersonMesh>) {
        self.0.retain(|m| m.key != mesh.key);
        self.0.push_back(Arc::clone(mesh));
        while self.0.len() > KEPT {
            self.0.pop_front();
        }
    }

    pub fn find(&self, key: u64) -> Option<Made> {
        self.0.iter().find(|m| m.key == key).map(|m| Made { mesh: Arc::clone(m), ms: 0.0, how: "kept" })
    }

    /// Nothing is kept of a library that was read again, or with the reuse switch off.
    pub fn clear(&mut self) {
        self.0.clear();
    }
}

/// A person's own mesh, with every corner of their hair told how much light reaches it from where
/// (`humanity_animation::hair_light`), in the place where a flat face's corner is told of its edges. (2 is added to each number:
/// a half float too near 0 is one the card may drop.) None where `stop` said so on the way.
#[allow(clippy::too_many_arguments)]
pub(crate) fn person_mesh(
    body: &humanity_animation::LoadedBody,
    base: &humanity_core::look_data::BodyBase,
    look: &humanity_animation::LookLibrary,
    humanoid: &humanity_animation::HumanoidDef,
    inputs: &humanity_animation::PersonInputs,
    key: u64,
    last: Option<&PersonMesh>,
    stop: &dyn Fn() -> bool,
) -> Option<PersonMesh> {
    use crate::renderer::soft_edges::pack_two;
    use humanity_core::vertex::pack_direction;
    steps::start();
    let mut mesh = humanity_animation::look::build_person_unless(body, base, look, humanoid, inputs, key, stop)?;
    // The head's skin is told which part of the world each place sees (`humanity_animation::skin_light`): the cone's cosine, and the way
    // it opens, as long as how much of the light goes by it. The scalp's is longer than 1 by how far inside the hairline it lies
    // (SCALP_DEEP_M is 0.8 more).
    let head = mesh.skeleton.joint_by_role(humanoid, "head").map(|j| mesh.skeleton.rest_position(j));
    let light = humanity_animation::light::of(&mesh, look, body, head, inputs.finer.quick, last);
    if stop() {
        return None;
    }
    for (k, told) in &light.hair {
        for (v, t) in mesh.model.primitives[*k].vertices.iter_mut().zip(told) {
            let n = Vec3::from(v.normal).try_normalize().unwrap_or(Vec3::Y);
            v.normal = [pack_direction(n), pack_two(t[0] + 2.0, t[1] + 2.0), pack_two(t[2] + 2.0, t[3] + 2.0)];
        }
    }
    for (k, told) in &light.skin {
        let deep = mesh.hairline.as_ref().filter(|(scalp, _)| scalp == k).map(|(_, deep)| deep.clone());
        for (i, (v, t)) in mesh.model.primitives[*k].vertices.iter_mut().zip(told).enumerate() {
            let n = Vec3::from(v.normal).try_normalize().unwrap_or(Vec3::Y);
            let inside = deep.as_ref().and_then(|d| d.get(i)).map_or(0.0, |d| (d / super::animation::SCALP_DEEP_M).clamp(0.0, 1.0) * 0.8);
            let way = t.way * (1.0 + inside) + Vec3::splat(2.0);
            v.normal = [pack_direction(n), pack_two(t.cosine + 2.0, way.x), pack_two(way.y, way.z)];
        }
    }
    mesh.light = light;
    steps::done("told");
    let took = steps::taken();
    let named = |(step, ms): &(&str, f32)| format!("{step} {ms:.0}");
    log::info!("Characters: the steps of that build, ms: {}", took.iter().map(named).collect::<Vec<_>>().join(", "));
    Some(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    const QUICK: u64 = 1;
    const WHOLE: u64 = 2;

    /// Who is looked at sees something at once: their quick mesh, then the whole one, and then nothing more is made.
    #[test]
    fn a_click_shows_a_quick_body_and_then_the_whole_one() {
        let next = |have, running| next(have, QUICK, WHOLE, running, true, None, true);
        assert_eq!(next(Some(9), None), Next::Quick);
        assert_eq!(next(Some(9), Some((QUICK, false))), Next::Wait);
        assert_eq!(next(Some(QUICK), None), Next::Whole);
        assert_eq!(next(Some(QUICK), Some((WHOLE, true))), Next::Wait);
        assert_eq!(next(Some(WHOLE), None), Next::Wait);
    }

    /// Everybody else gets the whole one at once: nobody watches them change.
    #[test]
    fn a_passer_by_is_built_once() {
        assert_eq!(next(None, QUICK, WHOLE, None, false, None, true), Next::Whole);
        assert_eq!(next(Some(WHOLE), QUICK, WHOLE, None, false, None, true), Next::Wait);
    }

    /// While a slider is held, each quick mesh is waited for though the look has moved on, and a whole one is given up.
    #[test]
    fn a_dragged_slider_moves_the_body_all_the_while() {
        assert!(!stale(Some(9), WHOLE, (7, false)), "an older look's quick one still comes");
        assert!(stale(Some(9), WHOLE, (7, true)), "an older look's whole one does not");
        assert!(!stale(Some(9), WHOLE, (WHOLE, true)));
        assert!(stale(Some(WHOLE), WHOLE, (7, false)), "nor anything, once they have the one they should");
    }

    /// A whole one there is no room for is not made again and again: the quick one stands for it, if that has room.
    #[test]
    fn too_big_a_mesh_is_tried_once() {
        for watched in [false, true] {
            let next = |have, too_big| next(have, QUICK, WHOLE, None, watched, too_big, true);
            assert_eq!(next(Some(9), Some(WHOLE)), Next::Quick);
            assert_eq!(next(Some(QUICK), Some(WHOLE)), Next::Wait);
            assert_eq!(next(Some(9), Some(QUICK)), Next::Wait);
        }
    }

    /// With the reuse switch off everybody is built anew on every frame, whatever they have.
    #[test]
    fn with_reuse_off_a_body_is_built_on_every_frame() {
        for (have, watched) in [(None, true), (Some(QUICK), true), (Some(WHOLE), true), (Some(WHOLE), false)] {
            assert_eq!(next(have, QUICK, WHOLE, None, watched, None, false), Next::Here);
        }
    }

    /// Nobody waits for a build that is let go: it is told to stop.
    #[test]
    fn a_build_let_go_is_told_to_stop() {
        let (_tx, rx) = std::sync::mpsc::channel();
        let stop = Arc::new(AtomicBool::new(false));
        drop(Building { rx, stop: Arc::clone(&stop), key: 1, whole: true });
        assert!(stop.load(Ordering::Relaxed));
    }
}
