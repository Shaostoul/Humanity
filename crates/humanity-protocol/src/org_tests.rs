//! Organisations, rung 1 (docs/design/organisations.md): the fold's promises, each seen red first.

use super::*;
use crate::pq_crypto::DilithiumKeypair;
use base64::{engine::general_purpose::STANDARD as B64, Engine};

/// A test organisation: its objects in the order they were made, and a clock that ticks a second
/// per change.
struct World {
    org: String,
    objects: Vec<Object>,
    clock: u64,
}

fn key(n: u8) -> DilithiumKeypair {
    DilithiumKeypair::from_seed(&[n; 32])
}

/// The roles a new organisation starts with: the shipped file.
fn book() -> RoleBook {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
    role_book_from_json(&std::fs::read_to_string(path).expect("data/orgs/roles.json")).expect("the shipped role book reads")
}

const T0: u64 = 1_800_000_000_000;

impl World {
    fn found(owner: &DilithiumKeypair, directory: Directory) -> World {
        let f = Founding { name: "Cart crew".into(), about: "Saturday cans".into(), directory, roles: book().roles };
        let o = build_founding(owner, &f, T0).expect("founds");
        World { org: o.object_id().unwrap().to_hex(), objects: vec![o], clock: T0 }
    }
    /// Sign `act` by `kp` one second after the last change, following the heads (as an app does);
    /// its entry id.
    fn sign(&mut self, kp: &DilithiumKeypair, act: Act) -> String {
        let prev = self.state().heads;
        self.clock += 1000;
        let at = self.clock;
        self.sign_as(kp, act, &prev, at)
    }
    /// Sign `act` following `prev`, dated `at`, and keep it; its entry id.
    fn sign_as(&mut self, kp: &DilithiumKeypair, act: Act, prev: &[String], at: u64) -> String {
        let o = build_entry(kp, &self.org, &act, prev, at).expect("signs");
        let id = o.object_id().unwrap().to_hex();
        self.objects.push(o);
        id
    }
    fn state(&self) -> OrgState {
        fold(&self.org, &self.objects, self.clock).expect("folds")
    }
    fn invite(&mut self, by: &DilithiumKeypair, who: &DilithiumKeypair, role: &str) -> String {
        self.sign(by, Act::Invite { who: who.public_key(), role: role.into(), until: self.clock + 86_400_000 })
    }
    /// Invite `who` as `role` (by `by`) and have them accept.
    fn join(&mut self, by: &DilithiumKeypair, who: &DilithiumKeypair, role: &str) {
        let inv = self.invite(by, who, role);
        self.sign(who, Act::Accept { invite: inv });
        assert_eq!(self.state().member(&who.public_key()).map(|m| m.role.clone()).as_deref(), Some(role), "joined as {role}");
    }
    fn refusal_of(&self, entry: &str) -> Option<Refusal> {
        self.state().log.iter().find(|l| l.entry_id == entry).expect("the entry is in the log").refused
    }
}

/// An all-day event on 23 January 2027 with id `n` repeated (32 hex digits) and nothing else set.
fn ev(n: u8, title: &str) -> OrgEvent {
    OrgEvent {
        id: format!("{n:02x}").repeat(16),
        title: title.into(),
        day: Some("2027-01-23".into()),
        last_day: None,
        at: None,
        until: None,
        repeat: None,
        repeat_until: None,
        place: None,
        details: None,
        color: None,
        cancelled: false,
    }
}

/// An announcement with id `n` repeated.
fn announce(n: u8, text: &str) -> Act {
    Act::Announce { id: format!("{n:02x}").repeat(16), text: text.into(), withdrawn: false }
}

/// A role grants exactly its permissions: for the shipped admin and member roles and a custom role
/// per enforced permission, every rung 1 action is tried; it is applied exactly when the role lists
/// the permission it needs. Measured on what the fold DID (the entry applied or refused), not on
/// what the role says.
///
/// Red first, 2026-11-14: with `need(st, perm::REMOVE)?` taken out of `Act::Remove`, "member may
/// members.remove: false, but the fold applied it" failed for the member role. Rung 3c, 2026-12-10
/// (an event and an announcement tried too, `calendar.edit` and `announce.post` now enforced): with
/// `need(st, perm::CALENDAR)?` taken out of `Act::Event`, "member may calendar.edit: false, but the
/// fold applied it" failed.
#[test]
fn a_role_grants_exactly_its_permissions() {
    let owner = key(1);
    let mut roles_to_try: Vec<Role> = book().roles.into_iter().filter(|r| r.id != OWNER).collect();
    for p in perm::ENFORCED {
        roles_to_try.push(Role { id: format!("only_{}", p.replace('.', "_")), name: format!("Only {p}"), rank: 30, perms: vec![p.to_string()] });
    }
    for role in roles_to_try {
        let mut w = World::found(&owner, Directory::Organisers);
        // A role ranked below every tested one, for targets and grants.
        w.sign(&owner, Act::RoleSet { role: Role { id: "low".into(), name: "Low".into(), rank: 0, perms: vec![] } });
        if !role.is_built_in() {
            w.sign(&owner, Act::RoleSet { role: role.clone() });
        }
        let actor = key(2);
        w.join(&owner, &actor, &role.id);
        let target = key(3);
        w.join(&owner, &target, "low");
        let st = w.state();
        let a = actor.public_key();
        let tried: Vec<(&str, String)> = vec![
            (perm::INVITE, w.invite(&actor, &key(4), "low")),
            (perm::ASSIGN, w.sign(&actor, Act::Assign { who: target.public_key(), role: MEMBER.into() })),
            (perm::DEFINE, w.sign(&actor, Act::RoleSet { role: Role { id: "new_one".into(), name: "New".into(), rank: 0, perms: vec![] } })),
            (perm::SETTINGS, w.sign(&actor, Act::Settings { name: Some("Renamed".into()), about: None, directory: None })),
            (perm::CALENDAR, w.sign(&actor, Act::Event { event: ev(1, "Cart day") })),
            (perm::ANNOUNCE, w.sign(&actor, announce(2, "Cans on Saturday"))),
            (perm::REMOVE, w.sign(&actor, Act::Remove { who: target.public_key() })),
        ];
        for (p, entry) in tried {
            let applied = w.refusal_of(&entry).is_none();
            assert_eq!(applied, role.grants(p), "{} may {p}: {}, but the fold {}", role.id, role.grants(p), if applied { "applied it" } else { "refused it" });
        }
        // directory.see_all: reading an organisers-only directory.
        assert_eq!(st.directory_for(&a).is_ok(), role.grants(perm::SEE_ALL), "{} reads an organisers-only directory", role.id);
        assert_eq!(st.can(&a, perm::SEE_ALL), role.grants(perm::SEE_ALL));
    }
}

