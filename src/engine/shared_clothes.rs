//! THE CLOTHES OF EVERYBODY PAST THE NEAR TIER (2026-12-25; docs/design/character-animation.md section 16): who wears
//! what from the shared wardrobe, sewn off the frame the first time anybody wears it.
//!
//! The sewing is `humanity_animation::look::wardrobe`, the room on the graphics card `renderer::skin_wardrobe`. This
//! holds what is in that room: each garment once for a body, however many wear it, and each outfit (these garments
//! together on this body) once, as the ranges of triangles that show. Two outfits that show the same of a primitive (a
//! shirt hides the same chest whatever the shoes) share the range.
//!
//! Until an outfit is ready its wearers are painted, as everybody was. A wardrobe that is full is emptied and filled
//! again with what people wear then; an outfit that does not fit an empty one stays painted, and the log says so.

use std::collections::HashMap;
use std::sync::{mpsc, Arc};

use humanity_animation::look::wardrobe::{self, Outfit, SharedGarment};
use humanity_animation::CharacterLibrary;

use crate::renderer::Renderer;

/// Outfits sewn at once, each on a thread of its own.
const SEWING: usize = 2;

/// A body's wardrobe has room for the triangles that show of this many whole bodies, beside every garment's own: about
/// twice what all the outfits of the ship take together (334,899 indices on the man's body, 2026-12-25).
const SHOWN_BODIES: usize = 4;

/// What a drawn region of a dressed person is: a primitive of the body, a garment, or the legs of one that has some.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Piece {
    Body(usize),
    Garment(usize),
    Legs(usize),
}

/// An outfit in the wardrobe: each piece and its region of the shared body (`Renderer::skin_middle`).
#[derive(Debug, Clone, PartialEq, Default)]
pub(crate) struct Dressed {
    pub pieces: Vec<(Piece, usize)>,
    /// `Outfit::lift`, `heel` and `ball`.
    pub lift: f32,
    pub heel: [f32; 2],
    pub ball: [f32; 2],
}

/// An outfit as it comes from its thread, with every garment in it.
type Sewn = (Outfit, Vec<(usize, SharedGarment)>);

/// One body's wardrobe.
#[derive(Default)]
struct OfBody {
    /// Where each garment's vertices are.
    garments: HashMap<usize, (u32, u32)>,
    /// The region of these triangles over these vertices (by where they start), for the next outfit that shows them.
    regions: HashMap<(u32, Vec<u32>), usize>,
    /// The outfits, by their garments. None: being sewn, or it does not fit.
    outfits: HashMap<Vec<usize>, Option<Arc<Dressed>>>,
}

/// Every body's wardrobe, and what is being sewn.
#[derive(Default)]
pub(crate) struct Wardrobe {
    /// reuse: site: sewn from the character library and let go with it (`forget`), and with the switch off the library
    /// is read again every few seconds (`ensure_loaded`), so nothing here is older than that.
    bodies: HashMap<usize, OfBody>,
    sewing: Vec<(usize, Vec<usize>, mpsc::Receiver<Sewn>)>,
}

/// The room a body's wardrobe is given, vertices and indices: every garment the library has once, and what shows of the
/// body under them.
pub(crate) fn room(lib: &CharacterLibrary, body: usize) -> (usize, usize) {
    let Some(look) = lib.look.as_ref().filter(|_| lib.bodies[body].base.is_some()) else { return (0, 0) };
    let every = look.garments.iter().filter(|g| wardrobe::is_shared(g.def.kind)).map(|g| g.built_size());
    let (v, i) = every.fold((0, 0), |s, x| (s.0 + x.0, s.1 + x.1));
    let whole: usize = lib.bodies[body].model.primitives.iter().map(|p| p.indices.len()).sum();
    (v, i + whole * SHOWN_BODIES)
}

/// Sew an outfit and every garment in it.
pub(crate) fn sew(lib: &CharacterLibrary, body: usize, garments: &[usize]) -> Option<Sewn> {
    let b = &lib.bodies[body];
    let (look, base) = (lib.look.as_ref()?, b.base.as_ref()?);
    let outfit = wardrobe::outfit(b, base, look, &lib.humanoid, garments);
    let sewn = outfit.worn.iter().filter_map(|&(g, _)| Some((g, wardrobe::shared_garment(b, base, look, &lib.humanoid, g)?))).collect();
    Some((outfit, sewn))
}

impl Wardrobe {
    /// Forget everything: the library was read again. The caller empties the room (`skin_wardrobe_clear`) or has let the
    /// bodies go.
    pub fn forget(&mut self) {
        self.bodies.clear();
        self.sewing.clear();
    }

    /// The garments of `worn` that come from the wardrobe.
    pub fn shared(lib: &CharacterLibrary, worn: &[usize]) -> Vec<usize> {
        let Some(look) = lib.look.as_ref() else { return Vec::new() };
        worn.iter().copied().filter(|&g| look.garments.get(g).is_some_and(|x| wardrobe::is_shared(x.def.kind))).collect()
    }

