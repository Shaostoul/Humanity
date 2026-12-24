//! THE BODIES OF CREATURES MADE FROM PARTS (alien invasions rung 6b, 2026-12-23; docs/design/alien-invasions.md, section
//! 10). A creature that is one of a made species (`species::MadeOf`) is drawn as a body grown from the plan its parts name
//! (`humanity_animation::grown`, `data/species/bodies/`), by the same skinning that draws people, instead of as boxes.
//!
//! A species' body is grown once, beside the game, when the first of it is there; the boxes stand in until it is ready,
//! for a species whose plan nobody has written yet, and on a computer that draws people as boxes. All of a species share
//! the one mesh, in one of the renderer's guest places (`skin_register_guests`), and the pictures its skin was painted on
//! (`grown::skin`, `data/species/skins/`). Each has its own feet (`steps::Walk`).
//!
//! It is grown twice: with a third of the points and a small picture for those further off, which is ready first, and as it
//! is seen from near.
//!
//! `gather` and `draw` are called from `animation::draw_people`, which owns the frame's skinning; `drawn` then tells
//! `frame_lists_world` which creatures need no boxes.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;

use glam::{Mat4, Vec3};
use humanity_animation::grown::skin::{colour_of, dress, look::SkinPlan, shapes::tuft_picture, FAR, FAR_PX, NEAR_PX};
use humanity_animation::grown::{grow_with, plan::{look_of, BodyPlan, Look, CELLS}, steps::{Gait, Walk}, Ask, Grown};
use humanity_animation::pose;
use humanity_core::ecs::components::{Creature, Dead, Transform};
use humanity_systems::attacks;
use humanity_systems::species::{body_side, MadeOf, Sheet};

use crate::engine::feet_ground::{PersonGround, WorldGround};
use crate::engine::state::EngineState;
use crate::renderer::materials::{MATERIAL_TYPE_CHARACTER, MATERIAL_TYPE_HAIR};
use crate::renderer::model_materials::{painted, picture_levels, Levels, ModelLook, Picture, MATERIAL_TYPE_MODEL};
use crate::renderer::Renderer;

/// Where the plans of the bodies are and those of the skins, in the data folder.
const BODIES: &str = "species/bodies";
const SKINS: &str = "species/skins";
/// As near and further off: how much larger the cells of its mesh are, its picture's size, and one tuft of fur in how many.
const LEVELS: [(f32, u32, u32); 2] = [(1.0, NEAR_PX, 1), (FAR, FAR_PX, 4)];
/// One is further off from this many times its own size on (a cube of its weight: 16 m for one of 60 kg), and near again a
/// tenth before that.
const FAR_FROM: f32 = 40.0;
/// How many species can be drawn with bodies at once, each near and further off.
pub(crate) const GUESTS: usize = 4 * LEVELS.len();
/// How wide and high the picture of a tuft of fur is, and what share of a texel hair has to cover to be drawn.
const TUFT_PX: u32 = 512;
const TUFT_CUT: f32 = 0.35;
/// A species nobody has seen for this long gives its place back, seconds.
const KEPT_S: f32 = 60.0;
/// With the reuse switch off the plans are read and the bodies grown again this often, seconds.
const REUSE_OFF_S: f32 = 10.0;
/// Set in the number the renderer knows a creature's pose by, so it is never a person's.
const MOTION_KEY: u64 = 0xC4EA_0000_0000_0000;

/// One creature this frame.
struct Now {
    e: hecs::Entity,
    kind: usize,
    at: Vec3,
    yaw: f32,
    /// How long it has been dead, seconds.
    dead_s: Option<f32>,
    body: crate::engine::hit_feel::BodyNow,
}