/// Rank: nobody acts on an equal or better, so an admin never removes or demotes the owner or
/// another admin, and the owner never leaves.
#[test]
fn nobody_acts_on_their_equal_or_better() {
    let (owner, a1, a2) = (key(1), key(2), key(3));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a1, ADMIN);
    w.join(&owner, &a2, ADMIN);
    let r1 = w.sign(&a1, Act::Remove { who: owner.public_key() });
    let r2 = w.sign(&a1, Act::Remove { who: a2.public_key() });
    let r3 = w.sign(&a1, Act::Assign { who: a2.public_key(), role: MEMBER.into() });
    let r4 = w.invite(&a1, &key(9), ADMIN);
    let r5 = w.sign(&owner, Act::Leave);
    assert_eq!(w.refusal_of(&r1), Some(Refusal::OwnerStays));
    assert_eq!(w.refusal_of(&r2), Some(Refusal::RankTooLow));
    assert_eq!(w.refusal_of(&r3), Some(Refusal::RankTooLow));
    assert_eq!(w.refusal_of(&r4), Some(Refusal::RankTooLow));
    assert_eq!(w.refusal_of(&r5), Some(Refusal::OwnerStays));
    assert_eq!(w.state().members.len(), 3);
}

/// A non-member cannot read a private directory, nor the audit log; an organisers-only directory
/// is for organisers; a public one names only those who chose to be named; and an invitation
/// carries the chain that proves it, never the member list.
///
/// Red first, 2026-11-14: with the `Directory::Members if !member` arm of `directory_for` removed,
/// "a stranger reads a members-only directory" failed (it returned the list).
#[test]
fn a_non_member_cannot_read_a_private_directory() {
    let (owner, admin, m1, shy, stranger) = (key(1), key(2), key(3), key(4), key(5));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &admin, ADMIN);
    w.join(&admin, &m1, MEMBER);
    w.join(&admin, &shy, MEMBER);
    w.sign(&shy, Act::Listing { name: "Shy".into(), level: Listing::Organisers });
    let st = w.state();
    assert_eq!(st.directory_for(&stranger.public_key()), Err(ReadRefusal::NotAMember), "a stranger reads a members-only directory");
    assert_eq!(st.audit_log_for(&stranger.public_key()).err(), Some(ReadRefusal::NotAMember), "a stranger reads the audit log");
    let as_member = st.directory_for(&m1.public_key()).expect("a member reads it");
    assert_eq!((as_member.named.len(), as_member.private), (3, 1), "the shy member is counted, not named, to a member");
    let as_admin = st.directory_for(&admin.public_key()).expect("an admin reads it");
    assert_eq!((as_admin.named.len(), as_admin.private), (4, 0), "organisers see everyone");
    // The shy member's lines in the audit log are not named to an ordinary member.
    let lines = st.audit_log_for(&m1.public_key()).unwrap();
    assert!(lines.iter().any(|(_, _, s)| s == &Some(Shown::Private)), "the shy member's acceptance shows as private");
    assert!(lines.iter().all(|(_, a, s)| !matches!(a, Shown::Named { name: Some(n), .. } if n == "Shy") && !matches!(s, Some(Shown::Named { name: Some(n), .. }) if n == "Shy")));

    w.sign(&owner, Act::Settings { name: None, about: None, directory: Some(Directory::Organisers) });
    let st = w.state();
    assert_eq!(st.directory_for(&m1.public_key()), Err(ReadRefusal::OrganisersOnly));
    assert!(st.directory_for(&admin.public_key()).is_ok());

    w.sign(&owner, Act::Settings { name: None, about: None, directory: Some(Directory::Public) });
    let st = w.state();
    let public = st.directory_for(&stranger.public_key()).expect("anyone reads a public directory");
    assert_eq!((public.named.len(), public.private), (3, 1), "a public directory still keeps the shy member's name");

    // The invitation a stranger holds names the founder, the inviter and the stranger, nobody else.
    w.sign(&owner, Act::Settings { name: None, about: None, directory: Some(Directory::Members) });
    let inv = w.invite(&admin, &stranger, MEMBER);
    let text = w.state().invite_bundle(&w.objects, &inv).expect("the bundle");
    let (org, objs) = parse_bundle(&text).expect("parses");
    // A member's fold holds what follows entries the invitation leaves out (rung 2); the invitee's
    // fold places them by what is there.
    assert!(!fold(&org, &objs, w.clock).expect("folds").invites.contains_key(&inv));
    let theirs = fold_invitation(&org, &objs, w.clock).expect("the invitee folds it");
    let known: BTreeSet<String> = theirs.log.iter().flat_map(|l| [Some(l.actor.clone()), l.subject.clone()]).flatten().map(|k| did_for_pubkey(&k)).collect();
    let expect: BTreeSet<String> = [&owner, &admin, &stranger].iter().map(|k| did_for_pubkey(&k.public_key())).collect();
    assert_eq!(known, expect, "the invitation names only its proof chain");
    assert!(theirs.invites.contains_key(&inv), "and it proves the invitation");
}

