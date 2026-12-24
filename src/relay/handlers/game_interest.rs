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
//! means for both, and costs one pass over the movers per move. On the first test ship every
//! place was within 210 m of every other, so with the shipped 250 m everyone aboard saw everyone,
//! and what changed was that nothing went to sockets that are not in the shared world. Since the
//! twelve plots along First Street (2026-10-04) the street runs 1.1 km: neighbours, 99 m apart,
//! see each other, and the households at its far end are out of view of the Commons until they
//! walk up it (`on_the_shipped_ship_neighbours_see_each_other_and_the_far_end_is_out_of_view`).
//!
//! COMING INTO VIEW AND GOING OUT. A mover that comes into a player's view is sent to that player
//! whole (`game_in_view`: its snapshot entry, as in the welcome), because nothing about it reached
//! them while it was away and a crew member dwelling at a chore sends no moves; one that goes out
//! of view is taken off their screen (`game_out_of_view`), or it would stand frozen where it was
//! last seen. A player's welcome lists only the movers in their view (`snapshot_for`), and their
//! join is announced only to the players they are in view of.
//!
//! WHAT A SLOW LINE MISSES (2026-12-24, docs/design/flood-defense.md section 20). A connection that falls too far behind
//! skips messages, and a coming or going among them was lost: somebody who walked up was not drawn, somebody who
//! left stood there. The app then names whom it draws (`game_view_again`) and is sent only what is not so
//! ([`view_again`]), never the whole view again: with 4 KB of key a person that is the last thing a slow line needs.

use super::game_state::{EntitySnapshot, GameWorld};
use crate::relay::flood::{key_id, KeyId};
use crate::relay::relay::{notice_text, RelayMessage, RelayState};
use axum::extract::ws::Message;
use glam::Vec3;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// Who sees whom: by viewer (always a player), everyone in their view (a player or a crew member)
/// and what they were last sent of that one's movement (game_moves.rs). Never saved: every player
/// is reaped on a restart, and a join re-judges its own.
#[derive(Debug, Clone, Default)]
pub struct Interest {
    seen: HashMap<u64, HashMap<u64, super::game_moves::Sent>>,
    /// When each viewer was last told again what they missed ([`view_again`]).
    told_again: HashMap<u64, Instant>,
}

/// Nobody is told again more often: whoever says they draw nobody is sent everybody in their view.
const AGAIN_AFTER: Duration = Duration::from_secs(4);
/// The most numbers read of one `game_view_again`.
const DRAWN_MOST: usize = 4_000;

/// One pair that changed: `viewer` now has `seen` in view (`in_view`), or no longer.
#[derive(Debug, Clone, PartialEq)]
pub struct ViewChange {
    pub viewer: u64,
    pub seen: u64,
    pub in_view: bool,
}

impl Interest {
    /// Forget everyone `id` saw and everyone who saw `id` (they left the world).
    pub fn forget(&mut self, id: u64) {
        self.seen.remove(&id);
        self.told_again.remove(&id);
        self.seen.values_mut().for_each(|seen| {
            seen.remove(&id);
        });
    }

    /// Every viewer, and who they have in view.
    pub fn everyone(&mut self) -> impl Iterator<Item = (&u64, &mut HashMap<u64, super::game_moves::Sent>)> {
        self.seen.iter_mut()
    }

    /// True when `viewer` has `seen` in view.
    pub fn sees(&self, viewer: u64, seen: u64) -> bool {
        self.seen.get(&viewer).is_some_and(|s| s.contains_key(&seen))
    }

    /// Judge one pair at distance `d`: in view within `in_m`, out past `out_m`, unchanged between.
    fn judge(&mut self, viewer: u64, seen: u64, d: f32, in_m: f32, out_m: f32, out: &mut Vec<ViewChange>) {
        let now = self.sees(viewer, seen);
        if !now && d <= in_m {
            self.seen.entry(viewer).or_default().insert(seen, Default::default());
            out.push(ViewChange { viewer, seen, in_view: true });
        } else if now && d > out_m {
            self.seen.entry(viewer).or_default().remove(&seen);
            out.push(ViewChange { viewer, seen, in_view: false });
        }
    }
}

