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

use std::collections::{BTreeMap, HashMap};
use std::sync::{mpsc, Arc};

use humanity_animation::look::wardrobe::{self, Outfit, SharedGarment, SharedHair};
use humanity_animation::CharacterLibrary;
use humanity_core::hair_recipe;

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

/// A style of hair as somebody wears it: the garment, their six hair sliders in quarters (nobody sees less from afar), and the hat
/// with a crown it goes under.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(crate) struct HairKey(usize, [i8; 6], Option<usize>);

impl HairKey {
    fn new(lib: &CharacterLibrary, g: usize, detail: &BTreeMap<String, f32>, hat: Option<usize>) -> Self {
        let grown = lib.look.as_ref().and_then(|l| l.garments.get(g)).is_some_and(|x| x.grown.is_some());
        HairKey(g, hair_recipe::SLIDERS.map(|(id, _, _)| if grown { (detail.get(id).copied().unwrap_or(0.0).clamp(-1.0, 1.0) * 4.0).round() as i8 } else { 0 }), hat)
    }

    fn detail(&self) -> BTreeMap<String, f32> {
        hair_recipe::SLIDERS.iter().zip(self.1).map(|((id, _, _), v)| (id.to_string(), f32::from(v) * 0.25)).collect()
    }
}

/// Hair in the wardrobe: the regions (`Renderer::skin_middle`) of the hair, of the scalp under it and of the skin outside its
/// hairline. The last two are drawn in place of the body's own painted hair.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Haired {
    pub hair: usize,
    pub scalp: Option<usize>,
    pub skin: Option<usize>,
}

/// What a thread was given to make, and what it made.
#[derive(Debug, Clone, PartialEq)]
enum Job {
    Outfit(Vec<usize>),
    Hair(HairKey),
}
enum Made {
    Outfit(Sewn),
    Hair(SharedHair),
}

/// The wardrobe has room for this many heads of hair somebody changed by the sliders, beside every style as written.
const OWN_HAIR: usize = 4;

/// One body's wardrobe.
#[derive(Default)]
struct OfBody {
    /// Where each garment's vertices are.
    garments: HashMap<usize, (u32, u32)>,
    /// The region of these triangles over these vertices (by where they start), for the next outfit that shows them.
    regions: HashMap<(u32, Vec<u32>), usize>,
    /// The outfits, by their garments. None: being sewn, or it does not fit.
    outfits: HashMap<Vec<usize>, Option<Arc<Dressed>>>,
    /// The hair. None: being grown, or it does not fit.
    hairs: HashMap<HairKey, Option<Haired>>,
}

/// Every body's wardrobe, and what is being sewn.
#[derive(Default)]
pub(crate) struct Wardrobe {
    /// reuse: site: sewn from the character library and let go with it (`forget`), and with the switch off the library
    /// is read again every few seconds (`ensure_loaded`), so nothing here is older than that.
    bodies: HashMap<usize, OfBody>,
    sewing: Vec<(usize, Job, mpsc::Receiver<Made>)>,
}

/// The room a body's wardrobe is given, vertices and indices: every garment the library has once (an outfit's top and trousers lie in
/// the outfit), and what shows of the body under them.
pub(crate) fn room(lib: &CharacterLibrary, body: usize) -> (usize, usize) {
    let Some(look) = lib.look.as_ref().filter(|_| lib.bodies[body].base.is_some()) else { return (0, 0) };
    let every = look.garments.iter().filter(|g| wardrobe::is_shared(g.def.kind) && g.half_of.is_none()).map(|g| g.built_size());
    let hair = look.garments.iter().filter(|g| look.hair.far.on && g.def.kind == humanity_animation::GarmentKind::Hair);
    let grown = hair.clone().find(|g| g.grown.is_some()).into_iter().flat_map(|g| std::iter::repeat_n(g, OWN_HAIR));
    let hair = hair.chain(grown).map(|g| wardrobe::shared_hair_size(&lib.bodies[body], look, g));
    let (v, i) = every.chain(hair).fold((0, 0), |s, x| (s.0 + x.0, s.1 + x.1));
    let whole: usize = lib.bodies[body].model.primitives.iter().map(|p| p.indices.len()).sum();
    (v, i + whole * SHOWN_BODIES)
}

/// The garment whose points are kept for `g`, and which of them is its first: the outfit it is half of, or itself.
fn whole_of(look: &humanity_animation::LookLibrary, g: usize) -> (usize, u32) {
    look.garments[g].half_of.unwrap_or((g, 0))
}