/// An invitation works only when the invitee accepts: an invite alone adds nobody; an acceptance
/// signed by anyone else, after expiry, after withdrawal, twice, or for an invite made before the
/// invitee was removed, is refused.
///
/// Red first, 2026-11-14: with the `inv.who != actor` check removed from `Act::Accept`, "someone
/// else accepts for the invitee" failed (the forger became a member).
#[test]
fn an_invitation_works_only_when_the_invitee_accepts() {
    let (owner, x, y) = (key(1), key(2), key(3));
    let mut w = World::found(&owner, Directory::Members);
    let inv = w.invite(&owner, &x, MEMBER);
    assert!(w.state().member(&x.public_key()).is_none(), "an invite alone adds nobody");
    let forged = w.sign(&y, Act::Accept { invite: inv.clone() });
    assert_eq!(w.refusal_of(&forged), Some(Refusal::NotTheInvitee), "someone else accepts for the invitee");
    assert!(w.state().member(&y.public_key()).is_none());
    let ok = w.sign(&x, Act::Accept { invite: inv.clone() });
    assert_eq!(w.refusal_of(&ok), None);
    assert!(w.state().member(&x.public_key()).is_some());
    w.sign(&x, Act::Leave);
    let again = w.sign(&x, Act::Accept { invite: inv });
    assert_eq!(w.refusal_of(&again), Some(Refusal::InviteUsed), "an invite works once");

    // Expired.
    let late = key(4);
    let inv = w.sign(&owner, Act::Invite { who: late.public_key(), role: MEMBER.into(), until: w.clock + 500 });
    let acc = w.sign(&late, Act::Accept { invite: inv });
    assert_eq!(w.refusal_of(&acc), Some(Refusal::InviteExpired));

    // Withdrawn.
    let z = key(5);
    let inv = w.invite(&owner, &z, MEMBER);
    w.sign(&owner, Act::Withdraw { invite: inv.clone() });
    let acc = w.sign(&z, Act::Accept { invite: inv });
    assert_eq!(w.refusal_of(&acc), Some(Refusal::InviteWithdrawn));

    // Made before a removal: the removed person needs a new invitation.
    let r = key(6);
    w.join(&owner, &r, MEMBER);
    w.sign(&owner, Act::Remove { who: r.public_key() });
    let fresh = w.invite(&owner, &r, MEMBER);
    w.sign(&r, Act::Accept { invite: fresh });
    assert!(w.state().member(&r.public_key()).is_some(), "a fresh invitation after the removal works");
}

/// Every membership and role change appears in the audit log, signed by its actor: folding the log
/// one entry at a time, each change to who is in it or which role they hold is matched by that
/// entry's line, applied, whose actor is the object's author and whose signature verifies; a
/// forged entry is not in the log at all and changes nothing.
///
/// Red first, 2026-11-14: with `st.log.push(...)` skipped for applied entries in `fold`, "a change
/// with no applied line" failed on the first acceptance.
#[test]
fn every_membership_change_appears_in_the_audit_log_signed_by_its_actor() {
    let (owner, a, b, c) = (key(1), key(2), key(3), key(4));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a, ADMIN);
    w.join(&a, &b, MEMBER);
    w.join(&a, &c, MEMBER);
    w.sign(&owner, Act::RoleSet { role: Role { id: "driver".into(), name: "Driver".into(), rank: 20, perms: vec![] } });
    w.sign(&a, Act::Assign { who: b.public_key(), role: "driver".into() });
    w.sign(&a, Act::Remove { who: c.public_key() });
    w.sign(&b, Act::Leave);
    w.sign(&owner, Act::RoleDrop { role: "driver".into() });

    // A forged entry: a real one with its signature broken.
    let mut forged = build_entry(&a, &w.org, &Act::Remove { who: owner.public_key() }, &w.state().heads, w.clock + 1).unwrap();
    forged.signature[10] ^= 0xff;
    let forged_id = forged.object_id().unwrap().to_hex();
    w.objects.push(forged);

    let roster = |st: &OrgState| st.members.values().map(|m| (m.did.clone(), m.role.clone())).collect::<BTreeMap<_, _>>();
    let mut before = roster(&fold(&w.org, &w.objects[..1], w.clock).unwrap());
    let mut changes = 0;
    for n in 2..=w.objects.len() {
        let st = fold(&w.org, &w.objects[..n], w.clock).unwrap();
        let after = roster(&st);
        if after != before {
            changes += 1;
            let o = &w.objects[n - 1];
            let id = o.object_id().unwrap().to_hex();
            let line = st.log.iter().find(|l| l.entry_id == id).unwrap_or_else(|| panic!("a change with no applied line: {id}"));
            assert_eq!(line.refused, None, "a change with no applied line: {id}");
            assert_eq!(line.actor, o.author_public_key, "the line names the signer");
            assert!(o.verify_signature().is_ok(), "the line's entry verifies");
        }
        before = after;
    }
    assert_eq!(changes, 6, "three joins, a role change, a removal and a leave");
    let st = w.state();
    assert!(st.log.iter().all(|l| l.entry_id != forged_id), "a forged entry is not in the log");
    assert!(st.member(&owner.public_key()).is_some());
    assert_eq!(st.dropped, 1);
}

/// The fold is the same whatever order the objects arrive in, and opening the same text twice
/// changes nothing (the merge).
#[test]
fn any_order_and_any_repeat_fold_the_same() {
    let (owner, a, b) = (key(1), key(2), key(3));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a, ADMIN);
    w.join(&a, &b, MEMBER);
    w.sign(&b, Act::Listing { name: "Bea".into(), level: Listing::Members });
    let want = w.state();
    let mut reversed: Vec<Object> = w.objects.iter().rev().cloned().collect();
    reversed.extend(w.objects.iter().cloned());
    let got = fold(&w.org, &reversed, w.clock).unwrap();
    assert_eq!(got.members, want.members);
    assert_eq!(got.log, want.log);

    let mut log = Vec::new();
    let text = bundle_text(&w.org, &w.objects);
    let (org, objs) = parse_bundle(&format!("Here you go: {text} thanks")).unwrap();
    assert_eq!(merge(&org, &mut log, objs.clone()), w.objects.len());
    assert_eq!(merge(&org, &mut log, objs), 0, "opening it twice adds nothing");
}

/// The shipped role book holds together: the owner holds every permission, nothing outranks it,
/// and the founding it makes is acceptable.
#[test]
fn the_shipped_roles_found_an_organisation() {
    let b = book();
    let owner = b.roles.iter().find(|r| r.id == OWNER).expect("an owner role");
    assert_eq!(owner.rank, TOP_RANK);
    assert_eq!(owner.perms, b.permissions, "the owner holds every permission, in the file's order");
    for p in perm::ENFORCED {
        assert!(b.permissions.iter().any(|x| x == p), "{p} is in the catalogue");
    }
    let f = Founding { name: "x".into(), about: String::new(), directory: Directory::Members, roles: b.roles };
    assert_eq!(founding_problem(&f), None);
}

