//! CLEAR PIPES (docs/design/clear-pipes-and-tanks.md): what is seen going through the home's pipes. Which pipes are
//! clear and what they show is data/homes/clear_vessels.ron (`pipes`), how much goes through each is
//! crates/humanity-ship/src/pipe_flow.rs, how the liquid in them is drawn renderer/clear_vessels.rs.
//!
//! HOW ONE IS MADE (`lay`, called as the home's pipes are routed, home_meshes.rs `rebuild_connection_objects`): its
//! straight lengths are clear, its elbows, its sleeves and its ends are solid, in what the pipe was made of before.
//!
//! WHAT MOVES IS TRUE. A few times a second each machine's giving and taking is shared out over the pipes: for water what
//! the plumbing gives and takes, liters a minute over the pipe's bore; for beads what the machines at work now
//! make and use, by their recipes, in grams a second. Nothing going through: the bubbles stand still, and a bead pipe is
//! empty.
//!
//! Only for the eye: nothing reads it back, nothing is saved, nothing is sent. {"clear_vessels":"0"} (ipc.rs) and Settings >
//! Graphics > Clear pipes and tanks turn it off.

use std::collections::{BTreeSet, HashMap};

use glam::{Quat, Vec3};
use humanity_core::ecs::components::{MachineInstanceId, PowerConsumer, WaterConsumer, WaterProducer, WaterTank};
use humanity_core::utilities::PortDir;
use humanity_ship::clear_vessels::{ClearPipe, ClearVessels, Shows};
use humanity_ship::pipe_flow::{flows, End, Pipe};
use humanity_systems::crafting::{CraftSave, RecipeRegistry};

use crate::engine::home_meshes::ConduitRun;
use crate::engine::state::EngineState;
use crate::renderer::clear_vessels::Tube;
use crate::renderer::copies::{CopyDraw, CopyInstance};
use crate::renderer::mesh::Mesh;

/// Farther than this from the eye what is in a pipe is not drawn, metres: a pipe is two or three pixels wide there.
const REACH_M: f32 = 14.0;
/// How often the flows are worked out, seconds.
const EVERY_S: f32 = 0.25;
/// The fastest anything is shown to go, metres a second, however fast the game's time runs.
const FASTEST_M_S: f32 = 2.5;
/// The closest together and the farthest apart grains are drawn, metres.
const GRAINS_APART_M: (f32, f32) = (0.02, 1.0);
/// The radius of the meshes a pipe is made of, stretched to each pipe's own.
const MADE_R: f32 = 0.05;
/// A sleeve's length and width beside its pipe's radius, and how far apart the sleeves on a long straight are, metres.
const SLEEVE_LONG: f32 = 3.0;
const SLEEVE_WIDE: f32 = 1.3;
const SLEEVES_APART_M: f32 = 3.0;

/// A placed part: its mesh, its material, where it stands, how it is turned and stretched (`connection_objects`).
type Part = (usize, usize, Vec3, Quat, Vec3);

/// One pipe with something in it.
struct Run {
    from: String,
    to: String,
    kind: String,
    /// Its middle line from `from` to `to`, home metres, and how long that is.
    path: Vec<Vec3>,
    long: f32,
    /// How far its hollow reaches from its middle.
    bore: f32,
    stream: Stream,
}

/// What goes along a pipe.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Stream {
    /// How fast, metres a second: less than nothing goes from `to` to `from`.
    speed: f32,
    /// How far it has gone in all.
    gone: f32,
    /// Grains: how far apart they are, and the stretch they are in, metres from the end they came in by.
    apart: f32,
    first: f32,
    last: f32,
    /// Whether they go from `to` to `from`.
    back: bool,
    color: [f32; 3],
}

impl Default for Stream {
    fn default() -> Self {
        Stream { speed: 0.0, gone: 0.0, apart: 1.0, first: 0.0, last: 0.0, back: false, color: [1.0; 3] }
    }
}