/// Sew an outfit and every garment in it.
pub(crate) fn sew(lib: &CharacterLibrary, body: usize, garments: &[usize]) -> Option<Sewn> {
    let b = &lib.bodies[body];
    let (look, base) = (lib.look.as_ref()?, b.base.as_ref()?);
    let outfit = wardrobe::outfit(b, base, look, &lib.humanoid, garments);
    let mut whole: Vec<usize> = outfit.worn.iter().map(|&(g, _)| whole_of(look, g).0).collect();
    whole.sort_unstable();
    whole.dedup();
    let sewn = whole.into_iter().filter_map(|g| Some((g, wardrobe::shared_garment(b, base, look, &lib.humanoid, g)?))).collect();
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
        if self.start(lib, body, Job::Outfit(garments.to_vec())) {
            self.bodies.entry(body).or_default().outfits.insert(garments.to_vec(), None);
        }
        None
    }

    /// The hair somebody wears, once it is in the wardrobe; the first call has it grown. None too while they wear none, under a
    /// closed helmet, and with `far: on` false in hair.ron.
    pub fn hair(&mut self, lib: &Arc<CharacterLibrary>, body: usize, worn: &[usize], detail: &BTreeMap<String, f32>) -> Option<(usize, Haired)> {
        let look = lib.look.as_ref().filter(|l| l.hair.far.on)?;
        let of = |g: &usize| look.garments.get(*g);
        if worn.iter().filter_map(of).any(|x| x.closes_the_head()) {
            return None;
        }
        let g = worn.iter().copied().find(|g| of(g).is_some_and(|x| x.def.kind == humanity_animation::GarmentKind::Hair))?;
        let hat = worn.iter().copied().find(|g| of(g).is_some_and(|x| x.has_crown()));
        let key = HairKey::new(lib, g, detail, hat);
        if let Some(have) = self.bodies.get(&body).and_then(|b| b.hairs.get(&key)) {
            return have.map(|h| (g, h));
        }
        if self.start(lib, body, Job::Hair(key)) {
            self.bodies.entry(body).or_default().hairs.insert(key, None);
        }
        None
    }

    /// Have a thread of its own do this, unless enough are at work.
    fn start(&mut self, lib: &Arc<CharacterLibrary>, body: usize, job: Job) -> bool {
        if self.sewing.len() >= SEWING {
            return false;
        }
        let (tx, rx) = mpsc::channel();
        let (lib, its) = (Arc::clone(lib), job.clone());
        let made = std::thread::Builder::new().name("clothes".into()).spawn(move || {
            let made = match its {
                Job::Outfit(garments) => sew(&lib, body, &garments).map(Made::Outfit),
                Job::Hair(key) => grow(&lib, body, key).map(Made::Hair),
            };
            if let Some(made) = made {
                let _ = tx.send(made);
            }
        });
        match made {
            Ok(_) => self.sewing.push((body, job, rx)),
            Err(e) => {
                log::warn!("Characters: could not start sewing clothes ({e}); trying again");
                return false;
            }
        }
        true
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
        let (body, job, _) = self.sewing.swap_remove(k);
        let (Some(sewn), Some(&gpu)) = (sewn, gpu_bodies.get(body)) else {
            log::warn!("Characters: an outfit's sewing stopped without one; its wearers past the near tier stay painted");
            return;
        };
        let _cost = humanity_core::frame_costs::stage("cpu.look_build");
        let t0 = std::time::Instant::now();
        let of = self.bodies.entry(body).or_default();
        let (sewn, garments) = match (sewn, job) {
            (Made::Outfit(sewn), Job::Outfit(garments)) => (sewn, garments),
            (Made::Hair(made), Job::Hair(key)) => {
                let mut placed = put_hair(renderer, gpu, &made);
                if placed.is_none() && !(of.garments.is_empty() && of.regions.is_empty() && of.hairs.values().all(Option::is_none)) {
                    log::info!("Characters: the wardrobe of {} is full; emptied, and filled again with what people wear now", lib.bodies[body].choice);
                    *of = OfBody::default();
                    renderer.skin_wardrobe_clear(gpu);
                    placed = put_hair(renderer, gpu, &made);
                }
                let name = lib.look.as_ref().and_then(|l| l.garments.get(key.0)).map_or("?", |x| x.def.id.as_str());
                match placed {
                    Some(_) => log::info!("Characters: {name} on {} for everybody past the near tier: {} triangles, {} points, onto the GPU in {:.2} ms", lib.bodies[body].choice, made.hair.len() / 3, made.made.vertices.len(), t0.elapsed().as_secs_f32() * 1000.0),
                    None => log::warn!("Characters: {name} on {} does not fit the wardrobe; painted on whoever wears it past the near tier", lib.bodies[body].choice),
                }
                of.hairs.insert(key, placed);
                return;
            }
            _ => return,
        };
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

/// Grow the hair of this key on a body.
fn grow(lib: &CharacterLibrary, body: usize, key: HairKey) -> Option<SharedHair> {
    let b = &lib.bodies[body];
    wardrobe::shared_hair(b, b.base.as_ref()?, lib.look.as_ref()?, &lib.humanoid, key.0, &key.detail(), key.2)
}

/// Put hair on the graphics card. None when it does not fit.
fn put_hair(renderer: &mut Renderer, gpu: usize, made: &SharedHair) -> Option<Haired> {
    let points = Some(renderer.skin_wardrobe_points(gpu, &made.made.vertices, &made.made.morphs)?);
    let mut region = |shows: &[u32]| if shows.is_empty() { Some(None) } else { renderer.skin_wardrobe_region(gpu, points, shows).map(Some) };
    Some(Haired { hair: region(&made.hair)??, scalp: region(&made.scalp)?, skin: region(&made.skin)? })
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
            let look = lib.look.as_ref()?;
            let data = &look.garments[*g].data;
            let (whole, first) = whole_of(look, *g);
            let (base, all) = *self.garments.get(&whole)?;
            let points = (base + first, if whole == *g { all } else { data.drawn.len() as u32 });
            let below: std::collections::HashSet<u32> = data.indices[data.legs_from..].iter().copied().collect();
            let (legs, top): (Vec<&[u32]>, Vec<&[u32]>) = shows.chunks_exact(3).partition(|t| below.contains(&t[0]));
            for (piece, shows) in [(Piece::Garment(*g), top), (Piece::Legs(*g), legs)] {
                if !shows.is_empty() {
                    pieces.push((piece, region(Some(points), shows.concat())?));
                }
            }
        }
        Some(Dressed { pieces, lift: outfit.lift, heel: outfit.heel, ball: outfit.ball })
    }
}
