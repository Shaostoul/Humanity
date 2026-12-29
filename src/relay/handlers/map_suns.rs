//! THE SUNS OVER THE TOWN SQUARE'S FLOOR MAP (docs/design/ship-homes-and-logistics.md section 10.4, 2026-12-23).
//! The operator: "players could show up as little stars on the map in town center.. A little 20 sided sphere like 5cm
//! diameter", and of whose they are: "Yeah, people can be anonymous by default."
//!
//! - `game_star` {star}: which star the sender is, a number their game dealt them; null, or nothing, when they are not
//!   shown. A game sends it when it comes into the world and when its person changes it. A person whose game never
//!   does is not shown: nothing here knows of them.
//! - `game_map_suns_request`, from somebody in the world: every sun there is, answered to them alone with `game_map_suns`
//!   {suns, next_s}.
//!
//! WHAT NOBODY IS TOLD. Whose a star is. Where its person stands: a sun floats over a street somewhere in a part of the
//! ship with at least 50 homes (`humanity_ship::floor_map::suns`), so that one coming to rest every evening says
//! nothing of who lives where. When somebody came, went or walked: the list is made anew once a minute, everybody in
//! it dealt a new spot at the same moment, and is the same for all who ask in between. Whoever hides their star
//! is gone from it at the next. Nothing of this is stored, and no log line names a star.

use std::collections::HashMap;
use std::sync::Arc;

use humanity_ship::floor_map::{on_ring, ring_zeros, suns, FloorMapFile, Sun, SUNS_ANSWER, STAR};

use super::game_state::GameWorld;
use super::move_check::relay_now_s;
use super::msg_handlers::{perception_rate_allows, send_game_private};
use crate::relay::relay::RelayState;

/// `GameWorld::map_suns`.
#[derive(Debug, Default)]
pub struct MapSuns {
    /// None until somebody asks: read once. Err: no file that reads, and so no suns.
    file: Option<Result<FloorMapFile, String>>,
    /// Which star each person in the world is, by their key.
    stars: HashMap<String, u64>,
    /// The list as everybody is told it, and until when, relay seconds.
    shown: Vec<Sun>,
    until_s: f64,
}

/// One message of a game about the suns.
pub async fn handle(state: &Arc<RelayState>, my_key: &str, kind: &str, raw: &serde_json::Value) {
    if kind == STAR {
        let star = raw.get("star").and_then(serde_json::Value::as_u64);
        state.game_world.write().await.set_star(my_key, star);
        return;
    }
    if !perception_rate_allows(state, my_key, "map_suns") {
        return;
    }
    if let Some(answer) = state.game_world.write().await.suns_for(my_key, relay_now_s()) {
        send_game_private(state, my_key, &answer).await;
    }
}

impl GameWorld {
    /// `my_key` is this star from now on, or none. Only for somebody in the world.
    fn set_star(&mut self, my_key: &str, star: Option<u64>) {
        match star.filter(|_| self.find_player_entity(my_key).is_some()) {
            Some(star) => self.map_suns.stars.insert(my_key.to_string(), star),
            None => self.map_suns.stars.remove(my_key),
        };
    }

    /// The suns as everybody is told them, for somebody in the world.
    fn suns_for(&mut self, my_key: &str, now_s: f64) -> Option<serde_json::Value> {
        self.find_player_entity(my_key)?;
        if now_s >= self.map_suns.until_s {
            self.deal_suns(now_s);
        }
        let next_s = (self.map_suns.until_s - now_s).ceil().max(1.0) as u32;
        Some(serde_json::json!({ "type": SUNS_ANSWER, "suns": self.map_suns.shown, "next_s": next_s }))
    }

