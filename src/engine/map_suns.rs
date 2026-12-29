//! THE PEOPLE ON THE TOWN SQUARE'S FLOOR MAP, each a small sun over it (docs/design/ship-homes-and-logistics.md
//! section 10.4, 2026-12-23). The operator: "players could show up as little stars on the map in town center.. A little 20 sided
//! sphere like 5cm diameter"; and "people can be anonymous by default."
//!
//! A person's star is one number, dealt when their character is first in the world and kept with their look
//! (`Appearance::star`); how it looks is renderer/player_suns.rs. On a server this game says which star it is, or that it is not to be
//! shown, and asks for the list while somebody is near the map; the server says no more than stars and streets
//! (relay/handlers/map_suns.rs has what nobody is told). In a person's own world the map shows their own sun, dealt the
//! same way.
//!
//! A new list comes over the map slowly: each sun goes out, waits its turn and comes in at its new spot, so that nothing on
//! the map ever changes all at once.

use std::time::{Duration, Instant};

use glam::Vec3;
use humanity_ship::floor_map::{on_ring, ring_zeros, suns, FloorMap, Sun, STAR, SUNS_ANSWER, SUNS_REQUEST};

use crate::engine::state::EngineState;
use crate::renderer::player_suns::Standing;

/// A sun comes in, and goes out, over this long, and all of them have had their turn after so long, seconds.
const FADE_S: f32 = 1.2;
const TURNS_S: f32 = 8.0;
/// A map further off than this has no suns: a sun is 5 cm.
const SEEN_M: f32 = 90.0;
/// An answer that does not come is asked for again after this.
const ANSWER_WITHIN: Duration = Duration::from_secs(10);
/// More than so many are not drawn, whatever a server says.
const MOST: usize = 2_000;

/// `EngineState::map_suns`.
#[derive(Default)]
pub(crate) struct MapSuns {
    /// What this server was last told of this person's star. None: nothing yet.
    told: Option<Option<u64>>,
    /// When the list is asked for, or dealt, next. None: at once.
    next: Option<Instant>,
    sky: Sky,
}

/// The suns as they come and go. Pure.
#[derive(Default, Debug)]
struct Sky(Vec<Shown>);

#[derive(Debug, Clone, PartialEq)]
struct Shown {
    sun: Sun,
    there: f32,
    /// Seconds until it starts to come or go.
    waits: f32,
    goes: bool,
}

impl Sky {
    /// A new list: whoever is not at the same spot in it goes, and then the new ones come, each star at its own moment.
    fn take(&mut self, mut list: Vec<Sun>) {
        list.truncate(MOST);
        let turn = |star: u64| (star.wrapping_mul(0x9e37_79b9_7f4a_7c15) >> 40) as f32 / (1u32 << 24) as f32 * TURNS_S;
        for s in &mut self.0 {
            if let Some(i) = list.iter().position(|l| *l == s.sun && !s.goes) {
                list.swap_remove(i);
            } else if !s.goes {
                (s.goes, s.waits) = (true, turn(s.sun.star));
            }
        }
        self.0.extend(list.into_iter().map(|sun| Shown { sun, there: 0.0, waits: turn(sun.star) + FADE_S, goes: false }));
    }

    /// `dt` seconds on. True when any of them is not as it was.
    fn step(&mut self, dt: f32) -> bool {
        let mut changed = false;
        for s in &mut self.0 {
            if s.waits > 0.0 {
                s.waits -= dt;
                continue;
            }
            let was = s.there;
            s.there = (s.there + if s.goes { -dt } else { dt } / FADE_S).clamp(0.0, 1.0);
            changed |= s.there != was;
        }
        self.0.retain(|s| !s.goes || s.there > 0.0 || s.waits > 0.0);
        changed
    }

