//! Tests of the relay's building rules (shared_build.rs) on a game world and a database of their
//! own, with no sockets: who may build and take down what, when a frame comes into view and
//! leaves it, the caps, one piece to a box, and the exact pose kept. The same rules on a real
//! relay, over its socket, are relay/features.rs's `shared_build` tests. Each was seen to fail
//! before it passed; the failure text is in its comment.

use super::*;
use humanity_protocol::pq_crypto::{build_plot_permit, derive_dilithium_seed, plot_permit_preimage, DilithiumKeypair};
use humanity_systems::construction::placement::quarter_turn;

/// "Now" for these tests, Unix seconds (any time works: permits are judged against it).
const NOW: u64 = 1_760_000_000;
const DAY: u64 = 86_400;

/// The name these tests' permits are made out for: the test audience, a name of this relay any
/// client may use (C8, 2026-11-21: a permit names the address its giver's app opened).
const HERE: &str = crate::relay::audience::TEST_AUDIENCE;

/// This relay's names in these tests: its loopback names on port 3210 and [`HERE`].
fn names() -> crate::relay::audience::OwnNames {
    crate::relay::audience::OwnNames::loopback("127.0.0.1:3210".parse().unwrap())
}

/// The relay key (Dilithium3 public key, hex) of the player whose seed is `[n; 32]`.
fn key(n: u8) -> String {
    hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[n; 32])).public_key())
}

/// The shipped ship, its pieces read from a fresh database, and in it the players `(seed, plot)`:
/// each with a plot holds it in the database and on their entity, as a join leaves them; one
/// with none is a guest.
fn ship(tag: &str, players: &[(u8, Option<&str>)]) -> (GameWorld, Storage) {
    let db = Storage::open_temp(&format!("sb_{tag}"));
    let mut world = GameWorld::new();
    load_pieces(&mut world, &db);
    for (n, plot) in players {
        let k = key(*n);
        let id = world.spawn_player(&k, [80.0, 1.7, 40.0]);
        let arrival = plot.and_then(|p| world.ship_plots.plot(p).cloned());
        world.set_home_plot(id, arrival.as_ref());
        if let Some(p) = plot {
            let held = db.claim_plot(&world.ship_plots.ship_id, &plot_owner_id(&k), &[p], &[p]).expect("a claim");
            assert_eq!(held.as_deref(), Some(*p));
        }
    }
    (world, db)
}

/// The player with seed `n`, as the rules see them, with `ranks`.
fn who(world: &GameWorld, n: u8, ranks: Ranks) -> Asker {
    Asker::in_world(world, &key(n), ranks, names()).expect("in the world")
}

/// The serial these tests' permits are named by, unless a test names another.
const SERIAL: &str = "00112233445566778899aabbccddeeff";

/// A household permit to build that the holder with seed `issuer` signs, on this relay, for the player with
/// seed `grantee` on `plot`, running out at `expiry`, minted at `minted` (the minting refuses an
/// end date already past at that time), named [`SERIAL`].
fn permit(world: &GameWorld, issuer: u8, plot: &str, grantee: u8, expiry: u64, minted: u64) -> Permit {
    permit_named(world, issuer, plot, grantee, SERIAL, expiry, minted)
}

/// [`permit`], named `serial`.
fn permit_named(_world: &GameWorld, issuer: u8, plot: &str, grantee: u8, serial: &str, expiry: u64, minted: u64) -> Permit {
    permit_to(PermitMay::Build, issuer, plot, grantee, serial, expiry, minted)
}

/// [`permit_named`], to do `may`.
fn permit_to(may: PermitMay, issuer: u8, plot: &str, grantee: u8, serial: &str, expiry: u64, minted: u64) -> Permit {
    let grantee = plot_owner_id(&key(grantee));
    let sig = build_plot_permit(&[issuer; 32], HERE, plot, &grantee, may.as_str(), serial, expiry, minted).expect("minted");
    Permit { issuer: key(issuer), aud: HERE.into(), plot: plot.into(), grantee, may, serial: serial.into(), expiry, sig }
}

/// A piece of `blueprint` in `frame` at `at` (frame metres), built by `owner`, for the book alone.
fn stored(id: u64, frame: &str, blueprint: &str, at: [f32; 3], owner: &str) -> StoredPiece {
    StoredPiece {
        piece_id: id,
        world_id: "mothership-1".into(),
        frame: frame.into(),
        blueprint_id: blueprint.into(),
        position: at,
        rotation: [0.0, 0.0, 0.0, 1.0],
        scale: [4.0, 0.2, 4.0],
        owner_did: owner.into(),
        placed_at_ms: 0,
    }
}

/// Put `p` straight into the book, as the database would have brought it at a start.
fn put(world: &mut GameWorld, p: StoredPiece) {
    world.pieces.standing.stand(p);
}

/// A build of `blueprint` in `frame` at `(x, y, z)` (frame metres) with `turns` quarter turns,
/// sized as basic.ron says, as the game sends it.
fn ask(world: &GameWorld, frame: &str, blueprint: &str, at: [f32; 3], turns: u8) -> BuildAsk {
    let size = world.pieces.blueprints.get(blueprint).expect("a shipped blueprint").size;
    BuildAsk {
        frame: frame.into(),
        blueprint_id: blueprint.into(),
        local: Transform { position: Vec3::from_array(at), rotation: quarter_turn(turns), scale: Vec3::from_array(size) },
        permit: None,
    }
}

/// Judge `a` for `who` and, when it passes, keep it: what a `game_build` does.
fn build(world: &mut GameWorld, db: &Storage, who: &Asker, a: &BuildAsk) -> Result<(StoredPiece, u64), Refusal> {
    judge_build(world, db, who, a, 1_000, NOW).and_then(|acc| keep(world, db, acc)).map_err(|r| r.refusal)
}

/// The player with `key`, in `state`'s world, puts up a wall on their plot `plot` (home_plots.rs's test of moving
/// house).
pub(in crate::relay::handlers) async fn stand_a_wall(state: &RelayState, plot: &str, key: &str) {
    let mut world = state.game_world.write().await;
    let who = Asker::in_world(&world, key, Ranks::default(), names()).expect("in the world");
    let wall = ask(&world, &plot_frame_id(plot), "wood_wall", [10.0, 0.0, 20.0], 0);
    build(&mut world, &state.db, &who, &wall).expect("a wall on your own plot");
}

