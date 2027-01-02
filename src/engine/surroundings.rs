//! THE HOMES ROUND YOU STAND WHOLE, WHEREVER YOU WALK (docs/design/ship-generator.md section 11, rung F3, 2026-12-23; the
//! operator: "Let's make every plot assignable.").
//!
//! Of a ring's sixteen thousand homes a dozen stand as themselves, with their walls, lamps and gardens, and every other is a
//! copy drawn from outside (engine/plot_copies.rs). Until this rung the dozen were the ones round your own home and the town
//! square, so a street further off was all copies, however long you stood in it. Now they are the nearest to where you
//! are (`ShipStructure::standing_neighbours`), and as you walk others take their place.
//!
//! WITHOUT A STUTTER. Once you are `MOVED_M` from where the dozen were last chosen, and others are nearer, a thread of its own
//! makes the next dozen ready: their view (crates/humanity-ship/src/neighbours.rs), their meshes on the graphics card, plate
//! by plate, the walls that hide what is behind them, and their gardens' ground. The frame that finds it done puts all of it
//! in place at once: new meshes in the slots the old ones had, and the walls and doors of those homes (`home_meshes::HomesRound`), for
//! what is drawn on a neighbour's plot stops a body. Your own home, its machines and the ship itself are not
//! touched, and every park's walls are there wherever you are (`neighbours::walked_onto`).
//! A home looks the same as its copy and as itself (`home_variety::model_of`), so what you see change is its inside.
//!
//! THE SHIP MAY CHANGE MEANWHILE: a wall you build, a plot opened to you. Then what the thread made is thrown away
//! (`BuildArea::ship_rev` moved on), the change having drawn the homes round you from the ship as it is, and the next frame asks
//! again. On a ship whose streets have walls, whose own meshes change with the doors in them (`NeighbourView::walled`), the
//! whole home is drawn again instead.
//!
//! AN OPEN HOME NEAR YOU stands as its owner built it once its copy and its furniture are ready (engine/shown_home.rs): the same
//! thread makes the homes round you again with it among them, and its inside, its doors and its furniture come in the same frame.
//!
//! THE GROUND GOES WITH YOU (2027-01-01, engine/near_ground.rs). Where no other homes are nearer than those that stand, and where none
//! ever will, as in a town still to be built, the cells round you have their ground and their grass all the same: the same thread lays
//! the gardens' ground again each `MOVED_M` you go, and that alone.
//!
//! WHAT IT COSTS: a frame in which nothing changes, one distance; a change, the thread's time and one frame's swap, both in
//! game.log and the second as `cpu.surroundings`. Asked for again only `MOVED_M` further on, so walking to and fro over
//! one spot asks for nothing.

use std::cell::RefCell;
use std::sync::mpsc;
use std::sync::Arc;
use std::time::Instant;

use humanity_ship::near_ground::NearGround;
use humanity_ship::neighbours::{made_apart, neighbour_view, seen_here, MadeView, NeighbourView};
use humanity_ship::ship_structure::ShipStructure;
use humanity_ship::shown_home::ShownHome;
use humanity_ship::wall_collision::{ship_sight_segments, WallSegment};

use crate::engine::home_meshes::{make_shell, put_shell, HomesRound, MadeShell, NEAR};
use crate::engine::plot_gardens::{self, WorkedOut};
use crate::engine::state::EngineState;

/// How far you go from where the homes that stand were chosen before they are chosen again, metres: a third of a home's length.
pub(crate) const MOVED_M: f32 = 12.0;

