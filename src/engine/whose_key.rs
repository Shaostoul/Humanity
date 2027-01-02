//! The whole keys of people in the shared world (2026-12-26, docs/design/flood-defense.md section 21). The server names whoever
//! comes into view, and lets this person know who they are (docs/design/names-in-the-world.md), by their id and the first letters of
//! their key ([`WhoIs`]), some 60 letters where the whole key is 3,904: with
//! a thousand people in one square the keys alone were 4 MB for each newcomer.
//!
//! This app asks for a whole key (`member_key`, engine/member_rows.rs) when it needs one: of whoever the person faces near
//! by, to hand them something or open their card; of whoever stands in their home, to show out somebody they blocked;
//! of whoever's key begins like a blocked one, to know; and of whoever was blocked without a name, to block them in the chat too. It takes only the key that has the id.

use std::time::{Duration, Instant};

use humanity_core::ecs::components::Transform;

use super::member_rows;
use super::state::EngineState;
use crate::gui::GuiState;
use crate::net::sync::RemotePlayer;

/// How often the people drawn are looked over.
const LOOK_EVERY: Duration = Duration::from_millis(200);

/// Once a frame.
pub(crate) fn frame(state: &mut EngineState) {
    let now = Instant::now();
    if state.gui_state.chat.members.world_looked.is_some_and(|at| now.duration_since(at) < LOOK_EVERY) {
        return;
    }
    state.gui_state.chat.members.world_looked = Some(now);
    let near = super::giving::faced(state);
    look(&mut state.game_world.world, &mut state.gui_state, near);
}

/// Give everybody drawn the key this app has for their id, and ask for those it needs. `faced`: whoever the person faces, near by.
pub(crate) fn look(world: &mut hecs::World, gs: &mut GuiState, faced: Option<hecs::Entity>) {
    let mut wanted = Vec::new();
    {
        let mine = super::home_door::my_home(gs);
        for (e, _, p) in world.query_mut::<(hecs::Entity, &Transform, &mut RemotePlayer)>() {
            let Some(is) = p.is.as_ref().filter(|_| p.person.key.is_none()) else { continue };
            p.person.key = gs.chat.members.whole_key(&is.id).map(str::to_string);
            let at_mine = || mine.is_some_and(|(ship, plot)| ship.off_plot(plot, (p.target_position.x, p.target_position.z)) == 0.0);
            if p.person.key.is_none() && (faced == Some(e) || super::block::looks_blocked(gs, &p.person, p.is.as_ref()) || at_mine()) {
                wanted.push(is.id.clone());
            }
        }
    }
    wanted.iter().for_each(|id| member_rows::ask_key(gs, id));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::engine::block::tests::{app, identity, tidy};
    use crate::engine::block::{block, block_person, hides_player};
    use humanity_core::person::Person;
    use humanity_protocol::did::WhoIs;
    use serde_json::json;

    /// A WHOLE KEY IS ASKED FOR ONLY WHEN IT IS NEEDED: of a thousand people in view, the one the person faces and the one whose key
    /// begins like that of somebody they blocked. That one is not drawn until the key says who it is, and then only the blocked
    /// one stays undrawn. A key that is not the id's is not taken, and one this app has already is never asked for. Of somebody
    /// blocked without a name it is asked for once they let this person know who they are.
    ///
    /// Seen red 2026-12-26 with everybody's key asked for: 1,003 questions and not 3.
    #[test]
    fn a_whole_key_is_asked_for_only_when_it_is_needed() {
        let (seed, me) = identity(149);
        let mut gs = app(&me, &seed, "whose-key");
        let key = |n: usize| format!("{n:08x}").repeat(4);
        let (blocked, alike, faced, friend) = (key(0xb10c), format!("{}ee", key(0xb10c)), key(0xface), key(0xf00d));
        block(&mut gs, &blocked);
        gs.chat.members.learn(&friend);
        let mut world = hecs::World::new();
        let mut stands = |id: usize, key: &str| {
            let p = RemotePlayer { player_id: id as u32, is: Some(WhoIs::of(key)), ..Default::default() };
            world.spawn((Transform::default(), p))
        };
        let crowd: Vec<_> = (1..=1000).map(|n| stands(n, &key(n))).collect();
        let [blocked_e, alike_e, faced_e, friend_e] = [(2001, &blocked), (2002, &alike), (2003, &faced), (2004, &friend)].map(|(n, k)| stands(n, k));
        let eve = Person { who: "c0de-eve".into(), ..Default::default() };
        block_person(&mut gs, &eve);
        world.spawn((Transform::default(), RemotePlayer { player_id: 2005, person: eve, is: Some(WhoIs::of(&key(0xe7e))), ..Default::default() }));
        look(&mut world, &mut gs, Some(faced_e));
        assert_eq!(gs.chat.members.keys_asked.len(), 4, "of a thousand people in view");
        let hidden = |world: &hecs::World, gs: &GuiState, e| hides_player(gs, &world.get::<&RemotePlayer>(e).unwrap());
        assert_eq!([blocked_e, alike_e, faced_e, friend_e, crowd[0]].map(|e| hidden(&world, &gs, e)), [true, true, false, false, false], "before the keys");
        assert_eq!(world.get::<&RemotePlayer>(friend_e).unwrap().person.key.as_ref(), Some(&friend), "known already");

        let says = |gs: &mut GuiState, of: &str, key: &str| member_rows::on_key(gs, &json!({ "type": "member_key", "id": WhoIs::of(of).id, "public_key": key }));
        says(&mut gs, &alike, &alike);
        says(&mut gs, &blocked, &blocked);
        says(&mut gs, &faced, &friend);
        look(&mut world, &mut gs, Some(faced_e));
        assert_eq!([blocked_e, alike_e].map(|e| hidden(&world, &gs, e)), [true, false], "the keys say who is who");
        assert!(world.get::<&RemotePlayer>(faced_e).unwrap().person.key.is_none(), "a key that is not the id's is not taken");
        tidy(&gs);
    }
}
