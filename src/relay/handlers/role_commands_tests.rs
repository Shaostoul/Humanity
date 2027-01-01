//! The role and name commands against the server's owner (the owner review's findings 3, 8 and 10,
//! 2026-11-20). Each test's red evidence is in its comment.

use super::*;
use crate::relay::handlers::held::tests::person;
use crate::relay::storage::owner::is_owner_protected;
use crate::relay::storage::Storage;

/// A server with an owner Owen (and a linked laptop key under his name), an admin Adam, and a
/// member Mia.
fn server(tag: &str) -> (RelayState, String, String, String) {
    let st = RelayState::new(Storage::open_temp_dir(&format!("role_cmds_{tag}")));
    let (own, adm, mia) = (person(71).key, person(72).key, person(73).key);
    st.db.register_name("Owen", &own).unwrap();
    st.db.register_name("Adam", &adm).unwrap();
    st.db.register_name("Mia", &mia).unwrap();
    st.db.claim_owner(&own, 0).unwrap();
    st.db.set_role(&adm, "admin").unwrap();
    let code = st.db.create_link_code("Owen", &own).unwrap().expect("test setup: a code for a name its maker holds");
    st.db.redeem_link_code(&code, "owen_laptop").unwrap();
    (st, own, adm, mia)
}

/// `/verify`, `/unverify`, `/donor` and `/name-release` naming the owner are refused WHOLE, with
/// words, and change nothing for any key bound to the owner's name (the laptop included); each
/// works on a member. Seen red 2026-11-20 with the owner check taken out of `name_command_in` (the
/// loop over `set_role` as reviewed): "/verify could not be saved for 1 of Owen's 2 device(s)", the
/// floor keeping the owner's row while the laptop was set to verified.
#[test]
fn the_role_and_name_commands_never_touch_the_owner() {
    let (st, own, adm, mia) = server("names");
    for cmd in ["/verify", "/unverify", "/donor", "/name-release"] {
        let (words, changed) = name_command_in(&st, &adm, cmd, "Owen");
        assert!(words.starts_with("Nobody can") && !changed, "{cmd}: {words}");
        assert_eq!(st.db.get_role(&own).unwrap(), "owner", "{cmd}: the owner's role is kept");
        assert_eq!(st.db.get_role("owen_laptop").unwrap(), "admin", "{cmd}: the owner's laptop is not demoted");
        assert!(st.db.keys_for_name("Owen").unwrap().contains(&own), "{cmd}: the owner's name is kept");
    }
    let (words, changed) = name_command_in(&st, &adm, "/verify", "Mia");
    assert!(changed && words.contains("Mia is now verified"), "{words}");
    assert_eq!(st.db.get_role(&mia).unwrap(), "verified");
    let (words, _) = name_command_in(&st, &mia, "/verify", "Adam");
    assert!(words.starts_with("Only admins"), "{words}");
    let (words, changed) = name_command_in(&st, &adm, "/name-release", "Mia");
    assert!(changed && words.contains("Released name 'Mia'"), "{words}");
}

/// A RELEASED NAME STAYS RELEASED (2026-11-29, the third critic's review): Mia's app, signed out by
/// the release, reconnected a second later offering "Mia", found it free and took it back, while the
/// admin was told anyone could claim it. Now the keys a release takes the name from cannot register
/// it for a day (storage/channels.rs `release_name`, `RELEASE_HOLD_MS`), anyone else can at once,
/// the admin's words say so, and Mia's app is told why; a hold that has run out keeps nobody out.
///
/// Seen red 2026-11-29 with `release_name` holding nothing: "Mia's app takes the name back a second
/// later" failed (left Registered).
#[test]
fn a_released_name_stays_released() {
    use crate::relay::storage::erased_accounts::NameRegistered;
    let (st, _own, adm, mia) = server("release_hold");
    let (words, changed) = name_command_in(&st, &adm, "/name-release", "Mia");
    assert!(changed && words.contains("cannot take it back for 24 hours"), "{words}");
    let refused = st.db.register_name_unless_erased("Mia", &mia).unwrap();
    assert!(matches!(refused, NameRegistered::ReleasedFromYou { .. }), "Mia's app takes the name back a second later: {refused:?}");
    let said = crate::relay::handlers::live_conns::name_refused_words("Mia", &refused);
    assert!(said.contains("released the name 'Mia'") && said.contains("24 hour"), "{said}");
    assert_eq!(st.db.register_name_unless_erased("Mia", "someone_else").unwrap(), NameRegistered::Registered, "anyone else claims it at once");
    st.db.with_conn(|c| c.execute("INSERT INTO name_release_holds (name, public_key, until_ms) VALUES ('Old', ?1, 0)", rusqlite::params![mia])).unwrap();
    assert_eq!(st.db.register_name_unless_erased("Old", &mia).unwrap(), NameRegistered::Registered, "a hold that has run out keeps nobody out");
}