/// The frozen log the WEBSITE built and signed (scripts/tests/fixtures/org-log-v1.json, from
/// scripts/gen-org-fixture.mjs) folds here to the state written by hand beside it, as it does in
/// scripts/tests/org-log-web.test.js: the desktop checks the website's signatures and encoding, and
/// both apps give one answer. It is also the shape a saved log has (`orgs/<id>.json`), opened the
/// way the desktop opens one, so this is the saved shape's guard too: change the shape and this
/// fails until the frozen file is rebuilt on purpose.
///
/// Red first, 2026-11-14: with `need(st, perm::REMOVE)?` and the `inv.who != actor` check taken
/// out, the members differed from the record (Mo's attempt to remove Shy applied); the website's
/// twin, with its invitee check taken out, read `already_member` where the record says
/// `not_the_invitee`. Rung 2, 2026-11-15 (the log rebuilt on purpose with `prev`, a handover, a
/// wrong member's acceptance, a voided change and a held entry): with holding switched off, with
/// the voiding pass returning after the first fold, and with the handover's recipient check taken
/// out, this test failed each time. Rung 3c, 2026-12-10 (the log rebuilt on purpose with events and
/// announcements: each permission refused and applied, an event replaced by id, one cancelled, an
/// announcement withdrawn, a title over its limit, an unreadable event, a removed admin's unseen
/// event voided): with the voiding pass returning after the first fold it failed again, and with
/// the records read before the rebuild (no events in the record) "the cart day is Mo's version"
/// failed.
#[test]
fn the_frozen_log_folds_as_recorded() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-log-v1.json");
    let text = std::fs::read_to_string(&path).expect("the frozen log");
    let fx: serde_json::Value = serde_json::from_str(&text).unwrap();
    let (org, objects) = parse_bundle(&text).expect("a saved log opens");
    assert_eq!(org, fx["org"].as_str().unwrap());
    let now = fx["now"].as_u64().unwrap();
    let st = fold(&org, &objects, now).expect("folds");
    let e = &fx["expect"];
    assert_eq!(st.name, e["name"].as_str().unwrap());
    assert_eq!(st.directory.as_str(), e["directory"].as_str().unwrap());
    let roles: Vec<&str> = st.roles.iter().map(|r| r.id.as_str()).collect();
    let want_roles: Vec<&str> = e["roles"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect();
    assert_eq!(roles, want_roles);
    let members: serde_json::Map<String, serde_json::Value> = st
        .members
        .values()
        .map(|m| (m.did.clone(), serde_json::json!({ "role": m.role, "name": m.name, "listing": m.listing.as_str() })))
        .collect();
    assert_eq!(serde_json::Value::Object(members), e["members"]);
    let open: Vec<String> = st.open_invites(now).iter().map(|i| i.id.clone()).collect();
    let want_open: Vec<String> = e["open_invites"].as_array().unwrap().iter().map(|i| i.as_str().unwrap().to_string()).collect();
    assert_eq!(open, want_open);
    let log: Vec<serde_json::Value> = st.log.iter().map(|l| serde_json::json!({ "entry": l.entry_id, "refused": l.refused.map(Refusal::word) })).collect();
    assert_eq!(serde_json::Value::from(log), e["log"]);
    let reader = |who: &str| B64.decode(fx["reader_keys"][who].as_str().unwrap()).unwrap();
    let count = |v: DirectoryView| serde_json::json!({ "named": v.named.len(), "private": v.private });
    assert_eq!(count(st.directory_for(&reader("member")).unwrap()), e["directory_as_member"]);
    assert_eq!(count(st.directory_for(&reader("admin")).unwrap()), e["directory_as_admin"]);
    assert_eq!(st.directory_for(&reader("stranger")), Err(ReadRefusal::NotAMember));
    assert_eq!(e["stranger_refused"], "not_a_member");
    assert_eq!(st.held as u64, e["held"].as_u64().unwrap(), "the entry following one this log does not hold waits");
    // Rung 3c: the events and announcements the website signed, folded here to the same record.
    let events: serde_json::Map<String, serde_json::Value> =
        st.events.values().map(|r| (r.event.id.clone(), serde_json::json!({ "event": r.event.to_json(), "by": did_for_pubkey(&r.by) }))).collect();
    assert_eq!(serde_json::Value::Object(events), e["events"], "the cart day is Mo's version, every field replaced; the picnic kept, cancelled");
    let anns: serde_json::Map<String, serde_json::Value> =
        st.announcements.values().map(|a| (a.id.clone(), serde_json::json!({ "text": a.text, "withdrawn": a.withdrawn, "by": did_for_pubkey(&a.by) }))).collect();
    assert_eq!(serde_json::Value::Object(anns), e["announcements"], "an announcement edited by its id, one kept withdrawn");
    assert_eq!(st.changes_used() as u64, e["changes_used"].as_u64().unwrap(), "every entry the log holds counts");
    assert_eq!(st.changes_used(), objects.len() - 1, "which is every object but the founding");
}

/// Rung 2: an entry delivered before an entry it follows waits (held: never applied, never refused)
/// and applies once that entry arrives, whatever order delivery took.
///
/// Red first, 2026-11-15: with the held loop in `fold_as` skipped (`hold &&` made `false &&`),
/// "nothing that follows it is refused" failed: B's listing, delivered before B's acceptance, was
/// refused as not_a_member instead of waiting.
#[test]
fn an_entry_that_arrives_before_what_it_follows_waits_then_applies() {
    let (owner, a, b) = (key(1), key(2), key(3));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a, ADMIN);
    let inv = w.invite(&a, &b, MEMBER);
    let accept = w.sign(&b, Act::Accept { invite: inv });
    let listing = w.sign(&b, Act::Listing { name: "Bea".into(), level: Listing::Members });
    let want = w.state();
    let early: Vec<Object> = w.objects.iter().filter(|o| o.object_id().unwrap().to_hex() != accept).cloned().collect();
    let st = fold(&w.org, &early, w.clock).unwrap();
    assert_eq!(st.held, 1, "the listing waits for the acceptance it follows");
    assert!(st.log.iter().all(|l| l.entry_id != listing), "nothing that follows it is refused, or applied");
    assert!(st.member(&b.public_key()).is_none());
    let mut all = early.clone();
    all.push(w.objects.iter().find(|o| o.object_id().unwrap().to_hex() == accept).unwrap().clone());
    let st = fold(&w.org, &all, w.clock).unwrap();
    assert_eq!(st.held, 0);
    assert_eq!(st.log, want.log);
    assert_eq!(st.member(&b.public_key()).and_then(|m| m.name.clone()).as_deref(), Some("Bea"));
}