/// The homes round you as they are drawn (`EngineState::surroundings`).
#[derive(Default)]
pub(crate) struct Surroundings {
    /// What the near set of the shell was made from.
    /// reuse: site: the homes round you. Their meshes stay while their view does, through every rebuild of your own home;
    /// with the switch off each rebuild makes them again, and `home_reuse::frame` rebuilds every 5 s.
    drawn: Option<Arc<NeighbourView>>,
    /// The next ones, on their way.
    making: Option<mpsc::Receiver<Made>>,
    /// The ship as the thread that makes them is given it, with the `ship_rev` it was copied at: a copy of all of it is several
    /// milliseconds with every home of the ring open, and the thread is asked again every dozen steps.
    /// reuse: site: the ship for the thread; with the switch off it is copied each time.
    copy: Option<(u64, Arc<ShipStructure>)>,
    /// The homes round you for whoever asks every frame (`view`), and what they were asked for.
    /// reuse: site: the neighbours a frame asks for.
    asked: RefCell<Option<(Asked, Arc<NeighbourView>)>>,
    /// What the ring's cells were laid in when the ground round you was last asked for (`FarPlots::near`).
    near: Option<Arc<NearGround>>,
}

/// The ship as it is (`BuildArea::ship_rev`), where on it you stand, and the finishes as edited.
type Asked = (u64, (u32, u32), u64);

/// The homes round a spot, ready to put in place.
struct Made {
    /// The ship they were made of (`BuildArea::ship_rev`), and the spot.
    rev: u64,
    around: (f32, f32),
    shown: Option<Arc<ShownHome>>,
    /// None where the same homes stand as before, and only the ground round you is another.
    homes: Option<MadeHomes>,
    gardens: WorkedOut,
    ms: f64,
}

/// The homes themselves.
struct MadeHomes {
    view: MadeView,
    shell: MadeShell,
    sight: Vec<WallSegment>,
    /// Their walls and doors, for the walk.
    walk: HomesRound,
}

/// Draw the homes round you as `near` has them, now: a world load, an edit of the ship, a plot opened to you. None: there are
/// none.
pub(crate) fn draw(state: &mut EngineState, near: Option<Arc<NeighbourView>>) {
    // What is on its way was made of the ship as it was.
    state.surroundings.making = None;
    let kept = match (&state.surroundings.drawn, &near) {
        (Some(have), Some(want)) => Arc::ptr_eq(have, want) && humanity_core::reuse::enabled(),
        (None, None) => true,
        _ => false,
    };
    if kept {
        return;
    }
    let floor = state.ring_floor();
    let made = match &near {
        Some(view) => make_shell(&gpu!(state).renderer.device, floor.as_ref(), view.meshes(), true),
        None => MadeShell::default(),
    };
    put_shell(state, NEAR, made);
    state.surroundings.drawn = near;
    gather_fences(state);
}

/// The thick fences that stand now, your own home's and those of the homes round you, for what is laid along them
/// (`HomeDraw::fences`): asked for whenever either set is drawn again.
pub(crate) fn gather_fences(state: &mut EngineState) {
    let mut all = state.home_draw.own_fences.clone();
    all.extend(state.surroundings.drawn.iter().flat_map(|v| v.meshes().fences.iter().cloned()));
    state.home_draw.fences = humanity_ship::home_fence::each_once(all);
}

/// The homes that stand changed with the ship itself, by a plot opened to you: draw them, and what hides behind their walls.
/// True when that was all there was to it; false when the whole home has to be drawn again (`NeighbourView::walled`).
pub(crate) fn draw_changed(state: &mut EngineState) -> bool {
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else { return true };
    let view = neighbour_view(ship);
    if view.walled() {
        return false;
    }
    state.sight_colliders = ship_sight_segments(ship);
    draw(state, Some(view));
    state.home_draw.edits += 1;
    true
}

/// The ship is about to be drawn again, and may be another one: the homes that stand are those round where you are.
pub(crate) fn from_here(state: &mut EngineState) {
    let at = (state.camera.position.x, state.camera.position.z);
    if !following(state) {
        return;
    }
    if let Some(ship) = state.gui_state.build.ship_structure.as_mut().filter(|s| off(s.stands_round(), at) >= MOVED_M) {
        ship.around = Some(at);
    }
}

/// Whether the homes that stand are the ones round you, with none on their way (engine/arriving.rs). True off the ship, and on
/// one that has none to choose from.
pub(crate) fn stand_here(state: &EngineState) -> bool {
    if state.surroundings.on_their_way() || state.shown_homes.on_its_way() {
        return false;
    }
    let at = (state.camera.position.x, state.camera.position.z);
    !crate::engine::home_plot::aboard(state) || state.gui_state.build.ship_structure.as_ref().map_or(true, |s| s.stand.is_none() || off(s.stands_round(), at) < MOVED_M)
}

