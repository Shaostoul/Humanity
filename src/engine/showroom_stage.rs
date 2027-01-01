//! THE CHARACTERS SCREEN'S STAGE (2026-12-28, the operator: "It's kinda hard to see my character", "I can't really
//! zoom in further than this making looking at the face difficult"): lamps of its own round the figure, and a camera that
//! comes up to the face. The numbers are data/showroom/stage.ron's (`humanity_core::showroom::Stage`), read each time
//! the screen opens.
//!
//! THE FIGURE STANDS WHERE THE CAMERA LOOKS (2026-12-31, the operator: "The character selector isn't pointing at my
//! character"). The stage is where your own eye was when the screen opened, less your height, in the picture's own
//! numbers (render space), worked out every frame and kept nowhere. It used to be a place of the home's, in ship metres:
//! a server that put your home away took the figure 1,500 m off the ship, and the camera showed the hull there.
//!
//! NOTHING LIES OVER IT: while the screen is open the scene is this stage alone (`draw`), whatever else a frame listed.
//! What is drawn from no list is left out where it is made: the home's lamps and the rooms' light (`RoomGi::on_stage`),
//! the ship's sunline (frame_sky_light.rs), its leaves, hull and armor (big_leaves.rs), the dust in the air (air.rs), the lawns (plot_copies.rs), the far gardens' pictures (frame_world_passes.rs), the grass beside the
//! streets (marks.rs), the fountains and every other effect (effects.rs), and the line round what you look at (looks.rs).

use glam::{Quat, Vec3};
use humanity_core::showroom::Stage;

use crate::engine::animation::body_rotation;
use crate::engine::frame_vars::FrameVars;
use crate::engine::state::EngineState;
use crate::renderer::camera::{Camera, CameraMode};
use crate::renderer::light::RoomLight;
use crate::renderer::RenderObject;

/// How high the stand is, metres (`world_load::place_avatar`).
pub(crate) const STAND_M: f32 = 0.15;
/// How far across the ball is that a planet's backdrop stands the figure on, metres (world_load.rs).
pub(crate) const BALL_RADIUS_M: f32 = 30.0;

/// The Characters screen opens: its numbers are read, and the camera stands where it starts.
pub(crate) fn open(state: &mut EngineState) {
    let stage = Stage::read(&state.data_dir);
    state.camera.orbit_distance = stage.opens_m;
    (state.camera.orbit_distance_min, state.camera.orbit_distance_max) = (stage.nearest_m, stage.farthest_m);
    state.camera.showroom_raise = 0.0;
    // In front of the figure, a little to one side: opened from inside the world, the camera kept the way you were
    // looking there, and you saw yourself from the side or from behind (2027-01-01).
    let (_, up) = floor(&state.camera, 0.0);
    let front = body_rotation(up, stage.opens_round.to_radians()) * Vec3::Z;
    (state.camera.yaw, state.camera.pitch) = state.camera.angles_along(-front);
    state.showroom_stage = Some(stage);
    look(state);
}

/// The Characters screen closes, whichever way: you stand where you stood, or where a server put you meanwhile, and look
/// the way you looked.
pub(crate) fn close(state: &mut EngineState) {
    state.gui_state.build.showroom_active = false;
    state.gui_state.build.showroom_confirm = false;
    state.controller.showroom_lock = false;
    state.camera.switch_mode(CameraMode::FirstPerson);
    (state.camera.yaw, state.camera.pitch) = state.showroom_return_look;
    state.put_eye(state.showroom_return_pos);
}

/// Every frame the screen is open: the camera looks at the figure, higher up the nearer it comes, and as much higher or
/// lower as the right mouse button was dragged.
pub(crate) fn look(state: &mut EngineState) {
    let Some(stage) = state.showroom_stage.as_ref().filter(|_| state.gui_state.build.showroom_active) else { return };
    let tall = state.gui_state.player.characters.my_height_m.unwrap_or(1.7 * state.gui_state.player.appearance.height_scale);
    let (at, raise) = looks_at(stage, tall, state.camera.orbit_distance, state.camera.showroom_raise);
    state.camera.showroom_raise = raise;
    let (top, up) = stand(state);
    state.camera.orbit_target = top + up * at;
}

