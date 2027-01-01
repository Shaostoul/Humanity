//! Who is in view of whom, and so who is sent what (increment 4 of
//! docs/design/ship-homes-and-logistics.md, section 5.10: "Deliver game events by zone, or to the
//! people involved, not to every socket").
//!
//! Until this increment every position update, every crew member's move and every line of crew
//! chatter went to EVERY socket on the server, chat-only ones included: about 45 KB/s per socket
//! at 12 players from positions alone (docs/design/shared-building.md section 5). Now a mover's
//! news goes only to the players in the shared world who have it IN VIEW: within
//! `in_view_m` (data/ship/shared_world.ron `delivery`), and out of view again past
//! `out_of_view_m`, the gap keeping someone walking along the edge from flickering.
//!
//! WHY BY DISTANCE AND NOT BY ROOM. The design says "by zone". The relay's rooms are the ship's
//! zones and the labelled volumes in them (ship_world.rs), but a room is not a line of sight: the
//! walker in its corridor is seen from the Commons through the open door (the co-presence rig's
//! meeting judges exactly that, `meet_walker_through_its_corridor`), and a person across First
//! Street's glass lid would vanish at the zone's edge. A distance with a gap is what "nearby"
//! means for both. On the first test ship every
//! place was within 210 m of every other, so with the shipped 250 m everyone aboard saw everyone,
//! and what changed was that nothing went to sockets that are not in the shared world. Since the
//! twelve plots along First Street (2026-10-04) the street runs 1.1 km: neighbours, 99 m apart,
//! see each other, and the households at its far end are out of view of the Commons until they
//! walk up it (`on_the_shipped_ship_neighbours_see_each_other_and_the_far_end_is_out_of_view`).
//!
//! WHO WORKS IT OUT (2026-12-26). The crowd's beats, for each person anew thirty times a second and apart from the world's
//! lock (crowd/beat.rs): who came into their view is sent to them whole (`game_in_view`, as a welcome lists the nearest), because
//! nothing about them reached that person while they were away; whoever goes out of view is taken off their screen
//! (`game_out_of_view`), or would stand frozen where they were last seen. Until then every step looked at everybody in the
//! world, under the one lock (docs/design/flood-defense.md section 21).
//!
//! WHAT A SLOW LINE MISSES (2026-12-24, docs/design/flood-defense.md section 20). A connection that falls too far behind
//! skips messages. The app then names whom it draws (`game_view_again`) and is sent only what is not so
//! (crowd/walker.rs `draws`), never the whole view again: with 4 KB of key a person that is the last thing a slow line needs.
//!
//! What is here: what anybody is told of somebody else, a welcome's list of the world, and the way of a game message to the
//! people it is for.

use super::game_state::{EntitySnapshot, GameEntity, GameWorld};
use crate::relay::crowd::walker::Card;
use crate::relay::crowd::{frame, Crew};
use crate::relay::flood::{key_id, KeyId};
use crate::relay::relay::{RelayMessage, RelayState};
use axum::extract::ws::Message;
use glam::Vec3;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::Duration;

/// Nobody is told again more often: whoever says they draw nobody is sent everybody in their view.
const AGAIN_AFTER: Duration = Duration::from_secs(4);
/// So many of the people and crew in view a welcome lists, the nearest; the next beat brings the others.
const TO_WELCOME: usize = 64;
/// The most numbers read of one `game_view_again`.
const DRAWN_MOST: usize = 4_000;


/// True for a crew member (an entity with a chore loop, game_state.rs `populate_ship_entities`).
fn is_crew(e: &super::game_state::GameEntity) -> bool {
    e.components.get("chore_agent").is_some()
}