fn off(a: (f32, f32), b: (f32, f32)) -> f32 {
    (a.0 - b.0).hypot(a.1 - b.1)
}

impl Surroundings {
    /// The neighbours of the ship aboard (`neighbour_view`), which knows an unchanged ship only by looking at every plot and
    /// room of it: asked again once the ship has changed, or the homes round you have.
    pub(crate) fn view(&self, build: &crate::gui::areas::build::BuildArea) -> Option<Arc<NeighbourView>> {
        let ship = build.ship_structure.as_ref()?;
        let (x, z) = ship.stands_round();
        let now: Asked = (build.ship_rev, (x.to_bits(), z.to_bits()), humanity_ship::home_variety::finish_edits());
        let mut asked = self.asked.borrow_mut();
        if let Some((_, view)) = asked.as_ref().filter(|(had, _)| humanity_core::reuse::keeps(Some(*had), now, humanity_core::reuse::enabled())) {
            return Some(view.clone());
        }
        let view = neighbour_view(ship);
        *asked = Some((now, view.clone()));
        Some(view)
    }

    /// Others are on their way: a picture asked for now waits for them (engine/ipc.rs).
    pub(crate) fn on_their_way(&self) -> bool {
        self.making.is_some()
    }
}

/// Whether the homes that stand follow you now: aboard, on the floor or low over it, the whole ship drawn, and nobody
/// building on it.
fn following(state: &EngineState) -> bool {
    let build = &state.gui_state.build;
    crate::engine::home_plot::aboard(state)
        && state.station_ride
        && !state.eye_plate.aloft
        && !build.construction_active
        && !state.home_draw.view_stale(crate::engine::editor::Cuts::default())
        && build.ship_structure.as_ref().is_some_and(|s| s.stand.is_some())
}

/// Once a frame, before anything reads which homes stand: put the next ones in place when they are ready, and ask for others
/// when you have walked away from these.
pub(crate) fn step(state: &mut EngineState) {
    let _cost = humanity_core::frame_costs::stage("cpu.surroundings");
    match state.surroundings.making.as_ref().map(|rx| rx.try_recv()) {
        Some(Err(mpsc::TryRecvError::Empty)) => return,
        Some(done) => {
            state.surroundings.making = None;
            match done {
                Ok(made) => put(state, made),
                Err(_) => log::warn!("the homes round you: the thread that makes them ready stopped without an answer"),
            }
        }
        None => {}
    }
    if !following(state) {
        return;
    }
    let at = (state.camera.position.x, state.camera.position.z);
    let Some(gpu) = state.gpu.as_ref() else { return };
    let device = gpu.renderer.device.clone();
    let rev = state.gui_state.build.ship_rev;
    let Some(ship) = state.gui_state.build.ship_structure.as_ref() else { return };
    let near = state.zone_view.far.near.clone();
    // The far homes' worker has told what the cells are laid in, or told it anew.
    let told = near.as_ref().map(Arc::as_ptr) != state.surroundings.near.as_ref().map(Arc::as_ptr);
    let shown = state.shown_homes.ready();
    let same = shown.as_ref().map(|s| s.n) == ship.shown.as_ref().map(|s| s.n);
    if same && !told && off(ship.stands_round(), at) < MOVED_M {
        return;
    }
    let ids = |plots: Vec<&humanity_ship::ship_structure::Plot>| plots.into_iter().map(|p| p.id.clone()).collect::<Vec<_>>();
    let same_homes = same && ids(ship.standing_from(at)) == ids(ship.standing_neighbours());
    let copy = &mut state.surroundings.copy;
    if !humanity_core::reuse::keeps(copy.as_ref().map(|(had, _)| *had), rev, humanity_core::reuse::enabled()) {
        *copy = Some((rev, Arc::new(ship.clone())));
    }
    let Some((_, next)) = copy.clone() else { return };
    let stand = if same_homes { state.surroundings.view(&state.gui_state.build) } else { None };
    state.surroundings.near = near.clone();
    state.surroundings.making = start(next, Asking { rev, around: at, shown, stand, near }, device);
}

