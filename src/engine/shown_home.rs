//! THE REAL ROOMS OF THE OPEN HOME NEAR YOU (docs/design/who-may-come-in.md, rung 3): when you come near a home that is open to
//! everybody, or to you, the copy its owner's app sent is fetched from the server, its furniture made ready, and the house they built put in
//! place of the plain one of its kind, furnished. You look, walk and use its doors. Nothing in it runs, holds or gives anything.
//!
//! WITHOUT A STUTTER. The copy is fetched and read, and the furniture's models are read, on threads of their own; the pieces go to
//! the graphics card a few a frame (`MAKE_FOR`); and the walls are made with the homes round you, on their thread
//! (engine/surroundings.rs), which puts the house, its doors and its furniture in place in one frame. Until then the plain home stands.
//!
//! ONE HOME AT A TIME, the one that is open (engine/household_world.rs `near_open`), however many are open aboard. Kept in memory
//! only, and let go once you are away from it: come back, and it is as it is then.

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

use glam::{Quat, Vec3};
use humanity_animation::interact::AnchorKind;
use humanity_core::build_permission::PermitMay;
use humanity_ship::crowd_nav::Footprint;
use humanity_ship::shown_home::{Shown, ShownHome};
use humanity_systems::grow_machines::GrowMedium;
use humanity_systems::home_copy::{HomeCopy, ShownCrop};

use crate::engine::home_meshes::{grow_spot, machine_body_mesh, new_slot, park_slot, plot_m2, Slot};
use crate::engine::interact::{ObjectRef, Placed};
use crate::engine::machine_models::{keep_materials, part_key, part_mesh, read_models, ReadModel};
use crate::engine::open_rooms::rooms_of;
use crate::engine::plot_gardens;
use crate::engine::state::{EngineState, GrowSpot};
use crate::gui::TowerConfig;
use crate::net::household::HeldPermit;
use crate::net::open_rooms::{To, Whose};
use crate::renderer::mesh::Mesh;
use crate::renderer::RenderObject;

/// How long of one frame may go to putting furniture on the graphics card.
const MAKE_FOR: Duration = Duration::from_millis(2);
/// A home whose copy the server has not got is asked for again after this long: its owner may only just have opened it.
const ASK_AGAIN: Duration = Duration::from_secs(60);
/// How far from its plot you may go before a home you have left is a plain one again, metres: too far to tell.
const GONE_M: f32 = 90.0;

pub(crate) type Models = HashMap<String, Result<ReadModel, String>>;

#[derive(Default)]
pub(crate) struct ShownHomes {
    near: Option<Near>,
    made: Option<Made>,
    /// The mesh and material slots its furniture is drawn with: the next home's takes them over.
    slots: Vec<Slot>,
    /// The seat in it that the use key sits you on now (`look`).
    seat: Option<Placed>,
    /// Dev tooling: a copy that stands on a plot in place of what a server has of it (`show`).
    given: Option<(String, HomeCopy)>,
}

/// The open home near you, and how far it has come.
struct Near {
    server: String,
    plot: String,
    stage: Stage,
}

enum Stage {
    Coming(Receiver<Result<HomeCopy, String>>),
    /// Read, and waiting for the last one to be gone.
    Here(Box<HomeCopy>),
    Reading(Arc<ShownHome>, Vec<ShownCrop>, Receiver<Models>),
    /// On the graphics card, or on its way there (`Made`).
    Making,
    /// There is none to show; asked for again then.
    None(Instant),
}

/// The furniture of one home as it is drawn.
struct Made {
    home: Arc<ShownHome>,
    models: Models,
    towers: Vec<TowerConfig>,
    grown: Arc<Vec<Grown>>,
    /// The bodies made so far, each piece like another drawn with the same ones.
    bodies: HashMap<String, Vec<Body>>,
    solid: Vec<RenderObject>,
    clear: Vec<RenderObject>,
    /// How many of its pieces are made, and how many slots they took.
    pieces: usize,
    slots: usize,
}