/// A body as it comes from where it was grown: for which of `LEVELS`, and the pictures of its parts.
struct Made {
    level: usize,
    body: Grown,
    looks: Vec<(&'static str, ModelLook)>,
}

/// A species' body as it is drawn from near, or from further off.
#[derive(Default)]
struct Detail {
    body: Option<Grown>,
    /// The pictures of its parts that the renderer does not have yet, and the materials that hold those it has.
    looks: Vec<(&'static str, ModelLook)>,
    pictures: Vec<(&'static str, usize)>,
    /// Its place in the renderer, and whether the body there is this one.
    guest: Option<usize>,
    up: bool,
}

struct Kind {
    sheet: Arc<Sheet>,
    skin: Option<Arc<SkinPlan>>,
    levels: [Detail; LEVELS.len()],
    growing: Option<Receiver<Made>>,
    unseen_s: f32,
    /// How much is left in what it runs on, 0 to 1.
    charge: f32,
}

/// One creature's own: how it stands on its feet, and which of `LEVELS` it was drawn as.
struct Own {
    walk: Walk,
    level: usize,
}

struct Plans {
    bodies: BTreeMap<String, Arc<BodyPlan>>,
    skins: BTreeMap<String, Arc<SkinPlan>>,
}

/// The picture of a tuft of fur, the same for every species, and how light it is on the whole. Made beside the game, by the first
/// that has fur.
fn tuft_levels() -> &'static (Levels, f32) {
    static TUFT: std::sync::OnceLock<(Levels, f32)> = std::sync::OnceLock::new();
    TUFT.get_or_init(|| {
        let (rgba, light) = tuft_picture(TUFT_PX, 1);
        (picture_levels(Picture { rgba, w: TUFT_PX, h: TUFT_PX }), light)
    })
}

/// The materials creatures are drawn with. Each picture is in one, and has another for every colour it is drawn in; those of
/// a species that has gone are used again.
#[derive(Default)]
struct Paints {
    /// By their colour, how rough, how much of a metal and how bright.
    plain: HashMap<[u8; 6], usize>,
    coloured: HashMap<(usize, [u8; 3]), usize>,
    spare: Vec<usize>,
    /// The one with the picture of a tuft of fur.
    tuft: Option<usize>,
}

impl Paints {
    fn picture(&mut self, renderer: &mut Renderer, look: &ModelLook) -> usize {
        renderer.set_model_material(self.spare.pop(), look)
    }

    fn drop_picture(&mut self, renderer: &mut Renderer, picture: usize) {
        let gone: Vec<_> = self.coloured.keys().filter(|k| k.0 == picture).copied().collect();
        let all = gone.iter().filter_map(|k| self.coloured.remove(k)).chain([picture]);
        for m in all.collect::<Vec<_>>() {
            renderer.drop_material_texture(m);
            self.spare.push(m);
        }
    }

    /// The material that draws `picture` in this colour, by the rules of material type `kind`.
    fn coloured(&mut self, renderer: &mut Renderer, picture: usize, colour: [f32; 3], kind: f32, params2: [f32; 4]) -> usize {
        // Finer steps than anybody can tell apart, so that one that is hit does not leave a material for every frame.
        let key = (picture, colour.map(|c| (c.clamp(0.0, 2.0) * 60.0).round() as u8));
        if let Some(m) = self.coloured.get(&key) {
            return *m;
        }
        let [r, g, b] = key.1.map(|c| f32::from(c) / 60.0);
        let m = match self.spare.pop() {
            Some(m) => {
                renderer.update_material_full(m, [r, g, b, 1.0], 0.0, 0.5, kind, 0.0);
                renderer.update_material_params2(m, params2);
                renderer.share_material_texture(m, picture);
                m
            }
            None => renderer.add_material_like(picture, [r, g, b, 1.0], 0.5, kind, params2).unwrap_or(picture),
        };
        self.coloured.insert(key, m);
        m
    }

    /// The one for a part that has no picture: `colour`, or its look's own. `lit`: does what glows on it glow?
    fn plain(&mut self, renderer: &mut Renderer, look: Option<&Look>, colour: [f32; 3], lit: bool) -> usize {
        let colour = look.and_then(|l| l.colour).unwrap_or(colour);
        let (rough, metal, glow) = look.map_or((0.6, 0.0, 0.0), |l| (l.rough, l.metal, if lit { l.glow } else { 0.0 }));
        let step = |v: f32, most: f32| ((v / most).clamp(0.0, 1.0) * 63.0).round() as u8;
        let key = [step(colour[0], 1.0), step(colour[1], 1.0), step(colour[2], 1.0), step(rough, 1.0), step(metal, 1.0), step(glow, 16.0)];
        *self.plain.entry(key).or_insert_with(|| renderer.add_material_full([colour[0], colour[1], colour[2], 1.0], metal, rough, MATERIAL_TYPE_CHARACTER, glow))
    }

