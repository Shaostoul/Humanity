//! WHAT THE SHIP SETS OUT NEAR YOU (2027-01-01, docs/design/ship-network.md section 4): the benches, taps, bins and notice boards along the
//! streets (data/ship/street_things.ron), and the machines and furniture that fill a hall under the homes (data/ways/sets.ron), drawn with
//! their own models, solid to walk into, and the seats to sit down on with the use key, as what stands in an open home is (shown_home.rs).
//!
//! WHAT IT COSTS. Those within `drawn_m` of you are listed again every few metres you go, some forty in a town's street and eighty in a hall; each kind
//! is read from disk once, on a thread, and every one of it drawn with the same shapes and materials. Nothing of it is sent or saved.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, TryRecvError};

use glam::{Quat, Vec3};
use humanity_ship::crowd_nav::Footprint;
use humanity_ship::plot_copies::fading_at;
use humanity_ship::shown_home::Shown;
use humanity_ship::street_things::{placed, Stand};

use crate::engine::home_meshes::{new_slot, park_slot, Slot};
use crate::engine::machine_models::keep_materials;
use crate::engine::shown_home::{divisor, look_of, make_bodies, read, Body, Models};
use crate::engine::state::EngineState;
use crate::renderer::RenderObject;

/// How far you go before those near you are listed again, metres.
const STEP_M: f32 = 8.0;
/// What stands on the homes' own places in the halls is drawn from this near, metres: many homes, and each has a few.
const HOMES_DRAWN_M: f32 = 45.0;
/// Only those this near are looked at for the use key, metres: farther than anybody reaches.
const AT_HAND_M: f32 = 6.0;
/// Lower than this under the streets is the deck: what stands on one side of it is not seen from the other.
const UNDER_M: f32 = 4.0;

#[derive(Default)]
pub(crate) struct SetOut {
    /// Those round where you were when they were listed, and a number that changes with the list.
    near: Vec<Shown>,
    /// Those from here on stand on the homes' own places, and are drawn from less far.
    homes_from: usize,
    number: u64,
    listed: Option<Listed>,
    drawn_m: f32,
    /// Each kind as it is drawn, by its machine.
    kinds: HashMap<String, Kind>,
    /// Which list, and at which furniture detail, every kind was last found to be made for.
    made_for: Option<(u64, u32)>,
    /// One of each kind whose model is being read, and where it comes from.
    reading: Option<(Vec<Shown>, Receiver<Models>)>,
    /// Slots that nothing is drawn with any more.
    free: Vec<Slot>,
}

/// What the list was made of: which reading of the ship, which of the machines, and where you were.
struct Listed {
    ship: u64,
    machines: u64,
    at: Vec3,
}

struct Kind {
    /// What it was made from, its furniture detail with it.
    look: (String, u32),
    bodies: Vec<Body>,
    /// The slots that took.
    slots: Vec<Slot>,
}

/// Once a frame, before anything asks for them (engine/hot_reload_gates.rs).
pub(crate) fn step(state: &mut EngineState) {
    let _cost = humanity_core::frame_costs::stage("cpu.set_out");
    let mut own = std::mem::take(&mut state.set_out);
    own.list(state);
    own.make(state);
    state.set_out = own;
}

/// Whether something at `a` and an eye at `b` are on the same side of the deck, by how high they are.
fn one_side(a: f32, b: f32) -> bool {
    (a < -UNDER_M) == (b < -UNDER_M)
}

impl SetOut {
    /// List those near you again, where you have gone far enough, or the ship or the machines were read again.
    fn list(&mut self, state: &EngineState) {
        let gs = &state.gui_state;
        let here = crate::engine::home_plot::aboard(state) && !crate::engine::home_look::by_itself(gs);
        let (Some(ship), Some(home), Some((things, floors))) =
            (gs.build.ship_structure.as_ref().filter(|_| here), gs.homes.home_machines.as_ref(), state.zone_view.street_things())
        else {
            if self.listed.take().is_some() {
                self.near.clear();
                self.number += 1;
            }
            return;
        };
        let now = Listed { ship: state.zone_view.read_as(), machines: state.home_draw.edits, at: state.eye_home() };
        let still = |l: &Listed| l.ship == now.ship && l.machines == now.machines && l.at.distance(now.at) < STEP_M;
        if humanity_core::reuse::enabled() && self.listed.as_ref().is_some_and(still) {
            return;
        }
        self.near.clear();
        let reach = things.drawn_m + STEP_M;
        for (floor, map) in floors.zip(&ship.rings).filter_map(|(f, map)| Some((f?, map))) {
            things.near(&floor, map, now.at, reach, |s| self.near.extend(placed(home, &things.rows[s.row].machine, &s)));
        }
        if let (Some(low), Some(moving)) = (crate::engine::ways_look::lowest(state), state.zone_view.moving()) {
            let sets = crate::engine::ways_look::sets_near(state, low, &moving.sets, now.at, reach);
            let (homes, halls): (Vec<_>, Vec<_>) = sets.into_iter().partition(|h| h.home.is_some());
            for (sets, reach) in [(halls, reach), (homes, HOMES_DRAWN_M + STEP_M)] {
                self.homes_from = self.near.len();
                for here in sets {
                    let stands = here.set.machines().map(|(kind, at, faces)| (kind, Stand { row: 0, foot: here.at(at), faces: faces + here.turned() }));
                    self.near.extend(stands.filter(|(_, s)| s.foot.distance(now.at) < reach).filter_map(|(kind, s)| placed(home, kind, &s)));
                }
            }
        } else {
            self.homes_from = self.near.len();
        }
        if self.listed.as_ref().is_none_or(|l| l.ship != now.ship) {
            let missing: std::collections::BTreeSet<&str> = things.rows.iter().map(|r| r.machine.as_str()).filter(|m| !home.catalog.contains_key(*m)).collect();
            log::info!("Streets and halls: {} things stand near you{}", self.near.len(), if missing.is_empty() { String::new() } else { format!("; this app has no machine for {missing:?}") });
        }
        self.drawn_m = things.drawn_m;
        self.number += 1;
        self.listed = Some(now);
    }