/// The only parts of a player's components anyone else is sent (`components_seen_by_others`).
pub const PLAYER_FIELDS_SEEN_BY_OTHERS: [&str; 3] = ["name", "appearance", "key"];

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
/// And of another PLAYER, only what draws and names them (2026-10-10): their name, their look
/// and their identity key (the key so someone who blocked them can leave them undrawn). Their
/// health, stamina, inventory, experience, reputation and quests are their own business, and
/// the game reads none of it for anyone else (engine/net_route.rs `snapshot_entry_messages`
/// reads the name, the look and the key). A crew member or a thing keeps its components, less
/// any `home_plot`: talking to the crew and using the ship's stores read them.
pub fn components_seen_by_others(e: &super::game_state::GameEntity) -> serde_json::Value {
    if e.entity_type == "player" {
        let mine = e.components.as_object();
        let shown = PLAYER_FIELDS_SEEN_BY_OTHERS
            .iter()
            .filter_map(|k| mine.and_then(|o| o.get(*k)).map(|v| (k.to_string(), v.clone())))
            .collect::<serde_json::Map<_, _>>();
        return serde_json::Value::Object(shown);
    }
    let mut c = e.components.clone();
    if let Some(o) = c.as_object_mut() {
        o.remove("home_plot");
        if let Some(q) = o.get_mut("current_quest").and_then(|q| q.as_object_mut()) {
            q.remove("home_plot");
        }
    }
    c
}

impl GameWorld {
    /// Re-judge every pair `moved` (a player or a crew member) is in, after it moved or arrived:
    /// a player against every other player (both ways) and every crew member; a crew member
    /// against every player. Returns the pairs that changed.
    pub fn rejudge_view(&mut self, moved: u64) -> Vec<ViewChange> {
        let (in_m, out_m) = (self.rules.delivery.in_view_m, self.rules.delivery.out_of_view_m);
        let Some(me) = self.entities.get(&moved) else { return Vec::new() };
        let at = Vec3::from(me.position);
        let me_player = me.entity_type == "player";
        if !me_player && !is_crew(me) {
            return Vec::new();
        }
        let others: Vec<(u64, f32, bool)> = self
            .entities
            .iter()
            .filter(|(id, e)| **id != moved && (e.entity_type == "player" || is_crew(e)))
            .map(|(id, e)| (*id, humanity_core::round_the_ring::apart(at, Vec3::from(e.position), self.round_m).length(), e.entity_type == "player"))
            .collect();
        let mut out = Vec::new();
        for (other, d, other_player) in others {
            if me_player {
                self.interest.judge(moved, other, d, in_m, out_m, &mut out);
            }
            if other_player {
                self.interest.judge(other, moved, d, in_m, out_m, &mut out);
            }
        }
        out
    }

    /// The keys of the players who have `seen` in view: who its moves go to.
    pub fn viewer_keys(&self, seen: u64) -> HashSet<String> {
        self.entities
            .iter()
            .filter(|(id, e)| e.entity_type == "player" && self.interest.sees(**id, seen))
            .filter_map(|(_, e)| e.owner.clone())
            .collect()
    }

    /// The welcome's world snapshot for player `viewer`: every entity but the movers (players and
    /// crew) out of their view; themselves always, with their own plot, and every other player
    /// without theirs (`components_seen_by_others`).
    pub fn snapshot_for(&self, viewer: u64) -> Vec<EntitySnapshot> {
        self.snapshot()
            .into_iter()
            .filter(|s| {
                let mover = self.entities.get(&s.entity_id).is_some_and(|e| e.entity_type == "player" || is_crew(e));
                !mover || s.entity_id == viewer || self.interest.sees(viewer, s.entity_id)
            })
            .map(|mut s| {
                if s.entity_id != viewer {
                    if let Some(e) = self.entities.get(&s.entity_id) {
                        s.components = components_seen_by_others(e);
                    }
                }
                s
            })
            .collect()
    }