    fn tuft(&mut self, renderer: &mut Renderer, colour: [f32; 3]) -> usize {
        let (p, light) = tuft_levels();
        let params2 = [1.0, 0.0, TUFT_CUT, *light];
        let picture = *self.tuft.get_or_insert_with(|| renderer.add_character_material([1.0; 4], 0.9, MATERIAL_TYPE_HAIR, params2, &p.levels, p.w, p.h));
        self.coloured(renderer, picture, colour, MATERIAL_TYPE_HAIR, params2)
    }
}

#[derive(Default)]
pub(crate) struct CreatureBodies {
    plans: Option<Plans>,
    read_s: f32,
    /// reuse: site: a species' grown body, kept while any of it is near: with the switch off it is grown again every
    /// few seconds.
    kinds: Vec<Kind>,
    now: Vec<Now>,
    owns: HashMap<hecs::Entity, Own>,
    /// Those drawn with a body this frame.
    pub(crate) drawn: HashSet<hecs::Entity>,
    paints: Paints,
    /// The renderer's places for them.
    guests: std::ops::Range<usize>,
}

/// The plans in one folder of the data, by their ids. One that does not read is left out, and Settings says so.
fn read_all<T>(data_dir: &Path, folder: &str, read: impl Fn(&str) -> Result<(String, T), String>, without: &str) -> BTreeMap<String, Arc<T>> {
    let files = std::fs::read_dir(data_dir.join(folder)).into_iter().flatten().flatten().map(|f| f.path());
    let read = files.filter(|p| p.extension().is_some_and(|e| e == "ron")).filter_map(|p| {
        let rel = format!("{folder}/{}", p.file_name()?.to_string_lossy());
        match std::fs::read_to_string(&p).map_err(|e| e.to_string()).and_then(|text| read(&text)) {
            Ok((id, plan)) => {
                humanity_core::embedded_data::note_reads_again(&rel);
                Some((id, Arc::new(plan)))
            }
            Err(e) => {
                log::error!("data/{rel}: {e}. {without}");
                humanity_core::embedded_data::note_refused(&rel, &e);
                None
            }
        }
    });
    read.collect()
}

impl Plans {
    fn read(data_dir: &Path) -> Plans {
        let body = |text: &str| BodyPlan::from_ron(text).map(|p| (p.id.clone(), p));
        let skin = |text: &str| SkinPlan::from_ron(text).map(|p| (p.id.clone(), p));
        Plans {
            bodies: read_all(data_dir, BODIES, body, "Species with this body are drawn as boxes"),
            skins: read_all(data_dir, SKINS, skin, "Species with this skin are drawn in one plain colour"),
        }
    }

    fn skin(&self, s: &Sheet) -> Option<Arc<SkinPlan>> {
        self.skins.get(s.part("skin")?).cloned()
    }
}

/// What to grow for a species.
fn ask(s: &Sheet) -> Ask {
    let size_m = body_side(s.mass_kg);
    // The one that leads them has that to show for it, where its plan says what.
    let leads = s.is_the_leader().then(|| "leads".to_string());
    Ask { size_m, hips_m: s.shape.middle() * size_m, parts: s.parts.iter().map(|p| p.id.clone()).chain(leads).collect(), code: u64::from(s.code) }
}

/// Begin to grow a species' body beside the game, if there is a plan for it: first as it is seen from further off, which is
/// sooner done.
fn begin(plans: &Plans, s: &Sheet) -> Option<Receiver<Made>> {
    let (plan, skin) = (plans.bodies.get(s.part("body")?)?.clone(), plans.skin(s));
    let (ask, (tx, rx)) = (ask(s), std::sync::mpsc::channel());
    let made = std::thread::Builder::new().name("creature-body".into()).spawn(move || {
        let (from, mut girth) = (std::time::Instant::now(), None);
        for (level, (coarse, px, one_in)) in LEVELS.into_iter().enumerate().rev() {
            let mut body = grow_with(&plan, &ask, coarse, girth);
            girth = Some(body.girth);
            let mut looks = Vec::new();
            if let Some(skin) = &skin {
                if skin.fur.is_some() {
                    tuft_levels();
                }
                let worn = dress(&mut body, skin, ask.code, px, one_in);
                let pictures = [("skin", Some(worn.skin)), ("plate", worn.plate), ("shell", worn.shell)];
                looks.extend(pictures.into_iter().filter_map(|(part, p)| p.map(|p| (part, painted(p.colour, p.surface, p.px)))));
            }
            log::info!("A body for species {}: {} points, after {:.0} ms", ask.code, body.model.vertex_count(), from.elapsed().as_secs_f32() * 1000.0);
            if tx.send(Made { level, body, looks }).is_err() {
                return;
            }
        }
    });
    made.map_err(|e| log::warn!("No thread to grow a creature's body on: {e}")).ok()?;
    Some(rx)
}

impl CreatureBodies {
    /// A plan was saved: read them again and grow every body anew, the old one drawn until then.
    pub(crate) fn request_reread(&mut self) {
        self.plans = None;
    }