/// Rung 2, the checkpoint (section 2.5): a removed admin signs a removal dated before their own
/// removal, following only what they had seen then. The owner, who removed them without seeing it,
/// is the checkpoint: the backdated change is voided on every app, so the member it named stays.
///
/// Red first, 2026-11-15: with the voiding loop in `fold_as` returning after the first pass, "the
/// backdated removal is voided" failed: it was applied and C was gone.
#[test]
fn a_change_backdated_before_its_signers_removal_is_voided() {
    let (owner, a, c) = (key(1), key(2), key(4));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a, ADMIN);
    w.join(&a, &c, MEMBER);
    let seen = w.state().heads;
    let at = w.clock;
    // The owner removes A, having seen nothing A did after this point.
    let removal = w.sign(&owner, Act::Remove { who: a.public_key() });
    // A, removed, signs a removal of C dated before their own removal, following what they had seen.
    let backdated = w.sign_as(&a, Act::Remove { who: c.public_key() }, &seen, at + 500);
    let st = w.state();
    assert_eq!(w.refusal_of(&removal), None);
    assert_eq!(w.refusal_of(&backdated), Some(Refusal::Voided), "the backdated removal is voided");
    assert!(st.member(&c.public_key()).is_some(), "C stays");
    // The same change the owner HAD seen (it is in what the removal follows) stands.
    let mut w2 = World::found(&owner, Directory::Members);
    w2.join(&owner, &a, ADMIN);
    w2.join(&a, &c, MEMBER);
    let seen_change = w2.sign(&a, Act::Listing { name: "Al".into(), level: Listing::Members });
    w2.sign(&owner, Act::Remove { who: a.public_key() });
    assert_eq!(w2.refusal_of(&seen_change), None, "a change the remover had seen stands");
}

/// Rung 2: the owner hands the organisation on only with both signatures: the owner's offer and the
/// named member's acceptance. Someone else's acceptance, an offer by a non-owner, a withdrawn offer
/// and an offer alone move nothing; the acceptance moves the owner role and makes the giver an admin.
///
/// Red first, 2026-11-15: with the `t.who != actor` check taken out of `AcceptTransfer`, "only the
/// member it names can take it" failed (C became the owner).
#[test]
fn a_handover_needs_both_signatures() {
    let (owner, a, c) = (key(1), key(2), key(4));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a, ADMIN);
    w.join(&a, &c, MEMBER);
    let by_admin = w.sign(&a, Act::Transfer { who: c.public_key(), until: w.clock + 86_400_000 });
    assert_eq!(w.refusal_of(&by_admin), Some(Refusal::OwnerOnly), "only the owner offers it");
    let offer = w.sign(&owner, Act::Transfer { who: a.public_key(), until: w.clock + 86_400_000 });
    assert_eq!(w.state().owner(), Some(owner.public_key().as_slice()), "an offer alone moves nothing");
    let wrong = w.sign(&c, Act::AcceptTransfer { transfer: offer.clone() });
    assert_eq!(w.refusal_of(&wrong), Some(Refusal::NotTheRecipient), "only the member it names can take it");
    assert_eq!(w.state().owner(), Some(owner.public_key().as_slice()));
    // A withdrawn offer cannot be taken.
    let mut w2 = World::found(&owner, Directory::Members);
    w2.join(&owner, &a, ADMIN);
    let offer2 = w2.sign(&owner, Act::Transfer { who: a.public_key(), until: w2.clock + 86_400_000 });
    w2.sign(&owner, Act::Withdraw { invite: offer2.clone() });
    let late = w2.sign(&a, Act::AcceptTransfer { transfer: offer2 });
    assert_eq!(w2.refusal_of(&late), Some(Refusal::HandoverClosed));
    // Both signatures: the role moves.
    let taken = w.sign(&a, Act::AcceptTransfer { transfer: offer });
    assert_eq!(w.refusal_of(&taken), None);
    let st = w.state();
    assert_eq!(st.owner(), Some(a.public_key().as_slice()));
    assert_eq!(st.member(&owner.public_key()).map(|m| m.role.as_str()), Some(ADMIN));
    // The new owner can now do what only an owner may: remove the old one, now an admin.
    let out = w.sign(&a, Act::Remove { who: owner.public_key() });
    assert_eq!(w.refusal_of(&out), None);
}

// ── Rung 3c (2026-12-10, section 8c.2): events and announcements ──

/// What `data/orgs/roles.json` says about when each permission is enforced is what the fold does:
/// every permission listed `enforced_from` this fold's rung or lower is in [`perm::ENFORCED`], and
/// none listed for a later rung is. The file's field so takes effect: it cannot claim a permission is
/// enforced while the code does not check it, nor fall behind the code.
///
/// Red first, 2026-12-10: with `perm::ENFORCED` back at rung 1's six, "calendar.edit is enforced from
/// rung 3, but the fold of rung 3 does not enforce it" failed.
#[test]
fn the_catalogue_says_what_the_fold_enforces() {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
    let v: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    let listed = v["permissions"].as_array().expect("permissions");
    for p in listed {
        let id = p["id"].as_str().expect("an id");
        let from = p["enforced_from"].as_u64().unwrap_or_else(|| panic!("{id} says from which rung it is enforced"));
        let enforced = perm::ENFORCED.contains(&id);
        assert_eq!(enforced, from <= FOLD_RUNG, "{id} is enforced from rung {from}, but the fold of rung {FOLD_RUNG} {} it", if enforced { "enforces" } else { "does not enforce" });
    }
    assert_eq!(listed.iter().filter(|p| p["enforced_from"].as_u64().is_some_and(|f| f <= FOLD_RUNG)).count(), perm::ENFORCED.len(), "every enforced permission is in the catalogue");
}

/// A member's event is refused (an ordinary member holds no `calendar.edit`); an admin's is applied
/// and is the organisation's event, signed by the admin.
///
/// Red first, 2026-12-10: with `need(st, perm::CALENDAR)?` taken out of `Act::Event`, "a member's
/// event is refused" failed (it was applied).
#[test]
fn a_members_event_is_refused_and_an_admins_applied() {
    let (owner, admin, m) = (key(1), key(2), key(3));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &admin, ADMIN);
    w.join(&admin, &m, MEMBER);
    let by_member = w.sign(&m, Act::Event { event: ev(1, "My own idea") });
    assert_eq!(w.refusal_of(&by_member), Some(Refusal::LacksPermission), "a member's event is refused");
    assert!(w.state().events.is_empty(), "and nobody's calendar shows it");
    let by_admin = w.sign(&admin, Act::Event { event: ev(1, "Cart day") });
    assert_eq!(w.refusal_of(&by_admin), None, "an admin's event is applied");
    let st = w.state();
    let rec = st.events.get(&ev(1, "").id).expect("the event");
    assert_eq!((rec.event.title.as_str(), rec.by.as_slice(), rec.entry.as_str()), ("Cart day", admin.public_key().as_slice(), by_admin.as_str()));
}

