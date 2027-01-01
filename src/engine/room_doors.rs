//! SHUTTING A ROOM'S DOOR (the operator's doors plan, 2026-12-29: "Rooms in a home: wooden, hinged, by hand, stays as left"). A hand
//! opens it as you walk up (doors.rs), and it stands open until somebody looks at it and presses E: the words at the
//! crosshair, and the press. Which kinds of door stay is a row of data/blueprints/opening_styles.ron (`stays`).

use glam::{Quat, Vec3};
use humanity_core::i18n::t;
use humanity_ship::door_panels::PanelPlacement;
use humanity_systems::door_anim::{style_hand, Swing};

use crate::engine::state::EngineState;

/// How near its leaf somebody stands to shut it, metres.
const REACH_M: f32 = 2.0;
/// And how squarely they look at it: the cosine of about 35 degrees.
const FACING: f32 = 0.82;

/// The open door of `doors` that a person at `eye` looks at (`looks`) and may shut: one that stays as it was left, not already going
/// to. `swings` go with the doors, as the engine keeps them.
fn door_to_shut(doors: &[(PanelPlacement, f32)], swings: &[Swing], eye: Vec3, looks: Vec3) -> Option<usize> {
    let off = |i: usize, p: &PanelPlacement, open: f32| {
        let side = swings.get(i).map_or(1.0, |s| s.side);
        let leaf = p.hinge + Quat::from_rotation_y(open * side * std::f32::consts::FRAC_PI_2) * (p.center - p.hinge);
        // The height of its leaf a person looks at, whether up or down.
        leaf + Vec3::Y * (eye.y - leaf.y).clamp(0.3, p.size.y - 0.3) - eye
    };
    let stays = |p: &PanelPlacement| !p.is_window && !p.others_only && style_hand(&p.style).is_some_and(|h| h.stays);
    let open = doors.iter().enumerate().filter(|(i, (p, open))| *open > 0.5 && stays(p) && !swings.get(*i).is_some_and(|s| s.shut));
    open.map(|(i, (p, open))| (i, off(i, p, *open)))
        .filter(|(_, d)| d.length() < REACH_M && d.normalize_or_zero().dot(looks) > FACING)
        .min_by(|a, b| a.1.length().total_cmp(&b.1.length()))
        .map(|(i, _)| i)
}

/// Once a frame: the door before the player that E shuts, and its words, when E is not already somebody else's.
pub(crate) fn frame(state: &mut EngineState) {
    let free = !crate::engine::home_door::e_is_taken(state) && crate::engine::home_plot::aboard(state);
    let door = free.then(|| door_to_shut(&state.door_panels, &state.door_swing, state.camera.position, state.camera.forward())).flatten();
    let homes = &mut state.gui_state.homes;
    homes.door_to_shut = door;
    homes.door_to_shut_prompt = if door.is_some() { t("hud.door_close").to_string() } else { String::new() };
}

/// The E press at it (the E chain in frame_keys.rs). False when there is none, so the chain carries on.
pub(crate) fn activate(state: &mut EngineState) -> bool {
    let Some(door) = state.gui_state.homes.door_to_shut.take() else { return false };
    state.gui_state.homes.door_to_shut_prompt.clear();
    let Some(swing) = state.door_swing.get_mut(door) else { return false };
    swing.shut = true;
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::door_panels::panel_placements;
    use humanity_ship::ship_structure::HomeDesign;

    /// THE TOWER HOUSE'S BEDROOM DOOR, left open, is shut by whoever stands before its leaf and looks at it, from either side; not
    /// by somebody who looks past it, stands farther off, or already shut it, and never is a front door, which falls shut of itself.
    #[test]
    fn a_door_left_open_is_shut_by_who_looks_at_it() {
        let body = HomeDesign::built_in("homestead_tower").expect("the tower house").body;
        let mut doors: Vec<(PanelPlacement, f32)> = panel_placements(&body).into_iter().map(|p| (p, 1.0)).collect();
        let swings = vec![Swing::default(); doors.len()];
        let stays: Vec<usize> = doors.iter().enumerate().filter(|(_, (p, _))| p.style == "room").map(|(i, _)| i).collect();
        assert!(stays.len() >= 2, "{} doors of rooms in the tower house", stays.len());
        for &i in &stays {
            let p = doors[i].0.clone();
            let leaf = p.hinge + Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * (p.center - p.hinge);
            let out = p.rotation * Vec3::X;
            for way in [out, -out] {
                let eye = leaf + way * 1.2 + Vec3::Y * 1.65;
                let found = |doors: &[(PanelPlacement, f32)], swings: &[Swing], eye: Vec3, looks: Vec3| door_to_shut(doors, swings, eye, looks);
                assert_eq!(found(&doors, &swings, eye, -way), Some(i), "{i} from {eye}");
                assert_eq!(found(&doors, &swings, eye, way), None, "with their back to it");
                assert_eq!(found(&doors, &swings, eye + way * 1.5, -way).filter(|d| *d == i), None, "from farther off");
                let mut shut = swings.clone();
                shut[i].shut = true;
                assert_eq!(found(&doors, &shut, eye, -way), None, "it is going to");
            }
            let open = std::mem::replace(&mut doors[i].1, 0.0);
            assert_eq!(door_to_shut(&doors, &swings, leaf + out * 1.2 + Vec3::Y * 1.65, -out).filter(|d| *d == i), None, "a shut one");
            doors[i].1 = open;
        }
        let front = doors.iter().position(|(p, _)| p.style == "swing" && !p.is_window).expect("its front door");
        let p = &doors[front].0;
        let leaf = p.hinge + Quat::from_rotation_y(std::f32::consts::FRAC_PI_2) * (p.center - p.hinge);
        let out = p.rotation * Vec3::X;
        assert_eq!(door_to_shut(&doors, &swings, leaf + out * 1.2 + Vec3::Y * 1.65, -out), None);
    }
}