    /// The renderer forgot every body, these too (the people's library was read again), and has these places for them.
    pub(crate) fn placed_anew(&mut self, guests: std::ops::Range<usize>) {
        self.guests = guests;
        for l in self.kinds.iter_mut().flat_map(|k| &mut k.levels) {
            (l.guest, l.up) = (None, false);
        }
    }

    fn kind_of(&mut self, sheet: &Arc<Sheet>) -> usize {
        // The one that leads a pack is the same species, and larger.
        let same = |k: &Kind| Arc::ptr_eq(&k.sheet, sheet) || (k.sheet.is_same(sheet) && k.sheet.mass_kg == sheet.mass_kg);
        if let Some(i) = self.kinds.iter().position(same) {
            return i;
        }
        let (growing, skin) = self.plans.as_ref().map_or((None, None), |p| (begin(p, sheet), p.skin(sheet)));
        self.kinds.push(Kind { sheet: sheet.clone(), skin, levels: Default::default(), growing, unseen_s: 0.0, charge: 1.0 });
        self.kinds.len() - 1
    }

    /// Read the plans if they are not, take in the bodies that are ready, and let go of what nobody sees.
    fn settle(&mut self, data_dir: &Path, dt: f32) {
        self.read_s += dt;
        let again = self.plans.is_none() || (!humanity_core::reuse::enabled() && self.read_s > REUSE_OFF_S);
        if again && !self.now.is_empty() {
            let plans = Plans::read(data_dir);
            for k in &mut self.kinds {
                (k.growing, k.skin) = (begin(&plans, &k.sheet), plans.skin(&k.sheet));
            }
            (self.plans, self.read_s) = (Some(plans), 0.0);
        }
        for (i, k) in self.kinds.iter_mut().enumerate() {
            k.unseen_s = if self.now.iter().any(|n| n.kind == i) { 0.0 } else { k.unseen_s + dt };
            match k.growing.as_ref().map(Receiver::try_recv) {
                Some(Ok(made)) => {
                    let l = &mut k.levels[made.level];
                    (l.body, l.looks, l.up) = (Some(made.body), made.looks, false);
                }
                Some(Err(TryRecvError::Disconnected)) => k.growing = None,
                _ => {}
            }
        }
    }

    /// A place in the renderer for kind `i` at this level: its own, a free one, or one of whichever has been unseen longest.
    fn place(&mut self, i: usize, level: usize) -> Option<usize> {
        if self.kinds[i].levels[level].guest.is_some() {
            return self.kinds[i].levels[level].guest;
        }
        let taken: Vec<usize> = self.kinds.iter().flat_map(|k| &k.levels).filter_map(|l| l.guest).collect();
        let free = self.guests.clone().find(|g| !taken.contains(g)).or_else(|| {
            let has = |k: &&mut Kind| k.unseen_s > 0.0 && k.levels.iter().any(|l| l.guest.is_some());
            let last = self.kinds.iter_mut().filter(has).max_by(|a, b| a.unseen_s.total_cmp(&b.unseen_s))?;
            let l = last.levels.iter_mut().find(|l| l.guest.is_some())?;
            l.up = false;
            l.guest.take()
        });
        self.kinds[i].levels[level].guest = free;
        free
    }