    /// What `viewer`, who draws `drawn`, does not know: who is in their view and not drawn, and who is drawn and not in
    /// their view any more.
    pub fn not_as_drawn(&self, viewer: u64, drawn: &HashSet<u64>) -> Vec<ViewChange> {
        let none = HashMap::new();
        let now = self.interest.seen.get(&viewer).unwrap_or(&none);
        let change = |seen: &u64, in_view| ViewChange { viewer, seen: *seen, in_view };
        let came = now.keys().filter(|id| !drawn.contains(*id)).map(|id| change(id, true));
        came.chain(drawn.iter().filter(|id| !now.contains_key(*id)).map(|id| change(id, false))).collect()
    }

    /// One entity as the welcome's snapshot lists it, for a `game_in_view` (always about someone
    /// else: a player never comes into their own view).
    pub fn entity_entry_json(&self, id: u64) -> Option<serde_json::Value> {
        let e = self.entities.get(&id)?;
        Some(serde_json::json!({
            "entity_id": id,
            "entity_type": e.entity_type,
            "position": e.position,
            "rotation": e.rotation,
            "components": components_seen_by_others(e),
        }))
    }

    /// The messages `changes` sends, as (player key, message): each viewer is sent the mover that
    /// came into view (`game_in_view`, its snapshot entry) or the id of the one that went out
    /// (`game_out_of_view`). `skip_viewer` is left out (a joiner, whose welcome lists its view).
    pub fn view_messages(&self, changes: &[ViewChange], skip_viewer: Option<u64>) -> Vec<(String, serde_json::Value)> {
        changes
            .iter()
            .filter(|c| Some(c.viewer) != skip_viewer)
            .filter_map(|c| {
                let key = self.entities.get(&c.viewer)?.owner.clone()?;
                let msg = if c.in_view {
                    serde_json::json!({ "type": "game_in_view", "entity": self.entity_entry_json(c.seen)? })
                } else {
                    serde_json::json!({ "type": "game_out_of_view", "entity_id": c.seen })
                };
                Some((key, msg))
            })
            .collect()
    }
}

/// `game_view_again {drawn}`: `key`'s connection missed messages, and these are the people and crew they draw. They are
/// sent what is not so now, in the order of the world: nothing sent before it can be about a later moment.
pub async fn view_again(state: &RelayState, key: &str, asked: &serde_json::Value) {
    let Some(drawn) = asked["drawn"].as_array() else { return };
    let drawn: HashSet<u64> = drawn.iter().take(DRAWN_MOST).filter_map(|id| id.as_u64()).collect();
    let mut world = state.game_world.write().await;
    let Some(viewer) = world.find_player_entity(key) else { return };
    let now = Instant::now();
    if world.interest.told_again.get(&viewer).is_some_and(|at| now.saturating_duration_since(*at) < AGAIN_AFTER) {
        return;
    }
    world.interest.told_again.insert(viewer, now);
    let changes = world.not_as_drawn(viewer, &drawn);
    send_each(state, world.view_messages(&changes, None));
}

/// Send one game message to the players named (the relay's send loop delivers it to their sockets
/// only, relay.rs `RelayMessage::GameTo`). Nothing goes out to no one.
pub fn send_to(state: &RelayState, to: HashSet<String>, msg: &serde_json::Value) {
    if to.is_empty() {
        return;
    }
    let _ = state.broadcast_tx.send(RelayMessage::GameTo { to: Arc::new(to), message: format!("__game__:{msg}") });
}

/// Send each (player key, message) pair (`GameWorld::view_messages`).
pub fn send_each(state: &RelayState, msgs: Vec<(String, serde_json::Value)>) {
    send_all(state, msgs.into_iter().map(|(key, msg)| (HashSet::from([key]), msg)).collect());
}