/// The first event with an id adds it; a later applied one with the same id replaces EVERY field (a
/// field it leaves out is gone, not kept from before), whoever holding `calendar.edit` signs it.
///
/// Red first, 2026-12-10: with the insert in `Act::Event` keeping the first version
/// (`entry(..).or_insert`), "the later entry replaces the title" failed.
#[test]
fn a_later_event_replaces_every_field_by_id() {
    let (owner, admin, driver) = (key(1), key(2), key(3));
    let mut w = World::found(&owner, Directory::Members);
    w.sign(&owner, Act::RoleSet { role: Role { id: "driver".into(), name: "Driver".into(), rank: 20, perms: vec![perm::CALENDAR.into()] } });
    w.join(&owner, &admin, ADMIN);
    w.join(&admin, &driver, "driver");
    let first = OrgEvent {
        day: None,
        at: Some(T0 + 86_400_000),
        until: Some(T0 + 86_400_000 + 3 * 3_600_000),
        repeat: Some(Repeat::Weekly),
        repeat_until: Some("2027-03-27".into()),
        place: Some("Kitsap Mall".into()),
        details: Some("Bring gloves.\nWe meet at the cart.".into()),
        color: Some("#2e86c1".into()),
        ..ev(1, "Cart day")
    };
    let added = w.sign(&admin, Act::Event { event: first.clone() });
    let added_at = w.clock;
    assert_eq!(w.state().events[&first.id].event, first, "the event reads back as it was signed");
    let second = ev(1, "Cart day, moved");
    let moved = w.sign(&driver, Act::Event { event: second.clone() });
    assert_eq!(w.refusal_of(&moved), None, "a custom role holding calendar.edit may change it");
    let st = w.state();
    assert_eq!(st.events.len(), 1, "one event, by its id");
    let rec = &st.events[&first.id];
    assert_eq!(rec.event.title, "Cart day, moved", "the later entry replaces the title");
    assert_eq!(rec.event, second, "and every other field: the place, repeat and colour it leaves out are gone");
    assert_eq!((rec.by.as_slice(), rec.entry.as_str(), rec.first_at), (driver.public_key().as_slice(), moved.as_str(), added_at));
    assert_ne!(added, moved);
}

/// A cancelled event is kept, marked cancelled, so members see it was called off; it is never
/// removed from the organisation's events.
///
/// Red first, 2026-12-10: with `Act::Event` removing a cancelled event (`st.events.remove`), "a
/// cancelled event is kept" failed.
#[test]
fn a_cancelled_event_is_kept_and_marked() {
    let (owner, admin) = (key(1), key(2));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &admin, ADMIN);
    let picnic = OrgEvent { last_day: Some("2027-01-24".into()), ..ev(7, "Picnic") };
    w.sign(&admin, Act::Event { event: picnic.clone() });
    let off = w.sign(&admin, Act::Event { event: OrgEvent { cancelled: true, ..picnic.clone() } });
    assert_eq!(w.refusal_of(&off), None);
    let st = w.state();
    let rec = st.events.get(&picnic.id).expect("a cancelled event is kept");
    assert!(rec.event.cancelled, "and marked cancelled");
    assert_eq!((rec.event.title.as_str(), rec.event.last_day.as_deref()), ("Picnic", Some("2027-01-24")));
}

/// An announcement needs `announce.post`: a member's and a calendar-only role's are refused, an
/// admin's is applied; a later one with its id changes the text, and withdrawing keeps it, marked.
///
/// Red first, 2026-12-10: with `need(st, perm::ANNOUNCE)?` taken out of `Act::Announce`, "a member's
/// announcement is refused" failed.
#[test]
fn an_announcement_needs_announce_post() {
    let (owner, admin, m, driver) = (key(1), key(2), key(3), key(4));
    let mut w = World::found(&owner, Directory::Members);
    w.sign(&owner, Act::RoleSet { role: Role { id: "driver".into(), name: "Driver".into(), rank: 20, perms: vec![perm::CALENDAR.into()] } });
    w.join(&owner, &admin, ADMIN);
    w.join(&admin, &m, MEMBER);
    w.join(&admin, &driver, "driver");
    let by_member = w.sign(&m, announce(3, "Free cans!"));
    assert_eq!(w.refusal_of(&by_member), Some(Refusal::LacksPermission), "a member's announcement is refused");
    let by_driver = w.sign(&driver, announce(3, "Free cans!"));
    assert_eq!(w.refusal_of(&by_driver), Some(Refusal::LacksPermission), "calendar.edit does not post announcements");
    assert!(w.state().announcements.is_empty());
    let posted = w.sign(&admin, announce(3, "Cart day moves to the mall."));
    assert_eq!(w.refusal_of(&posted), None, "an admin's announcement is applied");
    let posted_at = w.clock;
    w.sign(&admin, announce(3, "Cart day moves to the mall, 9 to noon."));
    assert_eq!(w.state().announcements[&"03".repeat(16)].text, "Cart day moves to the mall, 9 to noon.", "a later one with its id changes it");
    w.sign(&admin, Act::Announce { id: "03".repeat(16), text: "Cart day moves to the mall, 9 to noon.".into(), withdrawn: true });
    let st = w.state();
    let a = st.announcements.get(&"03".repeat(16)).expect("a withdrawn announcement is kept");
    assert!(a.withdrawn, "and marked withdrawn");
    assert_eq!((a.by.as_slice(), a.first_at), (admin.public_key().as_slice(), posted_at));
}

/// The checkpoint (section 2.5) voids a removed admin's event the remover had not seen, as any other
/// change: the admin signs it after being removed, dated before the removal and following only what
/// they had seen then, and it is on nobody's calendar. An event the owner HAD seen when removing them
/// stands.
///
/// Red first, 2026-12-10: with the voiding loop in `fold_as` returning after the first pass, "the
/// removed admin's unseen event is voided" failed (it was applied, and on the calendar).
#[test]
fn a_removed_admins_unseen_event_is_voided() {
    let (owner, a) = (key(1), key(2));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &a, ADMIN);
    let seen = w.state().heads;
    let at = w.clock;
    let removal = w.sign(&owner, Act::Remove { who: a.public_key() });
    let backdated = w.sign_as(&a, Act::Event { event: ev(9, "Not really") }, &seen, at + 500);
    assert_eq!(w.refusal_of(&removal), None);
    assert_eq!(w.refusal_of(&backdated), Some(Refusal::Voided), "the removed admin's unseen event is voided");
    assert!(w.state().events.is_empty(), "and on nobody's calendar");

    let mut w2 = World::found(&owner, Directory::Members);
    w2.join(&owner, &a, ADMIN);
    let seen_event = w2.sign(&a, Act::Event { event: ev(9, "Cart day") });
    w2.sign(&owner, Act::Remove { who: a.public_key() });
    assert_eq!(w2.refusal_of(&seen_event), None, "an event the remover had seen stands");
    assert_eq!(w2.state().events.len(), 1);
}