/// Which way the figure stands, radians to its left of facing you: it turns round once when asked to, so that one sees hair and loose
/// clothes swing (the operator, 2026-12-28: "Is there a preview", and a way to try out how they move).
pub(crate) fn facing(state: &EngineState) -> f32 {
    let turned = state.gui_state.build.showroom_turned.map(|t| t.elapsed().as_secs_f32());
    state.showroom_stage.as_ref().zip(turned).map_or(0.0, |(stage, s)| stage.turned(s))
}

/// How high the camera looks, metres over the stand, never off the figure; and what of the drag that leaves.
fn looks_at(stage: &Stage, tall: f32, away: f32, raise: f32) -> (f32, f32) {
    let own = stage.looks_at(tall, away);
    let at = (own + raise).clamp(0.0, tall);
    (at, at - own)
}

/// The stage's floor under an eye `eye_m` high at the camera's own place, and which way is up there (a planet's ground has
/// its own). The camera's place is where you stood when the screen opened: the screen turns the camera round the figure and
/// leaves that alone, and whatever moves you meanwhile (a server's welcome) is told to `showroom_return_pos`.
fn floor(camera: &Camera, eye_m: f32) -> (Vec3, Vec3) {
    let up = if camera.surface_mode { camera.surface_up } else { Vec3::Y };
    (camera.position - up * eye_m, up)
}

/// The stand's top, where the figure's feet are, in render space, and which way is up there.
pub(crate) fn stand(state: &EngineState) -> (Vec3, Vec3) {
    let (at, up) = floor(&state.camera, state.controller.eye_height());
    (at + up * STAND_M, up)
}

/// The frame's scene while the screen is open, in place of everything the stages before this one listed: the figure on its
/// stand, and the ground of the backdrop chosen.
pub(crate) fn draw(state: &mut EngineState, f: &mut FrameVars) {
    for list in [&mut f.all_objects, &mut f.transparent_objects, &mut f.overlay_objects, &mut f.planet_ghost] {
        list.clear();
    }
    f.ring_lines.clear();
    (f.ship_solids, f.ship_glass) = (0..0, 0..0);
    if !crate::engine::world_prep::drawn(state) {
        return;
    }
    let (solid, clear, over) = (&mut f.all_objects, &mut f.transparent_objects, &mut f.overlay_objects);
    crate::engine::animation::draw_people(state, solid, &mut f.people_render_space, clear, over, true, state.clock.dt);
    let (at, up) = floor(&state.camera, state.controller.eye_height());
    let turn = body_rotation(up, 0.0);
    let mut put = |(mesh, material): (usize, usize), from_floor: Vec3| {
        f.all_objects.push(RenderObject { fade: 0.0, position: at + turn * from_floor, rotation: turn, scale: Vec3::ONE, mesh, material });
    };
    for &(mesh, material, from_floor) in &state.avatar_objects {
        put((mesh, material), from_floor);
    }
    // The ground round the stand: a ball for a backdrop that is a planet, whose top you stand on, else a disc.
    let ball = state.showroom_backdrops.get(state.gui_state.build.showroom_backdrop).is_some_and(|b| b.sphere);
    if let Some((disc, material)) = state.showroom_ground {
        match state.showroom_body.filter(|_| ball) {
            Some(mesh) => put((mesh, material), -Vec3::Y * BALL_RADIUS_M),
            None if !ball => put((disc, material), Vec3::ZERO),
            None => {}
        }
    }
}

/// The stage's lamps this frame, which are all there are while the screen is open.
pub(crate) fn lamps(state: &EngineState) -> Vec<RoomLight> {
    state.showroom_stage.as_ref().map(|s| round_the_figure(s, stand(state), state.camera.effective_position())).unwrap_or_default()
}

