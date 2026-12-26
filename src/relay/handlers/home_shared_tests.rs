//! Two people who share a house (home_shared.rs), on the shipped ship and a relay with a database.
use super::*;
use crate::relay::handlers::game_state::JoinWake;
use crate::relay::handlers::shared_build;
use crate::relay::relay::RelayMessage;
use crate::relay::storage::NewPiece;
use glam::Vec3;
use serde_json::json;

const ANNS: &str = "r0-32-0";
const BOS: &str = "r0-46-0";
const DAY: u64 = 86_400;

/// A person with a key that signs: the seed it is made from, and the key.
fn person(n: u8) -> (Vec<u8>, String) {
    let seed = vec![n; 32];
    let signs = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
    (seed, hex::encode(humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&signs).public_key()))
}

struct Two {
    state: Arc<RelayState>,
    rx: tokio::sync::broadcast::Receiver<RelayMessage>,
    ann_seed: Vec<u8>,
    ann: String,
    bo: String,
}

impl Two {
    /// Ann and Bo each have a home.
    fn new(tag: &str) -> Two {
        let state = Arc::new(RelayState::new(Storage::open_temp(&format!("home_shared_{tag}"))));
        let rx = state.broadcast_tx.subscribe();
        let ((ann_seed, ann), (_, bo)) = (person(71), person(72));
        Two { state, rx, ann_seed, ann, bo }
    }

    async fn both_at_home(&self) -> String {
        let ship = self.state.game_world.read().await.ship_plots.ship_id.clone();
        for (key, plot) in [(&self.ann, ANNS), (&self.bo, BOS)] {
            assert_eq!(self.state.db.claim_plot(&ship, &plot_owner_id(key), &[plot], &[plot]).expect("the database answers").as_deref(), Some(plot));
        }
        ship
    }

    /// Ann's permit to `to`, to do `may` at her home, running out `days` from now (less than none: it did).
    fn permit(&self, to: &str, may: PermitMay, days: i64) -> Permit {
        let aud = crate::relay::audience::test_pass_audience(&self.state);
        let (grantee, serial) = (plot_owner_id(to), humanity_protocol::pq_crypto::new_friend_cert_serial().expect("randomness"));
        let expiry = (now_s() as i64 + days * DAY as i64) as u64;
        let sig = humanity_protocol::pq_crypto::build_plot_permit(&self.ann_seed, &aud, ANNS, &grantee, may.as_str(), &serial, expiry, expiry - 30 * DAY).expect("minted");
        Permit { issuer: self.ann.clone(), aud, plot: ANNS.into(), grantee, may, serial, expiry, sig }
    }

    /// Bo's game joins, asking to stand at `at` in Ann's home with `permit`: whether he may, and where he then stands.
    fn bo_wakes(&self, world: &GameWorld, permit: Permit, at: (f32, f32, f32)) -> (bool, Vec3) {
        let wake = JoinWake { place: ANNS.into(), at: Some(at), permit: Some(permit), rest: true };
        let mut join = JoinHome { ship_hash: Some(world.ship_plots.ship_hash.clone()), wake: Some(wake), ..Default::default() };
        lives_there(&self.state, world, &self.bo, &mut join);
        let home = world.assign_home(&self.state.db, &self.bo, &join);
        assert_eq!(home.plot.as_ref().map(|p| p.id.as_str()), Some(BOS), "his own home is his all the while");
        (join.lives_in.is_some(), Vec3::from(home.spawn))
    }

    /// What the server told `key` in messages of `kind` since the last look (which forgets everybody's).
    fn told(&mut self, key: &str, kind: &str) -> Vec<serde_json::Value> {
        let mut told = Vec::new();
        while let Ok(m) = self.rx.try_recv() {
            let RelayMessage::GameTo { to, message } = m else { continue };
            let v: serde_json::Value = serde_json::from_str(message.trim_start_matches("__game__:")).expect("a game message");
            if to.contains(key) && v["type"] == kind {
                told.push(v);
            }
        }
        told
    }
}

/// WHOEVER LIVES WITH SOMEBODY WAKES IN THEIR HOME, where they asked, and the gate knows it. A permit to come in or to build
/// is none to live there; nor is one made out to somebody else, one that ran out, or one whose holder was shown out: then
/// they stand at their own door, as ever.
#[tokio::test]
async fn whoever_lives_with_somebody_wakes_there() {
    let two = Two::new("wakes");
    two.both_at_home().await;
    let mut world = two.state.game_world.write().await;
    let there = world.ship_plots.plot(ANNS).expect("her home").clone();
    let own_door = world.ship_plots.plot(BOS).expect("his home").arrival(None);
    let at = (30.0, 0.0, 47.0);
    let pod = there.home_to_ship(Vec3::new(30.0, humanity_ship::ship_structure::SPAWN_EYE_HEIGHT_M, 47.0));

    let live = two.permit(&two.bo, PermitMay::Live, 30);
    assert_eq!(two.bo_wakes(&world, live.clone(), at), (true, pod));
    assert_eq!(two.bo_wakes(&world, live.clone(), (30.0, 0.0, 470.0)).1, own_door, "nowhere in her home");
    for (what, permit) in [
        ("to build", two.permit(&two.bo, PermitMay::Build, 30)),
        ("to build, made into one to live there", Permit { may: PermitMay::Live, ..two.permit(&two.bo, PermitMay::Build, 30) }),
        ("made out to Cy", two.permit("c0c0c0", PermitMay::Live, 30)),
        ("that ran out", two.permit(&two.bo, PermitMay::Live, -1)),
    ] {
        assert_eq!(two.bo_wakes(&world, permit, at), (false, own_door), "a permit {what}");
    }
    let me = world.spawn_player(&two.bo, pod.to_array());
    let wake = JoinWake { place: ANNS.into(), at: Some(at), permit: Some(live.clone()), rest: true };
    let asked = |lives_in: Option<&str>| JoinHome { wake: Some(wake.clone()), lives_in: lives_in.map(str::to_string), ..Default::default() };
    at_home_there(&mut world, me, &asked(None));
    assert_eq!(world.shut_home(me, pod, false, relay_now_s()).as_deref(), Some(ANNS), "a join that names her home lets nobody in by itself");
    at_home_there(&mut world, me, &asked(Some(ANNS)));
    assert_eq!(world.shut_home(me, pod, false, relay_now_s()), None);
    world.home_doors.change().show_out(&two.bo, &plot_owner_id(&two.ann), ANNS, relay_now_s());
    assert_eq!(two.bo_wakes(&world, live, at), (false, own_door), "she showed him out");
}