/// Over-limit fields are refused by name (`over_limit`): a title of 121 characters or none, a place of
/// 201, details of 2,001, an announcement of 4,001 or none. At the limits exactly (counted in
/// characters, here four-byte ones) each is applied. An event whose shape is wrong (an id that is not
/// 32 lowercase hex digits, both or neither of `day` and `at`, an end not after its start, a date that
/// does not exist, a last day before the first, `repeat_until` without `repeat`, a colour not
/// `#rrggbb`, a line break in a title) cannot be read: malformed.
///
/// Red first, 2026-12-10: with the `event_limit_problem` check taken out of `Act::Event`, "a title of
/// 121 characters is refused by name" failed (it was applied); with the `event_shape_problem` check
/// taken out of `event_from`, "an id that is not 32 hex digits is malformed" failed.
#[test]
fn over_limit_fields_are_refused_by_name() {
    let (owner, admin) = (key(1), key(2));
    let mut w = World::found(&owner, Directory::Members);
    w.join(&owner, &admin, ADMIN);
    let wide = |n: usize| "\u{1F96B}".repeat(n); // a tin can: one character, four bytes in UTF-8
    let over: Vec<(&str, Act)> = vec![
        ("a title of 121 characters is refused by name", Act::Event { event: ev(1, &wide(TITLE_MAX + 1)) }),
        ("an empty title", Act::Event { event: ev(1, "") }),
        ("a place of 201", Act::Event { event: OrgEvent { place: Some(wide(PLACE_MAX + 1)), ..ev(1, "x") } }),
        ("details of 2,001", Act::Event { event: OrgEvent { details: Some(wide(DETAILS_MAX + 1)), ..ev(1, "x") } }),
        ("an announcement of 4,001", announce(2, &wide(ANNOUNCE_MAX + 1))),
        ("an empty announcement", announce(2, "")),
    ];
    for (what, act) in over {
        let e = w.sign(&admin, act);
        assert_eq!(w.refusal_of(&e), Some(Refusal::OverLimit), "{what}");
    }
    let st = w.state();
    assert!(st.events.is_empty() && st.announcements.is_empty(), "nothing over a limit is applied");

    let at_limits = OrgEvent { place: Some(wide(PLACE_MAX)), details: Some(wide(DETAILS_MAX)), ..ev(3, &wide(TITLE_MAX)) };
    let full = w.sign(&admin, Act::Event { event: at_limits.clone() });
    let long = w.sign(&admin, announce(4, &wide(ANNOUNCE_MAX)));
    assert_eq!((w.refusal_of(&full), w.refusal_of(&long)), (None, None), "at the limits exactly, both are applied");
    assert_eq!(w.state().events[&at_limits.id].event, at_limits);

    let timed = |at: u64, until: u64| OrgEvent { day: None, at: Some(at), until: Some(until), ..ev(5, "x") };
    let malformed: Vec<(&str, OrgEvent)> = vec![
        ("an id that is not 32 hex digits is malformed", OrgEvent { id: "ab".repeat(15), ..ev(5, "x") }),
        ("an id in capitals", OrgEvent { id: "AB".repeat(16), ..ev(5, "x") }),
        ("both a day and a start", OrgEvent { at: Some(T0), until: Some(T0 + 1), ..ev(5, "x") }),
        ("neither a day nor a start", OrgEvent { day: None, ..ev(5, "x") }),
        ("an end not after its start", timed(T0, T0)),
        ("a start with no end", OrgEvent { until: None, ..timed(T0, T0 + 1) }),
        ("a time past what both apps count exactly", timed(TIME_MAX, TIME_MAX + 1)),
        ("a date that does not exist", OrgEvent { day: Some("2027-02-29".into()), ..ev(5, "x") }),
        ("a last day before the first", OrgEvent { last_day: Some("2027-01-22".into()), ..ev(5, "x") }),
        ("a last day on a timed event", OrgEvent { last_day: Some("2027-01-24".into()), ..timed(T0, T0 + 1) }),
        ("repeat_until without repeat", OrgEvent { repeat_until: Some("2027-03-01".into()), ..ev(5, "x") }),
        ("repeat_until before the first day", OrgEvent { repeat: Some(Repeat::Daily), repeat_until: Some("2027-01-01".into()), ..ev(5, "x") }),
        ("a colour not #rrggbb", OrgEvent { color: Some("blue".into()), ..ev(5, "x") }),
        ("a line break in a title", ev(5, "two\nlines")),
        ("a control character in a place", OrgEvent { place: Some("a\u{7}b".into()), ..ev(5, "x") }),
    ];
    for (what, event) in malformed {
        let e = w.sign(&admin, Act::Event { event });
        assert_eq!(w.refusal_of(&e), Some(Refusal::Malformed), "{what}");
    }
    let bad_id = w.sign(&admin, Act::Announce { id: "nope".into(), text: "Hello".into(), withdrawn: false });
    assert_eq!(w.refusal_of(&bad_id), Some(Refusal::Malformed), "an announcement whose id is not 32 hex digits");
    // Line breaks and tabs are words in details and announcements, never in a title or a place.
    let multi = w.sign(&admin, Act::Event { event: OrgEvent { details: Some("Line one\n\tLine two".into()), ..ev(6, "Fine") } });
    assert_eq!(w.refusal_of(&multi), None);
    assert_eq!(w.state().events.len(), 2, "only the event at the limits and the one with lines");
    for d in ["2028-02-29", "2000-02-29", "2027-12-31"] {
        assert!(is_date(d), "{d} is a date");
    }
    for d in ["1900-02-29", "2027-13-01", "2027-00-10", "2027-04-31", "27-01-01", "2027/01/01", "2027-1-01x"] {
        assert!(!is_date(d), "{d} is not a date");
    }
}

// ── BUG-516: both apps read the same signed bytes the same way, or neither reads them ──

/// scripts/tests/fixtures/org-canonical-v1.json (scripts/gen-org-canonical-fixture.mjs): objects the
/// website signed whose bytes the two apps used to read differently, each with what both must say.
fn canonical_fixture() -> serde_json::Value {
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-canonical-v1.json");
    serde_json::from_str(&std::fs::read_to_string(path).expect("the BUG-516 fixture")).unwrap()
}

