//! What the dev IPC reports of the player's body (2026-10-20): health, the wounds on it, and the
//! landings the walk handed to it. Permanent dev tooling.
//!
//! WHY IT EXISTS. Falls (crates/humanity-systems/src/falls.rs) shipped with unit tests and nothing that looked at
//! the running game: `player_landed` wrote no log line and no probe said what health or wounds
//! the player had, so a rig could not see a fall reach the body at all. This is what
//! scripts/verify-falls.js reads (judged by scripts/lib/falls-judge.js):
//!   - the home session's `vitals` (src/engine/ipc.rs `home_session_core`) carries `health`,
//!     `health_max` and `wounds` beside the satiation and hydration it always had;
//!   - every recorder frame carries `health`, so a rig sees WHEN health fell against the camera's
//!     drop on the same frame clock;
//!   - the recorder's done JSON carries `falls`: how many landings lib.rs took from the walk and
//!     handed to the body (`CameraController::take_landing`), the last one's speed, the Illness
//!     and injury mode, the walk's gravity, and whether dev flight was on; on a planet's ground
//!     also the body's name, with the gravity the PLANET walk pulled with (not the ship's), and
//!     whether a camera park still pins the eye (`probe_hold`, one of the planet exemptions);
//!   - every recorder frame on a planet's ground carries `planet_r`, the eye's distance from the
//!     body's centre (f64 metres): the height a planet fall is measured in, since the camera's y
//!     is not "up" there;
//!   - the showcase `illness` verb sets Settings > Gameplay > Illness and injury, as its radio does.
//!
//! The ECS is read, not the HUD's copy: the HUD can lag a frame or be fed by another path, and
//! the question a rig asks is what the body itself holds.

use humanity_core::ecs::components::{Controllable, Dead, Health, StatusEffects};
use humanity_systems::status_effects::StatusEffectRegistry;

/// The player's health now: the one Controllable with a Health that is not dead. None with no
/// living player (before the world loads, on the death screen).
pub(crate) fn health(world: &hecs::World) -> Option<(f32, f32)> {
    world
        .query::<(&Controllable, &Health, Option<&Dead>)>()
        .iter()
        .find(|(_, _, dead)| dead.is_none())
        .map(|(_, h, _)| (h.current, h.max))
}

/// The wounds on the player now (`wound` rows of status_effects.csv, crates/humanity-systems/src/wounds.rs): each
/// one's id, the name the game shows for it and the seconds it has left (game seconds, as a
/// wound counts them). Without a registry nothing can be told to be a wound, so the list is
/// empty and `registry` in `body_json` says so.
pub(crate) fn wounds(world: &hecs::World, registry: Option<&StatusEffectRegistry>) -> Vec<serde_json::Value> {
    let Some(reg) = registry else { return Vec::new() };
    let mut q = world.query::<(hecs::Entity, (&Controllable, &StatusEffects, Option<&Dead>))>();
    let Some((_, (_, effects, _))) = q.iter().find(|(_, (_, _, dead))| dead.is_none()) else {
        return Vec::new();
    };
    effects
        .active
        .iter()
        .filter_map(|a| {
            let def = reg.get(&a.id)?;
            (def.kind == humanity_systems::wounds::WOUND).then(|| {
                serde_json::json!({ "id": a.id, "name": def.name, "remaining_s": a.remaining })
            })
        })
        .collect()
}

/// The home session's `vitals`: the satiation and hydration it has always carried (the HUD's,
/// unchanged), and the body's health and wounds from the ECS.
pub(crate) fn vitals_json(
    satiation: f32,
    hydration: f32,
    world: &hecs::World,
    data: &humanity_core::hot_reload::data_store::DataStore,
) -> serde_json::Value {
    let registry = data.get::<StatusEffectRegistry>("status_effect_registry");
    let hp = health(world);
    serde_json::json!({
        "satiation": satiation,
        "hydration": hydration,
        "health": hp.map(|h| h.0),
        "health_max": hp.map(|h| h.1),
        "wounds": wounds(world, registry),
        // False when no status effect registry loaded: then `wounds` is empty because nothing
        // could be named a wound, not because there are none.
        "registry": registry.is_some(),
    })
}

/// The recorder's `falls` block (pure): `landings` is `CameraController::landings_taken`;
/// `gravity_m_s2` the gravity of the walk the player is on (the planet's when `planet` names
/// one); `probe_hold` whether a camera park still pins the eye (one of the planet walk's
/// exemptions, so a rig must see it gone before a planet fall can count); `climb_m_s`
/// [`planet_climb_m_s`].
#[allow(clippy::too_many_arguments)]
pub(crate) fn falls_core(
    landings: (u32, Option<f32>),
    illness_level: &str,
    gravity_m_s2: f32,
    flying: bool,
    aboard: bool,
    planet: Option<&str>,
    probe_hold: bool,
    climb_m_s: f32,
) -> serde_json::Value {
    serde_json::json!({
        "landings": landings.0,
        "last_m_s": landings.1,
        "mode": illness_level,
        "gravity_m_s2": gravity_m_s2,
        "flying": flying,
        "aboard": aboard,
        "planet": planet,
        "probe_hold": probe_hold,
        "climb_m_s": climb_m_s,
    })
}