/// The home's clear pipes, made again with its solid ones.
/// reuse: site: the meshes and the pane's material, made once and never changed.
#[derive(Default)]
pub(crate) struct Pipes {
    /// Their clear lengths, drawn with the see-through things.
    pub glass: Vec<Part>,
    runs: Vec<Run>,
    tube: Option<usize>,
    sleeve: Option<usize>,
    ball: Option<usize>,
    pane: Option<usize>,
    /// A grain, by how wide it is, millimetres; its material.
    grain: Option<(f32, usize, usize)>,
    /// Seconds until the flows are worked out again.
    wait: f32,
    /// This frame's grains (`place`).
    grains: Vec<CopyInstance>,
}

impl Pipes {
    /// Forget the pipes before they are laid again; the meshes stay.
    pub(crate) fn clear(&mut self) {
        self.glass.clear();
        self.runs.clear();
        self.grains.clear();
        self.wait = 0.0;
    }
}

/// Lay `run` as a clear pipe of outside radius `r`: `parts` are the stretches of its way that are shown, `solid` what its
/// joints are made of. `whole`: nothing of it is cut away in the build editor.
pub(crate) fn lay(state: &mut EngineState, look: &ClearPipe, run: &ConduitRun, parts: &[Vec<Vec3>], whole: bool, r: f32, solid: usize) {
    let mut pipes = std::mem::take(&mut state.clear_vessels.pipes);
    let renderer = &mut gpu!(state).renderer;
    let tube = *pipes.tube.get_or_insert_with(|| {
        let m = Mesh::cylinder(&renderer.device, MADE_R, 1.0, 24);
        renderer.add_mesh(m)
    });
    let sleeve = *pipes.sleeve.get_or_insert_with(|| {
        let m = Mesh::cylinder_capped(&renderer.device, MADE_R, 1.0, 24);
        renderer.add_mesh(m)
    });
    let ball = *pipes.ball.get_or_insert_with(|| {
        let m = Mesh::sphere(&renderer.device, MADE_R, 12, 24);
        renderer.add_mesh(m)
    });
    // The same clear pane as a window's (`is_clear_pane`).
    let pane = *pipes.pane.get_or_insert_with(|| renderer.add_material_full(humanity_ship::home_structure::WINDOW_RGBA, 0.0, 0.08, 1.0, 0.0));
    if let Shows::Grains { wide_mm, .. } = &look.shows {
        if pipes.grain.map(|g| g.0) != Some(*wide_mm) {
            let mesh = Mesh::sphere(&renderer.device, wide_mm * 0.0005, 6, 10);
            pipes.grain = Some((*wide_mm, renderer.add_mesh(mesh), renderer.add_material_full([0.8, 0.8, 0.8, 1.0], 0.6, 0.35, 0.0, 0.0)));
        }
    }
    let across = r / MADE_R;
    for part in parts {
        for (p, turn, long) in legs(part) {
            pipes.glass.push((tube, pane, p, turn, Vec3::new(across, long, across)));
            for at in sleeves(long, r) {
                let wide = across * SLEEVE_WIDE;
                state.connection_objects.push((sleeve, solid, p + turn * Vec3::Y * at, turn, Vec3::new(wide, (r * SLEEVE_LONG).min(long), wide)));
            }
        }
        for corner in part.iter().skip(1).take(part.len().saturating_sub(2)) {
            state.connection_objects.push((ball, solid, *corner, Quat::IDENTITY, Vec3::splat(across * SLEEVE_WIDE)));
        }
    }
    if let (true, Some(path)) = (whole, parts.first()) {
        let long: f32 = legs(path).map(|l| l.2).sum();
        pipes.runs.push(Run {
            from: run.from.clone(),
            to: run.to.clone(),
            kind: run.kind.clone(),
            path: path.clone(),
            long,
            bore: (r - look.wall_mm * 0.001).max(r * 0.5),
            stream: Stream::default(),
        });
    }
    state.clear_vessels.pipes = pipes;
}

/// The straight lengths of a way: where each begins, the turn from upright to along it, and how long it is.
fn legs(path: &[Vec3]) -> impl Iterator<Item = (Vec3, Quat, f32)> + '_ {
    path.windows(2).filter_map(|w| {
        let long = w[0].distance(w[1]);
        (long > 1e-3).then(|| (w[0], Quat::from_rotation_arc(Vec3::Y, (w[1] - w[0]) / long), long))
    })
}