/// A grow machine of a home shown, by an id no machine of one's own has, and what grows in it.
pub(crate) struct Grown {
    pub(crate) spot: GrowSpot,
    pub(crate) crops: Vec<ShownCrop>,
    /// The floor of one of its plots, m2; None for a tower's cups.
    pub(crate) plot_m2: Option<f32>,
}

/// One mesh of a piece, and the material it is drawn with.
#[derive(Clone, Copy)]
pub(crate) struct Body {
    pub(crate) slot: Slot,
    pub(crate) clear: bool,
}

impl Made {
    fn done(&self) -> bool {
        self.pieces >= self.home.furniture.len()
    }
}

impl ShownHomes {
    /// The home that is ready to stand on its plot, if one is (engine/surroundings.rs).
    pub(crate) fn ready(&self) -> Option<Arc<ShownHome>> {
        let near = self.near.as_ref().filter(|n| matches!(n.stage, Stage::Making))?;
        self.made.as_ref().filter(|m| m.done() && m.home.plot == near.plot).map(|m| m.home.clone())
    }

    pub(crate) fn seat(&self) -> Option<Placed> {
        self.seat
    }

    /// One is being made ready: a picture asked for now waits for it (engine/ipc.rs).
    pub(crate) fn on_its_way(&self) -> bool {
        self.near.as_ref().is_some_and(|n| match n.stage {
            Stage::Making => self.ready().is_none(),
            Stage::None(_) => false,
            _ => true,
        })
    }
}

/// Whose home stands on `plot`, as far as its rooms may be shown to me: one open to everybody, a friend's that is open to friends, or
/// that of somebody whose permit for it I hold and the server says works (the later one, should the home have changed hands). None: it is
/// shut to me, or its person only let me in after a knock.
fn whose(gs: &crate::gui::GuiState, plot: &str) -> Option<Whose> {
    let household = &gs.homes.household;
    if household.open_homes.contains(plot) {
        return Some(Whose::OpenToAll);
    }
    let friend = household.friends_homes.iter().find(|(_, at)| *at == plot).map(|(key, _)| key);
    let now_s = crate::engine::household::now_s();
    let works = |h: &&HeldPermit| h.permit.plot == plot && !household.usable_plots(std::slice::from_ref(*h), PermitMay::ComeIn, |_| true, now_s).is_empty();
    let held = || gs.chat.dm_store.as_ref()?.permits_held().iter().filter(works).max_by_key(|h| h.permit.expiry).map(|h| &h.from);
    Some(Whose::Theirs { person: friend.or_else(held)?.clone(), me: gs.identity.identity_keys.clone()? })
}

/// Which open home is to be shown, with this session's token at its server: the one near you, and once you have left it the same until
/// another is near, you are `GONE_M` from it or it is open no more. None while there is none, or not aboard, or not signed in there yet.
fn wanted(state: &EngineState) -> Option<To> {
    let gs = &state.gui_state;
    if !crate::engine::home_plot::aboard(state) {
        return None;
    }
    let (household, ship) = (&gs.homes.household, gs.build.ship_structure.as_ref()?);
    let at = (state.camera.position.x, state.camera.position.z);
    let still = |plot: &String| ship.plots.iter().find(|p| p.id == *plot).is_some_and(|p| ship.off_plot(p, at) < GONE_M * GONE_M);
    let left = || state.shown_homes.near.as_ref().map(|n| &n.plot).filter(|p| still(p));
    let open = |p: &&String| whose(gs, p.as_str()).is_some();
    let plot = household.near.as_ref().filter(open).or_else(left).filter(open)?.clone();
    let server = crate::gui::pages::chat::norm_server_url(&gs.servers.server_url);
    let given = state.shown_homes.given.as_ref().is_some_and(|(at, _)| *at == plot);
    let token = crate::gui::pages::chat::upload_token_here(gs).or_else(|| given.then(String::new))?;
    Some(To { server, token, plot })
}

