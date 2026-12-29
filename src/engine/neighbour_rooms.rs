//! NEIGHBOURS' ROOMS LIT IN YOUR GAME (2026-11-14, the Row Street follow-up,
//! docs/design/home-grid.md section 17.6; Row Street and its draft homes were deleted on
//! 2026-12-11, and this lights the neighbours of any plot).
//!
//! WHAT WAS WRONG. A neighbour's home is drawn without rooms (crates/humanity-ship/src/
//! neighbours.rs: render only), and indoors every surface takes its indirect light from the room
//! it faces (the room GI, renderer::room_probes): no room, no light but the 0.005 floor. Behind a
//! closed shell nobody saw it. Row Street's open green does (the operator: "I kinda prefer the open
//! green area"): from the green the neighbours' yards and house backs were near black beside your
//! own lit yard, by day and by night, so the green did not read as one green.
//!
//! WHAT THIS DOES. Every neighbour whose plot is within `LIT_RANGE_M` of the eye (and stays lit
//! until `LIT_SLACK_M` farther) hands the room GI its design's rooms, moved to its plot, and its
//! switched-on lamps (`Renderer::set_room_gi_neighbours`). They are AMBIENT-ONLY rooms: each takes
//! the room's ambient colour (`room_probes::room_ambient_with_unlit`: the sky through its glass
//! lid, its lamps' first arrival and their bounce, one colour a room, worked out on the GPU every
//! frame) and never holds probes, so the probe budget stays where the player is. Their lamps light
//! only their own rooms' ambient colour, never the fragment loop: no tile of the screen gains a
//! light, no party wall leaks one into your house, no shadow slot is spent.
//!
//! THE TECHNIQUE, and why it is a rung and not a stand-in. The ambient colour is the room GI's own
//! lowest level ("Ambient" in Settings), the integrating-sphere relation in progressive radiosity's
//! ambient-term form (Cohen, Chen, Wallace and Greenberg, SIGGRAPH 1988), and what ANY room shows
//! while its probes are not resident (probe streaming, docs/design/room-gi.md). Lit interiors seen
//! from outside in many games are faked behind windows (interior mapping, van Dongen 2008); here
//! the interiors are real geometry, so they need light, not a picture. The next rungs: a near
//! neighbour's lamps in the fragment loop once each is shadowed by the party wall (the shadow atlas
//! budget decides which), and its rooms holding probes (the probes then need the unlit lamps' first
//! arrival as the ambient colour has it).
//!
//! THE BUDGET (stated before it was built, 2026-11-14; docs/design/room-gi.md): at most
//! `MAX_NEIGHBOUR_ROOMS` rooms, whole plots nearest first. Each room costs one 64-thread workgroup
//! of `cs_ambient` a frame (about 1.5 us measured for the home's rooms, 2026-10-21: 0.073 ms for 48),
//! a 160-byte row of the room table and one texel of the ambient row; a pixel asks only the rooms
//! that reach its own square of ground (`room_probes::RoomGrid`). So 256 rooms: under 0.4 ms of `cs_ambient` and 40 KB. The plot
//! choice is a distance test over the neighbours each frame (about 50 aboard).

use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::Arc;

use glam::Vec3;
use humanity_ship::neighbours::{Neighbour, NeighbourView};
use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
use humanity_ship::shown_home::House;

use crate::engine::state::EngineState;
use crate::renderer::light::RoomLight;
use crate::renderer::room_probes::RoomBox;

/// A neighbour's plot is lit while its box is within this of the eye (metres): chosen 2026-11-14 to
/// take in, from the middle of Row Street's green, every house of the terraces either side (Row
/// Street went with the draft homes on 2026-12-11; from First Street it takes in the homestead plots
/// either side of the one beside you, and the cabin block).
pub const LIT_RANGE_M: f32 = 72.0;
/// A lit plot stays lit until its box is this much farther, so walking at the boundary does not
/// lay the room table out again every step.
pub const LIT_SLACK_M: f32 = 8.0;
/// The most neighbours' rooms the room table takes, whole plots nearest first.
pub const MAX_NEIGHBOUR_ROOMS: usize = 256;