/// The lamps of `stage` round a figure on `stand` (its place and its up), seen from `eye`.
fn round_the_figure(stage: &Stage, (stand, up): (Vec3, Vec3), eye: Vec3) -> Vec<RoomLight> {
    let to_eye = (eye - stand).reject_from_normalized(up).try_normalize().unwrap_or_else(|| up.any_orthonormal_vector());
    let lamp = |l: &humanity_core::showroom::StageLamp| {
        let at = stand + Quat::from_axis_angle(up, -l.round.to_radians()) * to_eye * l.away + up * l.up;
        RoomLight::lamp(at, [l.colour.0, l.colour.1, l.colour.2], l.lumens, stage.reach_m)
    };
    stage.lamps.iter().map(lamp).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shipped() -> Stage {
        Stage::read(&std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data"))
    }

    /// "TURN ROUND" IS ONE WHOLE TURN, gently: slow at its two ends, quick enough in the middle for the turning steps and for hair to
    /// swing (over 2.5 radians a second), always the same way, and at its end the figure looks at you as before.
    #[test]
    fn it_turns_round_once() {
        let stage = shipped();
        let at: Vec<f32> = (0..=(stage.turns_s * 60.0) as i32 + 30).map(|i| stage.turned(i as f32 / 60.0)).collect();
        let round = &at[..(stage.turns_s * 60.0) as usize];
        let fast = round.windows(2).map(|w| (w[1] - w[0]) * 60.0).collect::<Vec<_>>();
        assert!(fast.iter().all(|v| *v >= 0.0) && fast[0] < 0.2 && fast[fast.len() - 1] < 0.2, "{fast:?}");
        assert!(fast.iter().copied().fold(0.0, f32::max) > 2.5 && round[round.len() - 1] > 6.27, "{round:?}");
        assert!(at[0] == 0.0 && at[at.len() - 1] == 0.0);
    }

    /// THE SIDE YOU LOOK AT IS THE LIT ONE: from whichever side, the figure's face toward the camera has at least 150 lux,
    /// a well lit room's, and more than its back has.
    ///
    /// Seen red 2026-12-28 with the lamps standing still, as if always seen from the front: "from 90 degrees: 72 lux in front, 106 behind".
    #[test]
    fn the_side_you_look_at_is_well_lit() {
        let (stage, stand) = (shipped(), Vec3::new(12.0, 3.0, -7.0));
        for degrees in [0.0_f32, 90.0, 180.0, 270.0] {
            let out = Quat::from_rotation_y(degrees.to_radians()) * Vec3::Z;
            let lamps = round_the_figure(&stage, (stand, Vec3::Y), stand + out * 3.0 + Vec3::Y);
            let lux = |way: Vec3| {
                let skin = stand + Vec3::Y * 1.5 + way * 0.1;
                let one = |l: &RoomLight| {
                    let to = l.pos - skin;
                    let candela = l.intensity * crate::renderer::light::LUX_PER_UNIT * crate::renderer::light::luminance(l.color);
                    candela * way.dot(to.normalize()).max(0.0) / to.length_squared()
                };
                lamps.iter().map(one).sum::<f32>()
            };
            let (front, back) = (lux(out), lux(-out));
            assert!(front >= 150.0 && front > back, "from {degrees} degrees: {front:.0} lux in front, {back:.0} behind");
        }
    }

    /// YOU SEE YOUR CHARACTER'S FACE, whichever way you were looking when the screen opened, and look that way again when it
    /// closes (2027-01-01: opened from inside the world, the picker and Edit look showed the person's side).
    #[test]
    fn the_screen_opens_on_the_figures_front() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut s = crate::engine::sim_verbs::Session::boot(&data).expect("the homestead entered with no GPU");
        let state = &mut s.state;
        for looking in [(0.0, 0.0), (1.6, 0.3), (-2.9, -0.8)] {
            (state.camera.yaw, state.camera.pitch) = looking;
            crate::native_app::open_showroom(state, 1);
            let me = &crate::engine::animation::gather(state, true)[0];
            let front = body_rotation(me.up, me.facing) * Vec3::Z;
            let to_the_face = state.camera.forward().dot(-front);
            assert!(to_the_face > 0.9, "looking {looking:?} in the world, the camera is {:.0} degrees off the figure's front", to_the_face.acos().to_degrees());
            close(state);
            assert_eq!((state.camera.yaw, state.camera.pitch), looking, "closed, you look the way you looked");
        }
    }

    /// THE FIGURE STANDS WHERE THE CAMERA LOOKS, WHATEVER THE SERVER SAYS (2026-12-31, the operator's picture of the ship's hull
    /// where their character should have been): in your own home, after a welcome that puts that home away and stands you in
    /// the town, and on ground whose up is another. And nothing else is in the scene with it.
    #[test]
    fn the_figure_stands_where_the_camera_looks() {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut s = crate::engine::sim_verbs::Session::boot(&data).expect("the homestead entered with no GPU");
        let state = &mut s.state;
        crate::native_app::open_showroom(state, 0);
        let on_camera = |state: &mut EngineState, when: &str| {
            look(state);
            let people = crate::engine::animation::gather(state, true);
            let (feet, up, looks_at) = (people[0].feet, people[0].up, state.camera.orbit_target);
            let over = (looks_at - feet).dot(up);
            let beside = (looks_at - feet - up * over).length();
            assert!(people.len() == 1 && beside < 0.01 && (0.0..2.0).contains(&over), "{when}: the figure's feet are at {feet}, and the camera looks at {looks_at}");
        };
        on_camera(state, "in your own home");

        // Put away before the welcome, which would draw the ship again and needs a graphics card for it.
        let ship = state.gui_state.build.ship_structure.as_ref().expect("the world ship");
        let (hash, away) = (ship.ship_hash(), ship.put_home_away().expect("the home can be put away"));
        state.gui_state.build.ship_structure = Some(away);
        (state.game_joined, state.gui_state.world_people.copresence_solo) = (true, false);
        let welcome = serde_json::json!({ "type": "game_welcome", "player_id": 1, "ship": { "hash": hash }, "home_plot": null });
        state.gui_state.note_world_frame(true);
        (state.gui_state.shell.pending_notices, state.gui_state.chat.held_world_notices) = Default::default();
        assert!(crate::engine::home_plot::apply_welcome_home(state, &welcome), "the welcome is taken");
        assert!(state.gui_state.build.ship_structure.as_ref().is_some_and(|s| s.home_is_away()), "and the home stays away");
        // What it says waits for the world: the server's card says it here, and a notice would lie over the columns (BUG-NEW-25).
        let gui = &state.gui_state;
        assert!(gui.shell.pending_notices.is_empty() && !gui.chat.held_world_notices.is_empty(), "{:?} said, {:?} held", gui.shell.pending_notices, gui.chat.held_world_notices);
        on_camera(state, "a guest, whose home is put away");

        let mut f = FrameVars::new(std::time::Instant::now());
        f.showroom = true;
        let thing = RenderObject { fade: 0.0, position: state.camera.orbit_target, rotation: Quat::IDENTITY, scale: Vec3::ONE, mesh: 0, material: 0 };
        for list in [&mut f.all_objects, &mut f.transparent_objects, &mut f.overlay_objects, &mut f.planet_ghost] {
            list.push(thing.clone());
        }
        crate::engine::frame_floor::run(state, &mut f);
        let left = [&f.all_objects, &f.transparent_objects, &f.overlay_objects, &f.planet_ghost].map(|l| l.len());
        assert_eq!(left, [0; 4], "what other stages listed is not drawn over the figure");

        state.camera.set_surface_up(Vec3::new(0.6, 0.8, 0.0));
        on_camera(state, "on a planet's ground");
    }

    /// THE WHEEL GOES UP TO THE FACE: from where the screen opens the whole figure is in the picture, at the nearest the
    /// camera looks at the face from less than half a metre, and a drag cannot take it off the figure.
    ///
    /// Seen red 2026-12-28 with the numbers before it (nearest 1.5 m, looking at the belly): "as near as 1.5 m".
    #[test]
    fn the_camera_comes_up_to_the_face() {
        let stage = shipped();
        let tall = 1.6;
        assert!(stage.nearest_m <= 0.5, "as near as {} m", stage.nearest_m);
        let (far, _) = looks_at(&stage, tall, stage.opens_m, 0.0);
        assert!((0.7..0.95).contains(&far), "{far} m up from where it opens");
        let (near, _) = looks_at(&stage, tall, stage.nearest_m, 0.0);
        assert!((tall - 0.2..tall).contains(&near), "{near} m up at the nearest");
        assert_eq!(looks_at(&stage, tall, stage.nearest_m, -9.0), (0.0, -near), "dragged down: the shoes, and no farther");
        assert_eq!(looks_at(&stage, tall, stage.nearest_m, 9.0).0, tall, "dragged up: the top of the head");
    }
}
