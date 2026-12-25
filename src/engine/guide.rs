//! GUIDE ME (Maps increment 4, rung 3, 2026-12-22; docs/design/maps-zoom-to-anything.md, "Increment 4:
//! finding your way aboard"): the game leads you to what you chose, a find on the Map ("Guide me") or a
//! place a crew member shows you ("Show me the way"), one guide at a time (`GuiState.world.guide`).
//!
//! ON FOOT ABOARD it is the Map's own way (`humanity_ship::route`, through the doors, by lift and by
//! stairs), worked out again from your feet each time you have moved a step: the HUD's ring stands on
//! the way's next turn and leads you round it (`route::next_turn`), with the metres left and
//! what comes next ("Next: Lift down to Your home pod, 18 s"), and the way lies on the floor as a strip
//! as wide as a hand, a thin line farther off. Where no way runs (outdoors, off the ship, or none joins) the ring stands on the place itself.
//! Between two floors, on a stair or in a lift's moving car, you go on along the way you had
//! (`route::go_on`): asked for afresh there it would lead back to where the climb began. In a tram it is
//! the ride to the next stop and the way on from there (`directions::way_from`). When you are there it is
//! over, and a notice says so.
//!
//! Its cost: nothing while nothing guides you or you stand still; a step works the way out again
//! (0.12 ms, `route::tests::what_a_request_costs`). Whether the ship or a machine in it has changed is
//! looked at when it starts and every `CHECK_STEPS` steps after (0.6 ms), so a wall built meanwhile is gone
//! round; with the Dev page's "turn off all reuse" on, the ways are built again at every step.
//!
//! Proof: the headless walk's `guide` step (engine/sim_walk.rs) walks a body that only ever heads for the
//! ring, from your front door to the Commons and down your lift to your pod.

use crate::engine::frame_prelude::*;
use crate::gui::pages::maps::directions::{self, ARRIVED};
use crate::gui::{Guide, GuideTo, GuideWay, MapDirections, ToastKind};
use humanity_ship::route;
use humanity_systems::quests::{player_position, Aboard, DestinationList};