/// The neighbours lit this frame: their plots, their rooms and their lamps, in the home frame.
#[derive(Debug, Default, Clone)]
pub struct NeighbourLight {
    /// The plots lit, nearest the eye first.
    pub plots: Vec<String>,
    /// Their designs' rooms at their plots, as probe boxes, each plot's together (none of the open plot this player stands in,
    /// whose rooms are lit as their own: `rooms_you_are_in`).
    pub boxes: Vec<RoomBox>,
    /// Their switched-on lamps at their plots (none of the open plot this player stands in, whose
    /// lamps the fragment loop already lights: `home_meshes::open_plot_lights`).
    pub lamps: Vec<RoomLight>,
}

/// How far `eye` is from a plot's box (0 inside it).
fn plot_distance(eye: Vec3, p: &humanity_ship::ship_structure::Plot) -> f32 {
    let o = Vec3::new(p.origin.0, p.origin.1, p.origin.2);
    let s = Vec3::new(p.size.0, p.size.1, p.size.2);
    (o - eye).max(eye - (o + s)).max(Vec3::ZERO).length()
}

/// Which neighbours are lit with the eye at `eye` (home frame), as indices into the neighbours'
/// view, nearest first: every one whose plot is within `LIT_RANGE_M` (`LIT_SLACK_M` farther for
/// one in `held`, last frame's), while their rooms fit `MAX_NEIGHBOUR_ROOMS`.
fn lit_neighbours(view: &humanity_ship::neighbours::NeighbourView, eye: Vec3, held: &[String]) -> Vec<usize> {
    let mut near: Vec<(f32, usize)> = view
        .neighbours
        .iter()
        .enumerate()
        .filter_map(|(i, n)| {
            let d = plot_distance(eye, &n.plot);
            let reach = LIT_RANGE_M + if held.iter().any(|h| *h == n.plot.id) { LIT_SLACK_M } else { 0.0 };
            (d <= reach).then_some((d, i))
        })
        .collect();
    near.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut rooms = 0usize;
    let mut out = Vec::new();
    for (_, i) in near {
        let n = design_rooms(&view.neighbours[i].design).len();
        if rooms + n > MAX_NEIGHBOUR_ROOMS {
            continue;
        }
        rooms += n;
        out.push(i);
    }
    out
}

/// The neighbours lit with the eye at `eye` (home frame; `held`, last frame's lit plots, keeps a
/// lit one lit `LIT_SLACK_M` farther): their plots, rooms and lamps.
pub fn neighbour_light(ship: &ShipStructure, eye: Vec3, held: &[String]) -> NeighbourLight {
    let view = humanity_ship::neighbours::neighbour_view(ship);
    // The other half of a room this home shares with the one behind is lit with this one's (`room_gi::room_boxes`): a room of
    // its own there would take the whole one's place.
    let shared = humanity_ship::joined::own_ground(ship);
    // The open plot this player stands in has its lamps in the fragment loop already, and its rooms are the ship's
    // (`rooms_you_are_in`).
    let lit_open = entered_plot(ship);
    let mut out = NeighbourLight::default();
    for i in lit_neighbours(&view, eye, held) {
        let n = &view.neighbours[i];
        if lit_open != Some(n.plot.id.as_str()) {
            out.boxes.extend(rooms_on_its_plot(n, shared));
            out.lamps.extend(crate::engine::home_meshes::placed_room_lights(&n.design.body.lights, n.plot.origin.into()));
        }
        out.plots.push(n.plot.id.clone());
    }
    out
}

/// A neighbour's rooms where they stand on the ship, but for its half of a room that is ours to light.
fn rooms_on_its_plot(n: &Neighbour, shared: Option<((f32, f32), (f32, f32))>) -> Vec<RoomBox> {
    let ours = |b: &RoomBox| !b.open && shared.is_some_and(|g| humanity_ship::joined::on_ground(g, ((b.min.x + b.max.x) * 0.5, (b.min.z + b.max.z) * 0.5)));
    design_rooms(&n.design).iter().map(|b| b.shifted(n.plot.origin.into())).filter(|b| !ours(b)).collect()
}

/// The plot of the open home this player is in (`OpenPlots::lit`).
fn entered_plot(ship: &ShipStructure) -> Option<&str> {
    ship.open.lit.as_deref().filter(|p| ship.open.plots.contains(*p))
}

/// The open home this player is in, as it stands among the neighbours.
pub(crate) struct Entered(Arc<NeighbourView>, usize);

impl Entered {
    pub(crate) fn home(&self) -> &Neighbour {
        &self.0.neighbours[self.1]
    }
}