/// What the thread is asked for.
struct Asking {
    rev: u64,
    around: (f32, f32),
    shown: Option<Arc<ShownHome>>,
    /// The homes that stand, where they are the ones that should: then only the ground is laid again.
    stand: Option<Arc<NeighbourView>>,
    near: Option<Arc<NearGround>>,
}

/// Make the homes round a spot ready on a thread of their own.
fn start(ship: Arc<ShipStructure>, asking: Asking, device: wgpu::Device) -> Option<mpsc::Receiver<Made>> {
    let (tx, rx) = mpsc::channel();
    let data_dir = humanity_core::storage::data_dir();
    let spawned = std::thread::Builder::new().name("near-homes".into()).spawn(move || {
        let start = Instant::now();
        let Asking { rev, around, shown, stand, near } = asking;
        let mut ship = ShipStructure::clone(&ship);
        ship.around = Some(around);
        ship.shown = shown.clone();
        // First the view, which everything after it reads (`neighbour_view`, kept on this thread).
        let homes = match stand {
            Some(view) => {
                seen_here(&ship, view);
                None
            }
            None => {
                let view = made_apart(&ship);
                let shell = make_shell(&device, ship.floor.as_ref(), view.view().meshes(), true);
                Some(MadeHomes { view, shell, sight: ship_sight_segments(&ship), walk: HomesRound::of(&ship) })
            }
        };
        let gardens = plot_gardens::work_out(&device, &ship, near.as_deref(), &data_dir);
        let _ = tx.send(Made { rev, around, shown, homes, gardens, ms: start.elapsed().as_secs_f64() * 1000.0 });
    });
    match spawned {
        Ok(_) => Some(rx),
        Err(e) => {
            log::warn!("the homes round you: no thread to make them ready on ({e})");
            None
        }
    }
}

/// Put the homes made ready in place, unless the ship is another by now.
fn put(state: &mut EngineState, made: Made) {
    if state.gui_state.build.ship_rev != made.rev || !following(state) {
        return;
    }
    let start = Instant::now();
    let Some(ship) = state.gui_state.build.ship_structure.as_mut() else { return };
    ship.around = Some(made.around);
    let Some(homes) = made.homes else {
        plot_gardens::plant(state, made.gardens, false);
        let (x, z) = made.around;
        log::info!("The ground round you: laid round ({x:.0}, {z:.0}) in {:.0} ms on its thread, put in place in {:.1} ms", made.ms, start.elapsed().as_secs_f64() * 1000.0);
        return;
    };
    let other = made.shown.as_ref().map(|s| s.n) != ship.shown.as_ref().map(|s| s.n);
    ship.shown = made.shown;
    let MadeHomes { view, shell, sight, walk } = homes;
    let view = view.keep();
    if view.walled() || state.surroundings.drawn.as_ref().is_some_and(|v| v.walled()) {
        crate::engine::home_meshes::rebuild_homestead(state);
        return;
    }
    let homes = view.neighbours.len();
    put_shell(state, NEAR, shell);
    state.surroundings.drawn = Some(view);
    gather_fences(state);
    state.sight_colliders = sight;
    // The Maps page's plan looks for what changed.
    state.home_draw.edits += 1;
    plot_gardens::plant(state, made.gardens, false);
    // Their walls and doors, which everybody meets who walks through a garden.
    if other {
        crate::engine::home_meshes::open_plots_changed(state);
    } else {
        walk.put(state);
    }
    log::info!(
        "The homes round you: {homes} stand whole round ({:.0}, {:.0}), made ready in {:.0} ms on their thread, put in place in {:.1} ms",
        made.around.0,
        made.around.1,
        made.ms,
        start.elapsed().as_secs_f64() * 1000.0
    );
}