/// Once a frame, before the homes round you are looked at (engine/hot_reload_gates.rs).
pub(crate) fn step(state: &mut EngineState) {
    let want = wanted(state);
    let now = Instant::now();
    if state.shown_homes.near.is_none() && want.is_none() && state.shown_homes.made.is_none() {
        return;
    }
    let _cost = humanity_core::frame_costs::stage("cpu.shown_home");
    let same = matches!((&state.shown_homes.near, &want), (Some(n), Some(to)) if n.server == to.server && n.plot == to.plot);
    if !same {
        state.shown_homes.near = want.as_ref().map(|to| Near { server: to.server.clone(), plot: to.plot.clone(), stage: ask(state, to) });
    }
    let_go(state);
    let Some(mut near) = state.shown_homes.near.take() else { return };
    near.stage = match near.stage {
        Stage::Coming(from) => match from.try_recv() {
            Err(TryRecvError::Empty) => Stage::Coming(from),
            Ok(Ok(copy)) => Stage::Here(Box::new(copy)),
            Ok(Err(why)) => {
                log::info!("Homes: an open home near you stands as a plain one: {why}");
                Stage::None(now + ASK_AGAIN)
            }
            Err(TryRecvError::Disconnected) => Stage::None(now + ASK_AGAIN),
        },
        Stage::Here(copy) if state.shown_homes.made.is_none() => match place(state, &near.plot, &copy) {
            Some(home) => {
                let from = read(state, &home.furniture);
                Stage::Reading(home, copy.crops, from)
            }
            None => Stage::None(now + ASK_AGAIN),
        },
        Stage::Reading(home, crops, from) => match from.try_recv() {
            Err(TryRecvError::Empty) => Stage::Reading(home, crops, from),
            Err(TryRecvError::Disconnected) => Stage::None(now + ASK_AGAIN),
            Ok(models) => {
                keep_materials(state, &models, divisor(state));
                let towers = crate::gui::load_tower_configs(state.asset_manager.data_dir());
                let grown = Arc::new(growing(&home, crops, &state.gui_state.homes.grow_media, &towers));
                let (bodies, solid, clear) = Default::default();
                state.shown_homes.made = Some(Made { home, models, towers, grown, bodies, solid, clear, pieces: 0, slots: 0 });
                Stage::Making
            }
        },
        Stage::None(again) if now >= again => match &want {
            Some(to) => ask(state, to),
            None => Stage::None(again),
        },
        stage => stage,
    };
    state.shown_homes.near = Some(near);
    make(state, now);
}

/// Ask for the copy of a home.
fn ask(state: &EngineState, to: &To) -> Stage {
    if let Some((_, copy)) = state.shown_homes.given.as_ref().filter(|(at, _)| *at == to.plot) {
        return Stage::Here(Box::new(copy.clone()));
    }
    let Some(whose) = whose(&state.gui_state, &to.plot) else { return Stage::None(Instant::now() + ASK_AGAIN) };
    let to = to.clone();
    let (done, from) = channel();
    // A thread that does not start drops its end, and it is asked for again.
    let _ = std::thread::Builder::new().name("open_home_fetch".into()).spawn(move || done.send(rooms_of(&to, &whose)));
    Stage::Coming(from)
}

/// Where everything of the copy stands on its plot.
fn place(state: &EngineState, plot: &str, copy: &HomeCopy) -> Option<Arc<ShownHome>> {
    let gui = &state.gui_state;
    let (ship, mine) = (gui.build.ship_structure.as_ref()?, gui.homes.home_machines.as_ref()?);
    let home = copy.home();
    ShownHome::on(ship, plot, &home.design, home.machines, mine).map(Arc::new)
}