/// The open home this player is in, if it stands here. The neighbours' view is asked for only when there is one.
pub(crate) fn entered(ship: &ShipStructure) -> Option<Entered> {
    let plot = entered_plot(ship)?;
    let view = humanity_ship::neighbours::neighbour_view(ship);
    let i = view.neighbours.iter().position(|n| n.plot.id == plot)?;
    Some(Entered(view, i))
}

/// The rooms of the open home this player is in, for the room light to treat as their own home's (`room_gi::ShipRooms`).
pub(crate) fn rooms_you_are_in(ship: &ShipStructure) -> Vec<RoomBox> {
    entered(ship).map_or_else(Vec::new, |e| rooms_on_its_plot(e.home(), humanity_ship::joined::own_ground(ship)))
}

/// What tells a home's design from another's: a shipped one is made once and kept, so it goes by where it lies. One shown
/// as its owner built it goes again, and another may stand where it was in memory: it goes by its number.
fn which(design: &House) -> (usize, u64) {
    match design {
        House::Shipped(design) => (std::ptr::from_ref::<HomeDesign>(design) as usize, 0),
        House::Shown(shown) => (0, shown.n),
    }
}

/// A design's rooms as probe boxes in its own metres (`room_gi::room_box_in`). Kept per design
/// for the process: a shipped design is parsed once and never changes while the game runs
/// (`HomeDesign::built_in_ref`), so they cannot go stale; found again on every call while the
/// "turn off all reuse" switch is off (CLAUDE.md's no-caches rule, `humanity_core::reuse`).
fn design_rooms(design: &House) -> Rc<Vec<RoomBox>> {
    thread_local! {
        static ROOMS: RefCell<HashMap<(usize, u64), Rc<Vec<RoomBox>>>> = RefCell::new(HashMap::new());
    }
    let key = which(design);
    let reuse = humanity_core::reuse::enabled();
    if reuse {
        if let Some(r) = ROOMS.with(|m| m.borrow().get(&key).cloned()) {
            return r;
        }
    }
    let rooms: Vec<RoomBox> = design
        .body
        .detect_rooms()
        .iter()
        .map(|r| crate::engine::room_gi::room_box_in(&design.body, Vec3::ZERO, r))
        .collect();
    let rooms = Rc::new(rooms);
    if reuse {
        ROOMS.with(|m| m.borrow_mut().insert(key, rooms.clone()));
    }
    rooms
}