    /// Put the kinds among them on the graphics card, whose models are read on a thread of their own.
    fn make(&mut self, state: &mut EngineState) {
        let detail = divisor(state);
        if let Some((kinds, from)) = self.reading.take() {
            match from.try_recv() {
                Err(TryRecvError::Empty) => self.reading = Some((kinds, from)),
                // It is not tried again before others come near.
                Err(TryRecvError::Disconnected) => self.made_for = Some((self.number, detail)),
                Ok(models) => {
                    keep_materials(state, &models, detail);
                    for one in &kinds {
                        self.make_one(state, &models, one, detail);
                    }
                }
            }
            return;
        }
        if self.made_for == Some((self.number, detail)) {
            return;
        }
        let mut wanted: Vec<Shown> = Vec::new();
        for t in &self.near {
            let made = self.kinds.get(&t.kind).is_some_and(|k| k.look == (look_of(t), detail));
            if !made && !wanted.iter().any(|w| w.kind == t.kind) {
                wanted.push(t.clone());
            }
        }
        if wanted.is_empty() {
            self.made_for = Some((self.number, detail));
        } else {
            let from = read(state, &wanted);
            self.reading = Some((wanted, from));
        }
    }

    fn make_one(&mut self, state: &mut EngineState, models: &Models, one: &Shown, detail: u32) {
        for old in self.kinds.remove(&one.kind).into_iter().flat_map(|k| k.slots) {
            park_slot(&mut gpu!(state).renderer, &mut state.plate_parts, old);
            self.free.push(old);
        }
        let (free, mut slots) = (&mut self.free, Vec::new());
        let bodies = make_bodies(state, models, &[], one, |state| {
            slots.push(free.pop().unwrap_or_else(|| new_slot(&mut gpu!(state).renderer)));
            slots[slots.len() - 1]
        });
        self.kinds.insert(one.kind.clone(), Kind { look: (look_of(one), detail), bodies, slots });
    }
}

/// Those round you, where they stand (ship metres).
pub(crate) fn near(state: &EngineState) -> &[Shown] {
    &state.set_out.near
}

/// Those you could reach.
pub(crate) fn at_hand(state: &EngineState) -> impl Iterator<Item = &Shown> {
    let eye = state.eye_home();
    near(state).iter().filter(move |t| Vec3::from(t.placed.pos).distance(eye) < AT_HAND_M)
}

/// A number that changes with those round you.
pub(crate) fn number(state: &EngineState) -> u64 {
    state.set_out.number
}

/// They as what stops whoever walks there (engine/crowd_walk.rs).
pub(crate) fn footprints(state: &EngineState) -> impl Iterator<Item = Footprint> + '_ {
    near(state).iter().map(|t| Footprint::of_placed(&t.placed))
}

/// They into this frame's draw lists, in ship metres (engine/frame_floor.rs lays them on the ring's floor).
pub(crate) fn push_render_objects(state: &EngineState, out: &mut Vec<RenderObject>, clear: &mut Vec<RenderObject>) {
    let (own, eye) = (&state.set_out, state.eye_home());
    for (n, t) in own.near.iter().enumerate() {
        let position = Vec3::from(t.placed.pos);
        let drawn_m = if n < own.homes_from { own.drawn_m } else { HOMES_DRAWN_M };
        let (Some(kind), Some(fade)) = (own.kinds.get(&t.kind), fading_at(f64::from(position.distance(eye)), f64::from(drawn_m))) else { continue };
        if !one_side(position.y, eye.y) {
            continue;
        }
        let rotation = Quat::from_rotation_y(t.placed.rotation.to_radians());
        for body in &kind.bodies {
            let (mesh, material) = body.slot;
            let list = if body.clear { &mut *clear } else { &mut *out };
            list.push(RenderObject { position, rotation, scale: Vec3::ONE, mesh, material, fade });
        }
    }
}