/// /NAME-RELEASE AND /NAME-UNHOLD ARE IN THE ADMIN LOG, AND /NAME-UNHOLD SAYS WHAT IS TRUE (2026-11-29,
/// the fifth critic's review): a chat command never reached the admin log, the registry's own record
/// of what admins did; lifting a hold on a name someone has claimed since said the released identity
/// "may claim it again"; and a hold whose day had passed was reported as lifted.
///
/// Seen red 2026-11-29 with the admin log append taken out of `name_command`: "/name-release is in
/// the admin log" failed; and with the taken check taken out: "it says the name is claimed" failed.
#[test]
fn the_name_commands_are_logged_and_say_what_is_true() {
    let (st, _own, adm, mia) = server("name_log");
    let st = std::sync::Arc::new(st);
    let rt = tokio::runtime::Runtime::new().unwrap();
    rt.block_on(name_command(&st, &adm, "/name-release", "Mia"));
    let logged = |action: &str| st.db.admin_log_recent(50).unwrap().iter().filter(|r| r.action == action).count();
    assert_eq!(logged("members.name_release"), 1, "/name-release is in the admin log");
    st.db.register_name("Mia", "someone_else").unwrap();
    let (said, changed) = name_command_in(&st, &adm, "/name-unhold", "Mia");
    assert!(changed && said.contains("claimed") && !said.contains("may claim it again"), "it says the name is claimed: {said}");
    rt.block_on(name_command(&st, &adm, "/name-unhold", "Mia"));
    assert_eq!(logged("members.name_unhold"), 1, "/name-unhold is in the admin log");
    st.db.with_conn(|c| c.execute("INSERT INTO name_release_holds (name, public_key, until_ms) VALUES ('Gone', ?1, 1)", rusqlite::params![mia])).unwrap();
    let (said, changed) = name_command_in(&st, &adm, "/name-unhold", "Gone");
    assert!(!changed && said.starts_with("No hold"), "a hold whose day has passed is not reported lifted: {said}");
    rt.block_on(name_command(&st, &mia, "/name-unhold", "Gone"));
    assert_eq!(logged("members.name_unhold"), 1, "a member's refused command is not an admin's action");
}

/// The role picker (`set_user_role`): the owner role in any spelling is never assigned, the owner's
/// own role never changed, each with words for the admin; a member's role is set, stored
/// canonical. Seen red 2026-11-20 with the storage's canonical form taken out (the exact-word guard
/// as reviewed): "\"Owner\": refused by the storage too" failed, "Owner" was stored for Mia (her
/// apps, which trim and lower a role, would show her the owner's controls).
#[test]
fn the_role_picker_never_assigns_or_changes_the_owner() {
    let (st, own, adm, mia) = server("picker");
    for variant in ["owner", "Owner", " owner", "OWNER\t"] {
        let (words, changed) = set_user_role_in(&st, &adm, &mia, variant);
        assert!(!changed && words.as_deref().is_some_and(|w| w.contains("never assigned")), "{variant:?}: {words:?}");
        assert_eq!(st.db.get_role(&mia).unwrap(), "", "{variant:?}: nothing stored");
        assert!(st.db.set_role(&mia, variant).is_err_and(|e| is_owner_protected(&e)), "{variant:?}: refused by the storage too");
    }
    let (words, changed) = set_user_role_in(&st, &adm, &own, "verified");
    assert!(!changed && words.as_deref().is_some_and(|w| w.starts_with("Nobody can")), "{words:?}");
    assert_eq!(st.db.get_role(&own).unwrap(), "owner");
    let (words, changed) = set_user_role_in(&st, &adm, &mia, " Verified ");
    assert!(changed && words.is_some(), "{words:?}");
    assert_eq!(st.db.get_role(&mia).unwrap(), "verified", "stored canonical");
    let (words, _) = set_user_role_in(&st, &mia, &adm, "verified");
    assert_eq!(words.as_deref(), Some("Only admins can assign roles."));
    let mut def = st.db.role_def("verified");
    def.id = " Owner".into();
    def.built_in = false;
    assert!(st.db.upsert_role(&def).is_err_and(|e| is_owner_protected(&e)), "no role definition may be called owner");
}