    /// Where they stand, on each map whose corner is in `corners`, in the home's metres.
    fn standing(&self, map: &FloorMap, corners: &[Vec3]) -> Vec<Standing> {
        let on = |s: &Shown| {
            let (x, z) = map.place(s.sun.ring, s.sun.along, s.sun.round)?;
            Some(Vec3::new(x as f32, s.sun.high as f32, z as f32))
        };
        let there = self.0.iter().filter(|s| s.there > 0.0).filter_map(|s| Some((s, on(s)?)));
        there.flat_map(|(s, at)| corners.iter().map(move |c| Standing { seed: s.sun.star, at: *c + at, there: s.there })).collect()
    }
}

/// The server's list, and in how many seconds there is a new one. None: not that message. A sun that is nowhere on a
/// map is left out by `Sky::standing`.
fn read(v: &serde_json::Value) -> Option<(Vec<Sun>, u64)> {
    if v.get("type")?.as_str()? != SUNS_ANSWER {
        return None;
    }
    let list = v.get("suns").and_then(serde_json::Value::as_array).into_iter().flatten().take(MOST);
    let list = list.filter_map(|s| serde_json::from_value::<Sun>(s.clone()).ok()).map(|s| Sun { high: s.high.clamp(0.0, 1.0), ..s }).collect();
    Some((list, v.get("next_s").and_then(serde_json::Value::as_u64).unwrap_or(60).clamp(5, 600)))
}

/// A message of the server's, if it is this one (engine/net_route.rs).
pub(crate) fn hear(state: &mut EngineState, v: &serde_json::Value) -> bool {
    let Some((list, next_s)) = read(v) else { return false };
    state.map_suns.sky.take(list);
    // A little after it is there, and not everybody at one moment.
    state.map_suns.next = Some(Instant::now() + Duration::from_secs_f64(next_s as f64 + rand::random::<f64>() * 3.0));
    true
}

/// This person's star: dealt now when their character has none, and kept with their look.
fn own_star(state: &mut EngineState) -> u64 {
    let player = &mut state.gui_state.player;
    if player.appearance.star == 0 {
        player.appearance.star = rand::random::<u64>().max(1);
        player.appearance_dirty = true;
    }
    player.appearance.star
}

/// Once a frame, after the map's own tick.
pub(crate) fn tick(state: &mut EngineState, dt: f32) {
    let shown = state.gui_state.prefs.settings.star_on_map;
    if !state.game_welcomed {
        state.map_suns.told = None;
    } else {
        let star = shown.then(|| own_star(state));
        if state.map_suns.told != Some(star) {
            if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
                ws.send(&serde_json::json!({ "type": STAR, "star": star }).to_string());
                state.map_suns.told = Some(star);
            }
        }
    }
    if state.gui_state.build.showroom_active {
        card(state);
    }
    let near = state.gui_state.homes.floor_map.near && state.floor_map.map().is_some();
    if !near {
        if !state.map_suns.sky.0.is_empty() {
            (state.map_suns.sky, state.map_suns.next) = (Sky::default(), None);
            state.effects.player.suns.stand(Vec::new());
        }
        return;
    }
    if state.map_suns.next.is_none_or(|at| Instant::now() >= at) {
        ask_or_deal(state, shown);
    }
    let changed = state.map_suns.sky.step(dt);
    // reuse: site: with the switch off the suns are stood anew every frame, come or gone or not.
    if !changed && humanity_core::reuse::enabled() {
        return;
    }
    let Some((map, file)) = state.floor_map.map() else { return };
    let eye = state.home_frame().to_home(state.camera.position);
    let up = Vec3::Y * file.rise_m as f32;
    let maps: Vec<Vec3> = state.floor_map.squares().iter().filter(|c| c.distance(eye) < SEEN_M).map(|c| *c + up).collect();
    let standing = state.map_suns.sky.standing(map, &maps);
    state.effects.player.suns.stand(standing);
}

/// Their star as the character page says it (gui/pages/showroom.rs `draw_star`).
fn card(state: &mut EngineState) {
    let star = own_star(state);
    state.gui_state.player.star_card = state.effects.player.suns.star(star).map(|s| (s.kind, (s.temperature_k / 100.0).round() as u32 * 100, s.color));
}