/// How fast holding Space lifts the player off a planet's ground, m/s: on a planet Space is a
/// climb at the walk's own speed (lib.rs `walk_speed`: the controller's speed and its multiplier,
/// which carries every wound's limp and the gear worn, the wheel's gear, a carried load's share of
/// walking) times a load's share of the jump (`surface_move::carry_gated_radial`). A rig reads it
/// to hold Space long enough to rise a given height: a sprained and a broken ankle together climb
/// at 30% of an unhurt body (verify-falls' planet legs come after the legs aboard that broke them).
pub(crate) fn planet_climb_m_s(c: &crate::renderer::camera::CameraController) -> f32 {
    let gear = (c.fly_speed_mult as f64).clamp(1.0, crate::engine::frame_lock::SURFACE_SPEED_MULT_MAX) as f32;
    (c.speed * c.speed_multiplier).max(0.0) * gear * c.carry_speed_factor.clamp(0.0, 1.0) * c.jump_scale.clamp(0.0, 1.0)
}

/// Where the planet walk has the player this frame (2026-10-20, verify-falls' planet legs): the
/// body, the eye's distance from its centre (the frame lock's anchor, metres, f64: the height a
/// fall on a planet is measured in) and the gravity the walk pulled with this frame (lib.rs
/// `g_now`, `PlanetDef::gravity_at`). None aboard and off a planet's walk band: lib.rs clears
/// `surface_gravity_now` every frame and only the planet walk sets it, so Some means the planet
/// walk ran this frame.
pub(crate) fn planet_walk(state: &crate::engine::state::EngineState) -> Option<(String, f64, f32)> {
    let g = state.gui_state.world.surface_gravity_now?;
    if state.aboard_station || !state.surface_walk_band {
        return None;
    }
    let body = state.frame_lock_body.clone()?;
    Some((body, state.frame_lock_anchor.length(), g))
}

/// The recorder's `falls` block for the running game (see the module doc). On a planet the
/// gravity is the planet walk's own this frame, not the ship's (`interior_gravity`), so a rig
/// judges a planet landing against the gravity that made it.
pub(crate) fn falls_json(state: &crate::engine::state::EngineState) -> serde_json::Value {
    let flying = state.controller.fly_mode || state.gui_state.world_dev.cheat_fly_mode || state.gui_state.world_dev.cheat_hover;
    let planet = planet_walk(state);
    falls_core(
        state.controller.landings_taken(),
        state.gui_state.prefs.settings.level("illness"),
        planet.as_ref().map_or_else(|| state.controller.interior_gravity(), |p| p.2),
        flying,
        state.aboard_station,
        planet.as_ref().map(|p| p.0.as_str()),
        state.probe_hold.is_some(),
        planet_climb_m_s(&state.controller),
    )
}