/// What anyone else is told of entity `e`'s components (a welcome, `game_in_view`, an AI's
/// `game_query_entity` or `game_interact`): all of them, except where a player lives. A player's
/// entity carries their plot (`home_plot`: id, origin and size, set on every join by
/// ship_world.rs `set_home_plot`, and the plot their explore quest names) for the relay's own
/// rules; nobody else is told it (the design, section 5.10: "No endpoint lists who lives
/// where"; the review of increment 4, P7). Nothing in the game reads another player's plot: a
/// neighbour's home is drawn from the ship file's plots (crates/humanity-ship/src/neighbours.rs).
///
/// And of another PLAYER, only what draws them and, to whoever may know it, who they are (2026-10-10, 2026-12-25;
/// names_shown.rs `player_told`): their name and their short id, by which whoever needs the whole key asks for it (`member_key`). Their
/// health, stamina, inventory, experience, reputation and quests are their own business, and
/// the game reads none of it for anyone else (engine/net_route.rs `snapshot_entry_messages`).
/// A crew member or a thing keeps its components, less
/// any `home_plot`: talking to the crew and using the ship's stores read them.
pub fn components_told(world: &GameWorld, viewer: &str, e: &super::game_state::GameEntity) -> serde_json::Value {
    if e.entity_type == "player" {
        return world.player_told(viewer, e);
    }
    anybody_told(e)
}

/// The same of a crew member or a thing, which is for everybody.
fn anybody_told(e: &GameEntity) -> serde_json::Value {
    let mut c = e.components.clone();
    if let Some(o) = c.as_object_mut() {
        o.remove("home_plot");
        if let Some(q) = o.get_mut("current_quest").and_then(|q| q.as_object_mut()) {
            q.remove("home_plot");
        }
    }
    c
}

impl GameEntity {
    /// What the crowd's beats read of this one. Of a player, more than everybody is told: names_shown.rs `person_seen` says
    /// what of it a viewer is.
    fn card(&self) -> Arc<Card> {
        let of_player = || ["name", "is", "visitor", "appearance"].iter().filter_map(|k| Some((k.to_string(), self.components.get(*k)?.clone()))).collect();
        let components = if self.entity_type == "player" { serde_json::Value::Object(of_player()) } else { anybody_told(self) };
        Arc::new(Card { kind: self.entity_type.clone(), components })
    }
}

impl GameWorld {
    /// The people and crew that `viewer`'s welcome lists: the nearest of those near enough to come into view, and whoever they
    /// saw already and is not out of it, since no beat brings those. The others come with the next beat, thirty times a second,
    /// in messages that are made once for all who see them. A welcome with everybody in it was 740 KB each in a crowd of 2,000,
    /// made while the world stood still, and every connection kept room for it as long as it lasted (2026-12-26).
    pub fn movers_to_welcome(&self, viewer: u64) -> Vec<u64> {
        let (Some(me), rules) = (self.entities.get(&viewer), &self.rules.delivery) else { return Vec::new() };
        let saw: HashSet<u64> = self.walkers.get(&viewer).map(|w| w.sees().into_iter().collect()).unwrap_or_default();
        let at = Vec3::from(me.position);
        let crew = self.entities.things().iter().filter(|(_, e)| is_crew(e));
        let movers = self.entities.people().iter().filter(|(id, _)| **id != viewer).chain(crew);
        let away = |e: &GameEntity| humanity_core::round_the_ring::apart(at, Vec3::from(e.position), self.round_m).length();
        let (mut near, further): (Vec<(f32, u64)>, Vec<_>) = movers.map(|(id, e)| (away(e), *id)).partition(|(away, _)| *away <= rules.in_view_m);
        near.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
        near.truncate(TO_WELCOME);
        near.into_iter().chain(further.into_iter().filter(|(away, id)| *away <= rules.out_of_view_m && saw.contains(id))).map(|(_, id)| id).collect()
    }

    /// The welcome's world snapshot for player `viewer`: every entity but the movers (players and
    /// crew) that are not among `movers`; themselves always, with their own plot, and every other
    /// player without theirs (`components_told`).
    pub fn snapshot_for(&self, viewer: u64, movers: &[u64]) -> Vec<EntitySnapshot> {
        let movers: HashSet<u64> = movers.iter().copied().collect();
        let key = self.entities.get(&viewer).and_then(|e| e.owner.as_deref()).unwrap_or_default();
        let told = |(id, e): (&u64, &GameEntity)| EntitySnapshot {
            entity_id: *id,
            entity_type: e.entity_type.clone(),
            position: e.position,
            rotation: e.rotation,
            owner: e.owner.clone(),
            components: if *id == viewer { e.components.clone() } else { components_told(self, key, e) },
        };
        // (The crew are things too: only those of them near enough.)
        let things = self.entities.things().iter().filter(|(id, e)| !is_crew(e) || movers.contains(*id));
        let people = movers.iter().copied().chain([viewer]).collect::<HashSet<u64>>();
        let people = people.iter().filter_map(|id| self.entities.people().get_key_value(id));
        things.chain(people).map(told).collect()
    }