/// Where the solid sleeves on a straight length of pipe begin, metres along it: one at each end, and between them so many
/// that no clear length is over [`SLEEVES_APART_M`].
fn sleeves(long: f32, r: f32) -> Vec<f32> {
    let sleeve = r * SLEEVE_LONG;
    if long <= sleeve * 2.0 {
        return vec![0.0];
    }
    let clear = (long / SLEEVES_APART_M).ceil().max(1.0) as usize;
    (0..=clear).map(|k| (long - sleeve) * k as f32 / clear as f32).collect()
}

/// The flow through each of `runs` (the ids at its ends, its length) when `ends` give and take as they say, in their
/// order. `rounds` are the machines that take so much in and give it back: what comes in by one of its pipes goes out
/// by another. That is nobody's supply and nobody's use, so it is worked out by itself and laid over the rest: a full
/// tank stops what fills it and not what goes round.
fn carried(runs: &[(&str, &str, f32)], ends: &[(String, End)], rounds: &HashMap<String, f64>) -> Vec<f64> {
    let mut joints: Vec<(String, bool)> = Vec::new();
    let mut supply: Vec<End> = Vec::new();
    for (id, end) in ends.iter().filter(|(id, _)| !rounds.contains_key(id)) {
        joints.push((id.clone(), false));
        supply.push(*end);
    }
    let mut round = vec![End::default(); supply.len()];
    let mut joint = |id: &str, leaves: bool| {
        let sends = rounds.get(id).copied();
        let key = (id.to_string(), leaves && sends.is_some());
        joints.iter().position(|j| *j == key).unwrap_or_else(|| {
            joints.push(key);
            supply.push(End::default());
            round.push(End { gives: sends.map_or(0.0, |l| if leaves { l } else { -l }), ..End::default() });
            joints.len() - 1
        })
    };
    let mut pipes = Vec::with_capacity(runs.len());
    for (a, b, metres) in runs {
        pipes.push(Pipe { from: joint(a, true), to: joint(b, false), metres: *metres });
    }
    flows(&pipes, &supply).iter().zip(flows(&pipes, &round)).map(|(a, b)| a + b).collect()
}

/// What every machine gives the water pipes and takes from them, liters a game minute, as the plumbing counts it
/// (crates/humanity-systems/src/plumbing.rs), in the order it fills its tanks; and those that send it round.
fn water(state: &EngineState) -> (Vec<(String, End)>, HashMap<String, f64>) {
    let mut ends = Vec::new();
    let mut rounds = HashMap::new();
    let home = state.gui_state.homes.home_machines.as_ref();
    let types = home.map(|h| h.instance_types()).unwrap_or_default();
    let sends_round = |id: &str| home.and_then(|h| h.catalog.get(types.get(id)?)).map_or(0.0, |d| d.circulates_lpm);
    let mut machines = state.game_world.world.query::<(&MachineInstanceId, Option<&WaterTank>, Option<&WaterProducer>, Option<&WaterConsumer>, Option<&PowerConsumer>)>();
    for (id, tank, makes, uses, power) in machines.iter() {
        let runs = |needs_power: bool| !needs_power || power.is_some_and(|p| p.enabled);
        let round = sends_round(&id.0);
        if round > 0.0 && runs(power.is_some()) {
            rounds.insert(id.0.clone(), f64::from(round));
        }
        if tank.is_none() && makes.is_none() && uses.is_none() {
            continue;
        }
        let gives = makes.filter(|m| runs(m.needs_power)).map_or(0.0, |m| m.lpm) - uses.filter(|u| runs(u.needs_power)).map_or(0.0, |u| u.lpm);
        ends.push((
            id.0.clone(),
            End {
                gives: f64::from(gives),
                has_room: tank.is_some_and(|t| t.liters < t.capacity_l),
                holds_some: tank.is_some_and(|t| t.liters > 0.0),
            },
        ));
    }
    (ends, rounds)
}

