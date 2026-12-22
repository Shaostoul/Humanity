//! GUIDE ME (Maps increment 4, rung 3, 2026-12-22; docs/design/maps-zoom-to-anything.md, "Increment 4:
//! finding your way aboard"): the game leads you to what you chose, a find on the Map ("Guide me") or a
//! place a crew member shows you ("Show me the way"), one guide at a time (`GuiState.world.guide`).
//!
//! ON FOOT ABOARD it is the Map's own way (`humanity_ship::route`, through the doors, by lift and by
//! stairs), worked out again from your feet each time you have moved a step: the HUD's ring stands on
//! the way's next turn and leads you round it (`route::next_turn`), with the metres left and
//! what comes next ("Next: Lift down to Your home pod, 18 s"), and the way lies on the floor as a thin
//! line. Where no way runs (outdoors, off the ship, or none joins) the ring stands on the place itself.
//! Between two floors, on a stair or in a lift's moving car, you go on along the way you had
//! (`route::go_on`): asked for afresh there it would lead back to where the climb began. When you are
//! there it is over, and a notice says so.
//!
//! Its cost: nothing while nothing guides you or you stand still; a step works the way out again
//! (0.12 ms, `route::tests::what_a_request_costs`). Whether the ship or a machine in it has changed is
//! looked at when it starts and every `CHECK_STEPS` steps after (0.6 ms), so a wall built meanwhile is gone
//! round; with the Dev page's "turn off all reuse" on, the ways are built again at every step.
//!
//! Proof: the headless walk's `guide` step (engine/sim_walk.rs) walks a body that only ever heads for the
//! ring, from your front door to the Commons and down your lift to your pod.

use crate::engine::frame_prelude::*;
use crate::gui::pages::maps::directions;
use crate::gui::{Guide, GuideTo, GuideWay, MapDirections, ToastKind};
use humanity_ship::route;
use humanity_systems::quests::{player_position, Aboard, DestinationList};

/// How high above the floor the ring stands, metres (chest height, where a person looks).
const MARK_HEIGHT_M: f32 = 1.2;
/// How far over the floor the way's line lies, metres: clear of the floor's own surface.
const LINE_HEIGHT_M: f32 = 0.04;
/// How far ahead of you the ring keeps, metres: nearer a turn than this, it goes on round it.
const TURN_REACH_M: f32 = 0.6;
/// How far you move before the way is worked out again, metres: a step.
const STEP_M: f32 = 0.25;
/// How many steps before the ship and its machines are looked at again.
const CHECK_STEPS: u32 = 40;
/// What Directions answer when you are there (`directions::way_to`).
const ARRIVED: &str = "maps.find.arrived";

/// Once a step of the world (engine/frame_settles.rs): the guide where you now stand, or over.
pub(crate) fn tick(state: &mut EngineState) {
    let Some(mut guide) = state.gui_state.world.guide.take() else { return };
    if there(state, &mut guide) {
        let words = humanity_core::i18n::tf("maps.find.guide_there", &[("place", &guide.label)]);
        state.gui_state.shell.pending_toasts.push((words, ToastKind::Info));
        return;
    }
    state.gui_state.world.guide = Some(guide);
}

/// Work the guide out for where you stand; true when you are there.
fn there(state: &mut EngineState, guide: &mut Guide) -> bool {
    let Some(eye) = player_position(&state.game_world.world, &state.data_store) else { return false };
    let feet = eye - Vec3::Y * state.controller.eye_height();
    // Where it leads: a point, the place of the ship it is in, and whether being anywhere in it is there.
    let to = match &guide.to {
        GuideTo::Find(f) => f.goal.clone().map(|(place, at)| (at, Some(place), f.whole_place)),
        GuideTo::Place(id) => {
            let aboard = Aboard::of(&state.data_store);
            let def = state.data_store.get::<DestinationList>("quest_destinations").and_then(|d| d.destinations.iter().find(|x| x.id == *id));
            if def.is_some_and(|d| d.distance_from(eye, aboard).is_some_and(|m| m <= d.radius)) {
                return true;
            }
            def.and_then(|d| d.target(eye, aboard)).map(|at| (at, None, false))
        }
    };
    let Some((at, place, whole_place)) = to else {
        (guide.way, guide.mark) = (None, None);
        return false;
    };
    if !state.aboard_station {
        guide.way = None;
        guide.asked = None;
    } else {
        let g = &mut state.gui_state;
        let on_a_floor = g.tools.maps.find.ways.as_ref().is_some_and(|w| w.stands_on_a_floor(feet));
        let on_the_way = guide.way.as_mut().is_some_and(|w| route::go_on(&mut w.line, feet));
        if (on_a_floor || !on_the_way) && guide.asked.is_none_or(|(from, to)| from.distance(feet) > STEP_M || to != at) {
            if guide.steps % CHECK_STEPS == 0 || !humanity_core::reuse::enabled() {
                directions::refresh_ways(g);
            }
            guide.asked = Some((feet, at));
            guide.steps = guide.steps.wrapping_add(1);
            if let (Some(ship), Some(ways)) = (g.build.ship_structure.as_ref(), g.tools.maps.find.ways.as_mut()) {
                match directions::way_to(ship, ways, feet, place, at, whole_place) {
                    MapDirections::Walk { line, length_m, mut legs, next, .. } => {
                        guide.way = Some(GuideWay { line: line.into_iter().map(|(p, _)| p).collect(), left_m: length_m, next: next.map(|i| legs.swap_remove(i)) });
                    }
                    MapDirections::Not(ARRIVED) if matches!(guide.to, GuideTo::Find(_)) => return true,
                    MapDirections::Not(_) => guide.way = None,
                }
            }
        }
    }
    let (turn, left) = match &guide.way {
        Some(w) => (route::next_turn(&w.line, TURN_REACH_M).unwrap_or(at), w.left_m),
        None => (at, at.distance(feet)),
    };
    guide.mark = Some((state.home_frame().to_render(turn + Vec3::Y * MARK_HEIGHT_M), f64::from(left)));
    false
}

/// The way's line on the floor, home metres, for the frame's line list (engine/frame_lists_home.rs).
pub(crate) fn push_line(state: &EngineState, out: &mut Vec<crate::renderer::line::LineVertex>) {
    let Some(way) = state.gui_state.world.guide.as_ref().and_then(|g| g.way.as_ref()) else { return };
    let a = state.theme.accent();
    let points: Vec<[f32; 3]> = way.line.iter().map(|p| [p.x, p.y + LINE_HEIGHT_M, p.z]).collect();
    crate::renderer::line::push_polyline(out, &points, [a.r() as f32 / 255.0, a.g() as f32 / 255.0, a.b() as f32 / 255.0, 0.9]);
}