/// Read a showcase `illness` value: a level of Settings > Gameplay > Illness and injury
/// (data/gameplay/levels.json: `off`, `forgiving`, `realistic`), any case, spaces allowed. None
/// for anything else, so a typo changes nothing.
pub(crate) fn parse_illness_mode(raw: &str) -> Option<String> {
    let v = raw.trim().to_ascii_lowercase();
    crate::gui::gameplay_levels::setting("illness").and_then(|s| s.level(&v)).map(|l| l.id.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn registry() -> StatusEffectRegistry {
        StatusEffectRegistry::from_csv(include_bytes!(concat!(env!("HUMANITY_REPO_ROOT"), "/data/status_effects.csv")))
            .expect("status_effects.csv")
    }

    /// THE PROBE SAYS WHAT THE BODY HOLDS. A player at 90.3 of 100 with a sprained ankle and a
    /// well-fed buff: health and its max as the ECS has them, and the ankle (by its id and the
    /// name the game shows) as the one wound, the buff left out. A dead body and no player report
    /// no health. Seen red 2026-10-20 with `wounds` filtering on `kind == "buff"`: the list held
    /// Well Fed and not the ankle.
    #[test]
    fn the_probe_reports_health_and_the_wounds_by_name() {
        let reg = registry();
        let mut world = hecs::World::new();
        assert_eq!(health(&world), None, "no player, no health");
        let mut effects = StatusEffects::default();
        effects.apply("sprained_ankle", 1_209_600.0);
        effects.apply("well_fed", 600.0);
        let me = world.spawn((Controllable, Health { current: 90.3, max: 100.0 }, effects));
        assert_eq!(health(&world), Some((90.3, 100.0)));
        let w = wounds(&world, Some(&reg));
        assert_eq!(w.len(), 1, "{w:?}");
        assert_eq!(w[0]["id"], "sprained_ankle");
        assert_eq!(w[0]["name"], reg.get("sprained_ankle").unwrap().name.as_str());
        assert!(wounds(&world, None).is_empty(), "no registry: nothing can be named a wound");

        let mut data = humanity_core::hot_reload::data_store::DataStore::new();
        data.insert("status_effect_registry", reg);
        let v = vitals_json(70.0, 80.0, &world, &data);
        assert_eq!((v["satiation"].as_f64(), v["hydration"].as_f64()), (Some(70.0), Some(80.0)), "the old fields unchanged");
        assert!((v["health"].as_f64().unwrap() - 90.3).abs() < 1e-4 && v["health_max"] == 100.0, "{v}");
        assert_eq!((v["wounds"][0]["id"].as_str(), v["registry"].as_bool()), (Some("sprained_ankle"), Some(true)));

        world.insert_one(me, Dead::default()).unwrap();
        assert_eq!(health(&world), None, "a dead body reports no health");
        assert!(wounds(&world, Some(&registry())).is_empty());
    }

    /// THE PROBE IS WIRED INTO THE DEV IPC: the home session's vitals come from here, every
    /// recorder frame carries the health, its done JSON the `falls` block, and the showcase poll
    /// reads the `illness` verb. Without these the functions above are tested and never run.
    #[test]
    fn the_probe_is_wired_into_the_dev_ipc() {
        let src = include_str!("ipc.rs").replace("\r\n", "\n");
        for wired in [
            "\"vitals\": crate::engine::body_probe::vitals_json(gs.world.vitals.satiation, gs.world.vitals.hydration, world, data)",
            "\"health\": crate::engine::body_probe::health(&state.game_world.world)",
            "\"planet_r\": crate::engine::body_probe::planet_walk(state).map(|p| p.1)",
            "\"falls\": crate::engine::body_probe::falls_json(state)",
            // The `illness` verb is the verb table's since the headless sim runner's increment 5
            // (engine/verbs.rs), which the showcase poll takes it through.
            "crate::engine::verbs::take(state, &grab, \"illness\");",
        ] {
            assert!(src.contains(wired), "src/engine/ipc.rs never has {wired}");
        }
        let verbs = include_str!("verbs.rs").replace("\r\n", "\n");
        assert!(verbs.contains("crate::engine::body_probe::parse_illness_mode(&raw)"), "the verb table no longer reads `illness` with parse_illness_mode");
    }

    /// The `falls` block and the `illness` verb's words.
    #[test]
    fn the_falls_block_and_the_illness_words() {
        let v = falls_core((2, Some(7.67)), "realistic", 9.81, false, true, None, false, 5.0);
        assert_eq!((v["landings"].as_u64(), v["mode"].as_str(), v["aboard"].as_bool()), (Some(2), Some("realistic"), Some(true)));
        assert!((v["last_m_s"].as_f64().unwrap() - 7.67).abs() < 1e-4);
        assert_eq!((v["planet"].clone(), v["probe_hold"].as_bool(), v["climb_m_s"].as_f64()), (serde_json::Value::Null, Some(false), Some(5.0)));
        let p = falls_core((1, Some(7.0)), "realistic", 9.81, false, false, Some("earth"), true, 1.5);
        assert_eq!((p["planet"].as_str(), p["probe_hold"].as_bool()), (Some("earth"), Some(true)));
        assert_eq!(falls_core((0, None), "forgiving", 9.81, true, false, None, false, 5.0)["last_m_s"], serde_json::Value::Null);
        assert_eq!(falls_core((0, None), "forgiving", 9.81, true, false, None, false, 5.0)["mode"], "forgiving");
        // The planet climb: the walk's speed with its limp, the gear (at least 1) and a load's
        // shares. A sprained (0.75) and a broken (0.4) ankle climb at 1.5 m/s.
        let mut c = crate::renderer::camera::CameraController::new(5.0, 1.0);
        assert!((planet_climb_m_s(&c) - 5.0).abs() < 1e-6);
        c.speed_multiplier = 0.75 * 0.4;
        assert!((planet_climb_m_s(&c) - 1.5).abs() < 1e-5);
        c.jump_scale = 0.0;
        assert_eq!(planet_climb_m_s(&c), 0.0, "an overloaded body cannot climb");
        assert_eq!(parse_illness_mode(" Realistic ").as_deref(), Some("realistic"));
        assert_eq!(parse_illness_mode("forgiving").as_deref(), Some("forgiving"));
        assert_eq!(parse_illness_mode("OFF").as_deref(), Some("off"), "Off is a level too (2026-11-11)");
        for bad in ["", "real", "1", "on"] {
            assert_eq!(parse_illness_mode(bad), None, "{bad:?}");
        }
    }
}