    /// What others are shown of player `id` from now on: their name or their look changed.
    pub fn shown_now(&self, id: u64) {
        if let (Some(w), Some(e)) = (self.walkers.get(&id), self.entities.get(&id)) {
            w.now().card = e.card();
        }
    }

    /// Where the crew are now, and what they do, as the crowd's beats read it.
    pub fn crew(&self) -> Vec<Crew> {
        let one = |(id, e): (&u64, &GameEntity)| Crew { id: *id, at: e.position, rotation: e.rotation, card: e.card() };
        let mut crew: Vec<Crew> = self.entities.things().iter().filter(|(_, e)| is_crew(e)).map(one).collect();
        crew.sort_unstable_by_key(|c| c.id);
        crew
    }

    /// What the crew's chore events of one tick say to the players who have that crew member in view (`game_npc_update`). A step
    /// on the way is no news: where they walk to and how fast went out when they set off, and is in what a player they come
    /// near is sent (until 2026-12-23 every half second was a message of 300 bytes to everybody near, 1.5 KB a
    /// second each).
    pub fn crew_news(&self, events: Vec<super::game_state::NpcChoreEvent>) {
        for ev in events.into_iter().filter(|ev| !ev.on_the_way) {
            let mut payload = serde_json::json!({
                "type": "game_npc_update",
                "entity_id": ev.entity_id,
                "name": ev.name,
                "position": ev.position,
                "chore_id": ev.chore_id,
                "chore_label": ev.chore_label,
                "chore_state": ev.chore_state,
                "room_id": ev.room_id,
            });
            if let Some(to) = ev.to {
                (payload["to"], payload["speed"]) = (serde_json::json!(to), serde_json::json!(super::game_state::CHORE_WALK_SPEED));
            }
            self.crowd.tell(ev.entity_id, &payload);
        }
    }
}

/// `game_view_again {drawn}`: `who`'s connection missed messages, and these are the people and crew they draw. The next beat
/// sends them what is not so, and their next check names the building pieces they should hold (shared_build.rs `send_checks`).
pub fn view_again(state: &RelayState, who: &KeyId, asked: &serde_json::Value) {
    let (Some(drawn), Some(w)) = (asked["drawn"].as_array(), state.game_world.crowd.walker(who)) else { return };
    w.now().missed = true;
    w.draws(drawn.iter().take(DRAWN_MOST).filter_map(|id| id.as_u64()), AGAIN_AFTER);
}

/// Send one game message to the players named (the relay's send loop delivers it to their sockets
/// only, relay.rs `RelayMessage::GameTo`). Nothing goes out to no one.
pub fn send_to(state: &RelayState, to: HashSet<String>, msg: &serde_json::Value) {
    if to.is_empty() {
        return;
    }
    let _ = state.broadcast_tx.send(RelayMessage::GameTo { to: Arc::new(to), message: format!("__game__:{msg}") });
}

/// Send each message to the players named with it, in this order: each finds one in their mailbox (post.rs), with all of theirs in
/// it (docs/design/flood-defense.md section 14).
pub fn send_all(state: &RelayState, msgs: Vec<(HashSet<String>, serde_json::Value)>) {
    let mut to: HashMap<KeyId, Vec<Message>> = HashMap::new();
    for (keys, msg) in msgs {
        let text = frame(&msg);
        keys.iter().for_each(|key| to.entry(key_id(key)).or_default().push(text.clone()));
    }
    // Nothing goes out to no one.
    if !to.is_empty() {
        let _ = state.broadcast_tx.send(RelayMessage::GameEach(Each { to: Arc::new(to) }));
    }
}

/// Many people's game messages as one (`RelayMessage::GameEach`), each found by the digest of their key.
#[derive(Debug, Clone)]
pub struct Each {
    to: Arc<HashMap<KeyId, Vec<Message>>>,
}

impl Each {
    /// Whom it has something for.
    pub fn people(&self) -> impl Iterator<Item = &KeyId> {
        self.to.keys()
    }