/// THEIR THINGS GO HOME WITH THEM, and only theirs: from the home as it stands now, also after its person moved house, and
/// what was packed with it when it went. The permit may have run out, but has to be one to live there. Asking twice
/// loses nothing, and what their game has put away is gone from the server.
#[tokio::test]
async fn what_somebody_built_goes_home_with_them() {
    let mut two = Two::new("things");
    let ship = two.both_at_home().await;
    let (ann, bo) = (two.ann.clone(), two.bo.clone());
    // Ann has moved since she gave the permit: her home, and all that stands on it, is somewhere else.
    let moved = "r0-30-0";
    two.state.db.release_plot(&ship, &plot_owner_id(&ann)).unwrap();
    assert!(two.state.db.claim_plot(&ship, &plot_owner_id(&ann), &[moved], &[moved]).unwrap().is_some());
    let piece = |plot: &str, owner: &str, x: f32| NewPiece {
        world_id: ship.clone(), frame: plot_frame_id(plot), blueprint_id: "wood_foundation".into(), position: [x, 0.0, 20.0], rotation: [0.0, 0.0, 0.0, 1.0], scale: [4.0, 0.2, 4.0], owner_did: plot_owner_id(owner), placed_at_ms: 1,
    };
    let add = |plot: &str, owner: &str, x: f32| two.state.db.insert_world_piece(&piece(plot, owner, x)).unwrap();
    let (hers, his, at_his_own, packed) = (add(moved, &ann, 6.0), add(moved, &bo, 14.0), add(BOS, &bo, 6.0), add("r0-28-0", &bo, 6.0));
    two.state.db.with_conn(|c| c.execute("UPDATE world_pieces SET packed_for = ?1 WHERE piece_id = ?2", (plot_owner_id(&ann), packed as i64))).unwrap();
    {
        let mut world = two.state.game_world.write().await;
        shared_build::load_pieces(&mut world, &two.state.db);
        let at = world.default_spawn_position();
        world.spawn_player(&bo, at);
    }
    let asks = |permit: Permit| json!({ "type": THINGS_HOME, "permit": permit });
    let stands = |world: &GameWorld, plot: &str| world.pieces.pieces_in(&plot_frame_id(plot)).iter().map(|p| p.piece_id).collect::<Vec<_>>();

    things_home(&two.state, &bo, &asks(two.permit(&bo, PermitMay::Build, 30))).await;
    assert!(two.told(&bo, THINGS_HOME).is_empty(), "he only built there: what a guest built stays");
    let ended = two.permit(&bo, PermitMay::Live, -1);
    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    things_home(&two.state, &bo, &asks(ended.clone())).await;
    let all_his = json!([{ "piece_id": his, "blueprint_id": "wood_foundation" }, { "piece_id": packed, "blueprint_id": "wood_foundation" }]);
    let answer = json!({ "type": THINGS_HOME, "plot": ANNS, "pieces": all_his });
    assert_eq!(two.told(&bo, THINGS_HOME), vec![answer]);
    {
        let world = two.state.game_world.read().await;
        assert_eq!((stands(&world, moved), stands(&world, BOS)), (vec![hers], vec![at_his_own]), "hers stay, and so do those on his own plot");
    }
    // The answer was lost on the way: it is given again, but for what was packed at another plot.
    tokio::time::sleep(std::time::Duration::from_millis(250)).await;
    things_home(&two.state, &bo, &asks(ended)).await;
    assert_eq!(two.told(&bo, THINGS_HOME)[0]["pieces"][0]["piece_id"], json!(his));
    let kept = |two: &Two| two.state.db.packed_pieces(&ship, &plot_owner_id(&bo)).unwrap().len();
    assert_eq!(kept(&two), 2);
    things_home(&two.state, &bo, &json!({ "type": THINGS_HOME, "got": [his, packed, hers, at_his_own] })).await;
    assert_eq!(kept(&two), 0);
    let left: Vec<u64> = two.state.db.load_world_pieces(&ship).unwrap().iter().map(|p| p.piece_id).collect();
    assert_eq!(left, [hers, at_his_own], "his word takes only what was packed for him");
}