/// What grows in `home`, by the machine it grows in; a plant whose machine did not come along is left out.
fn growing(home: &ShownHome, crops: Vec<ShownCrop>, media: &[GrowMedium], towers: &[TowerConfig]) -> Vec<Grown> {
    let mut out: Vec<Grown> = Vec::new();
    for crop in crops {
        // One sown by its tower's design grows in the first tower of it.
        let design = format!("aeroponic_tower_{}", crop.at);
        let of = |is: &dyn Fn(&Shown) -> bool| home.furniture.iter().find(|f| is(f));
        let Some(f) = of(&|f| f.placed.id == crop.at).or_else(|| of(&|f| f.kind == design)) else { continue };
        let id = format!("shown{}:{}", home.n, f.placed.id);
        let at = out.iter().position(|g| g.spot.id == id).unwrap_or_else(|| {
            let spot = grow_spot(&f.placed, &f.kind, &id, towers);
            let medium = media.iter().find(|m| m.matches(&f.kind)).filter(|_| spot.helix.is_none());
            out.push(Grown { plot_m2: medium.map(|m| plot_m2(spot.size, m)), spot, crops: Vec::new() });
            out.len() - 1
        });
        out[at].crops.push(crop);
    }
    out
}

/// What Furniture detail divides a model's pictures by; 0: everything is drawn as plain boxes.
pub(crate) fn divisor(state: &EngineState) -> u32 {
    crate::gui::furniture_detail::texture_divisor(&state.gui_state.prefs.settings.furniture_detail, crate::renderer::bounced_light_detail::adapter_memory())
}

/// Read the models of `pieces` on a thread of its own, without the pictures of those that are on the graphics card already.
pub(crate) fn read(state: &EngineState, pieces: &[Shown]) -> Receiver<Models> {
    let (done, from) = channel();
    let (divisor, reuse) = (divisor(state), humanity_core::reuse::enabled());
    let wanted: HashSet<String> = pieces.iter().filter(|_| divisor > 0).filter_map(|f| f.placed.model.clone()).collect();
    let kept: HashSet<String> = state.machine_model_materials.iter().filter(|(_, k)| crate::engine::home_reuse::model_material_kept(k.drawn_at, divisor, reuse)).map(|(m, _)| m.clone()).collect();
    let data = state.asset_manager.data_dir().to_path_buf();
    let work = move || {
        let wanted: HashSet<&str> = wanted.iter().map(String::as_str).collect();
        let kept = wanted.iter().copied().filter(|m| kept.contains(*m)).collect();
        done.send(read_models(&crate::assets::AssetManager::new(data), &wanted, &kept, divisor))
    };
    let _ = std::thread::Builder::new().name("open_home_models".into()).spawn(work);
    from
}

/// Let the last home's furniture go, once its house does not stand any more and another, or none, is near.
fn let_go(state: &mut EngineState) {
    let Some(made) = &state.shown_homes.made else { return };
    let stands = state.gui_state.build.ship_structure.as_ref().and_then(|s| s.shown.as_ref()).is_some_and(|s| s.n == made.home.n);
    let near = state.shown_homes.near.as_ref().is_some_and(|n| matches!(n.stage, Stage::Making) && n.plot == made.home.plot);
    if stands || near {
        return;
    }
    let took = made.slots;
    state.shown_homes.made = None;
    for i in 0..took {
        let slot = state.shown_homes.slots[i];
        park_slot(&mut gpu!(state).renderer, &mut state.plate_parts, slot);
    }
}

/// Put pieces on the graphics card, for `MAKE_FOR` of this frame.
fn make(state: &mut EngineState, start: Instant) {
    let Some(mut made) = state.shown_homes.made.take() else { return };
    while !made.done() && start.elapsed() < MAKE_FOR {
        let home = made.home.clone();
        let piece = &home.furniture[made.pieces];
        let bodies = bodies(state, &mut made, piece);
        let p = &piece.placed;
        for body in bodies {
            let (mesh, material) = body.slot;
            let list = if body.clear { &mut made.clear } else { &mut made.solid };
            list.push(RenderObject { position: p.pos.into(), rotation: Quat::from_rotation_y(p.rotation.to_radians()), scale: Vec3::ONE, mesh, material, fade: 0.0 });
        }
        made.pieces += 1;
        if made.done() {
            made.models.clear();
            log::info!("Homes: the open home near you is ready: {} pieces, {} meshes", home.furniture.len(), made.slots);
        }
    }
    state.shown_homes.made = Some(made);
}