/// What a state shows, as the website's test writes it: the name, the About, the role ids, the event
/// ids and whether a handover is open.
fn summary(st: &OrgState, now: u64) -> serde_json::Value {
    serde_json::json!({
        "name": st.name,
        "about": st.about,
        "roles": st.roles.iter().map(|r| r.id.clone()).collect::<Vec<_>>(),
        "events": st.events.keys().cloned().collect::<Vec<_>>(),
        "handover": st.open_transfer(now).is_some(),
    })
}

fn objects_of(v: &serde_json::Value) -> Vec<Object> {
    v.as_array().unwrap().iter().map(|o| object_from_json(o).expect("a fixture object reads")).collect()
}

/// The refusal word of `entry` (or null when applied) and the state, once `extra` is folded after the
/// fixture's base log.
fn verdict(fx: &serde_json::Value, extra: Vec<Object>, entry: &str) -> (serde_json::Value, serde_json::Value) {
    let org = fx["org"].as_str().unwrap();
    let now = fx["now"].as_u64().unwrap();
    let mut objects = objects_of(&fx["base"]);
    objects.extend(extra);
    let st = fold(org, &objects, now).expect("folds");
    let line = st.log.iter().find(|l| l.entry_id == entry).map(|l| serde_json::json!(l.refused.map(Refusal::word)));
    (line.unwrap_or(serde_json::json!("not in the log")), summary(&st, now))
}

/// A change whose payload bytes are not the canonical encoding of what they hold (a repeated key, in
/// the payload and inside an event; a float where an event's start and a handover's end go; unsorted
/// keys; a longer integer than needed; an indefinite-length map; bytes left over; a key that is not
/// text; no bytes) is refused as malformed, as the website refuses it; a directory that is a number is
/// malformed in both; a key named __proto__ and a byte-order mark read alike.
///
/// Red first, 2026-12-10, with org.rs as it was (`payload_map` on the plain `from_canonical_bytes`),
/// 8 of the 14 read otherwise: the repeated key applied, naming the organisation "Alpha" (the
/// website, unfixed, "Beta"); the event with a repeated key, unsorted keys ("Gamma"), the longer
/// integer (the role "crew") and bytes left over ("Epsilon") applied, as on the unfixed website; the
/// indefinite map ("Delta"), the key that is not text (about "Keyed") and the number directory
/// ("Zeta") applied here and were malformed there. The floats were already malformed here, applied
/// there. The unfixed website also read the name "Proto" through a __proto__ key, stripped the
/// byte-order mark ("Bom"), refused a name of only that mark and dropped the empty payload.
#[test]
fn a_payload_not_in_its_one_form_is_refused_by_name() {
    let fx = canonical_fixture();
    let now = fx["now"].as_u64().unwrap();
    let base = fold(fx["org"].as_str().unwrap(), &objects_of(&fx["base"]), now).expect("the base log folds");
    assert_eq!(summary(&base, now), fx["base_state"]);
    let mut wrong = Vec::new();
    for c in fx["entries"].as_array().unwrap() {
        let (refused, state) = verdict(&fx, vec![object_from_json(&c["object"]).unwrap()], c["entry"].as_str().unwrap());
        if refused != c["refused"] || state != c["state"] {
            wrong.push(format!("{}: refused {refused}, state {state}", c["name"]));
        }
    }
    assert!(wrong.is_empty(), "read otherwise than the record says:\n{}", wrong.join("\n"));
}

/// A founding whose payload is not canonical (a repeated key, unsorted keys) founds nothing.
///
/// Red first, 2026-12-10, with `payload_map` on the plain decode: both founded an organisation (the
/// repeated one named "Alpha" here and "Beta" on the website, unfixed).
#[test]
fn a_founding_not_in_its_one_form_founds_nothing() {
    let fx = canonical_fixture();
    let now = fx["now"].as_u64().unwrap();
    let mut wrong = Vec::new();
    for c in fx["foundings"].as_array().unwrap() {
        let o = object_from_json(&c["object"]).unwrap();
        if let Ok(st) = fold(c["org"].as_str().unwrap(), &[o], now) {
            wrong.push(format!("{}: founded {:?}", c["name"], st.name));
        }
    }
    assert!(wrong.is_empty(), "founded what the record says founds nothing:\n{}", wrong.join("\n"));
}

/// A carried text whose JSON the two apps read differently opens, or is refused with the same word,
/// in both: a time or a version written `1.0` or `1e0` is that whole number; of a field written
/// twice the last counts; a time past 2^53 - 1, base64 not in its one form (no padding, a line break,
/// the unused bits set), no payload_encoding and a space_id that is a number make the text
/// `unreadable`; an unpaired surrogate, a number past a double's range and nesting past 32 are not a
/// text both read (`no_bundle`).
///
/// Red first, 2026-12-10, with org.rs as it was, 9 of the 13 read otherwise: the time written with
/// `.0` was dropped here (`as_u64` read it as no time, so the signed encoding changed) and applied on
/// the website; the versions written `1.0` were refused as `bundle_version` here and opened there;
/// the time past 2^53 - 1 and the number space_id opened here and were dropped there; the unpadded,
/// broken and odd-bit base64 and the missing payload_encoding were refused here with a raw error
/// (`object: ...`, no word to show) and opened there; 40 deep opened in both. The unpaired surrogate,
/// the huge number and the 130-deep nesting were already `no_bundle` here and opened there.
#[test]
fn a_carried_text_reads_the_same_in_both_apps() {
    let fx = canonical_fixture();
    let mut wrong = Vec::new();
    for c in fx["texts"].as_array().unwrap() {
        let name = &c["name"];
        match parse_bundle(c["text"].as_str().unwrap()) {
            Err(word) if serde_json::json!(word) == c["error"] => {}
            Err(word) => wrong.push(format!("{name}: refused as {word:?}")),
            Ok(_) if !c["error"].is_null() => wrong.push(format!("{name}: opened")),
            Ok((org, objects)) => {
                assert_eq!(org, fx["org"].as_str().unwrap());
                let (refused, state) = verdict(&fx, objects, c["entry"].as_str().unwrap());
                if refused != c["refused"] || state != c["state"] {
                    wrong.push(format!("{name}: opened, refused {refused}, state {state}"));
                }
            }
        }
    }
    assert!(wrong.is_empty(), "read otherwise than the record says:\n{}", wrong.join("\n"));
}