/// Ask the server for the list; in a person's own world deal their own sun a spot.
fn ask_or_deal(state: &mut EngineState, shown: bool) {
    if state.game_welcomed {
        if let Some(ws) = state.gui_state.chat.ws_client.as_ref() {
            ws.send(&serde_json::json!({ "type": SUNS_REQUEST }).to_string());
        }
        state.map_suns.next = Some(Instant::now() + ANSWER_WITHIN);
        return;
    }
    let star = shown.then(|| own_star(state));
    let eye = state.home_frame().to_home(state.camera.position);
    let (Some((_, file)), Some(ship)) = (state.floor_map.map(), state.gui_state.build.ship_structure.as_ref()) else { return };
    let zeros = ring_zeros(&ship.rings, ship.plots.iter().map(|p| (p.id.as_str(), p.origin)));
    let at = on_ring(&ship.rings, &zeros, eye);
    let people: Vec<_> = star.zip(at).into_iter().collect();
    let list = suns(&ship.rings, &people, file, rand::random::<f64>);
    let every = Duration::from_secs(u64::from(file.suns.every_s));
    state.map_suns.sky.take(list);
    state.map_suns.next = Some(Instant::now() + every);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sun(star: u64, along: f64) -> Sun {
        Sun { star, ring: 0, along, round: 400.0, high: 0.2 }
    }

    /// A NEW LIST NEVER CHANGES THE MAP AT ONCE: every sun fades, none faster than its 1.2 seconds, they take their turns
    /// over eight, one that stays where it was is left alone, and nobody is over the map twice at one moment.
    #[test]
    fn suns_come_and_go_slowly_and_each_in_its_turn() {
        let mut sky = Sky::default();
        let first: Vec<Sun> = (1..=200).map(|n| sun(n, 8.0 + 74.0 * (n % 30) as f64)).collect();
        sky.take(first.clone());
        let dt = 1.0 / 60.0;
        let mut second = first.clone();
        for s in second.iter_mut().skip(1) {
            s.along += 74.0;
        }
        let mut before: Vec<Shown> = Vec::new();
        for frame in 0..60 * 24 {
            if frame == 60 * 12 {
                assert!(sky.0.len() == 200 && sky.0.iter().all(|s| s.there == 1.0), "all of them have come");
                sky.take(second.clone());
            }
            sky.step(dt);
            let light = |of: &[Shown], s: &Shown| of.iter().find(|b| b.sun == s.sun).map_or(0.0, |b| b.there);
            let steps: Vec<f32> = sky.0.iter().map(|s| (s.there - light(&before, s)).abs()).collect();
            assert!(steps.iter().all(|d| *d <= dt / FADE_S + 1e-5), "no faster than 1.2 s: frame {frame}");
            assert!(steps.iter().filter(|d| **d > 0.0).count() < 90, "never all at once: frame {frame}");
            for star in [2, 77, 200] {
                assert!(sky.0.iter().filter(|s| s.sun.star == star && s.there > 0.0).count() <= 1, "star {star} twice, frame {frame}");
            }
            before = sky.0.clone();
        }
        assert_eq!(sky.0.len(), 200);
        assert!(sky.0.iter().all(|s| s.there == 1.0 && second.contains(&s.sun)), "all of them at their new spots");
        assert!(!sky.step(dt), "and then nothing changes");
    }

    /// What a server sends is read with care: rows that are none are left out, and heights and times stay within bounds.
    #[test]
    fn a_list_is_read_with_care() {
        let v = serde_json::json!({ "type": SUNS_ANSWER, "next_s": 0, "suns": [
            { "star": u64::MAX, "ring": 0, "along": 40.0, "round": 12.5, "high": 90.0 }, { "star": -1 }, "sun",
        ] });
        let (list, next_s) = read(&v).unwrap();
        assert_eq!((list.len(), list[0].star, list[0].high, next_s), (1, u64::MAX, 1.0, 5));
        assert_eq!(read(&serde_json::json!({ "type": "game_home" })), None);
        assert_eq!(read(&serde_json::json!({ "type": SUNS_ANSWER })), Some((Vec::new(), 60)));
    }
}