/// What `piece` is drawn with, each piece like another with the same.
fn bodies(state: &mut EngineState, made: &mut Made, piece: &Shown) -> Vec<Body> {
    let key = look_of(piece);
    if let Some(have) = made.bodies.get(&key) {
        return have.clone();
    }
    let took = &mut made.slots;
    let got = make_bodies(state, &made.models, &made.towers, piece, |state| {
        if *took == state.shown_homes.slots.len() {
            let slot = new_slot(&mut gpu!(state).renderer);
            state.shown_homes.slots.push(slot);
        }
        *took += 1;
        state.shown_homes.slots[*took - 1]
    });
    made.bodies.insert(key, got.clone());
    got
}

/// All that says how a piece looks: two with the same are drawn with the same meshes.
pub(crate) fn look_of(piece: &Shown) -> String {
    let p = &piece.placed;
    format!("{}|{:?}|{:?}|{}|{:?}|{:?}", piece.kind, p.model, p.shape, p.model_yaw, p.size, p.color)
}

/// Put what `piece` is drawn with on the graphics card: its model's parts, or its plain shape, each in a slot that `slot` gives.
pub(crate) fn make_bodies(state: &mut EngineState, models: &Models, towers: &[TowerConfig], piece: &Shown, mut slot: impl FnMut(&mut EngineState) -> Slot) -> Vec<Body> {
    let p = &piece.placed;
    let model = p.model.as_ref().and_then(|m| Some((m, models.get(m)?.as_ref().ok()?)));
    let color = [p.color.0, p.color.1, p.color.2, 1.0];
    let mut out: Vec<(Mesh, Option<usize>, bool)> = Vec::new();
    if let Some((path, model)) = model {
        let mut cpu = model.mesh.clone();
        cpu.fit_for_machine(p.size.1, p.model_yaw);
        for (i, part) in model.parts.iter().enumerate() {
            let look = state.machine_model_materials.get(&part_key(path, i)).map(|k| k.slot);
            out.push((part_mesh(&gpu_ref!(state).renderer.device, &cpu, part), look, part.clear));
        }
    } else {
        let tower = crate::engine::grow_tower::Helix::of_machine(towers, &piece.kind);
        let mesh = machine_body_mesh(&gpu_ref!(state).renderer.device, &state.gui_state.homes.grow_media, tower, &piece.kind, &p.shape, p.size);
        let boards = plot_gardens::is_boards(&state.gui_state.homes.grow_media, &piece.kind).then(|| plot_gardens::boards_material(&mut gpu!(state).renderer)).flatten();
        out.push((mesh, boards, false));
    }
    let mut got = Vec::with_capacity(out.len());
    for (mesh, look, clear) in out {
        let (mi, own) = slot(state);
        let r = &mut gpu!(state).renderer;
        r.replace_mesh(mi, mesh);
        let material = look.unwrap_or_else(|| {
            r.update_material_typed(own, color, 0.1, 0.7, 0.0);
            own
        });
        got.push(Body { slot: (mi, material), clear });
    }
    got
}

/// The furniture of the home that stands as its owner built it.
fn standing(state: &EngineState) -> Option<&Made> {
    let shown = state.gui_state.build.ship_structure.as_ref()?.shown.as_ref()?;
    state.shown_homes.made.as_ref().filter(|m| m.home.n == shown.n)
}

/// Its furniture, where it stands.
pub(crate) fn furniture(state: &EngineState) -> &[Shown] {
    standing(state).map_or(&[], |m| &m.home.furniture)
}

/// The seat in it, or along the street, that you look at and can reach, for the use key and its line at the crosshair. Asked once a frame, after which machine
/// of your own you look at (engine/frame_look_env.rs): that one comes first.
pub(crate) fn look(state: &mut EngineState) {
    let seat = seat_looked_at(state);
    state.gui_state.homes.seat_prompt = seat.as_ref().map_or_else(String::new, |(name, _)| humanity_core::i18n::tf("hud.use_sit", &[("name", name)]));
    state.shown_homes.seat = seat.map(|(_, placed)| placed);
}