    /// This person's frames, in order.
    pub fn for_key(&self, id: &KeyId) -> &[Message] {
        self.to.get(id).map_or(&[], Vec::as_slice)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::relay::crowd::tests::{beat, came_and_went, Eyes};

    /// `id` is at `to`, and a beat has passed.
    fn moved(world: &mut GameWorld, id: u64, to: [f32; 3]) {
        world.update_position(id, to, [0.0, 0.0, 0.0, 1.0]);
        beat(world);
    }

    fn sees(world: &GameWorld, viewer: u64, seen: u64) -> bool {
        world.walkers[&viewer].sees().contains(&seen)
    }

    /// TWO PLAYERS FAR APART ARE NOT SENT EACH OTHER'S MOVES: with a 50 m view (60 m to lose it)
    /// the players at the two front doors, 99 m apart, see nothing of each other; walking to 39.5 m
    /// brings each into the other's view (both ways, in one re-judging); back to 54.5 m keeps them
    /// (the gap); 69.5 m takes them out. Seen red 2026-10-04 with every
    /// player in the world answered, as the relay delivered before: "a player 99 m away was sent the
    /// move".
    #[test]
    fn players_out_of_view_are_not_sent_each_others_moves() {
        let mut world = GameWorld::new();
        (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m) = (50.0, 60.0);
        let a = world.spawn_player("e11e00aa", [53.5, 1.7, 40.5]);
        let b = world.spawn_player("e11e00bb", [53.5, 1.7, 139.5]);
        let (mut anns, mut bobs) = (Eyes::of(&world, a), Eyes::of(&world, b));
        beat(&world);
        assert!(!sees(&world, a, b), "a player 99 m away was sent the move");
        // (Near the Commons, crew members come into b's view too; only the pair matters here.)
        let mut pair = |world: &mut GameWorld, z: f32| {
            (anns.heard(), bobs.heard());
            moved(world, b, [53.5, 1.7, z]);
            let (of_b, of_a) = (came_and_went(&anns.heard()), came_and_went(&bobs.heard()));
            ((of_b.0.contains(&b), of_a.0.contains(&a)), (of_b.1.contains(&b), of_a.1.contains(&a)))
        };
        let (nothing, both) = ((false, false), (true, true));
        assert_eq!(pair(&mut world, 95.0), (nothing, nothing), "54.5 m is not yet in view");
        assert_eq!(pair(&mut world, 80.0), (both, nothing), "both see each other at 39.5 m");
        assert!(sees(&world, a, b) && sees(&world, b, a));
        assert_eq!(pair(&mut world, 95.0), (nothing, nothing), "54.5 m keeps them in view (the gap)");
        assert_eq!(pair(&mut world, 110.0), (nothing, both), "69.5 m takes both out");
        assert!(!sees(&world, a, b) && !sees(&world, b, a));
    }

    /// PEOPLE SEE EACH OTHER ACROSS THE LINE HALF WAY ROUND THE RING, where its numbers start again (`Floor::nearest_z`): two
    /// players 6 m apart with that line between them are in each other's view, though their z differ by the whole way round.
    #[test]
    fn players_across_the_line_half_way_round_see_each_other() {
        let mut world = GameWorld::new();
        let half = world.round_m.expect("the shipped ship has a floor") / 2.0;
        let (a, b) = (world.spawn_player("a11e00aa", [3.0, 1.7, half - 3.0]), world.spawn_player("b0bb00bb", [3.0, 1.7, 3.0 - half]));
        let (mut anns, mut bobs) = (Eyes::of(&world, a), Eyes::of(&world, b));
        beat(&world);
        assert!(sees(&world, a, b) && sees(&world, b, a), "6 m apart across the line");
        (anns.heard(), bobs.heard());
        moved(&mut world, b, [3.0, 1.7, 400.0 - half]);
        assert!(!sees(&world, a, b), "400 m past the line is out of view");
    }

    /// THE CREW ARE IN VIEW ONLY NEAR THEM: with a 50 m view, a player at the door of a plot far
    /// from the shared places (r0-30-0's on the seed ship; since 2026-12-18 the last plot's, at the far
    /// end of the generated ship) is sent no crew member in their welcome (every one works a shared
    /// place, more than 60 m off) but is sent themselves and every thing that does not move;
    /// walking into the Commons (to where a guest arrives) brings the crew into view, each sent
    /// whole with the lines it says. Seen red 2026-10-04 with `snapshot_for`
    /// listing everything: "no crew member in the far player's welcome" (left: 6).
    #[test]
    fn the_crew_are_in_view_only_near_them() {
        let mut world = GameWorld::new();
        (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m) = (50.0, 60.0);
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        // The last home's door (the parks and commons, 2026-12-20, come after the homes).
        let last = world.ship_plots.plots.iter().rev().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none()).expect("the ship has homes").id.clone();
        let far_door = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some(&last)).unwrap().home_spawn_world().unwrap();
        let p = world.spawn_player("e11e00cc", far_door.to_array());
        let snap = world.snapshot_for(p, &world.movers_to_welcome(p));
        let mut eyes = Eyes::of(&world, p);
        let crew_in = |snap: &[EntitySnapshot]| snap.iter().filter(|s| s.components.get("chore_agent").is_some()).count();
        assert_eq!(crew_in(&snap), 0, "no crew member in the far player's welcome");
        assert!(snap.iter().any(|s| s.entity_id == p), "the player is in their own welcome");
        assert!(snap.iter().any(|s| s.entity_type == "food_store"), "things that do not move are always listed");
        let commons = humanity_ship::ship_structure::ShipStructure::load_ship_file(&data).unwrap().guest_spawn().expect("the ship has a Commons");
        moved(&mut world, p, commons.to_array());
        let msgs = eyes.heard();
        let crew = msgs.iter().filter(|m| m["type"] == "game_in_view" && m["entity"]["components"].get("dialog").is_some()).count();
        assert!(crew >= 5, "the crew came into view in the Commons: {crew}");
        assert!(crew_in(&world.snapshot_for(p, &world.movers_to_welcome(p))) >= 5);
    }

    /// A CREW MEMBER'S WALK IS ONE MESSAGE (2026-12-23, docs/design/flood-defense.md section 16): where they set off to
    /// and how fast, to who has them in view, and nothing more until they are there. Who they come near on the way is
    /// sent them whole, with the same.
    #[test]
    fn a_crew_members_walk_is_one_message() {
        let mut world = GameWorld::new();
        assert!(!world.chores.is_empty(), "the shipped chores");
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let commons = humanity_ship::ship_structure::ShipStructure::load_ship_file(&data).unwrap().guest_spawn().expect("the ship has a Commons");
        let p = world.spawn_player("e11e00dd", commons.to_array());
        let mut eyes = Eyes::of(&world, p);
        let (mut said, mut on_the_way) = (HashMap::<u64, Vec<serde_json::Value>>::new(), 0);
        for _ in 0..20 * 120 {
            let events = world.tick(0.05);
            on_the_way += events.iter().filter(|e| e.on_the_way).count();
            world.crew_news(events);
            for m in eyes.told(&world).into_iter().filter(|m| m["type"] == "game_npc_update") {
                said.entry(m["entity_id"].as_u64().unwrap()).or_default().push(m);
            }
        }
        assert!(on_the_way > 100, "nobody walked: {on_the_way}");
        let mut walks = 0;
        for (who, all) in &said {
            for two in all.windows(2).filter(|two| two[0]["chore_state"] == "traveling") {
                assert_eq!(two[1]["chore_state"], "working", "{who} was heard of on the way: {two:?}");
                let at = |v: &serde_json::Value| Vec3::from(serde_json::from_value::<[f32; 3]>(v.clone()).unwrap());
                assert!(at(&two[0]["to"]).distance(at(&two[1]["position"])) < 0.1, "{who} is where they said they would go");
                assert_eq!(two[0]["speed"], serde_json::json!(super::super::game_state::CHORE_WALK_SPEED));
                walks += 1;
            }
        }
        assert!(walks >= 3, "walks heard of whole: {walks}");
        // Somebody on the way, as who comes near is sent them.
        for _ in 0..20 * 600 {
            let on_the_way = world.entities.iter().find(|(_, e)| e.components["chore"]["state"] == "traveling").map(|(id, _)| *id);
            if let Some(id) = on_the_way {
                let snap = world.snapshot_for(p, &world.movers_to_welcome(p)).into_iter().find(|s| s.entity_id == id);
                if let Some(s) = snap {
                    assert!(s.components["chore"]["target"].is_array() && s.components["chore"]["speed"].is_number(), "{:?}", s.components["chore"]);
                    return;
                }
            }
            world.tick(0.05);
        }
        panic!("nobody was on the way in ten minutes");
    }

    /// ON THE SHIPPED SHIP NEIGHBOURS SEE EACH OTHER, AND THE FAR END OF FIRST STREET IS OUT OF
    /// VIEW (restated 2026-10-04 for the twelve plots along First Street). Until then this test
    /// was "everyone aboard sees everyone": every place was within 209 m of every other, inside
    /// the shipped 250 m view, so delivery by view changed nothing anyone saw. Twelve homesteads
    /// cannot all stand within 250 m of each other (twelve 55 x 89 m plots cover 58,740 m2, and
    /// the largest area whose points are all within 250 m of each other is a circle 250 m across,
    /// 49,087 m2), and First Street now runs 1.1 km, so the view does the job it was made for
    /// (data/ship/shared_world.ron: "a bigger ship is where they start to matter"). With the
    /// shipped view, measured on the relay's own ship file:
    ///   - the two places aboard farthest apart (the farthest two corners of every zone, plot and
    ///     corridor, measured, not picked) are past the view, and two players standing there are
    ///     not sent each other;
    ///   - every plot's door and the doors of the plots either side of it (99 m apart) are in
    ///     each other's view: a household sees its neighbours come and go;
    ///   - the Commons (where a guest arrives) and the doors of r0-32-0 and r0-30-0 are in each other's
    ///     view, which the co-presence rig's walker at home relies on to see the game in the
    ///     Commons.
    ///
    /// Seen red 2026-10-04 (the restated test) on the two-plot ship file: "the farthest two
    /// corners aboard, zone street-1 at [75, 4, 195] and plot p1 at [0, 0, 0], are 209.0 m apart:
    /// inside the 300 m it takes to go out of view, so everyone aboard still sees everyone".
    ///
    /// Since 2026-12-18 the ship is generated (crates/humanity-ship/src/ring_plots.rs): the
    /// plots stand along the ship's length, on streets off Main Street (the spine; on both its sides since
    /// 2026-12-23), so a plot's neighbours are the plots beside it ALONG THE LENGTH (the ship file lists them
    /// nearest the middle first, alternating fore and aft); and the cabins are gone with the seed
    /// ship, so only homesteads neighbour each other.
    #[test]
    fn on_the_shipped_ship_neighbours_see_each_other_and_the_far_end_is_out_of_view() {
        use humanity_ship::ship_space::{tube_box, Aabb};
        use humanity_ship::ship_structure::{HomeDesign, ShipStructure};
        let mut world = GameWorld::new();
        let ship = ShipStructure::load_ship_file(std::path::Path::new("data")).expect("the relay's ship file");
        let mut boxes: Vec<(String, Aabb)> = Vec::new();
        for z in &ship.zones {
            let o = z.origin_vec();
            boxes.push((format!("zone {}", z.id), (o, o + Vec3::new(z.body.width, z.body.height, z.body.depth))));
        }
        for p in &ship.plots {
            boxes.push((format!("plot {}", p.id), p.aabb()));
            if let Ok(g) = ship.plot_door_tube(p, HomeDesign::built_in_ref(&p.kind)) {
                boxes.push((format!("plot {}'s corridor", p.id), tube_box(&g)));
            }
        }
        for c in &ship.corridors {
            if let Ok(g) = ship.corridor_geometry(c) {
                boxes.push((format!("corridor {} to {}", c.from_zone, c.to_zone), tube_box(&g)));
            }
        }
        let corners = |(lo, hi): Aabb| [0u8, 1, 2, 3, 4, 5, 6, 7].map(|i| Vec3::new(if i & 1 == 0 { lo.x } else { hi.x }, if i & 2 == 0 { lo.y } else { hi.y }, if i & 4 == 0 { lo.z } else { hi.z }));
        let all: Vec<(String, Vec3)> = boxes.iter().flat_map(|(n, b)| corners(*b).map(|c| (n.clone(), c))).collect();
        // The one farthest from any corner, and the one farthest from that: about the farthest two, without asking every pair.
        let farthest = |from: Vec3| all.iter().max_by(|a, b| a.1.distance(from).total_cmp(&b.1.distance(from))).cloned().expect("the ship has places");
        let (na, a_at) = farthest(all[0].1);
        let (nb, b_at) = farthest(a_at);
        let far = a_at.distance(b_at);
        let (view, gone) = (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m);
        assert!(
            far > gone,
            "the farthest two corners aboard, {na} at {a_at} and {nb} at {b_at}, are {far:.1} m apart: inside the {gone} m it takes to go out of view, so everyone aboard still sees everyone"
        );
        // Two players standing there (at eye height over each corner's floor) are not sent each other.
        let a = world.spawn_player("e11e00dd", [a_at.x, 1.7, a_at.z]);
        let b = world.spawn_player("e11e00ee", [b_at.x, 1.7, b_at.z]);
        let _eyes = [a, b].map(|id| Eyes::of(&world, id));
        beat(&world);
        assert!(!sees(&world, a, b) && !sees(&world, b, a), "{far:.0} m apart, out of view");
        assert!(world.snapshot_for(a, &world.movers_to_welcome(a)).iter().all(|s| s.entity_id != b), "nor in each other's welcome");
        world.despawn_player("e11e00dd");
        world.despawn_player("e11e00ee");

        // Neighbours: each plot's door and the door of the plot beside it along the ship's length,
        // each with the shipped design of its kind.
        let door_of = |p: &humanity_ship::ship_structure::Plot| {
            let design = HomeDesign::built_in_ref(&p.kind).unwrap_or_else(|| panic!("the shipped {} design", p.kind));
            (p.id.clone(), ShipStructure::plot_spawn(p, design))
        };
        let doors: Vec<(String, glam::Vec3)> = ship.plots.iter().filter(|p| p.kind == "homestead").map(door_of).collect();
        assert!(doors.len() >= 12, "the homes: {}", doors.len());
        let mut along = doors.clone();
        // The homes this side of Main Street: the ones across it and further round are beside them too, on rows of their own.
        along.retain(|(id, _)| humanity_ship::home_cells::PlotKey::of(id).is_some_and(|k| k.out == 0));
        along.sort_by(|a, b| a.1.x.total_cmp(&b.1.x));
        for w in along.windows(2) {
            let ((ia, pa), (ib, pb)) = (&w[0], &w[1]);
            assert!(pa.distance(*pb) < view, "{ia}'s door and {ib}'s are {:.1} m apart, past the {view} m view", pa.distance(*pb));
            let a = world.spawn_player("e11e0d0a", pa.to_array());
            let b = world.spawn_player("e11e0d0b", pb.to_array());
            let _eyes = [a, b].map(|id| Eyes::of(&world, id));
            beat(&world);
            assert!(sees(&world, a, b) && sees(&world, b, a), "neighbours on {ia} and {ib} see each other");
            world.despawn_player("e11e0d0a");
            world.despawn_player("e11e0d0b");
        }
        // The Commons and the two doors nearest it (the first two plots' until 2026-12-19, when the
        // plots came to stand one a 74 m pair and r0-30-0 is 340 m from the Commons).
        let commons = ship.guest_spawn().expect("the ship has a Commons");
        let mut nearest = doors.clone();
        nearest.sort_by(|a, b| a.1.distance(commons).total_cmp(&b.1.distance(commons)));
        for (id, door) in nearest.iter().take(2) {
            let a = world.spawn_player("e11e0c0a", commons.to_array());
            let b = world.spawn_player("e11e0c0b", door.to_array());
            let _eyes = [a, b].map(|id| Eyes::of(&world, id));
            beat(&world);
            assert!(sees(&world, a, b) && sees(&world, b, a), "the Commons and {id}'s door see each other");
            world.despawn_player("e11e0c0a");
            world.despawn_player("e11e0c0b");
        }
    }

    /// NOBODY IS TOLD WHO LIVES WHERE (the review of increment 4, P7; the design, section 5.10:
    /// "No endpoint lists who lives where"). A player's entity carries their plot (`home_plot`:
    /// id, origin and size, and the plot their explore quest names) for the relay's own rules, and
    /// the welcome's snapshot and `game_in_view` sent it, with their name, to every other player.
    /// Nothing in the game reads another player's plot (a neighbour's home is drawn from the
    /// ship file's plots, crates/humanity-ship/src/neighbours.rs). Now another player's entry says nothing of it;
    /// a player's own entry keeps it.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "a's welcome says where b lives: {...,
    /// \"current_quest\":{... \"home_plot\":\"r0-30-0\" ...}, ..., \"home_plot\":{\"id\":\"r0-30-0\",
    /// \"origin\":[0.0,0.0,99.0],\"size\":[55.0,3.0,89.0]}, ..., \"name\":\"Bea\", ...}".
    #[test]
    fn nobody_is_told_who_lives_where() {
        let mut world = GameWorld::new();
        let a = world.spawn_player("e11e00f1", [53.5, 1.7, 40.5]);
        let b = world.spawn_player("e11e00f2", [53.5, 1.7, 139.5]);
        let (p1, p2) = (world.ship_plots.plot("r0-32-0").cloned().expect("r0-32-0"), world.ship_plots.plot("r0-30-0").cloned().expect("r0-30-0"));
        world.set_home_plot(a, Some(&p1));
        world.set_home_plot(b, Some(&p2));
        if let Some(o) = world.entities.get_mut(&b).and_then(|e| e.components.as_object_mut()) {
            o.insert("name".to_string(), serde_json::json!("Bea"));
        }
        world.shown_now(b);
        let says_where = |c: &serde_json::Value| c.get("home_plot").is_some_and(|p| !p.is_null()) || c.get("current_quest").and_then(|q| q.get("home_plot")).is_some_and(|p| !p.is_null());
        let snap = world.snapshot_for(a, &world.movers_to_welcome(a));
        let theirs = snap.iter().find(|s| s.entity_id == b).expect("b is in a's welcome");
        assert!(!says_where(&theirs.components), "a's welcome says where b lives: {}", theirs.components);
        let own = snap.iter().find(|s| s.entity_id == a).expect("a is in their own welcome");
        assert!(own.components.get("home_plot").is_some_and(|p| p["id"] == "r0-32-0"), "a's own entry keeps their plot");
        let card = world.walkers[&b].now().card.clone();
        assert!(!says_where(&card.components), "game_in_view says where b lives: {}", card.components);
    }

    /// ANOTHER PLAYER IS SENT ONLY WHAT DRAWS SOMEONE (2026-10-10): their look and a code for them (their name and short id
    /// too, to whoever may know them: names_shown_tests.rs), never their health, stamina, inventory, experience,
    /// reputation or quests; their own welcome entry keeps all of it. Seen red 2026-10-10 on the code before the change:
    /// "b's game_in_view carries more than the name, look and key".
    #[test]
    fn another_player_is_sent_only_a_players_look_and_a_code() {
        let mut world = GameWorld::new();
        let a = world.spawn_player("e11e00f3", [53.5, 1.7, 40.5]);
        let b = world.spawn_player("e11e00f4", [53.5, 1.7, 45.5]);
        if let Some(o) = world.entities.get_mut(&b).and_then(|e| e.components.as_object_mut()) {
            o.insert("name".to_string(), serde_json::json!("Bea"));
            o.insert("is".to_string(), serde_json::json!({ "id": "x", "starts": "e11e00f4" }));
            o.insert("appearance".to_string(), serde_json::json!({ "skin": [0.6, 0.4, 0.3] }));
        }
        world.shown_now(b);
        let fields = |c: &serde_json::Value| {
            let mut k: Vec<String> = c.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
            k.sort();
            k
        };
        let card = world.walkers[&b].now().card.clone();
        assert_eq!(fields(&card.components), ["appearance", "is", "name"], "a beat has more to tell of b than the name, the look and the short id: {}", card.components);
        let snap = world.snapshot_for(a, &world.movers_to_welcome(a));
        let theirs = snap.iter().find(|s| s.entity_id == b).expect("b is in a's welcome");
        assert_eq!(fields(&theirs.components), ["appearance", "who"], "a's welcome carries more than the look and the code: {}", theirs.components);
        let own = snap.iter().find(|s| s.entity_id == a).expect("a is in their own welcome");
        assert!(own.components.get("inventory").is_some() && own.components.get("current_quest").is_some(), "a's own entry keeps their state");
    }
}