/// ONE ACTION GIVES ANY ROLE (`members.role`, 2026-12-25): on every device under the name, never the owner's role nor
/// to the owner, never to whoever gives it, and only a role this server has. No role is stored as `user`, as
/// /unmod stores it, so an unused name is still freed one day.
#[test]
fn one_action_gives_any_role_and_never_the_owners() {
    let (st, own, adm, mia) = server("give");
    let st = std::sync::Arc::new(st);
    let rt = tokio::runtime::Runtime::new().unwrap();
    let code = st.db.create_link_code("Mia", &mia).unwrap().unwrap();
    st.db.redeem_link_code(&code, "mia_phone").unwrap();
    let give = |name: &str, role: &str| rt.block_on(give_role(&st, &adm, name, role));
    for role in ["mod", "verified", "donor", "admin"] {
        assert!(give("Mia", role).is_ok(), "{role}");
        assert_eq!((st.db.get_role(&mia).unwrap().as_str(), st.db.get_role("mia_phone").unwrap().as_str()), (role, role), "both of her devices");
    }
    assert!(give("Mia", "unverified").is_ok());
    assert_eq!(st.db.get_role(&mia).unwrap(), "user", "no role");
    for (name, role, why) in [("Mia", " Owner", "Only the owner"), ("Owen", "mod", "Nobody can"), ("Adam", "mod", "You can't"), ("Mia", "captain", "Only a role"), ("Nobody", "mod", "User '")] {
        let said = give(name, role).unwrap_err();
        assert!(said.starts_with(why), "{name}, {role}: {said}");
    }
    assert_eq!((st.db.get_role(&mia).unwrap().as_str(), st.db.get_role(&own).unwrap().as_str(), st.db.get_role(&adm).unwrap().as_str()), ("user", "owner", "admin"), "nothing changed");
}

/// A link code redeemed BY the owner's own key (a browser keeps its key when it links with a code)
/// is REFUSED (the second review, R5): the owner's key is never bound under another name (that name
/// would rank as the owner and refuse every admin action on it), the owner's role never changes,
/// and the code stays unused. Seen red 2026-11-20 with the redeem's raw `ON CONFLICT ... SET role`
/// as first reviewed (BUG-345's redeem side): "the owner survives" failed; and with the owner check
/// taken out of `redeem_link_code_unless_erased`: "refused with words" was Linked("Mia").
#[test]
fn a_link_code_redeemed_by_the_owner_keeps_the_owner() {
    use crate::relay::storage::erased_accounts::LinkRedeemed;
    let (st, own, _adm, mia) = server("redeem");
    st.db.set_role(&mia, "verified").unwrap();
    let code = st.db.create_link_code("Mia", &mia).unwrap().expect("test setup: a code for a name its maker holds");
    assert_eq!(st.db.redeem_link_code_unless_erased(&code, &own).unwrap(), LinkRedeemed::OwnerKey, "refused with words");
    assert!(crate::relay::handlers::owner::OWNER_LINK_REFUSED.contains("owner role"));
    assert!(st.db.redeem_link_code(&code, &own).unwrap().is_none(), "by every path");
    assert_eq!(st.db.get_role(&own).unwrap(), "owner", "the owner survives");
    assert_eq!(st.db.owner_keys().unwrap(), [own.clone()]);
    assert!(st.db.current_name_for_key(&own).unwrap().as_deref() != Some("Mia"), "never bound under Mia's name");
    assert!(st.db.redeem_link_code_unless_erased(&code, &person(77).key).unwrap() == LinkRedeemed::Linked("Mia".into()), "the code still works for another device");
    // And the owner's own code redeemed by the owner's own key: refused too, still the owner.
    let code = st.db.create_link_code("Owen", &own).unwrap().expect("test setup: a code for a name its maker holds");
    assert!(st.db.redeem_link_code(&code, &own).unwrap().is_none());
    assert_eq!(st.db.get_role(&own).unwrap(), "owner");
    // The account erase's floor.
    assert_eq!(st.db.delete_account(&own, "Owen"), vec![("owner_FAILED".to_string(), 1)]);
    assert_eq!(st.db.get_role(&own).unwrap(), "owner", "the owner's row is never erased");
}