/// Send each message to the players named with it, in this order, as ONE message in the relay's
/// queue however many people it is for.
///
/// WHY ONE (2026-12-23, docs/design/flood-defense.md section 14). Every socket reads the same queue
/// of 256 messages (relay.rs `DEFAULT_BROADCAST_CAPACITY`), and one that falls further behind skips
/// what it missed. A message a person, sent to everybody at once (the building check every 5 s, a
/// crew member coming into a crowd's view), is more than the queue holds once 256 people are in the
/// world: in the load test with 400 everyone then skipped, every 5 seconds.
pub fn send_all(state: &RelayState, msgs: Vec<(HashSet<String>, serde_json::Value)>) {
    let mut to: HashMap<KeyId, Vec<Message>> = HashMap::new();
    for (keys, msg) in msgs {
        let text = Message::Text(notice_text(format!("__game__:{msg}")));
        keys.iter().for_each(|key| to.entry(key_id(key)).or_default().push(text.clone()));
    }
    Each::new(to, None).send(state);
}

/// Many people's game messages as one in the relay's queue (`RelayMessage::GameEach`): each socket
/// finds its own by its key's digest (hashing the key itself, 3,904 characters, once a message and
/// socket was most of the relay's work in a crowd).
#[derive(Debug, Clone)]
pub struct Each {
    to: Arc<HashMap<KeyId, Vec<Message>>>,
    /// Not worth sending after this (a beat of movement, game_moves.rs); None: always.
    until: Option<Instant>,
}

impl Each {
    pub fn new(to: HashMap<KeyId, Vec<Message>>, until: Option<Instant>) -> Self {
        Self { to: Arc::new(to), until }
    }

    /// Nothing goes out to no one.
    pub fn send(self, state: &RelayState) {
        if !self.to.is_empty() {
            let _ = state.broadcast_tx.send(RelayMessage::GameEach(self));
        }
    }

    /// This person's frames, in order.
    pub fn for_key(&self, id: &KeyId) -> &[Message] {
        let late = self.until.is_some_and(|until| Instant::now() > until);
        self.to.get(id).filter(|_| !late).map_or(&[], Vec::as_slice)
    }
}