fn seat_looked_at(state: &EngineState) -> Option<(String, Placed)> {
    // And a bench out on the street.
    let theirs: Vec<&Shown> = furniture(state).iter().chain(crate::engine::street_things::at_hand(state)).collect();
    let gs = &state.gui_state;
    if theirs.is_empty() || gs.homes.targeted_machine.is_some() || gs.homes.targeted_control_panel.is_some() || state.interact.me.is_some() || gs.build.construction_active {
        return None;
    }
    let (lib, home) = (state.animation.library()?, gs.homes.home_machines.as_ref()?);
    let seats: Vec<(&Shown, usize)> = theirs
        .into_iter()
        .filter_map(|f| {
            let anchors = home.catalog.get(&f.kind)?.anchors.iter().filter_map(|id| lib.anchors.index(id));
            Some((f, anchors.into_iter().find(|&a| lib.anchors.anchors[a].kind == AnchorKind::Sit)?))
        })
        .collect();
    let (frame, eye) = (state.home_frame(), state.eye_home());
    let feet = eye - Vec3::Y * state.controller.eye_height();
    let ahead = frame.turn_at(eye).inverse() * state.camera.forward();
    let at = seats.iter().map(|(f, _)| (f.placed.label_at(), f.placed.pos.1));
    let storey = |p, foot| humanity_ship::sight::storey_floor(gs.build.ship_zones()?, p, foot);
    let (f, anchor) = seats[humanity_ship::sight::walk_up_target(eye, feet.y, ahead, at, &gs.world.sight_blockers, storey)?];
    let placed = Placed { anchor, origin: f.placed.pos.into(), yaw: f.placed.anchor_yaw_deg().to_radians(), object: ObjectRef::Shown };
    let def = &lib.anchors.anchors[anchor];
    let to = placed.approach(def) - feet;
    (Vec3::new(to.x, 0.0, to.z).length() <= def.reach_m).then(|| (f.placed.label.clone(), placed))
}

/// Which home stands as its owner built it, as a number no other in this run has.
pub(crate) fn number(state: &EngineState) -> Option<u64> {
    standing(state).map(|m| m.home.n)
}

/// What grows in it, for the plants' own drawing (home_meshes.rs `plan_plant_groups`).
pub(crate) fn grown(state: &EngineState) -> Arc<Vec<Grown>> {
    standing(state).map(|m| m.grown.clone()).unwrap_or_default()
}

/// Whether `door`, of the ship's doors (`EngineState::door_panels`), is one inside it: they are the last of them.
pub(crate) fn has_door(state: &EngineState, door: usize) -> bool {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else { return false };
    let inside = ship.shown.as_ref().map_or(0, |s| s.panels(ship).len());
    door + inside >= state.door_panels.len()
}

/// Its furniture into this frame's draw lists, in ship metres (engine/frame_floor.rs lays it on the ring's floor).
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>, clear: &mut Vec<RenderObject>) {
    if let Some(made) = standing(state) {
        out.extend(made.solid.iter().cloned());
        clear.extend(made.clear.iter().cloned());
    }
}

/// Its furniture as what stops whoever walks there (engine/crowd_walk.rs `furniture_of`).
pub(crate) fn footprints(state: &EngineState) -> Vec<Footprint> {
    standing(state).map_or_else(Vec::new, |made| made.home.furniture.iter().map(|f| Footprint::of_placed(&f.placed)).collect())
}

/// Dev tooling (the showcase's `shown_home`): your own home's copy, but for your closed rooms, stands on `plot` as an open home there
/// would, in any world; an empty plot takes it away again.
pub(crate) fn show(state: &mut EngineState, plot: &str) {
    if let Some((was, _)) = state.shown_homes.given.take() {
        state.gui_state.homes.household.open_homes.remove(&was);
        state.shown_homes.near = None;
    }
    if plot.is_empty() {
        return;
    }
    match crate::engine::home_look::as_it_stands(state).and_then(|home| home.copy("")) {
        Ok(copy) => {
            state.shown_homes.given = Some((plot.to_string(), copy));
            state.gui_state.homes.household.open_homes.insert(plot.to_string());
        }
        Err(why) => log::warn!("Showcase: shown_home: {why}"),
    }
}