    fn deal_suns(&mut self, now_s: f64) {
        let file = self.map_suns.file.get_or_insert_with(|| {
            let read = FloorMapFile::load(std::path::Path::new("data"));
            if let Err(why) = &read {
                tracing::warn!("Game: {why}: no suns on the floor map");
            }
            read
        });
        let Ok(file) = file else {
            (self.map_suns.shown, self.map_suns.until_s) = (Vec::new(), now_s + 60.0);
            return;
        };
        let here: HashMap<&str, [f32; 3]> = self.entities.values().filter(|e| e.entity_type == "player").filter_map(|e| Some((e.owner.as_deref()?, e.position))).collect();
        // Whoever left is forgotten.
        self.map_suns.stars.retain(|key, _| here.contains_key(key.as_str()));
        let sp = &self.ship_plots;
        let zeros = ring_zeros(&sp.rings, sp.plots.iter().map(|p| (p.id.as_str(), p.origin)));
        let people: Vec<(u64, (u64, f64, f64))> = self
            .map_suns
            .stars
            .iter()
            .filter_map(|(key, star)| {
                let at = here.get(key.as_str())?;
                Some((*star, on_ring(&sp.rings, &zeros, glam::Vec3::from(*at))?))
            })
            .collect();
        self.map_suns.shown = suns(&sp.rings, &people, file, rand::random::<f64>);
        self.map_suns.until_s = now_s + f64::from(file.suns.every_s);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(world: &mut GameWorld, key: &str, now_s: f64) -> Option<Vec<Sun>> {
        world.suns_for(key, now_s).map(|a| serde_json::from_value(a["suns"].clone()).expect("suns"))
    }

    fn door(world: &GameWorld, id: &str) -> [f32; 3] {
        let p = world.ship_plots.plot(id).expect("a plot").origin;
        [p.0 + 5.0, p.1 + 1.7, p.2 + 5.0]
    }

    /// A PERSON IS SHOWN ONLY AS A STAR, AND ONLY WHEN THEIR GAME SAYS WHICH: the list has no key and no place of theirs,
    /// changes for everybody at once and once a minute, forgets whoever hid or left, and is for people in the world alone.
    #[test]
    fn the_suns_change_together_once_a_minute_and_name_nobody() {
        let mut world = GameWorld::new();
        assert!(!world.ship_plots.rings.is_empty(), "the ship and its rings");
        for (key, id) in [("aa11", "r0-32-0"), ("bb22", "r0-18-0"), ("cc33", "r0-28-0")] {
            let at = door(&world, id);
            world.spawn_player(key, at);
        }
        world.set_star("aa11", Some(501));
        world.set_star("bb22", Some(17));
        world.set_star("dd44", Some(9));
        let first = shown(&mut world, "cc33", 1000.0).expect("they are in the world");
        assert_eq!(first.iter().map(|s| s.star).collect::<Vec<_>>(), [17, 501], "whoever said which star they are, and is here");
        let text = world.suns_for("cc33", 1000.0).unwrap().to_string();
        for word in ["aa11", "bb22", "cc33", "r0-", "Player"] {
            assert!(!text.contains(word), "{word} is told: {text}");
        }
        assert_eq!(world.suns_for("ee55", 1000.0), None, "nobody outside the world is told");

        // Somebody walks, somebody hides, somebody comes out: nothing of it shows before the minute is over.
        let there = door(&world, "r0-48-0");
        let id = world.find_player_entity("aa11").unwrap();
        world.update_position(id, there, [0.0, 0.0, 0.0, 1.0]);
        world.set_star("bb22", None);
        world.set_star("cc33", Some(3));
        assert_eq!(shown(&mut world, "aa11", 1059.0).unwrap(), first);
        let second = shown(&mut world, "aa11", 1060.0).unwrap();
        assert_eq!(second.iter().map(|s| s.star).collect::<Vec<_>>(), [3, 501]);
        assert_ne!((second[1].along, second[1].round), (first[1].along, first[1].round), "dealt a new spot");
        world.despawn_player("cc33");
        assert_eq!(shown(&mut world, "aa11", 1121.0).unwrap().len(), 1, "gone with their person");
        assert!(!world.map_suns.stars.contains_key("cc33"), "and forgotten");
    }

    /// Where the person stands and where their sun does are not the same place, however often it is dealt: over 200 deals it never
    /// comes nearer to their door than chance has it.
    #[test]
    fn a_sun_does_not_give_its_persons_place_away() {
        let mut world = GameWorld::new();
        let at = door(&world, "r0-18-0");
        world.spawn_player("aa11", at);
        world.set_star("aa11", Some(1));
        let sp = world.ship_plots.clone();
        let (_, along, round) = on_ring(&sp.rings, &ring_zeros(&sp.rings, sp.plots.iter().map(|p| (p.id.as_str(), p.origin))), glam::Vec3::from(at)).unwrap();
        let street = |along: f64| ((along - sp.rings[0].margin_m) / 74.0).round();
        let mut own = 0;
        for n in 0..200 {
            let s = shown(&mut world, "aa11", 1000.0 + 60.0 * f64::from(n)).unwrap()[0];
            own += usize::from((street(s.along) - street(along)).abs() < 1.0 && (s.round - round).abs() < 40.0);
        }
        // Two of the 56 homes face that stretch of street: 7 of 200 by chance.
        assert!(own < 25, "{own} of 200 at their own door");
    }
}