impl GameWorld {
    /// What the crew's chore events of one tick send, and to whom: each event (`game_npc_update`)
    /// to the players who have that crew member in view, after the move it reports is re-judged
    /// (a player it just came near is sent it whole, one it left takes it off their screen). A step on
    /// the way is no news: where they walk to and how fast went out when they set off, and is in what a
    /// player they came near is sent (until 2026-12-23 every half second was a message of 300 bytes to
    /// everybody near, 1.5 KB a second each).
    pub fn npc_deliveries(&mut self, events: Vec<super::game_state::NpcChoreEvent>) -> Vec<(HashSet<String>, serde_json::Value)> {
        let mut out = Vec::new();
        for ev in events {
            let changes = self.rejudge_view(ev.entity_id);
            out.extend(self.view_messages(&changes, None).into_iter().map(|(k, m)| (HashSet::from([k]), m)));
            if ev.on_the_way {
                continue;
            }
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
            out.push((self.viewer_keys(ev.entity_id), payload));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn moved(world: &mut GameWorld, id: u64, to: [f32; 3]) -> Vec<ViewChange> {
        world.update_position(id, to, [0.0, 0.0, 0.0, 1.0]);
        world.rejudge_view(id)
    }

    /// TWO PLAYERS FAR APART ARE NOT SENT EACH OTHER'S MOVES: with a 50 m view (60 m to lose it)
    /// the players at the two front doors, 99 m apart, see nothing of each other; walking to 39.5 m
    /// brings each into the other's view (both ways, in one re-judging); back to 54.5 m keeps them
    /// (the gap); 69.5 m takes them out. Seen red 2026-10-04 with `viewer_keys` answering every
    /// player in the world, as the relay delivered before: "a player 99 m away was sent the
    /// move".
    #[test]
    fn players_out_of_view_are_not_sent_each_others_moves() {
        let mut world = GameWorld::new();
        (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m) = (50.0, 60.0);
        let a = world.spawn_player("e11e00aa", [53.5, 1.7, 40.5]);
        let b = world.spawn_player("e11e00bb", [53.5, 1.7, 139.5]);
        world.rejudge_view(a);
        world.rejudge_view(b);
        assert!(!world.viewer_keys(b).contains("e11e00aa"), "a player 99 m away was sent the move");
        // (Near the Commons, crew members come into b's view too; only the pair matters here.)
        let pair = |cs: Vec<ViewChange>| -> Vec<ViewChange> { cs.into_iter().filter(|c| (c.viewer, c.seen) == (a, b) || (c.viewer, c.seen) == (b, a)).collect() };
        assert!(pair(moved(&mut world, b, [53.5, 1.7, 95.0])).is_empty(), "54.5 m is not yet in view");
        let came = pair(moved(&mut world, b, [53.5, 1.7, 80.0]));
        assert_eq!(came.len(), 2, "both see each other at 39.5 m: {came:?}");
        assert!(came.iter().all(|c| c.in_view));
        assert!(world.viewer_keys(b).contains("e11e00aa") && world.viewer_keys(a).contains("e11e00bb"));
        assert!(pair(moved(&mut world, b, [53.5, 1.7, 95.0])).is_empty(), "54.5 m keeps them in view (the gap)");
        let went = pair(moved(&mut world, b, [53.5, 1.7, 110.0]));
        assert_eq!(went.len(), 2, "69.5 m takes both out: {went:?}");
        assert!(went.iter().all(|c| !c.in_view));
        // What each is sent: the other's whole entry coming in, its id going out.
        let msgs = world.view_messages(&came, None);
        assert!(msgs.iter().any(|(k, m)| k == "e11e00aa" && m["type"] == "game_in_view" && m["entity"]["entity_id"] == b));
        let gone = world.view_messages(&went, None);
        assert!(gone.iter().any(|(k, m)| k == "e11e00aa" && m["type"] == "game_out_of_view" && m["entity_id"] == b));
    }

    /// WHOEVER MISSED MESSAGES IS TOLD WHAT IS NOT AS THEY DRAW IT, AND NOTHING ELSE (2026-12-24): Ann draws Ben, who is still
    /// there, and somebody who has left; Cy walked up meanwhile. She is sent Cy whole and the other's number, nothing
    /// about Ben; asking again at once, or drawing it right, brings nothing.
    #[tokio::test]
    async fn whoever_missed_messages_is_told_what_is_not_as_they_draw_it() {
        let state = std::sync::Arc::new(RelayState::new(crate::relay::storage::Storage::open_temp("view_again")));
        let (ben, cy, crew) = {
            let mut world = state.game_world.write().await;
            let mut at = |key: &str, x: f32| {
                let id = world.spawn_player(key, [x, 1.7, 80.0]);
                world.rejudge_view(id);
                id
            };
            let (ann, ben, cy) = (at("k_ann", 50.0), at("k_ben", 52.0), at("k_cy", 54.0));
            let crew: Vec<u64> = world.interest.seen[&ann].keys().copied().filter(|id| *id != ben && *id != cy).collect();
            (ben, cy, crew)
        };
        let mut rx = state.broadcast_tx.subscribe();
        let mut told = || {
            let mut said = Vec::new();
            while let Ok(m) = rx.try_recv() {
                let RelayMessage::GameEach(each) = m else { panic!("{m:?}") };
                assert_eq!(each.for_key(&key_id("k_ben")).len(), 0, "nobody else is told");
                for m in each.for_key(&key_id("k_ann")) {
                    let Message::Text(t) = m else { panic!("{m:?}") };
                    let v: serde_json::Value = serde_json::from_str(t).unwrap();
                    said.push(serde_json::from_str::<serde_json::Value>(v["message"].as_str().unwrap().trim_start_matches("__game__:")).unwrap());
                }
            }
            said
        };
        let gone = 999_999u64;
        let drawn: Vec<u64> = crew.iter().copied().chain([ben, gone]).collect();
        view_again(&state, "k_ann", &serde_json::json!({ "drawn": drawn })).await;
        let said = told();
        assert_eq!(said.len(), 2, "{said:?}");
        assert_eq!((said[0]["type"].as_str(), said[0]["entity"]["entity_id"].as_u64()), (Some("game_in_view"), Some(cy)), "whole, as whoever comes into view");
        assert_eq!(said[1], serde_json::json!({ "type": "game_out_of_view", "entity_id": gone }));

        view_again(&state, "k_ann", &serde_json::json!({ "drawn": [] })).await;
        assert_eq!(told(), Vec::<serde_json::Value>::new(), "not again at once");
        state.game_world.write().await.interest.told_again.clear();
        let right: Vec<u64> = crew.iter().copied().chain([ben, cy]).collect();
        view_again(&state, "k_ann", &serde_json::json!({ "drawn": right })).await;
        view_again(&state, "k_nobody", &serde_json::json!({ "drawn": [] })).await;
        assert_eq!(told(), Vec::<serde_json::Value>::new(), "drawn right, and not in the world");
    }

    /// PEOPLE SEE EACH OTHER ACROSS THE LINE HALF WAY ROUND THE RING, where its numbers start again (`Floor::nearest_z`): two
    /// players 6 m apart with that line between them are in each other's view, though their z differ by the whole way round.
    #[test]
    fn players_across_the_line_half_way_round_see_each_other() {
        let mut world = GameWorld::new();
        let half = world.round_m.expect("the shipped ship has a floor") / 2.0;
        let (a, b) = (world.spawn_player("a11e00aa", [3.0, 1.7, half - 3.0]), world.spawn_player("b0bb00bb", [3.0, 1.7, 3.0 - half]));
        world.rejudge_view(a);
        assert!(world.interest.sees(a, b) && world.interest.sees(b, a), "6 m apart across the line");
        moved(&mut world, b, [3.0, 1.7, 400.0 - half]);
        assert!(!world.interest.sees(a, b), "400 m past the line is out of view");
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
        // The last home's door (the parks across Main Street, 2026-12-20, come after the homes).
        let last = world.ship_plots.plots.iter().rev().find(|p| humanity_ship::ring_plots::shared_cell_plot(&p.id).is_none()).expect("the ship has homes").id.clone();
        let far_door = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some(&last)).unwrap().home_spawn_world().unwrap();
        let p = world.spawn_player("e11e00cc", far_door.to_array());
        world.rejudge_view(p);
        let snap = world.snapshot_for(p);
        let crew_in = |snap: &[EntitySnapshot]| snap.iter().filter(|s| s.components.get("chore_agent").is_some()).count();
        assert_eq!(crew_in(&snap), 0, "no crew member in the far player's welcome");
        assert!(snap.iter().any(|s| s.entity_id == p), "the player is in their own welcome");
        assert!(snap.iter().any(|s| s.entity_type == "food_store"), "things that do not move are always listed");
        let commons = humanity_ship::ship_structure::ShipStructure::load_ship_file(&data).unwrap().guest_spawn().expect("the ship has a Commons");
        let came = moved(&mut world, p, commons.to_array());
        let msgs = world.view_messages(&came, None);
        let crew: Vec<&serde_json::Value> = msgs.iter().filter(|(_, m)| m["type"] == "game_in_view" && m["entity"]["components"].get("dialog").is_some()).map(|(_, m)| m).collect();
        assert!(crew.len() >= 5, "the crew came into view in the Commons: {}", crew.len());
        assert!(crew_in(&world.snapshot_for(p)) >= 5);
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
        world.rejudge_view(p);
        let (mut said, mut on_the_way) = (HashMap::<u64, Vec<serde_json::Value>>::new(), 0);
        for _ in 0..20 * 120 {
            let events = world.tick(0.05);
            on_the_way += events.iter().filter(|e| e.on_the_way).count();
            for (to, m) in world.npc_deliveries(events) {
                if m["type"] == "game_npc_update" && to.contains("e11e00dd") {
                    said.entry(m["entity_id"].as_u64().unwrap()).or_default().push(m);
                }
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
                let snap = world.snapshot_for(p).into_iter().find(|s| s.entity_id == id);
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
        world.rejudge_view(a);
        world.rejudge_view(b);
        assert!(!world.viewer_keys(b).contains("e11e00dd") && !world.viewer_keys(a).contains("e11e00ee"), "{far:.0} m apart, out of view");
        assert!(world.snapshot_for(a).iter().all(|s| s.entity_id != b), "nor in each other's welcome");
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
            world.rejudge_view(a);
            world.rejudge_view(b);
            assert!(world.viewer_keys(b).contains("e11e0d0a") && world.viewer_keys(a).contains("e11e0d0b"), "neighbours on {ia} and {ib} see each other");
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
            world.rejudge_view(a);
            world.rejudge_view(b);
            assert!(world.viewer_keys(b).contains("e11e0c0a") && world.viewer_keys(a).contains("e11e0c0b"), "the Commons and {id}'s door see each other");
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
        world.rejudge_view(a);
        world.rejudge_view(b);
        let says_where = |c: &serde_json::Value| c.get("home_plot").is_some_and(|p| !p.is_null()) || c.get("current_quest").and_then(|q| q.get("home_plot")).is_some_and(|p| !p.is_null());
        let snap = world.snapshot_for(a);
        let theirs = snap.iter().find(|s| s.entity_id == b).expect("b is in a's welcome");
        assert!(!says_where(&theirs.components), "a's welcome says where b lives: {}", theirs.components);
        let own = snap.iter().find(|s| s.entity_id == a).expect("a is in their own welcome");
        assert!(own.components.get("home_plot").is_some_and(|p| p["id"] == "r0-32-0"), "a's own entry keeps their plot");
        let came = world.entity_entry_json(b).expect("b's entry");
        assert!(!says_where(&came["components"]), "game_in_view says where b lives: {}", came["components"]);
        assert_eq!(came["components"]["name"], "Bea", "their name is still said");
    }

    /// ANOTHER PLAYER IS SENT ONLY WHAT DRAWS AND NAMES SOMEONE (2026-10-10): their name, look
    /// and key, never their health, stamina, inventory, experience, reputation or quests; their
    /// own welcome entry keeps all of it. Seen red 2026-10-10 on the code before the change:
    /// "b's game_in_view carries more than the name, look and key".
    #[test]
    fn another_player_is_sent_only_a_players_name_look_and_key() {
        let mut world = GameWorld::new();
        let a = world.spawn_player("e11e00f3", [53.5, 1.7, 40.5]);
        let b = world.spawn_player("e11e00f4", [53.5, 1.7, 45.5]);
        if let Some(o) = world.entities.get_mut(&b).and_then(|e| e.components.as_object_mut()) {
            o.insert("name".to_string(), serde_json::json!("Bea"));
            o.insert("key".to_string(), serde_json::json!("e11e00f4"));
            o.insert("appearance".to_string(), serde_json::json!({ "skin": [0.6, 0.4, 0.3] }));
        }
        world.rejudge_view(a);
        world.rejudge_view(b);
        let fields = |c: &serde_json::Value| {
            let mut k: Vec<String> = c.as_object().map(|o| o.keys().cloned().collect()).unwrap_or_default();
            k.sort();
            k
        };
        let came = world.entity_entry_json(b).expect("b's entry");
        assert_eq!(fields(&came["components"]), ["appearance", "key", "name"], "b's game_in_view carries more than the name, look and key: {}", came["components"]);
        let snap = world.snapshot_for(a);
        let theirs = snap.iter().find(|s| s.entity_id == b).expect("b is in a's welcome");
        assert_eq!(fields(&theirs.components), ["appearance", "key", "name"], "nor does a's welcome: {}", theirs.components);
        let own = snap.iter().find(|s| s.entity_id == a).expect("a is in their own welcome");
        assert!(own.components.get("inventory").is_some() && own.components.get("current_quest").is_some(), "a's own entry keeps their state");
    }
}