/// What a rig reads (engine/ipc.rs): the plot whose own house and furniture stand, and how many pieces.
pub(crate) fn probe_json(state: &EngineState) -> serde_json::Value {
    match standing(state) {
        Some(made) => serde_json::json!({ "plot": made.home.plot, "pieces": made.home.furniture.len(), "walls": made.home.design.body.walls.len() }),
        None => serde_json::Value::Null,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::ship_structure::ShipStructure;

    /// WHAT ITS OWNER GROWS STANDS IN THEIR HOME: every plant of the example home, whose beds and towers are all planted, finds the machine it
    /// grows in where the copy stands on somebody's plot, by an id that no machine of the visitor's own has, though they live in the same kind of home; a plant whose machine
    /// did not come along, as the mushrooms under the deck or one in a closed room do not, is left out; and one sown by its tower's
    /// design is in a tower of it.
    /// Seen red 2026-12-25 with their beds under the names of your own: "cool_bed_0 may be a machine of the visitor's".
    #[test]
    fn a_shown_home_s_plants_stand_in_its_machines() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = ShipStructure::load_and_assemble_shipped(&data, Some("r0-30-0")).expect("the shipped ship assembles");
        let mine = humanity_systems::grow_machines::load_home(&data.join("machines/home.ron")).expect("the household's machines");
        let copy = crate::engine::home_look::example(&data).expect("the example home");
        let home = copy.home();
        let below = |c: &&ShownCrop| home.machines.instances.iter().any(|i| i.id == c.at && i.zone == humanity_ship::ship_structure::HOME_POD_ZONE_ID);
        let below = copy.crops.iter().filter(below).count();
        assert!(below > 0, "the example grows mushrooms under the deck");
        let home = ShownHome::on(&ship, "r0-32-0", &home.design, home.machines, &mine).expect("it fits");
        let (media, towers) = (humanity_systems::grow_machines::load_grow_media(&data), crate::gui::load_tower_configs(&data));

        let grown = growing(&home, copy.crops.clone(), &media, &towers);
        assert!(copy.crops.len() > 100, "the example grows {} plants", copy.crops.len());
        assert_eq!(grown.iter().map(|g| g.crops.len()).sum::<usize>(), copy.crops.len() - below, "each in its machine");
        let plot = ship.plots.iter().find(|p| p.id == "r0-32-0").expect("the plot");
        // The visitor may have the very same home: its machines' ids are theirs too.
        let theirs: Vec<String> = home.furniture.iter().map(|f| f.placed.id.clone()).collect();
        for g in &grown {
            assert!(!theirs.contains(&g.spot.id), "{} may be a machine of the visitor's", g.spot.id);
            let off = ship.off_plot(plot, (g.spot.pos.x, g.spot.pos.z));
            assert_eq!(off, 0.0, "{} stands off its plot", g.spot.id);
            assert!(g.plot_m2.is_some() != g.spot.helix.is_some(), "{}: cups, or plots with a floor", g.spot.id);
        }
        assert!(grown.iter().any(|g| g.spot.helix.is_some()) && grown.iter().any(|g| g.plot_m2.is_some()), "towers and beds");

        let lost = ShownCrop { at: "gone_1".into(), ..copy.crops[0].clone() };
        assert!(growing(&home, vec![lost], &media, &towers).is_empty());
        let tower = home.furniture.iter().find_map(|f| f.kind.strip_prefix("aeroponic_tower_")).expect("a tower");
        let by_design = growing(&home, vec![ShownCrop { at: tower.into(), ..copy.crops[0].clone() }], &media, &towers);
        assert!(by_design.len() == 1 && by_design[0].spot.ty.ends_with(tower));
    }
}
