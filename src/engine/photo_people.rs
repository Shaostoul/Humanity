//! PEOPLE IN A PICTURE (2026-12-24, docs/design/camera-blur.md section 4). "We could add NPCs to pictures to show not
//! empty rooms. We can even pose people in silly fashions" (the operator). Made-up people who stand where you put
//! them, in a pose of data/characters/poses.ron, while photo mode is open. The panel (gui/pages/photo.rs) keeps the
//! list in `GuiState.world.photo.people`; this finds the ground under each, and gives engine/animation.rs a body to
//! draw and the pose it stands in. They are drawn here and nowhere else: nothing about them is saved or sent, and
//! nobody walks round them.
//!
//! A PLACE IS SAID FROM WHERE YOU STAND, to your left and ahead, so it is the same aboard, on a planet and in a tram.

use std::collections::HashMap;

use glam::{Mat4, Quat, Vec3};
use humanity_animation::poses::{Figure, Held, PoseDef, Rests};
use humanity_animation::{CharacterLibrary, Ground, Pose};
use humanity_core::skin_data::SkinnedModelData;

use crate::engine::anchor_probe::{seat_drop, skinned_drawn};
use crate::engine::animation::{body_rotation, facing_about, facing_for_camera_yaw, FigureKey, Person, ShapeValues};
use crate::engine::feet_ground::{PersonGround, WorldGround};
use crate::engine::state::EngineState;
use crate::gui::pages::photo::{Camera, PhotoPerson};
use crate::renderer::RenderObject;

/// Which of the made-up names of data/crowd/townspeople.ron go to whom.
const FOLK_SEED: u64 = 0x7068_6f74_6f21;
/// The other one of two who come together is this far on in the numbers.
const OTHER_ONE: u32 = 1 << 30;
/// Somebody new stands this far off when the camera looks at no floor near by, and never nearer or further than these.
const AHEAD_M: f32 = 3.0;
const NEAR_FAR_M: (f32, f32) = (1.5, 6.0);

/// Everybody in the picture, for one frame.
#[derive(Default)]
pub(crate) struct Posing {
    pub poses: HashMap<FigureKey, PoseDef>,
    things: Vec<(Held, Vec3, Quat)>,
}

impl Posing {
    /// Somebody's palms are here in the world, and `turn` is the way they stand: what they hold goes between them.
    pub(crate) fn hold(&mut self, key: FigureKey, palms: [Vec3; 2], turn: Quat) {
        if let Some(h) = self.poses.get(&key).and_then(|d| d.holds.as_ref()) {
            self.things.push((h.clone(), (palms[0] + palms[1]) * 0.5 + turn * Vec3::from(h.at), turn));
        }
    }
}

/// The things people hold, made when first held, and again after photo mode closed, so a changed model is seen.
#[derive(Default)]
pub(crate) struct Things {
    made: HashMap<String, Option<Thing>>,
    /// The slots of the ones made before, to be filled again.
    before: HashMap<String, Vec<Part>>,
    old: bool,
}

struct Thing {
    parts: Vec<Part>,
    /// Its width and height as made, metres.
    size: (f32, f32),
}

/// One material's worth of a thing.
#[derive(Clone, Copy)]
struct Part {
    mesh: usize,
    material: usize,
    clear: bool,
    /// The material is this thing's alone, a flat colour; not one its model shares with those placed in the home.
    flat: bool,
}

impl Things {
    /// Photo mode closed.
    pub(crate) fn let_go(&mut self) {
        self.old = true;
    }
}

/// Where your own body stands: its feet, the way up there, and the way it faces.
pub(crate) fn my_place(state: &EngineState) -> (Vec3, Vec3, f32) {
    let (up, facing) = if state.camera.surface_mode {
        let up = state.camera.surface_up.normalize_or_zero();
        (up, facing_about(up, state.camera.forward()))
    } else {
        (Vec3::Y, facing_for_camera_yaw(state.camera.yaw))
    };
    (state.camera.position - up * state.controller.eye_height(), up, facing)
}