/// Once a frame, before room GI's own update (`room_gi::before_scene`): the neighbours near the
/// eye to the renderer. Their rooms are laid out again only when the lit set changes (the
/// renderer compares), and every frame with the reuse switch off.
pub(crate) fn before_scene(state: &mut EngineState) {
    /// The plots lit last frame, each with what tells its design from another ([`which`]), and the open one whose lamps
    /// are left out.
    type Held = (Vec<(String, (usize, u64))>, Option<String>);
    thread_local! {
        static HELD: RefCell<Held> = const { RefCell::new((Vec::new(), None)) };
    }
    let eye = state.home_frame().to_home(state.camera.effective_position());
    let was = HELD.with(|h| h.borrow().clone());
    let held: Vec<String> = was.0.iter().map(|(plot, _)| plot.clone()).collect();
    let build = &state.gui_state.build;
    let mut now: Held = Default::default();
    let lit = match build.ship_structure.as_ref().zip(state.surroundings.view(build)) {
        Some((ship, view)) if !gpu!(state).renderer.room_gi.neighbours_off => {
            // By the design too: a home built differently on a plot that stays lit (a room shared with it, or one that is
            // shown as its owner built it) has other rooms.
            let of = |i: usize| (view.neighbours[i].plot.id.clone(), which(&view.neighbours[i].design));
            now = (lit_neighbours(&view, eye, &held).into_iter().map(of).collect(), ship.open.lit.clone());
            if now == was && humanity_core::reuse::enabled() {
                return;
            }
            neighbour_light(ship, eye, &held)
        }
        _ => NeighbourLight::default(),
    };
    if lit.plots != held {
        log::info!(
            "[RoomGI] neighbours lit: {} plots, {} rooms, {} lamps ({})",
            lit.plots.len(),
            lit.boxes.len(),
            lit.lamps.len(),
            lit.plots.join(" ")
        );
    }
    HELD.with(|h| *h.borrow_mut() = now);
    gpu!(state).renderer.set_room_gi_neighbours(lit.boxes, lit.lamps);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::renderer::room_probes::{assign_lights, room_ambient_with_unlit, DirectSource};
    use humanity_ship::ship_structure::{HomeDesign, Plot};

    /// The shipped ship with the homestead on r0-32-0, as a new homestead game makes it. (Until
    /// 2026-12-11 these tests stood on Row Street with the two-bedroom row house on r1; the draft
    /// homes and Row Street were deleted that day, and the lighting is the same for any design.)
    fn ship_on_p1() -> ShipStructure {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let ship = ShipStructure::load_ship_file(&data).expect("the shipped ship file");
        let design = HomeDesign::built_in("homestead").expect("the shipped homestead");
        ship.assemble(design, "r0-32-0").expect("it assembles at r0-32-0")
    }

    /// Halfway between the player's own r0-32-0 and r0-30-0 along the row, level with r0-30-0's middle round the
    /// floor (since 2026-12-19, when a row pair grew to 74 m and the plots stand one a pair): r0-30-0 and
    /// r0-32-0 each about 57 m off (r0-32-0 inside the range, so its being left out is the own-plot rule, not
    /// the distance), r0-40-0 about 205 m. From 2026-12-18 it stood in the middle of r0-30-0's own street,
    /// where r0-32-0 is now 108 m off, past the range; on the seed ship in First Street at (70, 1.7, 150).
    fn eye_of(ship: &ShipStructure) -> Vec3 {
        let plot = |id: &str| ship.plots.iter().find(|p| p.id == id).unwrap_or_else(|| panic!("the ship has {id}"));
        let (p1, p2) = (plot("r0-32-0"), plot("r0-30-0"));
        Vec3::new((p1.origin.0 + p1.size.0 + p2.origin.0) / 2.0, p2.origin.1 + 1.7, p2.origin.2 + p2.size.2 / 2.0)
    }

    fn in_plot(b: &RoomBox, p: &Plot) -> bool {
        let c = (b.min + b.max) * 0.5;
        let (o, s) = (Vec3::new(p.origin.0, p.origin.1, p.origin.2), Vec3::new(p.size.0, p.size.1, p.size.2));
        c.cmpge(o).all() && c.cmple(o + s).all()
    }

    /// A NEIGHBOUR'S ROOM IS LIT WITHIN RANGE AND DARK BEYOND IT. From the street beside r0-30-0 (the
    /// player's home on r0-32-0), r0-30-0's rooms are in the room table, and those with a lamp read lit at
    /// night (no sky, no sun: their lamps alone, through the ambient colour), never black, and at
    /// least four of them brightly (white paper out of the lamps' own light at 1 nit or more: 3 lux
    /// from the walls alone, enough to find your way by); r0-40-0, about 97 m away
    /// down the row (r0-28-0, 148 m down First Street, on the seed ship), is past the range and has no
    /// room, so it keeps the old floor; the player's own plot, within the range, is never a
    /// neighbour; the budget holds.
    ///
    /// Seen red 2026-11-14 with the selection a stub: "no room of r3 is lit from the green behind it"
    /// (the Row Street version of this test).
    ///
    /// Since 2026-12-18 "brightly" is counted rather than asked of every lamp-lit room: the shipped
    /// cell home's open grass (21 x 5 x 13 m of open air) holds one warm lamp by its seat, which
    /// lights it to about 0.002 at night ("p2's room Vec3(96.0, 0.0, 0.0)..Vec3(117.0, 5.0, 12.975)
    /// has lamps and reads [0.0019031388, 0.0017894539, 0.0013912634] at night", seen that day):
    /// lit, not bright, as a yard lamp is. (Those readings are from before lamps were in lumens.)
    #[test]
    fn a_neighbour_s_room_is_lit_within_range_and_dark_beyond() {
        let ship = ship_on_p1();
        let plot = |id: &str| ship.plots.iter().find(|p| p.id == id).cloned().unwrap_or_else(|| panic!("no plot {id}"));
        let eye = eye_of(&ship);
        let nl = neighbour_light(&ship, eye, &[]);
        let p2 = plot("r0-30-0");
        let p2_rooms: Vec<usize> = (0..nl.boxes.len()).filter(|&i| in_plot(&nl.boxes[i], &p2)).collect();
        assert!(!p2_rooms.is_empty(), "no room of r0-30-0 is lit from between r0-32-0 and r0-30-0");
        let owned = assign_lights(&nl.boxes, &nl.lamps);
        let dark = DirectSource::Scene { lights: vec![], sun: None };
        let mut lit = 0;
        let mut nits = Vec::new();
        for &i in &p2_rooms {
            if owned[i].is_empty() {
                continue;
            }
            let lamps: Vec<RoomLight> = owned[i].iter().map(|&k| nl.lamps[k]).collect();
            let amb = room_ambient_with_unlit(&nl.boxes[i], &dark, &lamps, |_| Vec3::ZERO);
            assert!(amb.max_element() > 0.0, "r0-30-0's room {:?}..{:?} has lamps and reads black at night", nl.boxes[i].min, nl.boxes[i].max);
            nits.push(amb.max_element() * crate::renderer::exposure::curve::LUX_PER_UNIT);
            lit += usize::from(nits.last().is_some_and(|n| *n > 1.0));
        }
        assert!(lit >= 4, "{lit} of r0-30-0's rooms are lit brightly by their lamps at night: {nits:?} nits");
        let p5 = plot("r0-40-0");
        let far = plot_distance(eye, &p5);
        assert!(far > LIT_RANGE_M + LIT_SLACK_M, "r0-40-0 stands past the range ({far} m)");
        assert!(nl.boxes.iter().all(|b| !in_plot(b, &p5)), "r0-40-0, {far:.0} m away, is lit beyond the range");
        assert!(plot_distance(eye, &plot("r0-32-0")) < LIT_RANGE_M, "the player's own plot stands within the range");
        assert!(!nl.plots.iter().any(|p| p == "r0-32-0"), "the player's own plot is lit as a neighbour's");
        assert!(nl.boxes.len() <= MAX_NEIGHBOUR_ROOMS, "{} rooms, over the budget", nl.boxes.len());
    }

    /// A PIXEL TESTS THE ROOMS THAT CAN HOLD IT, NEVER ALL OF THEM (the frame cost, 2026-11-14 and
    /// 2026-12-23). Over a grid of floor points across the neighbours lit between p1 and p2 the
    /// room grid picks what a walk of the whole table picks, in under five boxes on average (4.0 on the new ship, 2026-12-25, where
    /// the home's own plot is beside a town centre and the town hall's planted roof is a room over its rooms).
    #[test]
    fn a_pixel_tests_the_few_rooms_that_can_hold_it() {
        use crate::renderer::room_probes::{pick_order, pick_room, RoomGrid};
        let ship = ship_on_p1();
        let nl = neighbour_light(&ship, eye_of(&ship), &[]);
        let own = crate::engine::room_gi::room_boxes(Some(&ship), &ship.generate_meshes().room_info);
        assert!(own.len() > 100, "the ship's own rooms: {}", own.len());
        let rooms: Vec<RoomBox> = own.into_iter().chain(nl.boxes).collect();
        let table: Vec<RoomBox> = pick_order(&rooms).into_iter().map(|i| rooms[i].clone()).collect();
        let grid = RoomGrid::new(&table);
        let (mut outside, mut tests, mut most, mut points) = (0usize, 0usize, 0usize, 0usize);
        // From 60 m before the home to 60 m past the plot beside it, on the floor and at a wall's
        // height, by a step no wall spacing shares.
        for y in [0.02, 1.7] {
            let mut z = -30.0;
            while z <= 90.0 {
                let mut x = -60.0;
                while x <= 170.0 {
                    let p = Vec3::new(x, y, z);
                    for n in [Vec3::Y, Vec3::X, Vec3::NEG_Z] {
                        let (picked, tested) = grid.pick(&table, p, n);
                        assert_eq!(picked, pick_room(&table, p, n), "at {p} facing {n}");
                        outside += usize::from(picked.is_none());
                        tests += tested;
                        most = most.max(tested);
                        points += 1;
                    }
                    x += 1.37;
                }
                z += 1.37;
            }
        }
        assert!(outside > points / 10 && outside < points, "{outside} of {points} points in no room: the grid misses the street");
        let mean = tests as f32 / points as f32;
        println!("{} rooms: {mean:.2} boxes a point, {most} at most, {outside} of {points} points in no room", table.len());
        assert!(mean < 5.0 && most < 24, "a point tests {mean:.1} boxes on average and {most} at most, of {} rooms", table.len());
    }
}