/// What the machines at work now give the bead pipe and take from it, grams a game second, by their recipes; and the good
/// most of it is.
fn grains(state: &EngineState, goods: &[String], hoppers: &[String]) -> (Vec<(String, End)>, Option<String>) {
    let Some(home) = state.gui_state.homes.home_machines.as_ref() else { return (Vec::new(), None) };
    let placed = home.all_instances();
    let mut ends: Vec<(String, End)> = placed
        .iter()
        .filter(|i| hoppers.contains(&i.machine))
        .map(|i| (i.id.clone(), End { gives: 0.0, has_room: true, holds_some: true }))
        .collect();
    let crafts = state
        .data_store
        .get::<std::sync::Mutex<Vec<CraftSave>>>("active_crafts_export")
        .and_then(|m| m.lock().ok().map(|c| c.clone()))
        .unwrap_or_default();
    let Some(recipes) = state.data_store.get::<RecipeRegistry>("recipe_registry") else { return (ends, None) };
    let dark: BTreeSet<String> = {
        let mut q = state.game_world.world.query::<(&MachineInstanceId, &PowerConsumer)>();
        q.iter().filter(|(_, p)| !p.enabled).map(|(id, _)| id.0.clone()).collect()
    };
    let piped = |list: &[(String, u32)]| -> Vec<(String, f64)> {
        list.iter().filter(|(id, _)| goods.iter().any(|g| id.ends_with(g.as_str()))).map(|(id, n)| (id.clone(), f64::from(*n))).collect()
    };
    let mut most: Option<(String, f64)> = None;
    for craft in crafts {
        let Some(recipe) = recipes.running(&craft.recipe_id).filter(|r| r.craft_time > 0.0) else { continue };
        let at = match &craft.machine_id {
            Some(id) => placed.iter().find(|i| &i.id == id),
            None => placed.iter().find(|i| recipe.required_station.as_ref() == Some(&i.machine)),
        };
        let Some((at, def)) = at.and_then(|i| Some((i, home.catalog.get(&i.machine)?))).filter(|(i, _)| !dark.contains(&i.id)) else { continue };
        let mut gives = 0.0;
        for (dir, list, sign) in [(PortDir::Out, &recipe.outputs, 1.0), (PortDir::In, &recipe.inputs, -1.0)] {
            if !def.beads(dir) {
                continue;
            }
            for (item, grams) in piped(list) {
                let rate = grams / f64::from(recipe.craft_time);
                gives += sign * rate;
                if most.as_ref().map_or(true, |m| rate > m.1) {
                    most = Some((item, rate));
                }
            }
        }
        match ends.iter_mut().find(|(id, _)| *id == at.id) {
            Some((_, end)) => end.gives += gives,
            None => ends.push((at.id.clone(), End { gives, ..End::default() })),
        }
    }
    (ends, most.map(|m| m.0))
}

/// How fast everything in the pipes goes, from what the machines do now.
fn work_out(state: &EngineState, data: &ClearVessels, runs: &mut [Run]) {
    // The world's time may run faster than the clock on the wall.
    let faster = humanity_systems::time::scaled_dt(1.0, &state.data_store);
    for look in &data.pipes {
        let of: Vec<usize> = (0..runs.len()).filter(|&i| runs[i].kind == look.kind).collect();
        if of.is_empty() {
            continue;
        }
        let lines: Vec<(&str, &str, f32)> = of.iter().map(|&i| (runs[i].from.as_str(), runs[i].to.as_str(), runs[i].long)).collect();
        match &look.shows {
            Shows::Bubbles { .. } => {
                let (ends, rounds) = water(state);
                let through = carried(&lines, &ends, &rounds);
                for (&i, lpm) in of.iter().zip(through) {
                    let bore = runs[i].bore;
                    let speed = lpm as f32 / 60_000.0 / (std::f32::consts::PI * bore * bore) * faster;
                    runs[i].stream.speed = speed.clamp(-FASTEST_M_S, FASTEST_M_S);
                }
            }
            Shows::Grains { weighs_g, speed_m_s, goods, hoppers, colors, .. } => {
                let (ends, most) = grains(state, goods, hoppers);
                let through = carried(&lines, &ends, &HashMap::new());
                let color = most.and_then(|m| colors.iter().find(|(id, _)| *id == m)).map_or([1.0; 3], |(_, c)| [c.0, c.1, c.2]);
                for (&i, grams) in of.iter().zip(through) {
                    runs[i].stream.pour(grams as f32 * faster, *weighs_g, speed_m_s.min(FASTEST_M_S), color);
                }
            }
        }
    }
}