/// Where the photograph is taken from, said from where you stand, and how far off somebody new is put.
fn camera((feet, up, facing): (Vec3, Vec3, f32), eye: Vec3, view: Vec3) -> Camera {
    let own = body_rotation(up, facing).inverse();
    let (at, looks) = (own * (eye - feet), own * view);
    // Where the middle of the picture meets the floor you stand on.
    let level = looks.x.hypot(looks.z);
    let aim_m = if looks.y < -0.02 { at.y / -looks.y * level } else { AHEAD_M };
    Camera { left: at.x, ahead: at.z, turned_deg: looks.x.atan2(looks.z).to_degrees(), aim_m: aim_m.clamp(NEAR_FAR_M.0, NEAR_FAR_M.1) }
}

/// The people of the panel's list and what their poses are called, for the panel (engine/photo_mode.rs, once a frame).
pub(crate) fn tell_the_panel(state: &mut EngineState) {
    let camera = camera(my_place(state), state.camera.effective_position(), state.camera.view_dir());
    let lib = state.animation.library();
    let p = &mut state.gui_state.world.photo;
    p.camera = camera;
    let Some(poses) = lib.as_ref().map(|l| &l.poses) else { return };
    // Whoever only comes with somebody else is not chosen alone.
    let chosen = poses.poses.iter().filter(|a| !poses.poses.iter().any(|b| b.with.as_ref().is_some_and(|w| w.pose == a.id)));
    if !chosen.clone().map(|a| &a.id).eq(&p.poses) {
        p.poses = chosen.map(|a| a.id.clone()).collect();
    }
    let two = |q: &PhotoPerson| poses.get(&q.pose).is_some_and(|d| d.with.is_some());
    p.full = p.people.iter().map(|q| 1 + usize::from(two(q))).sum::<usize>() >= p.most_people;
    if p.people.iter().any(|q| q.name.is_empty()) {
        let folk = humanity_ship::town_life::told().folk;
        for q in p.people.iter_mut().filter(|q| q.name.is_empty()) {
            let two = two(q);
            let name = |who| folk.name(FOLK_SEED, who);
            q.name = if two { humanity_core::i18n::tf("photo.two_people", &[("one", &name(q.who)), ("other", &name(q.who + OTHER_ONE))]) } else { name(q.who) };
        }
    }
}

/// Everybody of `list` added to the people of this frame, on the ground under each.
pub(crate) fn stand(list: &[PhotoPerson], me: (Vec3, Vec3, f32), eye: Vec3, lib: &CharacterLibrary, world: &WorldGround, people: &mut Vec<Person>) -> Posing {
    let (feet, up, facing) = me;
    let own = body_rotation(up, facing);
    let ground = PersonGround { world, reference: feet.y };
    let mut posing = Posing::default();
    let mut add = |who: u32, crew: bool, def: &PoseDef, left: f32, ahead: f32, over_m: f32, turned_deg: f32| {
        let turned_deg = turned_deg % 360.0;
        let flat = feet + own * Vec3::new(left, 0.0, ahead);
        let floor = ground.ground(flat).map_or(flat, |g| g.point);
        let stands = floor + up * over_m;
        let facing = facing + turned_deg.to_radians();
        let key = FigureKey::Posed(who);
        let seed = crate::engine::animation::figure_seed(key);
        let wearer = if crew { "crew" } else { "other" };
        // The measured colours that go with their face, as everybody aboard has.
        let colours = lib.wearer(wearer).map(|w| w.varied_complexion(seed));
        people.push(Person {
            key,
            feet: stands,
            facing,
            height: 1.0,
            shape: ShapeValues::Varied(seed),
            wearer,
            body: None,
            skin: colours.map(|c| c.skin),
            hair: colours.map(|c| c.hair),
            eyes: colours.map(|c| c.eyes),
            iris: None,
            outfit: None,
            up,
            crouch: false,
            airborne: false,
            detail: Default::default(),
            dress: Default::default(),
            act: None,
            look: def.looks_at_you.then_some(eye),
            first_person: false,
            mirror_only: false,
            held: [None, None],
            second_hand: None,
        });
        posing.poses.insert(key, def.clone());
    };
    for q in list {
        let Some(def) = lib.poses.get(&q.pose) else { continue };
        add(q.who, q.crew, def, q.left, q.ahead, q.over_m, q.turned_deg);
        if let Some((w, other)) = def.with.as_ref().and_then(|w| Some((w, lib.poses.get(&w.pose)?))) {
            let by = Quat::from_rotation_y(q.turned_deg.to_radians()) * Vec3::new(w.at.0, 0.0, w.at.1);
            add(q.who + OTHER_ONE, q.crew, other, q.left + by.x, q.ahead + by.z, q.over_m, q.turned_deg + w.turned_deg);
        }
    }
    posing
}

