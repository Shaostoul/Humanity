//! From ship/ship_structure.rs (`storey_fields_tests`): an older game is refused as another ship, by
//! the engine's welcome check (`home_plot::plan_welcome`).

use humanity_ship::ship_structure::*;
use glam::Vec3;

/// AN OLDER GAME IS REFUSED AS ANOTHER SHIP (ship homes increment 7): growing the homestead
/// plots changed the ship's hash, and the game's welcome check (engine/home_plot.rs
/// `plan_welcome`) refuses any relay whose hash is not its own, in the one plain sentence,
/// without giving up a plot. Both ways round: a game built before the plots grew (its ship is
/// this one with 3 m homestead plots, whose hash is the Wave 0 pin, the hash of the ship file
/// before increment 7) meeting a relay running this file, and this game meeting an older relay.
/// The same ship is never refused as another.
///
/// Proven green 2026-10-20 (the existing behaviour, held with the new hash): the refusal does
/// not depend on which way the hash moved.
///
/// Since the seed ship was deleted on 2026-12-18 the older ship is the generated one with its
/// homestead plots 3 m tall, as an older game's were: its hash is not this ship's. (Until then it
/// was the seed ship's file before increment 7, pinned at "effbdfbec3360115", and without General
/// Services, which came on 2026-11-21.)
#[cfg(feature = "native")]
#[test]
fn an_older_game_is_refused_as_another_ship() {
    use crate::engine::home_plot::{plan_welcome, WelcomeContext, WelcomeHome};
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let now = ShipStructure::load_and_assemble_shipped(&data, None).expect("the shipped ship assembles");
    let mut older = now.clone();
    for p in older.plots.iter_mut().filter(|p| p.kind == "homestead") {
        p.size.1 = 3.0;
    }
    assert_ne!(older.ship_hash(), now.ship_hash(), "the older game's ship is another ship");
    let welcome = |hash: &str| serde_json::json!({ "type": "game_welcome", "player_id": 7, "world_snapshot": [], "home_plot": null, "ship": { "id": now.id, "hash": hash }, "rejoin": false });
    let ctx = WelcomeContext { arrived_on: None, server: "http://127.0.0.1:3210", camera: Vec3::new(53.5, 1.7, 40.5), data_dir: None, other_kind: None };
    for (what, game, relay) in [("an older game, this relay", &older, now.ship_hash()), ("this game, an older relay", &now, older.ship_hash())] {
        match plan_welcome(Some(game), &welcome(&relay), &ctx) {
            WelcomeHome::Refuse { sentence, give_up_plot } => {
                assert_eq!(sentence, OTHER_SHIP_SENTENCE, "{what}");
                assert!(!give_up_plot, "{what}: a plot that is not ours to give");
            }
            other => panic!("{what}: another ship must be refused: {other:?}"),
        }
    }
    assert!(!matches!(plan_welcome(Some(&now), &welcome(&now.ship_hash()), &ctx), WelcomeHome::Refuse { .. }), "the same ship is not refused");
}

/// A SHIP WITH ITS WALLS ELSEWHERE IS COME INTO, AND SAID (2027-01-02; `humanity_ship::same_ship`): a game and a server of
/// two versions meet when what one stands on is the same. Said on arriving and not after a lost connection, and never to
/// somebody who stays out. Seen red with one fingerprint for everything: the game refused the welcome.
#[cfg(feature = "native")]
#[test]
fn a_ship_with_its_walls_elsewhere_is_come_into_and_said() {
    use crate::engine::home_plot::{built_otherwise, plan_welcome, WelcomeContext, WelcomeHome};
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let ours = ShipStructure::load_and_assemble_shipped(&data, None).expect("the shipped ship assembles");
    let mut theirs = ours.clone();
    theirs.zones.iter_mut().find(|z| z.id != HOME_ZONE_ID && !z.body.walls.is_empty()).expect("a place with walls").body.walls.remove(0);
    let welcome = |ship: &ShipStructure| serde_json::json!({ "type": "game_welcome", "player_id": 7, "world_snapshot": [], "home_plot": null, "ship": ship.named() });
    let ctx = WelcomeContext { arrived_on: None, server: "http://127.0.0.1:3210", camera: Vec3::new(53.5, 1.7, 40.5), data_dir: None, other_kind: None };
    let (same, other) = (welcome(&ours), welcome(&theirs));
    let plan = plan_welcome(Some(&ours), &other, &ctx);
    assert!(matches!(plan, WelcomeHome::Guest { .. }), "one wall shuts somebody out: {plan:?}");
    assert!(built_otherwise(Some(&ours), &other, &plan, true).is_some_and(|words| words.contains("walk through a wall")));
    assert_eq!(built_otherwise(Some(&ours), &other, &plan, false), None, "said again after a lost connection");
    assert_eq!(built_otherwise(Some(&ours), &same, &plan, true), None, "said of the same ship");
    let refused = WelcomeHome::Refuse { sentence: String::new(), give_up_plot: false };
    assert_eq!(built_otherwise(Some(&ours), &other, &refused, true), None, "said to somebody who stays out");
}

/// A NEWER VERSION IS NAMED ONLY WHEN THERE IS ONE (2027-01-02): with the newest game, the sentence sent people to an update that did not
/// exist. Every other refusal is said as it is.
///
/// Seen red 2027-01-02 with the one sentence for all: "a newer version" was named with none there.
#[cfg(feature = "native")]
#[test]
fn another_ship_names_a_newer_version_only_when_there_is_one() {
    use crate::engine::home_plot::{no_ship, ship_mismatch};
    use crate::gui::areas::world_people::refusal_now;
    use crate::updater::UpdateState as U;
    let there = U::Available { version: "9.0.0".into(), download_url: String::new(), release_notes: String::new(), asset_size: 1 };
    let t = humanity_core::i18n::t;
    for (state, words) in [(there, "shared_world.other_ship_newer"), (U::Ready { version: "9.0.0".into() }, "shared_world.other_ship_newer"), (U::UpToDate, "shared_world.other_ship_wait"), (U::Idle, "shared_world.other_ship")] {
        assert_eq!(refusal_now(ship_mismatch(), &state), t(words));
        assert_eq!(refusal_now(no_ship(), &state), no_ship());
    }
    assert!(t("shared_world.other_ship_newer").contains("newer version is there") && t("shared_world.other_ship_wait").contains("no newer version"));
}