/// THE ROLE AND NAME COMMANDS ARE LOGGED WITHOUT THE PERSON (2026-12-17, BUG-535): `/verify`,
/// `/unverify` and `/donor` wrote no admin-log row, and `/name-release`'s row was the answer, which
/// names the person (storage/admin_log.rs: never a person's key or name, which would outlive their
/// account erase). Seen red 2026-12-17 with the summary put back as the answer: "says what, never
/// whom".
#[test]
fn the_role_and_name_commands_are_logged_without_the_person() {
    let (st, _own, adm, _mia) = server("role_log");
    let st = std::sync::Arc::new(st);
    let rt = tokio::runtime::Runtime::new().unwrap();
    for cmd in ["/verify", "/unverify", "/donor", "/name-release"] {
        rt.block_on(name_command(&st, &adm, cmd, "Mia"));
    }
    rt.block_on(name_command(&st, &adm, "/verify", "Nobody"));
    let rows = st.db.admin_log_recent(50).unwrap();
    for action in ["members.verify", "members.unverify", "members.donor", "members.name_release"] {
        assert!(rows.iter().any(|r| r.action == action && r.ok), "{action} is in the admin log");
    }
    assert!(rows.iter().any(|r| r.action == "members.verify" && !r.ok), "a /verify that found nobody is logged as not applied");
    for r in &rows {
        assert!(!r.summary.contains("Mia") && !r.summary.contains("Nobody"), "{}: says what, never whom: {}", r.action, r.summary);
    }
}

/// WHOEVER HAS POWERS IS IN ONE LIST, NAMED OR NOT (`Storage::with_powers`, 2026-12-25): the owner first, then admins,
/// then moderators, a person's devices as one; a key with a role whose name was freed is in it with no name, and its
/// role is taken away by the letters the list knows it by. Anybody else is neither in it nor given a role that way.
/// Seen red 2026-12-25 with a moderator who has a name found by those letters too.
#[test]
fn a_key_with_powers_and_no_name_is_listed_and_loses_its_role() {
    let (st, _own, adm, mia) = server("nameless");
    let st = std::sync::Arc::new(st);
    let rt = tokio::runtime::Runtime::new().unwrap();
    st.db.set_role(&mia, "mod").unwrap();
    st.db.set_role("k_gone", "admin").unwrap();
    st.db.set_role("k_verified", "verified").unwrap();
    let list = || st.db.with_powers().unwrap().into_iter().map(|(name, keys, role)| (name, keys.len(), role)).collect::<Vec<_>>();
    let row = |name: &str, keys: usize, role: &str| (name.to_string(), keys, role.to_string());
    assert_eq!(list(), [row("Owen", 2, "owner"), row("Adam", 1, "admin"), row("", 1, "admin"), row("Mia", 1, "mod")]);

    let id = |key: &str| humanity_protocol::did::code_of(&crate::relay::flood::key_id(key));
    let give = |who: &str, role: &str| rt.block_on(give_role(&st, &adm, who, role));
    assert!(give(&id("k_verified"), "admin").unwrap_err().contains("not found"), "only somebody with powers is known by those letters");
    assert!(give(&id(&mia), "unverified").unwrap_err().contains("not found"), "whoever has a name goes by it");
    assert!(give(&id("k_gone"), "unverified").is_ok());
    assert_eq!(st.db.get_role("k_gone").unwrap(), "user", "it can do nothing any more");
    assert_eq!(list(), [row("Owen", 2, "owner"), row("Adam", 1, "admin"), row("Mia", 1, "mod")]);
}