/// Put a body into its pose, its height over the ground read from the mesh it is drawn with.
#[allow(clippy::too_many_arguments)]
pub(crate) fn strike(def: &PoseDef, who: &Figure, mesh: &SkinnedModelData, seat: &[(usize, usize)], weights: &[(usize, f32)], rows: &mut Vec<[f32; 4]>, pose: &mut Pose, joints: &mut Vec<Mat4>) {
    let mut low = |joints: &[Mat4], rests: Rests| {
        rows.clear();
        humanity_animation::pose::palette_rows(who.skel, joints, rows);
        let hips = joints[who.hands.hips].w_axis.truncate();
        match rests {
            Rests::Lowest(_) => skinned_drawn(mesh, weights, rows, &Mat4::IDENTITY, 1).iter().map(|v| v.y).reduce(f32::min),
            Rests::Seat(_) => seat_drop(mesh, seat, weights, rows, hips, Some(Vec3::Z)).map(|drop| hips.y - drop),
        }
    };
    def.strike(who, &mut low, pose, joints);
}

/// What they hold, at the size their pose says and in their hands, into `solid` and `clear`.
pub(crate) fn draw_things(state: &mut EngineState, posing: &Posing, solid: &mut Vec<RenderObject>, clear: &mut Vec<RenderObject>) {
    // reuse: site: a thing in a hand is made once each time photo mode is open; with reuse off, every frame.
    if std::mem::take(&mut state.photo_things.old) || !humanity_core::reuse::enabled() {
        let made = std::mem::take(&mut state.photo_things.made);
        state.photo_things.before.extend(made.into_iter().filter_map(|(id, t)| Some((id, t?.parts))));
    }
    for (held, middle, turn) in &posing.things {
        if !state.photo_things.made.contains_key(&held.thing) {
            let slots = state.photo_things.before.remove(&held.thing).unwrap_or_default();
            let made = make(state, &held.thing, &slots);
            if made.is_none() {
                log::warn!("Nobody can hold {}: it is not in data/machines/catalog.ron", held.thing);
            }
            state.photo_things.made.insert(held.thing.clone(), made);
        }
        let Some(Some(thing)) = state.photo_things.made.get(&held.thing) else { continue };
        let scale = held.wide_m / thing.size.0;
        let foot = *middle - *turn * Vec3::Y * (thing.size.1 * 0.5 * scale);
        for p in &thing.parts {
            let out = if p.clear { &mut *clear } else { &mut *solid };
            out.push(RenderObject { fade: 0.0, position: foot, rotation: *turn, scale: Vec3::splat(scale), mesh: p.mesh, material: p.material });
        }
    }
}