    /// These garments together on this body, once they are in the wardrobe; the first call has them sewn.
    pub fn dressed(&mut self, lib: &Arc<CharacterLibrary>, body: usize, garments: &[usize]) -> Option<Arc<Dressed>> {
        if garments.is_empty() {
            return None;
        }
        if let Some(have) = self.bodies.get(&body).and_then(|b| b.outfits.get(garments)) {
            return have.clone();
        }
        if self.sewing.len() < SEWING {
            let (tx, rx) = mpsc::channel();
            let (job_lib, job) = (Arc::clone(lib), garments.to_vec());
            match std::thread::Builder::new().name("clothes".into()).spawn(move || {
                if let Some(sewn) = sew(&job_lib, body, &job) {
                    let _ = tx.send(sewn);
                }
            }) {
                Ok(_) => {
                    self.sewing.push((body, garments.to_vec(), rx));
                    self.bodies.entry(body).or_default().outfits.insert(garments.to_vec(), None);
                }
                Err(e) => log::warn!("Characters: could not start sewing clothes ({e}); trying again"),
            }
        }
        None
    }

    /// Once a frame: the next outfit that is sewn goes into the wardrobe (one a frame, about a megabyte at most).
    /// `gpu_bodies` are the shared bodies' ids.
    pub fn take_in(&mut self, lib: &CharacterLibrary, renderer: &mut Renderer, gpu_bodies: &[usize]) {
        let mut done = None;
        for (k, (_, _, rx)) in self.sewing.iter().enumerate() {
            match rx.try_recv() {
                Ok(sewn) => {
                    done = Some((k, Some(sewn)));
                    break;
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    done = Some((k, None));
                    break;
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let Some((k, sewn)) = done else { return };
        let (body, garments, _) = self.sewing.swap_remove(k);
        let (Some(sewn), Some(&gpu)) = (sewn, gpu_bodies.get(body)) else {
            log::warn!("Characters: an outfit's sewing stopped without one; its wearers past the near tier stay painted");
            return;
        };
        let _cost = humanity_core::frame_costs::stage("cpu.look_build");
        let t0 = std::time::Instant::now();
        let of = self.bodies.entry(body).or_default();
        let mut placed = of.put(lib, body, renderer, gpu, &sewn);
        if placed.is_none() && !(of.garments.is_empty() && of.regions.is_empty()) {
            log::info!("Characters: the wardrobe of {} is full; emptied, and filled again with what people wear now", lib.bodies[body].choice);
            *of = OfBody::default();
            renderer.skin_wardrobe_clear(gpu);
            placed = of.put(lib, body, renderer, gpu, &sewn);
        }
        let names = || garments.iter().filter_map(|&g| lib.look.as_ref()?.garments.get(g).map(|x| x.def.id.as_str())).collect::<Vec<_>>().join(" and ");
        match placed.as_ref() {
            Some(d) => {
                let (used, all) = renderer.skin_wardrobe_bytes(gpu);
                log::info!(
                    "Characters: {} on {} for everybody past the near tier: {} pieces, lift {:.3} m, onto the GPU in {:.2} ms (the wardrobe: {:.1} of {:.1} MB)",
                    names(),
                    lib.bodies[body].choice,
                    d.pieces.len(),
                    d.lift,
                    t0.elapsed().as_secs_f32() * 1000.0,
                    used as f64 / 1_048_576.0,
                    all as f64 / 1_048_576.0
                );
            }
            None => log::warn!("Characters: {} on {} does not fit the wardrobe; painted on whoever wears it past the near tier", names(), lib.bodies[body].choice),
        }
        of.outfits.insert(garments, placed.map(Arc::new));
    }
}

impl OfBody {
    /// Put an outfit on the graphics card: the garments that are not there yet, and the triangles that show. None when it
    /// does not fit.
    fn put(&mut self, lib: &CharacterLibrary, body: usize, renderer: &mut Renderer, gpu: usize, (outfit, sewn): &Sewn) -> Option<Dressed> {
        for (g, made) in sewn {
            if !self.garments.contains_key(g) {
                let at = renderer.skin_wardrobe_points(gpu, &made.vertices, &made.morphs)?;
                self.garments.insert(*g, at);
            }
        }
        let mut region = |points: Option<(u32, u32)>, shows: Vec<u32>| -> Option<usize> {
            let key = (points.map_or(0, |p| p.0), shows);
            if let Some(&r) = self.regions.get(&key) {
                return Some(r);
            }
            let r = renderer.skin_wardrobe_region(gpu, points, &key.1)?;
            self.regions.insert(key, r);
            Some(r)
        };
        let mut pieces = Vec::new();
        let mut first = 0u32;
        for (k, prim) in lib.bodies[body].model.primitives.iter().enumerate() {
            match outfit.body.get(k).and_then(Option::as_ref) {
                // Whole: the body's own region.
                None => pieces.push((Piece::Body(k), k)),
                Some(shows) if shows.is_empty() => {}
                Some(shows) => pieces.push((Piece::Body(k), region(None, shows.iter().map(|i| i + first).collect())?)),
            }
            first += prim.vertices.len() as u32;
        }
        for (g, shows) in outfit.worn.iter().filter(|(_, shows)| !shows.is_empty()) {
            let data = &lib.look.as_ref()?.garments[*g].data;
            let below: std::collections::HashSet<u32> = data.indices[data.legs_from..].iter().copied().collect();
            let (legs, top): (Vec<&[u32]>, Vec<&[u32]>) = shows.chunks_exact(3).partition(|t| below.contains(&t[0]));
            for (piece, shows) in [(Piece::Garment(*g), top), (Piece::Legs(*g), legs)] {
                if !shows.is_empty() {
                    pieces.push((piece, region(Some(*self.garments.get(g)?), shows.concat())?));
                }
            }
        }
        Some(Dressed { pieces, lift: outfit.lift, heel: outfit.heel, ball: outfit.ball })
    }
}