/// WHO MAY BUILD WHERE (the operator, 2026-10-03 and 2026-10-05; shared_build.rs `may_build`),
/// row by row. Ann holds r0-32-0, Bo r0-30-0, Cy r0-38-0, Ray (who has the ship-editing rank) r0-28-0; Gil is a
/// guest. Ann builds on her own plot; Bo and Gil on hers only with a household permit she
/// signed for them on THIS relay, and the permit is judged on the relay's own facts: Ann's r0-32-0
/// permit does nothing on Cy's r0-38-0, Bo's permit does nothing for Cy, one signed for another
/// server or one whose signature is not one is a bad permit, one run out is expired, one running
/// past 90 days is too long, and one Cy signed for r0-32-0 is not from its holder. The ship's shared
/// spaces take the rank, whatever permit comes with the build, and the rank gives no plot.
///
/// Seen red 2026-10-05 with the holder check removed from `permit_lets_in` (any valid signature
/// let its grantee in): "Bo with a permit Cy signed for Ann's p1: Ok(()), expected
/// Err(PermitNotFromHolder)".
#[test]
fn who_may_build_where() {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    let (world, db) = ship("may_build", &[(1, Some("r0-32-0")), (2, Some("r0-30-0")), (3, Some("r0-38-0")), (5, Some("r0-28-0")), (4, None)]);
    let (plain, rank) = (Ranks::default(), Ranks { can_edit_ship: true, take_down_any: false });
    let good = permit(&world, 1, "r0-32-0", 2, NOW + 30 * DAY, NOW);
    let other_server = {
        let mut p = permit(&world, 1, "r0-32-0", 2, NOW + 30 * DAY, NOW);
        let elsewhere = "elsewhere.example";
        p.sig = build_plot_permit(&[1; 32], elsewhere, "r0-32-0", &p.grantee, p.may.as_str(), &p.serial, p.expiry, NOW).unwrap();
        p.aud = elsewhere.into();
        p
    };
    let too_long = {
        // Signed by hand, as a modified game could: the minting never makes one past 90 days.
        let mut p = good.clone();
        p.expiry = NOW + 92 * DAY;
        let issuer = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[1; 32]));
        p.sig = B64.encode(issuer.sign(plot_permit_preimage(HERE, "r0-32-0", &p.grantee, p.may.as_str(), &p.serial, p.expiry).as_bytes()));
        p
    };
    let to_come_in = permit_to(PermitMay::ComeIn, 1, "r0-32-0", 2, SERIAL, NOW + 30 * DAY, NOW);
    let not_a_signature = Permit { sig: "bm90LWEtc2ln".into(), ..good.clone() };
    // The street r0-32-0's door opens on (First Street, `zone:street-1`, until the seed ship was
    // deleted on 2026-12-18; each plot has a street of its own on the generated ship).
    let anns_street = world.ship_plots.door_zones.iter().find(|(p, _)| p == "r0-32-0").map(|(_, z)| format!("zone:{z}")).expect("r0-32-0's street");
    let rows: Vec<(&str, Asker, &str, Option<Permit>, Option<Why>)> = vec![
        ("Ann on her own plot", who(&world, 1, plain), "plot:r0-32-0", None, None),
        ("Bo on Ann's plot", who(&world, 2, plain), "plot:r0-32-0", None, Some(Why::NotYourPlot)),
        ("Gil the guest on Ann's plot", who(&world, 4, plain), "plot:r0-32-0", None, Some(Why::Guest)),
        ("Bo with Ann's permit", who(&world, 2, plain), "plot:r0-32-0", Some(good.clone()), None),
        ("Bo, whom Ann lets in and not build", who(&world, 2, plain), "plot:r0-32-0", Some(to_come_in.clone()), Some(Why::PermitOnlyToComeIn)),
        ("Bo, whom Ann lets in, his permit rewritten to build", who(&world, 2, plain), "plot:r0-32-0", Some(Permit { may: PermitMay::Build, ..to_come_in }), Some(Why::PermitBad)),
        ("Gil with a permit from Ann", who(&world, 4, plain), "plot:r0-32-0", Some(permit(&world, 1, "r0-32-0", 4, NOW + DAY, NOW)), None),
        ("Bo with Ann's r0-32-0 permit on Cy's r0-38-0", who(&world, 2, plain), "plot:r0-38-0", Some(good.clone()), Some(Why::PermitBad)),
        ("Cy with the permit Ann gave Bo", who(&world, 3, plain), "plot:r0-32-0", Some(good.clone()), Some(Why::PermitBad)),
        ("Bo with a permit given on another server", who(&world, 2, plain), "plot:r0-32-0", Some(other_server), Some(Why::PermitBad)),
        ("Bo with a permit whose signature is not one", who(&world, 2, plain), "plot:r0-32-0", Some(not_a_signature), Some(Why::PermitBad)),
        ("Bo with a permit that has run out", who(&world, 2, plain), "plot:r0-32-0", Some(permit(&world, 1, "r0-32-0", 2, NOW - DAY, NOW - 10 * DAY)), Some(Why::PermitExpired)),
        ("Bo with a permit running 92 days", who(&world, 2, plain), "plot:r0-32-0", Some(too_long), Some(Why::PermitTooLong)),
        ("Bo with a permit Cy signed for Ann's r0-32-0", who(&world, 2, plain), "plot:r0-32-0", Some(permit(&world, 3, "r0-32-0", 2, NOW + DAY, NOW)), Some(Why::PermitNotFromHolder)),
        ("Ann in the Commons", who(&world, 1, plain), "zone:commons", None, Some(Why::ShipRank)),
        ("Bo in the Commons with Ann's permit", who(&world, 2, plain), "zone:commons", Some(good), Some(Why::ShipRank)),
        ("Ray, with the rank, in the Commons", who(&world, 5, rank), "zone:commons", None, None),
        ("Ray, with the rank, on Ann's street", who(&world, 5, rank), anns_street.as_str(), None, None),
        ("Ray, with the rank, on Ann's plot", who(&world, 5, rank), "plot:r0-32-0", None, Some(Why::NotYourPlot)),
    ];
    let mut wrong = Vec::new();
    for (what, asker, frame, permit, want) in &rows {
        let f = world.pieces.frames.get(frame).expect("a frame of the ship");
        let got = may_build(&db, &world.ship_plots.ship_id, f, asker, permit.as_ref(), NOW);
        let want_r = match want {
            None => Ok(()),
            Some(w) => Err(*w),
        };
        let got_r = got.map_err(|r| r.why.unwrap_or(Why::Unknown));
        if got_r != want_r {
            wrong.push(format!("{what}: {got_r:?}, expected {want_r:?}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// WHO MAY TAKE DOWN WHAT (shared_build.rs `may_remove`), row by row. On Ann's r0-32-0 stand her own
/// foundation and a wall Bo put up with her permit; Ray put a wall up in the Commons. Ann takes
/// down anything on her plot, Bo's wall too; Bo, with his permit, only his own wall (Ann's
/// foundation is not his piece), and without it nothing; with a permit run out, nothing; Cy, a
/// visitor, and Gil, a guest, nothing; Bo again, once Ann only lets him in, not even his own wall. Ada, an admin, takes down anything anywhere. In the
/// Commons whoever has the rank takes down any piece, and Ann, without it, none.
///
/// Seen red 2026-10-05 with the builder check removed from `may_remove` (a permit let its holder
/// take down anything on the plot): "Bo with Ann's permit, Ann's foundation: Ok(()), expected
/// Err(NotYourPiece)".
#[test]
fn who_may_take_down_what() {
    let (mut world, db) =
        ship("may_remove", &[(1, Some("r0-32-0")), (2, Some("r0-30-0")), (3, Some("r0-38-0")), (5, Some("r0-28-0")), (6, Some("r0-40-0")), (4, None)]);
    let did = |n: u8| plot_owner_id(&key(n));
    let anns = stored(1, "plot:r0-32-0", "wood_foundation", [20.0, 0.0, 20.0], &did(1));
    let bos = stored(2, "plot:r0-32-0", "wood_foundation", [30.0, 0.0, 20.0], &did(2));
    let rays = stored(3, "zone:commons", "wood_foundation", [10.0, 0.0, 10.0], &did(5));
    for p in [&anns, &bos, &rays] {
        put(&mut world, p.clone());
    }
    let plain = Ranks::default();
    let rank = Ranks { can_edit_ship: true, take_down_any: false };
    let admin = Ranks { can_edit_ship: true, take_down_any: true };
    let good = permit(&world, 1, "r0-32-0", 2, NOW + 30 * DAY, NOW);
    let run_out = permit(&world, 1, "r0-32-0", 2, NOW - DAY, NOW - 10 * DAY);
    let to_come_in = permit_to(PermitMay::ComeIn, 1, "r0-32-0", 2, SERIAL, NOW + 30 * DAY, NOW);
    let rows: Vec<(&str, Asker, &StoredPiece, Option<Permit>, Option<Why>)> = vec![
        ("Ann, her own foundation", who(&world, 1, plain), &anns, None, None),
        ("Ann, Bo's wall on her plot", who(&world, 1, plain), &bos, None, None),
        ("Bo with Ann's permit, his own wall", who(&world, 2, plain), &bos, Some(good.clone()), None),
        ("Bo with Ann's permit, Ann's foundation", who(&world, 2, plain), &anns, Some(good.clone()), Some(Why::NotYourPiece)),
        ("Bo without the permit, his own wall", who(&world, 2, plain), &bos, None, Some(Why::NotYourPlot)),
        ("Bo, whom Ann only lets in now, his own wall", who(&world, 2, plain), &bos, Some(to_come_in), Some(Why::PermitOnlyToComeIn)),
        ("Bo with a permit that has run out, his own wall", who(&world, 2, plain), &bos, Some(run_out), Some(Why::PermitExpired)),
        ("Cy, a visitor, Ann's foundation", who(&world, 3, plain), &anns, None, Some(Why::NotYourPlot)),
        ("Gil, a guest, Ann's foundation", who(&world, 4, plain), &anns, None, Some(Why::NotYourPlot)),
        ("Ada, an admin, Ann's foundation", who(&world, 6, admin), &anns, None, None),
        ("Ada, an admin, Ray's piece in the Commons", who(&world, 6, admin), &rays, None, None),
        ("Ray, with the rank, his own piece in the Commons", who(&world, 5, rank), &rays, None, None),
        ("Bo, given the rank, Ray's piece in the Commons", who(&world, 2, rank), &rays, None, None),
        ("Ann, without the rank, Ray's piece in the Commons", who(&world, 1, plain), &rays, None, Some(Why::ShipRank)),
    ];
    let mut wrong = Vec::new();
    for (what, asker, piece, permit, want) in &rows {
        let f = world.pieces.frames.get(&piece.frame).expect("a frame of the ship");
        let got = may_remove(&db, &world.ship_plots.ship_id, f, piece, asker, permit.as_ref(), NOW);
        let want_r = match want {
            None => Ok(()),
            Some(w) => Err(*w),
        };
        let got_r = got.map_err(|r| r.why.unwrap_or(Why::Unknown));
        if got_r != want_r {
            wrong.push(format!("{what}: {got_r:?}, expected {want_r:?}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A PERMIT ITS HOLDER TOOK BACK LETS NOBODY IN (ship homes 5b, amendment A1). Ann holds r0-32-0 and
/// gives Bo a permit named `SERIAL`; Bo's foundation stands there. Before anything is taken back
/// Bo builds, and takes down his own foundation, with it. Cy "withdrawing" that serial on her own
/// account changes nothing (the list is keyed by the issuer, as for friendship passes). Once Ann
/// takes it back (`cert_revoke`, the withdrawal list friendship passes use) Bo can neither build
/// nor take down his own foundation with it, each refused `permit_withdrawn`; a second permit Ann
/// gives him under another serial still works (a withdrawal names one permit); Cy showing the
/// withdrawn permit is told only `permit_bad` (the signature over the asker's own id is checked
/// before the list is read, so nothing is said about someone else's permit); and Ann on her own
/// plot needs no permit at all.
///
/// Seen red 2026-10-12 with the withdrawal lookup skipped in `permit_lets_in`: "Bo builds with
/// the permit Ann took back: Ok(()), expected Err(PermitWithdrawn)" and "Bo takes down his own
/// foundation with the permit Ann took back: Ok(()), expected Err(PermitWithdrawn)".
#[test]
fn a_withdrawn_permit_no_longer_lets_its_holder_in() {
    let (mut world, db) = ship("withdrawn", &[(1, Some("r0-32-0")), (2, Some("r0-30-0")), (3, Some("r0-38-0"))]);
    let bos_piece = stored(1, "plot:r0-32-0", "wood_foundation", [30.0, 0.0, 20.0], &plot_owner_id(&key(2)));
    put(&mut world, bos_piece.clone());
    let plain = Ranks::default();
    let p1 = world.pieces.frames.get("plot:r0-32-0").expect("r0-32-0");
    let given = permit(&world, 1, "r0-32-0", 2, NOW + 30 * DAY, NOW);
    let second = permit_named(&world, 1, "r0-32-0", 2, "ffeeddccbbaa99887766554433221100", NOW + 30 * DAY, NOW);
    let ship_id = world.ship_plots.ship_id.clone();
    let judge = |who_n: u8, permit: Option<&Permit>| {
        let asker = who(&world, who_n, plain);
        let build = may_build(&db, &ship_id, &p1, &asker, permit, NOW).map_err(|r| r.why.unwrap_or(Why::Unknown));
        let remove = may_remove(&db, &ship_id, &p1, &bos_piece, &asker, permit, NOW).map_err(|r| r.why.unwrap_or(Why::Unknown));
        (build, remove)
    };
    let today = (NOW / DAY) as i64;
    assert_eq!(judge(2, Some(&given)), (Ok(()), Ok(())), "before it is taken back, Bo builds and takes down his own foundation");

    db.withdraw_friend_cert(&key(3), SERIAL, today).expect("Cy's withdrawal is kept");
    assert_eq!(judge(2, Some(&given)), (Ok(()), Ok(())), "Cy cannot take back a permit Ann gave");

    db.withdraw_friend_cert(&key(1), SERIAL, today).expect("Ann's withdrawal is kept");
    let mut wrong = Vec::new();
    let (build, remove) = judge(2, Some(&given));
    let rows: Vec<(&str, Result<(), Why>, Result<(), Why>)> = vec![
        ("Bo builds with the permit Ann took back", build, Err(Why::PermitWithdrawn)),
        ("Bo takes down his own foundation with the permit Ann took back", remove, Err(Why::PermitWithdrawn)),
        ("Bo builds with the second permit Ann gave him", judge(2, Some(&second)).0, Ok(())),
        ("Cy shows the permit Ann gave Bo and took back", judge(3, Some(&given)).0, Err(Why::PermitBad)),
        ("Ann on her own plot", judge(1, None).0, Ok(())),
    ];
    for (what, got, want) in rows {
        if got != want {
            wrong.push(format!("{what}: {got:?}, expected {want:?}"));
        }
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

/// A PERMIT CHECK ANSWERS AS A BUILD WOULD (ship homes 5b, plan section 3.5: `judge_permit_check`
/// and `permit_status`, the answer to `game_permit_check`). Ann holds r0-32-0, Bo r0-30-0, Cy r0-38-0 and Eve
/// r0-40-0; Gil is a guest. Row by row, the plot each permit names is judged for the player showing
/// it, and the same permit is carried by a wall built on that plot (`judge_build`, the whole
/// build path): the check must say what the build is told, and what the row expects.
/// - Ann's 30-day permit for Bo works, and so does hers for Gil the guest.
/// - Run out: `permit_expired`. Signed by hand to run 92 days: `permit_too_long`.
/// - Eve's permit for r0-40-0, after Eve gave r0-40-0 back: `permit_not_from_holder`.
/// - Ann's permit for Cy, shown by Bo (another grantee); one she signed for another server; her
///   r0-32-0 permit with its plot changed to r0-38-0 (another plot): each `permit_bad`, as the signature
///   is over the relay's own facts.
/// - Bo's own plot: works whatever the permit says (here Ann's r0-32-0 permit renamed r0-30-0, whose
///   signature is no good), as a build on his own plot needs none.
/// - A permit Ann took back (`cert_revoke`'s list): `permit_withdrawn`.
/// - A plot this ship does not have (p99): `permit_bad` (a build there is `bad_frame`).
///
/// The answers as sent: a permit that works is `ok` alone; one that does not carries its why
/// and that why's words, the same a build would; one the relay could not judge (too soon, not
/// in the world, the database not answering) is `again` with neither; and no answer names a key
/// or a `did:hum`.
///
/// Seen red 2026-10-12 with `permit_lets_in` returning Ok at its top: "Bo, a permit that ran out:
/// check Ok(()), build Ok(()), expected Err(PermitExpired)" failed, and the same for the too
/// long, given back, another grantee, another server, another plot and taken back rows (the
/// taken-back row is the check's `permit_withdrawn`). And with the permit branch taken out of
/// `may_build` (a build on another's plot refused as if no permit came with it), the check left
/// as it was, so only the comparison with the build could see it: "Bo, Ann's permit: check
/// Ok(()), build Err(NotYourPlot), expected Ok(())" failed.
#[test]
fn a_permit_check_answers_as_a_build_would() {
    use base64::{engine::general_purpose::STANDARD as B64, Engine};
    let (world, db) = ship("permit_check", &[(1, Some("r0-32-0")), (2, Some("r0-30-0")), (3, Some("r0-38-0")), (6, Some("r0-40-0")), (4, None)]);
    let ship_id = world.ship_plots.ship_id.clone();
    let plain = Ranks::default();
    let good = permit(&world, 1, "r0-32-0", 2, NOW + 30 * DAY, NOW);
    let too_long = {
        // Signed by hand, as a modified game could: the minting never makes one past 90 days.
        let mut p = good.clone();
        p.expiry = NOW + 92 * DAY;
        let issuer = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[1; 32]));
        p.sig = B64.encode(issuer.sign(plot_permit_preimage(HERE, "r0-32-0", &p.grantee, p.may.as_str(), &p.serial, p.expiry).as_bytes()));
        p
    };
    let other_server = {
        let mut p = good.clone();
        p.aud = "elsewhere.example".into();
        p.sig = build_plot_permit(&[1; 32], &p.aud, "r0-32-0", &p.grantee, p.may.as_str(), &p.serial, p.expiry, NOW).unwrap();
        p
    };
    let renamed = |plot: &str| Permit { plot: plot.into(), ..good.clone() };
    let taken_back = permit_named(&world, 1, "r0-32-0", 2, "ffeeddccbbaa99887766554433221100", NOW + 30 * DAY, NOW);
    db.withdraw_friend_cert(&key(1), &taken_back.serial, (NOW / DAY) as i64).expect("Ann's withdrawal is kept");
    let eves = permit(&world, 6, "r0-40-0", 2, NOW + 30 * DAY, NOW);
    assert!(db.release_plot_by_id(&ship_id, "r0-40-0").unwrap(), "Eve gives r0-40-0 back");

    let rows: Vec<(&str, u8, Permit, Result<(), Why>)> = vec![
        ("Bo, Ann's permit", 2, good.clone(), Ok(())),
        ("Gil the guest, Ann's permit for him", 4, permit(&world, 1, "r0-32-0", 4, NOW + DAY, NOW), Ok(())),
        ("Bo, a permit that ran out", 2, permit(&world, 1, "r0-32-0", 2, NOW - DAY, NOW - 10 * DAY), Err(Why::PermitExpired)),
        ("Bo, a permit running 92 days", 2, too_long, Err(Why::PermitTooLong)),
        ("Bo, Eve's permit for the r0-40-0 she gave back", 2, eves, Err(Why::PermitNotFromHolder)),
        ("Bo, Ann's permit for Cy", 2, permit(&world, 1, "r0-32-0", 3, NOW + DAY, NOW), Err(Why::PermitBad)),
        ("Bo, Ann's permit given on another server", 2, other_server, Err(Why::PermitBad)),
        ("Bo, Ann's r0-32-0 permit renamed r0-38-0", 2, renamed("r0-38-0"), Err(Why::PermitBad)),
        ("Bo, his own plot", 2, renamed("r0-30-0"), Ok(())),
        ("Bo, the permit Ann took back", 2, taken_back, Err(Why::PermitWithdrawn)),
    ];
    let mut wrong = Vec::new();
    for (what, n, p, want) in &rows {
        let asker = who(&world, *n, plain);
        let check = judge_permit_check(&world.pieces, &db, &ship_id, &asker, p, NOW);
        let mut wall = ask(&world, &format!("plot:{}", p.plot), "wood_wall", [10.0, 0.2, 18.0], 0);
        wall.permit = Some(p.clone());
        let build = judge_build(&world, &db, &asker, &wall, 1_000, NOW).map(|_| ()).map_err(|r| r.refusal.why.unwrap_or(Why::Unknown));
        let check_r = check.clone().map_err(|r| r.why.unwrap_or(Why::Unknown));
        if check_r != *want || build != *want {
            wrong.push(format!("{what}: check {check_r:?}, build {build:?}, expected {want:?}"));
        }
        // The answer as sent.
        let text = serde_json::to_string(&permit_status(7, &p.plot, &check)).unwrap();
        let sent: serde_json::Value = serde_json::from_str(&text).unwrap();
        let (ok, why) = (sent["ok"].as_bool(), sent["why"].as_str());
        let want_sent = match want {
            Ok(()) => (Some(true), None),
            Err(w) => (Some(false), Some(w.as_str())),
        };
        let words = want.err().map(|w| shared::why_words(Action::Build, Reason::NotAllowed, Some(w)));
        if (ok, why) != want_sent || sent["message"].as_str().map(str::to_string) != words || sent.get("again").is_some() {
            wrong.push(format!("{what}: sent {text}"));
        }
        if sent["req_id"] != 7 || sent["plot"] != p.plot.as_str() || text.contains("did:hum") || text.contains(&key(1)) || text.contains(&key(2)) {
            wrong.push(format!("{what}: the answer says more than its own: {text}"));
        }
    }
    // A plot this ship does not have: a bad permit to the check (a build there is a bad frame).
    let nowhere = judge_permit_check(&world.pieces, &db, &ship_id, &who(&world, 2, plain), &renamed("p99"), NOW);
    if nowhere.as_ref().err().and_then(|r| r.why) != Some(Why::PermitBad) {
        wrong.push(format!("Bo, a permit for p99: {nowhere:?}, expected PermitBad"));
    }
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));

    // One to come in opens the door and builds nothing (who-may-come-in.md, rung 1).
    let (bo, to_come_in) = (who(&world, 2, plain), permit_to(PermitMay::ComeIn, 1, "r0-32-0", 2, SERIAL, NOW + DAY, NOW));
    assert!(judge_permit_check(&world.pieces, &db, &ship_id, &bo, &to_come_in, NOW).is_ok(), "a permit to come in works");
    let mut wall = ask(&world, "plot:r0-32-0", "wood_wall", [10.0, 0.2, 18.0], 0);
    wall.permit = Some(to_come_in);
    let built = judge_build(&world, &db, &bo, &wall, 1_000, NOW).map(|_| ()).map_err(|r| r.refusal.why);
    assert_eq!(built, Err(Some(Why::PermitOnlyToComeIn)), "and builds nothing");

    // Not judged this time: ask again, with no why and no words.
    for (what, r) in [
        ("too soon", Refusal::new(Reason::RateLimited, "")),
        ("not in the world", Refusal::new(Reason::NotInGame, "")),
        ("the database not answering", Refusal::new(Reason::StorageError, "who holds r0-32-0 could not be read")),
    ] {
        let text = serde_json::to_string(&permit_status(8, "r0-32-0", &Err(r))).unwrap();
        assert_eq!(text, r#"{"type":"game_permit_status","req_id":8,"plot":"r0-32-0","ok":false,"again":true}"#, "{what}");
    }
}

/// A FRAME COMES INTO VIEW AT 250 M AND LEAVES ONLY PAST 300 M (increment 4's distances,
/// data/ship/shared_world.ron). At r0-32-0's door the frames in view are the Commons, First Street and
/// r0-32-0 to r0-38-0, and since ship homes increment 6 the cabin block's hall and its sixteen cabins (89 m
/// away at the farthest), and r0-28-0 (256.5 m) is not. Walking north along x 53.5, over r0-28-0's floor: at 260 m
/// from it r0-28-0 is still out, at 249 m it comes in, back at 290 m it stays in (the gap that keeps
/// someone at the edge from flickering), and at 301 m it leaves; nothing else changes on the way.
///
/// Seen red 2026-10-05 with the gap ignored (a frame left past 250 m, `d > in_m`): "290 m keeps
/// p4 in view / left: [\"plot:r0-38-0\"] / right: []".
///
/// Restated 2026-12-18 for the generated ship (crates/humanity-ship/src/ring_plots.rs: the plots
/// in a row along the ship's length, each with a street of its own along its fore edge, the shared
/// places on pairs between them, Main Street across their ends): at r0-32-0's door the frames in view
/// are every zone and plot whose floor comes within 250 m of it, worked out here across the floor
/// (as the ship stands: the Commons, General Services, the South Commons, Main Street, most streets,
/// r0-32-0 to r0-44-0 and r0-46-0), and r0-22-0, past the South Commons, is not. Walking along the row at the door's z
/// toward r0-22-0: at 260 m r0-22-0 is still out, at 249 m it comes into view with its street (6 m nearer,
/// out at 254 m and in at 243), back at 290 m both stay in, and at 301 m r0-22-0 leaves while its
/// street, at 295 m, stays; nothing else changes on the way.
///
/// Restated 2026-12-19 for the 74 m row pairs (master plan 1.12): r0-22-0 is 444 m along, so walking
/// to 260 m from it took the player 184 m down the row and the Commons out of view. The plot
/// first past 250 m is r0-24-0, 296 m along beyond General Services, r0-30-0 and r0-28-0; the same walk toward
/// it, from 260 m to 301 m, is the one above with r0-24-0 for r0-22-0.
///
/// Restated again the same day when the homestead turned onto its 34 x 55 m plot: the home's spawn
/// moved into the house at the plot's back, 31.7 m along from its street door, so the walk back to
/// 290 m from r0-24-0 went 25.7 m behind the spawn and a fore street came into view ("290 m: nothing
/// comes into view on the way back: [\"zone:street-13\"]"). The walk starts at r0-32-0's street door
/// (the plot's front edge on its corridor's line), where the spawn stood before.
///
/// Restated 2026-12-22, when the mall took the pair beside the town centre and r0-30-0 crossed to the fore
/// side: the plot first past 250 m aft of r0-32-0's door, 296 m along, is r0-40-0 where it was r0-24-0.
///
/// Restated 2026-12-23, when homes came to stand across Main Street as well: they and their streets' parts pass
/// within view at distances of their own, as the parks do, and are left out of what the walk compares.
#[test]
fn a_frame_comes_into_view_at_250_m_and_leaves_past_300() {
    let (mut world, _db) = ship("view", &[(1, Some("r0-32-0"))]);
    let id = world.find_player_entity(&key(1)).unwrap();
    let (in_m, out_m) = (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m);
    assert_eq!((in_m, out_m), (250.0, 300.0), "the shipped view");
    let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
    let p1_ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(&data, Some("r0-32-0")).unwrap();
    let spawn = p1_ship.home_spawn_world().unwrap();
    let p1 = p1_ship.plots.iter().find(|p| p.id == "r0-32-0").expect("the ship has r0-32-0");
    // r0-32-0's street door: its front edge (the plot's corner's x) on its corridor's centreline.
    let door = Vec3::new(p1.origin.0, spawn.y, p1.door.lat);
    let x5 = world.ship_plots.plot("r0-40-0").expect("the ship has r0-40-0").origin.0;
    let p5_street = world.ship_plots.door_zones.iter().find(|(p, _)| p == "r0-40-0").map(|(_, z)| format!("zone:{z}")).expect("r0-40-0's street");
    // Across the floor from `at` to a frame's box.
    let floor_gap = |f: &humanity_ship::build_frames::BuildFrame, at: Vec3| {
        let dx = (f.origin.x - at.x).max(at.x - (f.origin.x + f.size.x)).max(0.0);
        let dz = (f.origin.z - at.z).max(at.z - (f.origin.z + f.size.z)).max(0.0);
        (dx * dx + dz * dz).sqrt()
    };
    // What stands across Main Street (the parks, since 2026-12-20 plots too, each a frame nobody holds; the homes
    // there and their streets' parts since 2026-12-23) passes within view of a walk along the row at distances of
    // its own: this walk is about r0-40-0, so it is left out of what the walk compares.
    let this_side = |ids: Vec<String>| -> Vec<String> {
        // Nor are the odd rows', back to back with this row's.
        let across = |p: &str| humanity_ship::home_cells::PlotKey::of(p).is_none_or(|k| k.out != 0 || k.row % 2 == 1);
        ids.into_iter().filter(|f| !f.strip_prefix("plot:").is_some_and(across) && !f.contains("-part-")).collect()
    };
    let want: Vec<String> =
        this_side(world.pieces.frames.frames.iter().filter(|f| floor_gap(f, door) <= in_m).map(|f| f.id.clone()).collect());
    for must in ["zone:commons", "zone:town-centre", "plot:r0-32-0", "plot:r0-30-0", "plot:r0-38-0"] {
        assert!(want.iter().any(|w| w == must), "{must} is in view from r0-32-0's door: {want:?}");
    }
    assert!(!want.iter().any(|w| w == "plot:r0-40-0" || *w == p5_street), "r0-40-0 and its street are out of view from r0-32-0's door: {want:?}");
    let book = &mut world.pieces;
    book.views.insert(id, Viewer::new(&key(1)));
    let mut at = |x: f32| {
        let (came, went) = book.rejudge(id, Vec3::new(x, door.y, door.z), in_m, out_m);
        (this_side(book.names(&came).collect()), this_side(book.names(&went).collect()))
    };
    let (came, went) = at(door.x);
    assert_eq!(came, want, "the frames in view at r0-32-0's door");
    assert!(went.is_empty());
    // r0-40-0's floor starts at x5 and spans the door's z, so standing in the row the distance is x5 - x.
    assert_eq!(at(x5 - 260.0), (vec![], vec![]), "260 m: r0-40-0 not yet in view");
    assert_eq!(at(x5 - 249.0), (vec![p5_street.clone(), "plot:r0-40-0".to_string()], vec![]), "249 m: r0-40-0 comes into view, and its street");
    let (came, went) = at(x5 - 290.0);
    assert!(came.is_empty(), "290 m: nothing comes into view on the way back: {came:?}");
    assert_eq!(went, Vec::<String>::new(), "290 m keeps r0-40-0 in view / left: {went:?} / right: []");
    assert_eq!(at(x5 - 301.0), (vec![], vec!["plot:r0-40-0".to_string()]), "301 m: r0-40-0 leaves the view, its street stays");
    let mut still = want.clone();
    still.push(p5_street);
    still.sort();
    let mut sees = this_side(world.pieces.frames_in_view(id));
    sees.sort();
    assert_eq!(sees, still);
}

/// THE CAPS HOLD (shared.rs: 512 pieces to a frame, 512 to a builder, 4,096 to a ship). Ann
/// builds a foundation on her own r0-32-0 each time: refused `frame_full` while r0-32-0 holds 512 pieces
/// (a permit holder's, say); `owner_full` while she keeps 512 elsewhere (in the Commons and on
/// r0-30-0); `world_full` while the ship holds as many as its computer has room for (here 1,000), spread over its other frames;
/// and built when it holds one fewer.
///
/// Seen red 2026-10-05 with the frame cap's check removed from `judge_build`: "p1 holds 512
/// pieces: Ok(()), expected frame_full".
#[test]
fn the_caps_hold() {
    let (mut world, db) = ship("caps", &[(1, Some("r0-32-0"))]);
    let ann = who(&world, 1, Ranks::default());
    let spot = ask(&world, "plot:r0-32-0", "wood_foundation", [10.0, 0.0, 20.0], 0);
    let fill = |world: &mut GameWorld, frame: &str, n: usize, owner: &str, first: u64| {
        for i in 0..n as u64 {
            // Far from the spot (and from each other), so only the count matters.
            put(world, stored(first + i, frame, "wood_foundation", [1000.0 + i as f32 * 5.0, 0.0, 0.0], owner));
        }
    };
    let reason = |world: &mut GameWorld| build(world, &db, &ann, &spot).map(|_| ()).map_err(|r| r.reason);

    fill(&mut world, "plot:r0-32-0", shared::MAX_PIECES_PER_FRAME, "did:hum:SomeoneElse", 1);
    let got = reason(&mut world);
    assert_eq!(got, Err(Reason::FrameFull), "r0-32-0 holds 512 pieces: {got:?}, expected frame_full");
    let clear = |world: &mut GameWorld| world.pieces.standing = StandingPieces::default();
    clear(&mut world);

    let anns = plot_owner_id(&key(1));
    fill(&mut world, "zone:commons", 300, &anns, 1);
    fill(&mut world, "plot:r0-30-0", shared::MAX_PIECES_PER_OWNER - 300, &anns, 1000);
    assert_eq!(reason(&mut world), Err(Reason::OwnerFull), "Ann keeps 512 pieces elsewhere");
    clear(&mut world);

    world.pieces.room_for(1_000);
    let others: Vec<String> = world.pieces.frames.frames.iter().map(|f| f.id.clone()).filter(|f| f != "plot:r0-32-0").collect();
    let each = 1_000usize.div_ceil(others.len());
    for (k, f) in others.iter().take(1_000).enumerate() {
        fill(&mut world, f, each, "did:hum:SomeoneElse", 10_000 * (k as u64 + 1));
    }
    assert!(world.pieces.standing.len() >= 1_000);
    assert_eq!(reason(&mut world), Err(Reason::WorldFull), "the ship holds as many as there is room for");
    // One fewer than the cap: built.
    let theirs = world.pieces.standing.of("did:hum:SomeoneElse");
    for id in &theirs[999..] {
        world.pieces.standing.take(*id);
    }
    assert_eq!(world.pieces.standing.len(), 999);
    assert_eq!(reason(&mut world), Ok(()), "one under the cap");
}

/// ONE PIECE TO A BOX (shared.rs `same_box`, the rule the player's own home keeps with
/// `placement::occupied`). A foundation on r0-32-0, then the same foundation again: `occupied`, and
/// nothing kept. A wall on it is another box, and so is that wall turned a quarter; turned a
/// half it covers the first wall's box again: `occupied`. A foundation a metre over is another
/// box. Four pieces, four rows.
///
/// Seen red 2026-10-05 with the same-box check removed from `judge_build`: "the same foundation
/// again: Ok(()), expected occupied".
#[test]
fn one_piece_to_a_box() {
    let (mut world, db) = ship("occupied", &[(1, Some("r0-32-0"))]);
    let ann = who(&world, 1, Ranks::default());
    // (At x 10: the seed ship's plots were 55 m wide and this stood at x 20; the generated ship's
    // are 21 m wide since 2026-12-18.)
    let foundation = ask(&world, "plot:r0-32-0", "wood_foundation", [10.0, 0.0, 20.0], 0);
    assert!(build(&mut world, &db, &ann, &foundation).is_ok());
    let again = build(&mut world, &db, &ann, &foundation).map(|_| ()).map_err(|r| r.reason);
    assert_eq!(again, Err(Reason::Occupied), "the same foundation again: {again:?}, expected occupied");
    let wall = |turns: u8| ask(&world, "plot:r0-32-0", "wood_wall", [10.0, 0.2, 18.0], turns);
    let (wall0, wall1, wall2) = (wall(0), wall(1), wall(2));
    let over = ask(&world, "plot:r0-32-0", "wood_foundation", [11.0, 0.0, 20.0], 0);
    assert!(build(&mut world, &db, &ann, &wall0).is_ok(), "a wall on it");
    assert!(build(&mut world, &db, &ann, &wall1).is_ok(), "that wall turned a quarter");
    let half = build(&mut world, &db, &ann, &wall2).map(|_| ()).map_err(|r| r.reason);
    assert_eq!(half, Err(Reason::Occupied), "turned a half, the first wall's box again");
    assert!(build(&mut world, &db, &ann, &over).is_ok(), "a metre over");
    assert_eq!(world.pieces.pieces_in("plot:r0-32-0").len(), 4);
    assert_eq!(db.load_world_pieces(&world.ship_plots.ship_id).unwrap().len(), 4, "and four rows");
}

/// A CROWD'S CHECK IS A FEW MESSAGES IN THE RELAY'S QUEUE (2026-12-23, game_interest.rs `send_all`), one for each time the world
/// waits for it (2027-01-01, `CHECKS_AT_ONCE`), and each player's own is in one of them.
#[tokio::test]
async fn a_crowds_check_is_a_few_messages_in_the_relays_queue() {
    let st = Arc::new(RelayState::new(Storage::open_temp("sb_crowd")));
    let keys: Vec<String> = (0..300).map(|n| format!("k{n:03}")).collect();
    {
        let mut world = st.game_world.write().await;
        for key in &keys {
            let id = world.spawn_player(key, [60.0, 1.7, 60.0]);
            world.pieces.views.insert(id, Viewer::new(key));
        }
    }
    let mut rx = st.broadcast_tx.subscribe();
    send_checks(&st, Some(1)).await;
    let pieces = each_told(&mut rx);
    assert_eq!(pieces.len(), 300usize.div_ceil(CHECKS_AT_ONCE), "one message for each time the world waits");
    for k in keys.iter().map(|k| crate::relay::flood::key_id(k)) {
        let own: Vec<_> = pieces.iter().flat_map(|each| each.for_key(&k)).collect();
        assert!(matches!(own[..], [frame] if frame.to_text().unwrap().contains("game_pieces_check")), "each player finds their own, once");
    }
}

/// What the relay's queue holds of messages for each.
fn each_told(rx: &mut tokio::sync::broadcast::Receiver<crate::relay::relay::RelayMessage>) -> Vec<crate::relay::handlers::game_interest::Each> {
    std::iter::from_fn(|| match rx.try_recv() {
        Ok(crate::relay::relay::RelayMessage::GameEach(each)) => Some(each),
        _ => None,
    })
    .collect()
}

/// A CHECK NAMES THE FRAMES ONCE A MINUTE (2027-01-01), to a twelfth of the people at a time, and to somebody whose game missed something at
/// the next one. Their ranks are in every one.
#[tokio::test]
async fn a_check_names_the_frames_once_a_minute_and_after_a_miss() {
    let st = Arc::new(RelayState::new(Storage::open_temp("sb_rounds")));
    let keys: Vec<String> = (0..24).map(|n| format!("k{n:03}")).collect();
    {
        let mut world = st.game_world.write().await;
        for key in &keys {
            let id = world.spawn_player(key, [60.0, 1.7, 60.0]);
            world.pieces.views.insert(id, Viewer::new(key));
        }
    }
    let mut rx = st.broadcast_tx.subscribe();
    let id_of = |key: &str| crate::relay::flood::key_id(key);
    let mut told = vec![0; keys.len()];
    for round in 1..=12 {
        send_checks(&st, Some(round)).await;
        let sent = each_told(&mut rx);
        for (n, key) in keys.iter().enumerate() {
            let own: Vec<String> = sent.iter().flat_map(|each| each.for_key(&id_of(key))).map(|m| m.to_text().unwrap().to_string()).collect();
            assert!(own.len() == 1 && own[0].contains("ranks"), "round {round}, {key}: {own:?}");
            told[n] += usize::from(own[0].contains("frames"));
        }
    }
    assert_eq!(told, vec![1; 24], "each once in twelve checks");
    // The one who was told in the twelfth is not due in the thirteenth, but their connection missed something.
    let names = |sent: &[crate::relay::handlers::game_interest::Each], key: &str| {
        sent.iter().flat_map(|each| each.for_key(&id_of(key))).any(|m| m.to_text().unwrap().contains("frames"))
    };
    send_checks(&st, Some(12)).await;
    let sent = each_told(&mut rx);
    let one = keys.iter().find(|key| names(&sent, key)).expect("somebody is due");
    // (game_interest.rs `view_again` marks it; the real connection is in features.rs.)
    st.game_world.read().await.walkers.values().find(|w| w.key_id == id_of(one)).unwrap().now().missed = true;
    for (round, want) in [(13, true), (14, false)] {
        send_checks(&st, Some(round)).await;
        assert_eq!(names(&each_told(&mut rx), one), want, "round {round}");
    }
}

/// AS MANY PIECES AS A COMPUTER HAS ROOM FOR, and a build is judged as quickly as with none: two hundred thousand of them on the ship, and a
/// thousand builds judged take less time than it took to put those up.
#[test]
fn a_build_is_judged_as_quickly_however_much_stands_on_the_ship() {
    let (mut world, db) = ship("many_pieces", &[(1, Some("r0-32-0"))]);
    let ann = who(&world, 1, Ranks::default());
    let spot = ask(&world, "plot:r0-32-0", "wood_foundation", [10.0, 0.0, 20.0], 0);
    let others: Vec<String> = world.pieces.frames.frames.iter().map(|f| f.id.clone()).filter(|f| f != "plot:r0-32-0").collect();
    let began = std::time::Instant::now();
    for i in 0..200_000u64 {
        let n = i as usize;
        put(&mut world, stored(i + 1, &others[n % others.len()], "wood_foundation", [1000.0 + n as f32, 0.0, 0.0], &format!("did:hum:{}", n % 5_000)));
    }
    let filled = began.elapsed();
    let began = std::time::Instant::now();
    for _ in 0..1_000 {
        assert!(judge_build(&world, &db, &ann, &spot, 1_000, 1).is_ok());
        assert!(judge_unbuild(&world, &db, &ann, 200_001, None, 1).is_err());
    }
    let judged = began.elapsed();
    println!("200,000 pieces put up in {filled:?}; 1,000 builds and take-downs judged in {judged:?}");
    assert!(judged < filled, "1,000 judged in {judged:?}, 200,000 put up in {filled:?}");
}

/// THE CHECK GOES OUT WITH THE TIME SYNC (the review of increment 5, findings 1 and 5): the loop in
/// relay/mod.rs that sends `game_time_sync` every `shared::CHECK_INTERVAL_S` seconds also sends
/// every player their check (`send_checks`). The end-to-end test calls `send_checks` itself, so
/// without this a relay that never sent a check would pass it, and every game's lost messages
/// would go unnoticed again.
///
/// Seen red 2026-10-05 with the `send_checks` line taken out of the loop: "the time sync loop
/// never sends the checks".
#[test]
fn the_check_goes_out_with_the_time_sync() {
    let src = include_str!(concat!(env!("HUMANITY_REPO_ROOT"), "/src/relay/mod.rs")).replace("\r\n", "\n");
    let start = src.find("// Game TimeSync broadcast").expect("the time sync loop in relay/mod.rs");
    let end = src[start..].find("// Scheduled re-votes").map_or(src.len(), |e| start + e);
    let body = &src[start..end];
    let every = format!("Duration::from_secs({})", shared::CHECK_INTERVAL_S);
    assert!(body.contains(&every), "the time sync loop no longer runs every {} s: {body}", shared::CHECK_INTERVAL_S);
    assert!(body.contains("round += 1;") && body.contains("shared_build::send_checks(&game_state, Some(round)).await"), "the time sync loop never sends the checks");
}

/// THE POSE KEPT IS THE EXACT ONE (shared.rs `pose_in_frame`): a wall sent a little off (x 0.4 mm
/// and z 0.3 mm off the grid, turned 0.2 degrees off a quarter about a tilted axis, all inside
/// the tolerances) is kept, in the relay's book and in its row, exactly on the grid, exactly the
/// quarter turn the game's placement makes and exactly its blueprint's footprint; its height is
/// kept as sent; and the copy sent to its builder carries those numbers, `mine`, and no builder.
///
/// Seen red 2026-10-05 with the pose as sent kept instead of the exact one: "kept on the grid /
/// left: [20.0004, 0.2, 30.0003] / right: [20.0, 0.2, 30.0]".
#[test]
fn the_pose_kept_is_the_exact_one() {
    let (mut world, db) = ship("exact", &[(1, Some("r0-32-0"))]);
    let ann = who(&world, 1, Ranks::default());
    let mut sent = ask(&world, "plot:r0-32-0", "wood_wall", [20.0004, 0.2, 30.0003], 1);
    sent.local.rotation = (quarter_turn(1) * Quat::from_rotation_x(0.2_f32.to_radians())).normalize();
    let (kept, seq) = build(&mut world, &db, &ann, &sent).expect("inside the tolerances");
    assert_eq!(kept.position, [20.0, 0.2, 30.0], "kept on the grid / left: {:?} / right: [20.0, 0.2, 30.0]", kept.position);
    assert_eq!(kept.rotation, quarter_turn(1).to_array(), "exactly the quarter turn");
    assert_eq!(kept.scale, [4.0, 3.0, 0.2], "exactly the wall's footprint and height");
    assert_eq!(seq, 1, "the first change in r0-32-0");
    let rows = db.load_world_pieces(&world.ship_plots.ship_id).unwrap();
    assert_eq!(rows, vec![kept.clone()], "the row holds the same numbers");
    let copy = kept.to_piece_for(&ann.did);
    assert!(copy.mine && copy.position == kept.position && copy.rotation == kept.rotation);
    let text = serde_json::to_string(&copy).unwrap();
    assert!(!text.contains("did:hum") && !text.contains("owner"), "no builder in the copy: {text}");
}

/// A PERMIT NAMES THE ADDRESS ITS GIVER'S APP OPENED, AND IS TAKEN ONLY FOR A NAME OF THIS RELAY
/// THE ASKER MAY USE (C8 of the signed-requests round 3, 2026-11-21). Ann's permit made out for a
/// name of this relay lets Bo build on her plot; the same permit made out at another server's
/// address (a server claiming this relay's did:hum gets permits naming ITS address) is
/// `permit_bad`; one made out for this relay's loopback name is taken from a client on this
/// computer and refused from anywhere else (relay/audience.rs `OwnNames::admit_pass`).
/// Seen red with the `admit_pass` line taken out of `permit_lets_in` and the permit's own
/// audience trusted: "made out at another server", left `Ok(())`, right `Err(PermitBad)`.
#[test]
fn a_permit_is_taken_only_for_this_relays_own_names() {
    let (world, db) = ship("permit_aud", &[(1, Some("r0-32-0")), (2, Some("r0-30-0"))]);
    let p1 = world.pieces.frames.get("plot:r0-32-0").expect("r0-32-0 is a frame of the ship");
    let made_for = |aud: &str| {
        let mut p = permit(&world, 1, "r0-32-0", 2, NOW + DAY, NOW);
        p.sig = build_plot_permit(&[1; 32], aud, "r0-32-0", &p.grantee, p.may.as_str(), &p.serial, p.expiry, NOW).unwrap();
        p.aud = aud.into();
        p
    };
    let bo_afar = who(&world, 2, Ranks::default());
    assert_eq!(bo_afar.peer, None, "no socket here, so no address: as a client from nowhere near");
    let bo_here = Asker { peer: Some("127.0.0.1".parse().unwrap()), ..who(&world, 2, Ranks::default()) };
    let judge = |asker: &Asker, p: &Permit| {
        may_build(&db, &world.ship_plots.ship_id, p1, asker, Some(p), NOW).map_err(|r| r.why.unwrap_or(Why::Unknown))
    };
    assert_eq!(judge(&bo_afar, &made_for(HERE)), Ok(()), "made out for this relay");
    assert_eq!(judge(&bo_afar, &made_for("elsewhere.example")), Err(Why::PermitBad), "made out at another server");
    assert_eq!(judge(&bo_afar, &made_for("127.0.0.1:3210")), Err(Why::PermitBad), "this relay's loopback name, from afar");
    assert_eq!(judge(&bo_here, &made_for("127.0.0.1:3210")), Ok(()), "this relay's loopback name, from this computer");
}

/// WHAT WAS PACKED STANDS ON ANOTHER PLOT AS IT STOOD (2026-12-24, homes_away.rs): the same metres from the plot's corner,
/// and on an odd row, where the home stands turned half round, turned with it, a wall's own turn too; turned back it is as
/// it was. What reaches past the plot, stands where something stands, or has no blueprint any more stays packed.
#[test]
fn what_was_packed_stands_on_another_plot_as_it_stood() {
    let (mut world, _db) = ship("that_fit", &[]);
    let homes: Vec<String> = world.plot_ids_of_kind("homestead").into_iter().map(str::to_string).collect();
    let (even, odd): (Vec<&String>, Vec<&String>) = homes.iter().partition(|p| !humanity_ship::home_cells::PlotKey::of(p).expect("a home's plot").home_turned());
    let [here, there, turned] = [even[0], even[1], odd[0]].map(|p| plot_frame_id(p));
    let size = world.pieces.frames.get(&here).expect("a frame of the ship").size;
    let old = |id: u64, x: f32| stored(id, &here, "wood_foundation", [x, 0.0, 20.0], "did:hum:ann");
    let fit = |world: &GameWorld, frame: &str, pieces: &[StoredPiece]| that_fit(world, frame, pieces).iter().map(|p| (p.piece_id, p.position)).collect::<Vec<_>>();

    assert_eq!(fit(&world, &there, &[old(1, 6.0), old(2, 10.0)]), [(1, [6.0, 0.0, 20.0]), (2, [10.0, 0.0, 20.0])]);
    let round = that_fit(&world, &turned, &[old(1, 6.0)]);
    assert_eq!(round[0].position, [size.x - 6.0, 0.0, size.z - 20.0], "with the home, which is turned there");
    let facing = |p: &StoredPiece| (Quat::from_array(p.rotation) * Vec3::X).x.round();
    assert_eq!((facing(&old(1, 6.0)), facing(&round[0])), (1.0, -1.0), "and it faces the other way");
    let back = that_fit(&world, &here, &round);
    assert_eq!((back[0].position, facing(&back[0])), ([6.0, 0.0, 20.0], 1.0), "turned twice it is as it was");

    assert_eq!(fit(&world, &there, &[old(1, 6.0), old(2, size.x + 3.0)]).len(), 1, "what reaches past the plot stays packed");
    assert_eq!(fit(&world, &there, &[old(1, 6.0), old(2, 6.0)]).len(), 1, "one box, one piece");
    assert!(fit(&world, &there, &[stored(1, &here, "no_such_piece", [6.0, 0.0, 20.0], "did:hum:ann")]).is_empty());
    let first = that_fit(&world, &there, &[old(1, 6.0)]).remove(0);
    put(&mut world, first);
    assert_eq!(fit(&world, &there, &[old(3, 6.0), old(4, 10.0)]).iter().map(|(id, _)| *id).collect::<Vec<_>>(), [4], "beside what stands there, not in it");
}