/// A thing of the catalog, as a placed one is drawn (engine/home_meshes.rs), into the slots it had.
fn make(state: &mut EngineState, id: &str, had: &[Part]) -> Option<Thing> {
    use crate::engine::machine_models::{part_key, part_mesh, read_models, ModelMaterial};
    let def = state.gui_state.homes.home_machines.as_ref()?.catalog.get(id)?.clone();
    let divisor = crate::gui::furniture_detail::texture_divisor(&state.gui_state.prefs.settings.furniture_detail, crate::renderer::bounced_light_detail::adapter_memory());
    let colour = [def.color.0, def.color.1, def.color.2, 1.0];
    let part_of = |r: &mut crate::renderer::Renderer, n: usize, mesh, clear: bool, shared: Option<usize>| {
        let before = had.get(n);
        let mesh = match before {
            Some(p) => {
                r.replace_mesh(p.mesh, mesh);
                p.mesh
            }
            None => r.add_mesh(mesh),
        };
        let material = shared.unwrap_or_else(|| match before.filter(|p| p.flat) {
            Some(p) => {
                r.update_material_typed(p.material, colour, 0.1, 0.7, 0.0);
                p.material
            }
            None => r.add_material(colour, 0.1, 0.7),
        });
        Part { mesh, material, clear, flat: shared.is_none() }
    };
    let mut parts = Vec::new();
    if let Some(path) = def.model.as_deref().filter(|_| divisor > 0) {
        let read = read_models(&state.asset_manager, &[path].into(), &Default::default(), divisor);
        match read.get(path) {
            Some(Ok(model)) => {
                let mut cpu = model.mesh.clone();
                cpu.fit_for_machine(def.size.1, def.model_yaw);
                for (n, part) in model.parts.iter().enumerate() {
                    let r = &mut gpu!(state).renderer;
                    let key = part_key(path, n);
                    let shared = match (state.machine_model_materials.get(&key), &part.look) {
                        (Some(k), _) if k.drawn_at == divisor => Some(k.slot),
                        (k, Some(look)) => {
                            let slot = r.set_model_material(k.map(|k| k.slot), look);
                            state.machine_model_materials.insert(key, ModelMaterial { slot, drawn_at: divisor, bytes: look.bytes() });
                            Some(slot)
                        }
                        (_, None) => None,
                    };
                    let mesh = part_mesh(&r.device, &cpu, part);
                    parts.push(part_of(r, n, mesh, part.clear, shared));
                }
            }
            Some(Err(why)) => log::warn!("{id}'s model {path} was not read ({why}), so it is held as a plain box"),
            None => {}
        }
    }
    if parts.is_empty() {
        let r = &mut gpu!(state).renderer;
        let mesh = crate::engine::home_meshes::machine_mesh(&r.device, &def.shape, def.size);
        parts.push(part_of(r, 0, mesh, false, None));
    }
    Some(Thing { parts, size: (def.size.0.max(0.01), def.size.1) })
}

/// The people a picture tool asks for, one after another with a semicolon between: pose, number (who), metres to the
/// left, metres ahead, degrees turned from facing you, and, if wanted, metres over the ground and "crew".
/// "wave 4 0.5 3 0; sit_on_a_bench 9 -1 4 20 0 crew".
pub(crate) fn from_words(text: &str) -> Result<Vec<PhotoPerson>, String> {
    let mut out = Vec::new();
    for one in text.split(';').map(str::trim).filter(|s| !s.is_empty()) {
        let bad = || format!("{one:?}: pose who left ahead turned [over_m] [crew]");
        let mut words: Vec<&str> = one.split_whitespace().collect();
        let crew = words.last() == Some(&"crew");
        words.truncate(words.len() - usize::from(crew));
        let [pose, who, numbers @ ..] = words.as_slice() else { return Err(bad()) };
        let numbers = numbers.iter().map(|n| n.parse::<f32>().ok().filter(|v| v.is_finite())).collect::<Option<Vec<_>>>().ok_or_else(bad)?;
        let (left, ahead, turned, over_m) = match numbers[..] {
            [l, a, t] => (l, a, t, 0.0),
            [l, a, t, o] => (l, a, t, o),
            _ => return Err(bad()),
        };
        let who = who.parse().ok().filter(|w| *w < OTHER_ONE).ok_or_else(bad)?;
        out.push(PhotoPerson { who, name: String::new(), pose: pose.to_string(), crew, left, ahead, over_m, turned_deg: 180.0 + turned });
    }
    Ok(out)
}

#[cfg(test)]
#[path = "photo_people_tests.rs"]
mod tests;