    /// At which of `LEVELS` one of kind `i` is drawn that should be drawn at `wanted`, and its place in the renderer: the other
    /// if that one is not ready. One body a frame is given to the renderer, with its pictures (`given`).
    fn ready(&mut self, renderer: &mut Renderer, i: usize, wanted: usize, given: &mut bool) -> Option<(usize, usize)> {
        for level in [wanted, 1 - wanted] {
            if self.kinds[i].levels[level].body.is_none() {
                continue;
            }
            let Some(guest) = self.place(i, level) else { continue };
            let l = &mut self.kinds[i].levels[level];
            if !l.up && !*given {
                *given = true;
                renderer.skin_set_guest(guest, l.body.as_ref().map(|b| &b.model));
                if !l.looks.is_empty() {
                    l.pictures.drain(..).for_each(|(_, p)| self.paints.drop_picture(renderer, p));
                    l.pictures = l.looks.drain(..).map(|(part, look)| (part, self.paints.picture(renderer, &look))).collect();
                }
                l.up = true;
            }
            if l.up {
                return Some((level, guest));
            }
        }
        None
    }
}

/// How many of a machine's cells are not empty when so much is left in all of them together.
pub(crate) fn cells_lit(charge: f32) -> u32 {
    (charge * CELLS.len() as f32).ceil() as u32
}

/// Is `part` one of them, and empty? The last goes out first.
fn is_spent(part: &str, charge: f32) -> bool {
    CELLS.iter().position(|c| *c == part).is_some_and(|i| i as u32 >= cells_lit(charge))
}

/// How a part of a machine looks that has stopped, or has nothing in it.
fn spent(part: &str) -> &str {
    if look_of(part) == "cell" { "spent" } else { look_of(part) }
}

/// Which creatures with a species of their own are here this frame, and their bodies begun where they are new.
pub(crate) fn gather(state: &mut EngineState, dt: f32) {
    state.creature_bodies.drawn.clear();
    if !state.animation.draws_bodies() {
        return;
    }
    let seen: Vec<(Arc<Sheet>, Now)> = state
        .game_world
        .world
        .query::<(hecs::Entity, &Creature, &Transform, Option<&Dead>, &MadeOf)>()
        .without::<&humanity_systems::ai::Raider>()
        .iter()
        .map(|(e, c, t, dead, m)| {
            // It leans from a blow as its boxes do (engine/frame_lists_world.rs), and falls in its own way (`Walk::stands`):
            // with motion reduced it lies there at once.
            let dead_s = dead.map(|d| if state.gui_state.prefs.settings.reduce_motion { f32::MAX } else { d.since });
            let body = crate::engine::hit_feel::body(state, e, c.body_side, c.tint, dead.map(|d| d.since));
            let ahead = t.rotation * Vec3::Z;
            (m.0.clone(), Now { e, kind: 0, at: t.position, yaw: ahead.x.atan2(ahead.z), dead_s, body })
        })
        .collect();
    let attack = if seen.iter().any(|(s, _)| s.runs_s.is_some()) { attacks::with(&state.data_store, |a| a.now.as_ref().and_then(|n| Some((n.kind.clone()?, n.charge())))).flatten() } else { None };
    let b = &mut state.creature_bodies;
    b.now.clear();
    for (sheet, now) in seen {
        let kind = b.kind_of(&sheet);
        // One that came in no attack is as good as new.
        b.kinds[kind].charge = attack.as_ref().filter(|(k, _)| k.is_same(&sheet)).map_or(1.0, |(_, left)| *left);
        b.now.push(Now { kind, ..now });
    }
    let here: HashSet<hecs::Entity> = b.now.iter().map(|n| n.e).collect();
    b.owns.retain(|e, _| here.contains(e));
    b.settle(&state.data_dir, dt);
}

/// Put the bodies of this frame's creatures among the skinned ones. Called between the renderer's `skin_begin_frame` and
/// `skin_submit`. `home` puts the ship they are in where it is drawn, `eye` is where that is seen from, and `ground` is what is
/// under their feet there.
pub(crate) fn draw(b: &mut CreatureBodies, renderer: &mut Renderer, home: &Mat4, eye: Vec3, ground: &WorldGround, dt: f32) {
    let (mut rows, mut model, mut given) = (Vec::new(), Vec::new(), false);
    for n in std::mem::take(&mut b.now) {
        let (was, size_m) = (b.owns.get(&n.e).map_or(0, |o| o.level), body_side(b.kinds[n.kind].sheet.mass_kg));
        let far = home.transform_point3(n.at).distance(eye) > FAR_FROM * size_m * if was == 0 { 1.0 } else { 0.9 };
        let Some((level, guest)) = b.ready(renderer, n.kind, usize::from(far), &mut given) else { continue };
        let k = &b.kinds[n.kind];
        let l = &k.levels[level];
        let Some(body) = &l.body else { continue };
        let gait = Gait { cover_m: k.sheet.cover_m, swing_s: k.sheet.swing_s };
        let own = b.owns.entry(n.e).or_insert_with(|| Own { walk: Walk::new(n.e.to_bits().get()), level });
        own.level = usize::from(far);
        own.walk.step(body, &gait, n.at, n.yaw, dt, n.dead_s, &PersonGround { world: ground, reference: n.at.y });
        let stands = own.walk.stands(body, n.body.lean);
        own.walk.pose(body, &stands, &mut model);
        rows.clear();
        pose::palette_rows(&body.skeleton, &model, &mut rows);
        let morphs = pose::morph_rows(&[], body.model.vertex_count() as u32);
        let index = renderer.skin_push_palette(n.e.to_bits().get() ^ MOTION_KEY, pose::affine_rows(&(*home * stands)), &morphs, &rows);
        let plan = b.plans.as_ref().and_then(|p| p.bodies.get(&body.skeleton.rig));
        for (region, part) in body.model.primitives.iter().enumerate() {
            let part = part.material.as_str();
            let worn = k.skin.as_ref().and_then(|s| colour_of(s, part, n.body.tint));
            let picture = l.pictures.iter().find(|p| p.0 == part).map(|p| p.1);
            let material = match (worn, picture) {
                (Some(colour), Some(picture)) => b.paints.coloured(renderer, picture, colour, MATERIAL_TYPE_MODEL, [1.0, 0.0, 0.0, 0.0]),
                (Some(colour), None) if !["skin", "plate", "shell"].contains(&part) => b.paints.tuft(renderer, colour),
                _ => {
                    let runs = n.dead_s.is_none();
                    let look = plan.and_then(|p| p.looks.get(if !runs || is_spent(part, k.charge) { spent(part) } else { look_of(part) }));
                    b.paints.plain(renderer, look, n.body.tint, runs)
                }
            };
            renderer.skin_middle(guest, region, material, index);
        }
        b.drawn.insert(n.e);
    }
    // One nobody has seen for a while is grown again if it comes back.
    for l in b.kinds.iter().filter(|k| k.unseen_s > KEPT_S).flat_map(|k| &k.levels) {
        if let Some(g) = l.guest {
            renderer.skin_set_guest(g, None);
        }
        l.pictures.iter().for_each(|(_, p)| b.paints.drop_picture(renderer, *p));
    }
    b.kinds.retain(|k| k.unseen_s <= KEPT_S);
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_systems::species::Parts;

    /// EVERY BODY AND EVERY SKIN A SPECIES CAN HAVE HAS A PLAN, and what a body's plan says of a part is said of one there is: a
    /// wrong name in either file would leave a species its boxes, or its horn on a head that never rams, and nobody would be told.
    ///
    /// RED 2026-12-23, twice: with the plan for fur called something else, and with a set of claws no part asks for.
    /// Red again 2026-12-23 with a mast no plan knows.
    #[test]
    fn every_body_and_skin_a_species_can_have_has_a_plan() {
        let dir = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let plans = Plans::read(&dir);
        let parts = Parts::load(&dir).expect("the parts read");
        let (mut bodies, mut skins, mut others) = (HashSet::new(), HashSet::new(), HashSet::new());
        let all = &parts;
        // What grows has none.
        let made = all.families.iter().flat_map(|f| (0..500).map(move |code| all.make(&f.id, code).expect("a species"))).filter(|s| s.grows.is_none());
        others.insert("leads".to_string());
        for s in made {
            for had in s.parts {
                if had.slot == "body" {
                    bodies.insert(had.id);
                    continue;
                }
                if had.slot == "skin" {
                    skins.insert(had.id.clone());
                }
                others.insert(had.id);
            }
        }
        assert_eq!(plans.bodies.keys().cloned().collect::<HashSet<_>>(), bodies);
        assert_eq!(plans.skins.keys().cloned().collect::<HashSet<_>>(), skins);
        for p in plans.bodies.values() {
            assert!(p.when.keys().all(|k| others.contains(k)), "{}: {:?} against {others:?}", p.id, p.when.keys());
        }
    }

    /// A MACHINE'S CELLS GO DARK ONE AFTER ANOTHER, the last first, a quarter of its time each, and none glows on one that is empty.
    ///
    /// RED 2026-12-23 with each of: the first cell goes out first; a mast no plan knows; the last spark is not seen.
    #[test]
    fn its_cells_go_dark_one_after_another() {
        let lit = |charge: f32| CELLS.map(|c| !is_spent(c, charge));
        assert_eq!(lit(1.0), [true; 4]);
        assert_eq!(lit(0.76), [true; 4]);
        assert_eq!(lit(0.74), [true, true, true, false]);
        assert_eq!(lit(0.3), [true, true, false, false]);
        assert_eq!(lit(0.01), [true, false, false, false]);
        assert_eq!(lit(0.0), [false; 4]);
        assert!(!is_spent("lamp", 0.0) && spent("cell_2") == "spent" && spent("lamp") == "lamp");
    }
}
