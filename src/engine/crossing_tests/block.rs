//! From engine/block.rs's tests (the GUI's blocking): a blocked player has no figure, name or
//! place in the HUD's list, read through the engine's routing of the relay's frames (`net_route`).

use crate::engine::block::tests::{app, identity, tidy};
use crate::engine::block::*;
use humanity_core::person::Person;

/// IN THE GAME (section 4.5, "Game figure and name"): the relay's entry for a player says who they are, as far as we may
/// know it, and someone we blocked, by their key or by the relay's code for them, has no name over them and no figure drawn
/// (both places read `hides_player`); anyone else is drawn, named or not. Seen red 2026-10-10 two ways: `hides_player` answering false, "no name over the
/// blocked player"; and the figure pass in lib.rs without its check, "the figure pass asks it".
/// 10m R9, the HUD's co-presence list too: seen red 2026-10-10 with `copresence_names`
/// ignoring `hidden`, "the blocked player is not in the HUD's list" (Cy listed); and with
/// lib.rs handing it `&|_| false`, the count assertion (left 2, right 3).
#[test]
fn a_blocked_players_figure_and_name_are_not_drawn() {
    use crate::net::protocol::NetMessage;
    let (seed, me) = identity(148);
    let mut gs = app(&me, &seed, "block-game");
    block(&mut gs, "cy");
    let nameless = |who: &str| Person { who: who.into(), ..Default::default() };
    block_person(&mut gs, &nameless("c0de-eve"));

    let entry = serde_json::json!({ "entity_id": 7, "entity_type": "player", "position": [1.0, 1.7, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "components": { "who": "c0de-cy", "name": "Cy", "key": "cy" } });
    let people: Vec<Person> = crate::engine::net_route::snapshot_entry_messages(&entry, None)
        .into_iter()
        .filter_map(|m| match m { NetMessage::PlayerJoined { person, .. } => Some(person), _ => None })
        .collect();
    let named = |who: &str, name: &str, key: &str| Person { who: who.into(), name: Some(name.into()), key: Some(key.into()) };
    assert_eq!(people, [named("c0de-cy", "Cy", "cy")], "a snapshot entry's person reaches the player record");

    let mut world = hecs::World::new();
    for (id, person) in [(7u32, named("c0de-cy", "Cy", "cy")), (8, named("c0de-dee", "Dee", "dee")), (9, nameless("c0de-9")), (10, nameless("c0de-eve"))] {
        let at = glam::Vec3::new(id as f32, 1.7, 0.0);
        world.spawn((
            humanity_core::ecs::components::Transform { position: at, rotation: glam::Quat::IDENTITY, scale: glam::Vec3::ONE },
            crate::net::sync::RemotePlayer {
                player_id: id,
                person,
                look: None,
                last_position: at,
                target_position: at,
                last_rotation: glam::Quat::IDENTITY,
                target_rotation: glam::Quat::IDENTITY,
                velocity: glam::Vec3::ZERO,
                interpolation_t: 1.0,
                last_update_time: 0.0,
                posture: Default::default(),
                doing: Default::default(),
            },
        ));
    }
    let labels = crate::engine::net_route::nameplate_labels(&world, crate::engine::state::HomeFrame::at(glam::Vec3::ZERO), &|p| hides_player(&gs, p));
    let names: Vec<String> = labels.into_iter().map(|l| l.name).collect();
    assert_eq!(names, ["Dee"], "no name over the blocked players, and nothing over somebody whose name we may not know");

    // 10m R9: nor in the HUD's "N here: ..." list, which counts every other player.
    let here = crate::engine::net_route::copresence_names(&world, &|p| hides_player(&gs, p));
    assert_eq!(here, (vec!["Dee".to_string()], 1), "the blocked players are not in the HUD's list, and one more is there");

    let lib = humanity_terrain::planet_chunks::frame_loop_source();
    assert_eq!(
        lib.matches("crate::engine::block::hides_player(&state.gui_state").count(),
        3,
        "the figure pass asks it, and so do the nameplates and the HUD's co-presence list"
    );
    tidy(&gs);
}