impl Stream {
    /// `grams` go through each second (less than nothing: from `to` to `from`), in grains of `each` grams at `speed`.
    fn pour(&mut self, grams: f32, each: f32, speed: f32, color: [f32; 3]) {
        if grams.abs() < 1e-6 {
            self.speed = 0.0;
            return;
        }
        if self.back != (grams < 0.0) {
            *self = Stream { back: grams < 0.0, ..Stream::default() };
        }
        self.speed = speed.copysign(grams);
        self.apart = (speed * each / grams.abs()).clamp(GRAINS_APART_M.0, GRAINS_APART_M.1);
        self.color = color;
    }

    /// `dt` seconds later, in a pipe `long` metres long. `carries` is how fast grains go once in the pipe, 0 for a liquid:
    /// the last of them run out by themselves when no more come.
    fn step(&mut self, dt: f32, long: f32, carries: f32) {
        if carries == 0.0 {
            // Counted round, so that it stays exact; the bubbles are dealt anew once in half a kilometre.
            self.gone = (self.gone + self.speed * dt) % 512.0;
            return;
        }
        let on = carries * dt;
        self.gone = (self.gone + on) % 512.0;
        if self.speed != 0.0 {
            self.first = 0.0;
            self.last = (self.last + on).min(long);
        } else if self.last > 0.0 {
            self.first += on;
            self.last = (self.last + on).min(long);
            if self.first >= long {
                (self.first, self.last) = (0.0, 0.0);
            }
        }
    }

    /// Where along the pipe each grain is now, metres from the end they came in by, and a number of its own.
    fn grains(&self) -> impl Iterator<Item = (f32, i64)> + '_ {
        let (from, to) = (((self.first - self.gone) / self.apart).floor() as i64 - 1, ((self.last - self.gone) / self.apart).ceil() as i64);
        (from..=to).map(|n| ((n as f32 + chance(n, 1)) * self.apart + self.gone, n)).filter(|(s, _)| *s >= self.first && *s < self.last)
    }
}