/// How high above the floor the ring stands, metres (chest height, where a person looks).
const MARK_HEIGHT_M: f32 = 1.2;
/// How far over the floor the way's line lies, metres: clear of the floor's own surface.
const LINE_HEIGHT_M: f32 = 0.04;
/// How wide and how thick the strip on the floor is, metres. A thin line alone could hardly be seen on a
/// pale street (BUG-661, looked at in the game on 2026-12-22).
const STRIP_W_M: f32 = 0.10;
const STRIP_H_M: f32 = 0.01;
/// How much of the way ahead of you is drawn as the strip, metres: farther off it would be thinner than the
/// line, which goes on to the end.
const STRIP_REACH_M: f32 = 40.0;
/// How brightly the strip shows: a mark on the screen, as plain by day as by night.
const STRIP_GLOW: f32 = crate::renderer::light::mark(0.8);
/// How far ahead of you the ring keeps, metres: nearer a turn than this, it goes on round it.
const TURN_REACH_M: f32 = 0.6;
/// How far you move before the way is worked out again, metres: a step.
const STEP_M: f32 = 0.25;
/// How many steps before the ship and its machines are looked at again.
const CHECK_STEPS: u32 = 40;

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
        // In a tram the way is the ride and what comes after it, the same until its doors open or it is a
        // minute nearer.
        let tram = g.world.in_tram;
        let on_a_floor = g.tools.maps.find.ways.as_ref().is_some_and(|w| w.stands_on_a_floor(feet));
        let on_the_way = tram.is_none() && guide.way.as_mut().is_some_and(|w| {
            // Past half way round the ring your numbers start again, and the way's go on.
            let round = g.build.ship_structure.as_ref().and_then(|s| s.round_m());
            let here = w.line.first().map_or(feet, |p| humanity_core::round_the_ring::counted_near(feet, *p, round));
            route::go_on(&mut w.line, here)
        });
        let moved = |from: Vec3| tram.is_none() && from.distance(feet) > STEP_M;
        if (on_a_floor || !on_the_way) && guide.asked.is_none_or(|(from, to, was)| moved(from) || to != at || was != tram) {
            if guide.steps % CHECK_STEPS == 0 || !humanity_core::reuse::enabled() {
                directions::refresh_ways(g);
            }
            guide.asked = Some((feet, at, tram));
            guide.steps = guide.steps.wrapping_add(1);
            if let (Some(ship), Some(ways)) = (g.build.ship_structure.as_ref(), g.tools.maps.find.ways.as_mut()) {
                match directions::way_from(ship, ways, feet, tram, place, at, whole_place) {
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

/// The way with a point at every joint of the ring's floor it goes over: each stretch is drawn on the plate it lies on.
fn over_joints(state: &EngineState, line: &[Vec3]) -> Vec<Vec3> {
    state.ring_floor().map_or_else(|| line.to_vec(), |f| f.over_joints(line))
}

/// The way's line on the floor, home metres, for the frame's line list (engine/frame_lists_home.rs).
pub(crate) fn push_line(state: &EngineState, out: &mut Vec<crate::renderer::line::LineVertex>) {
    let Some(way) = state.gui_state.world.guide.as_ref().and_then(|g| g.way.as_ref()) else { return };
    let a = state.theme.accent();
    let points: Vec<[f32; 3]> = over_joints(state, &way.line).iter().map(|p| [p.x, p.y + LINE_HEIGHT_M, p.z]).collect();
    crate::renderer::line::push_polyline(out, &points, [a.r() as f32 / 255.0, a.g() as f32 / 255.0, a.b() as f32 / 255.0, 0.9]);
}

/// The way's strip on the floor, home metres, for the frame's see-through things
/// (engine/frame_lists_home.rs): one flat box a stretch, in the accent colour, lit from within so it is
/// seen in a dark hall too. Nothing is made for it until something first guides you.
pub(crate) fn push_strip(state: &mut EngineState, out: &mut Vec<RenderObject>) {
    let Some(way) = state.gui_state.world.guide.as_ref().and_then(|g| g.way.as_ref()) else { return };
    let strips = strips(&over_joints(state, &way.line));
    let color = egui::Rgba::from(state.theme.accent()).to_array();
    let gpu = gpu!(state);
    let (mesh, material) = *state.guide_strip.get_or_insert_with(|| {
        (gpu.renderer.add_mesh(Mesh::box_xyz(&gpu.renderer.device, 1.0, 1.0, 1.0)), gpu.renderer.add_material_full(color, 0.0, 0.8, 1.0, STRIP_GLOW))
    });
    gpu.renderer.update_material_full(material, color, 0.0, 0.8, 1.0, STRIP_GLOW); // the theme's colour as it is now
    out.extend(strips.into_iter().map(|(position, rotation, scale)| RenderObject { position, rotation, scale, mesh, material, fade: 0.0 }));
}

/// The next `STRIP_REACH_M` of the way as flat boxes: the middle of each one's underside, its turn and its
/// size. Each reaches half a width past its ends, so the corners join. It ends where a lift takes you off
/// this floor (a climb steeper than any stair).
fn strips(line: &[Vec3]) -> Vec<(Vec3, Quat, Vec3)> {
    let mut left = STRIP_REACH_M;
    let mut out = Vec::new();
    for w in line.windows(2) {
        let along = w[1] - w[0];
        let (flat, whole) = (along.x.hypot(along.z), along.length());
        let len = whole.min(left);
        if len <= 0.0 {
            continue;
        }
        left -= len;
        if along.y.abs() > flat * 2.0 {
            break;
        }
        let middle = w[0] + along * (len / whole * 0.5) + Vec3::Y * (LINE_HEIGHT_M - STRIP_H_M);
        let turn = Quat::from_rotation_y(-along.z.atan2(along.x)) * Quat::from_rotation_z(along.y.atan2(flat));
        out.push((middle, turn, Vec3::new(len + STRIP_W_M, STRIP_H_M, STRIP_W_M)));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE STRIP LIES ALONG THE WAY (BUG-661): along the floor, round a corner, up a stair at the stair's
    /// slope, as far as the lift's shaft, and no farther than its reach; each box's two ends are where its
    /// stretch of the way begins and ends, and the corners join.
    ///
    /// Seen red 2026-12-22 with the turn the other way about: "box 0 runs from [0, 0, 0] to
    /// [3, 0, 4]: [1.5, 0.03, 2] +- [1.4999999, 0, -1.9999999]".
    #[test]
    fn the_strip_lies_along_the_way() {
        let at = |x: f32, y: f32, z: f32| Vec3::new(x, y, z);
        // Across a room, round a corner, up a stair, up a lift, and off down a long street.
        let line = [at(0.0, 0.0, 0.0), at(3.0, 0.0, 4.0), at(3.0, 0.0, 9.0), at(-1.0, 3.0, 9.0), at(-1.0, 21.0, 9.0), at(-1.0, 21.0, 209.0)];
        let boxes = strips(&line);
        assert_eq!(boxes.len(), 3, "a room, a corner, a stair, and there the lift: {boxes:?}");
        for (i, (middle, turn, size)) in boxes.iter().enumerate() {
            let lift = Vec3::Y * (LINE_HEIGHT_M - STRIP_H_M);
            let half = *turn * Vec3::X * ((size.x - STRIP_W_M) * 0.5);
            assert!((*middle - half - lift).distance(line[i]) < 1e-3 && (*middle + half - lift).distance(line[i + 1]) < 1e-3, "box {i} runs from {} to {}: {middle} +- {half}", line[i], line[i + 1]);
            assert!((*turn * Vec3::Z).y.abs() < 1e-4, "box {i} lies flat across the way");
        }
        let street = strips(&[at(0.0, 0.0, 0.0), at(0.0, 0.0, 200.0)]);
        assert_eq!(street.len(), 1);
        assert!((street[0].2.x - STRIP_W_M - STRIP_REACH_M).abs() < 1e-3 && (street[0].0.z - STRIP_REACH_M * 0.5).abs() < 1e-3, "no farther than its reach: {street:?}");
        assert!(strips(&[at(1.0, 0.0, 1.0), at(1.0, 0.0, 1.0)]).is_empty(), "nowhere to go, nothing drawn");
    }
}