/// A number from 0 to 1 that is always the same for the same `n` and `what`.
fn chance(n: i64, what: u32) -> f32 {
    let mut h = (n as u32).wrapping_mul(0x9E37_79B9) ^ what.wrapping_mul(0x85EB_CA6B);
    h = (h ^ (h >> 15)).wrapping_mul(0xC2B2_AE35);
    h = (h ^ (h >> 13)).wrapping_mul(0x27D4_EB2F);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

/// `along` metres down a way: the place, and the turn from upright to along it.
fn at(path: &[Vec3], along: f32) -> Option<(Vec3, Quat)> {
    let mut left = along;
    for (p, turn, long) in legs(path) {
        if left <= long {
            return Some((p + turn * Vec3::Y * left.max(0.0), turn));
        }
        left -= long;
    }
    None
}

/// How far `eye` is from the straight line between two places.
fn off_line(eye: Vec3, a: Vec3, b: Vec3) -> f32 {
    let (along, to) = (b - a, eye - a);
    let t = (to.dot(along) / along.length_squared().max(1e-9)).clamp(0.0, 1.0);
    to.distance(along * t)
}

/// Move what is in the pipes on by `dt` seconds: the lengths of pipe with a liquid in them near the eye, and the grains for
/// `place`. Called once a frame, with the tanks (clear_vessels.rs `frame`).
pub(crate) fn frame(state: &mut EngineState, data: &ClearVessels, dt: f32) -> Vec<Tube> {
    let mut pipes = std::mem::take(&mut state.clear_vessels.pipes);
    pipes.grains.clear();
    let mut tubes = Vec::new();
    let build = &state.gui_state.build;
    if !pipes.runs.is_empty() && !build.showroom_active && !build.construction_hidden_types.contains("Pipe") {
        pipes.wait -= dt;
        // With the reuse switch off, every frame.
        if pipes.wait <= 0.0 || !humanity_core::reuse::enabled() {
            pipes.wait = EVERY_S;
            work_out(state, data, &mut pipes.runs);
        }
        let (eye, home) = (state.seen_from_home(), state.home_frame());
        let still = state.gui_state.prefs.settings.reduce_motion;
        for (k, run) in pipes.runs.iter_mut().enumerate() {
            let Some(look) = data.pipe(&run.kind) else { continue };
            match &look.shows {
                Shows::Bubbles { liquid, every_m } => {
                    if !still {
                        run.stream.step(dt, run.long, 0.0);
                    }
                    let takes = data.liquid(liquid).map_or((0.0, 0.0, 0.0), |l| l.takes);
                    let mut before = 0.0;
                    for (p, turn, long) in legs(&run.path) {
                        if off_line(eye, p, p + turn * Vec3::Y * long) < REACH_M {
                            let (plate, off) = home.standing_at(p.z);
                            tubes.push(Tube {
                                foot: plate * p + off,
                                turn: plate * turn,
                                radius: run.bore,
                                long,
                                level: long,
                                lean: [0.0; 2],
                                takes: [takes.0, takes.1, takes.2],
                                bubble_every: *every_m,
                                gone: run.stream.gone - before,
                                seed: k as f32 * 7.31,
                            });
                        }
                        before += long;
                    }
                }
                Shows::Grains { speed_m_s, wide_mm, .. } => {
                    // Kept still they stand along the whole pipe while any go through it.
                    if still {
                        (run.stream.first, run.stream.last) = (0.0, if run.stream.speed == 0.0 { 0.0 } else { run.long });
                    } else {
                        run.stream.step(dt, run.long, speed_m_s.min(FASTEST_M_S));
                    }
                    let room = (run.bore - wide_mm * 0.0005).max(0.0);
                    for (s, n) in run.stream.grains() {
                        let along = if run.stream.back { run.long - s } else { s };
                        let Some((p, turn)) = at(&run.path, along).filter(|(p, _)| p.distance(eye) < REACH_M) else { continue };
                        let (around, out) = (chance(n, 2) * std::f32::consts::TAU, chance(n, 3).sqrt() * room);
                        let p = p + turn * Vec3::new(around.cos() * out, 0.0, around.sin() * out);
                        let (plate, off) = home.standing_at(p.z);
                        pipes.grains.push(CopyInstance::new(plate * p + off, plate, run.stream.color, 0.0));
                    }
                }
            }
        }
    }
    state.clear_vessels.pipes = pipes;
    tubes
}

/// This frame's grains into the copies `placed` and `draws` (`plot_copies::place`): one draw for all of them.
pub(crate) fn place(pipes: &Pipes, placed: &mut Vec<CopyInstance>, draws: &mut Vec<CopyDraw>) {
    let Some((_, mesh, material)) = pipes.grain.filter(|_| !pipes.grains.is_empty()) else { return };
    let first = placed.len() as u32;
    placed.extend_from_slice(&pipes.grains);
    draws.push(CopyDraw { mesh, material, at: first..placed.len() as u32, see_through: false });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn end(id: &str, gives: f64, tank: Option<(bool, bool)>) -> (String, End) {
        let (has_room, holds_some) = tank.unwrap_or_default();
        (id.to_string(), End { gives, has_room, holds_some })
    }

    fn near(got: &[f64], want: &[f64]) {
        assert!(got.len() == want.len() && got.iter().zip(want).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?}, wanted {want:?}");
    }

    /// THE RESERVE TANK'S THREE PIPES: the ship's main fills it and rests once it is full, and the purifier's water goes
    /// round all the while, out by one pipe and back by the other. Seen red 2026-12-24 with both worked out as one: a full
    /// tank held the purifier's water up too, "[0.2493638676844784, 0.2500000000000001, 0.0006361323155214846]".
    #[test]
    fn the_purifiers_water_goes_round_whether_the_tank_fills_or_not() {
        let pipes = [("main", "tank", 20.0), ("tank", "purifier", 9.0), ("purifier", "tank", 9.0)];
        let rounds = HashMap::from([("purifier".to_string(), 0.25)]);
        let filling = [end("main", 98.0, None), end("tank", 0.0, Some((true, true)))];
        near(&carried(&pipes, &filling, &rounds), &[98.0, 0.25, 0.25]);
        let full = [end("main", 98.0, None), end("tank", 0.0, Some((false, true)))];
        near(&carried(&pipes, &full, &rounds), &[0.0, 0.25, 0.25]);
        // Without power it sends nothing round.
        near(&carried(&pipes, &full, &HashMap::new()), &[0.0, 0.0, 0.0]);
        // Its way back taken away, nothing goes round either: the tank is not emptied into it.
        near(&carried(&pipes[..2], &full, &rounds), &[0.0, 0.0]);
    }

    /// GRAINS COME IN AT ONE END AND RUN OUT AT THE OTHER: as many as weigh what goes through, none before the first has got
    /// there, and none left once the last is out.
    #[test]
    fn grains_run_in_and_out() {
        let mut s = Stream::default();
        // 2.75 g a second in grains of 0.11 g is 25 a second; at 2 m a second one every 8 cm.
        s.pour(2.75, 0.11, 2.0, [1.0; 3]);
        assert!((s.apart - 0.08).abs() < 1e-5, "{}", s.apart);
        assert_eq!(s.grains().count(), 0, "nothing has come in yet");
        s.step(1.0, 8.0, 2.0);
        assert!(s.grains().all(|(at, _)| (0.0..2.0).contains(&at)), "past the first of them");
        assert!((23..=27).contains(&s.grains().count()), "{} in the first 2 m", s.grains().count());
        let one = s.grains().nth(9).expect("a grain");
        s.step(0.5, 8.0, 2.0);
        let later = s.grains().find(|g| g.1 == one.1).expect("the same grain, farther on");
        assert!((later.0 - one.0 - 1.0).abs() < 1e-3, "{} then {}", one.0, later.0);
        for _ in 0..40 {
            s.step(0.1, 8.0, 2.0);
        }
        assert!((96..=104).contains(&s.grains().count()), "{} in the full 8 m", s.grains().count());
        s.pour(0.0, 0.11, 2.0, [1.0; 3]);
        s.step(3.0, 8.0, 2.0);
        assert!(s.grains().all(|(at, _)| (6.0..8.0).contains(&at)) && s.grains().count() > 10, "the last 2 m of them");
        s.step(1.5, 8.0, 2.0);
        assert_eq!(s.grains().count(), 0);
        // The other way they start again from the other end.
        s.pour(-2.75, 0.11, 2.0, [1.0; 3]);
        assert!(s.back && s.speed < 0.0 && s.last == 0.0);
    }

    /// A LONG STRAIGHT HAS SLEEVES at both ends and between, no clear length over 3 m, and a short one is one sleeve.
    #[test]
    fn a_long_straight_is_joined() {
        assert_eq!(sleeves(0.05, 0.012), vec![0.0]);
        for (long, r) in [(1.0, 0.012), (3.0, 0.03), (18.0, 0.012)] {
            let at = sleeves(long, r);
            assert!(at[0] == 0.0 && (at[at.len() - 1] + r * SLEEVE_LONG - long).abs() < 1e-3, "{long} m: {at:?}");
            assert!(at.windows(2).all(|w| w[1] - w[0] <= SLEEVES_APART_M + 1e-3), "{long} m: {at:?}");
        }
    }

    /// The way of a pipe is followed round its corners, and a place's distance from it is to its nearest point.
    #[test]
    fn a_way_is_followed_round_its_corners() {
        let way = [Vec3::ZERO, Vec3::new(0.0, 2.0, 0.0), Vec3::new(3.0, 2.0, 0.0)];
        let (p, turn) = at(&way, 3.0).expect("on it");
        assert!(p.distance(Vec3::new(1.0, 2.0, 0.0)) < 1e-5 && (turn * Vec3::Y).distance(Vec3::X) < 1e-5);
        assert!(at(&way, 5.5).is_none());
        assert!((off_line(Vec3::new(5.0, 2.0, 0.0), way[1], way[2]) - 2.0).abs() < 1e-5);
        assert!((off_line(Vec3::new(1.0, 5.0, 0.0), way[1], way[2]) - 3.0).abs() < 1e-5);
    }
}
