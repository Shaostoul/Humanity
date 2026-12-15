// Child of gui/org_door.rs (#[path]): the organisation door's rules (rung 0, D3 to D5 of
// docs/reference/research/2026-12-08-org-round8/design.md), no socket. Each test was seen failing
// once on purpose; the red message is at the test.

use super::*;
use humanity_protocol::object::Object;
use humanity_protocol::org::{build_entry, build_founding, fold, role_book_from_json, Directory, Founding, ADMIN, MEMBER};
use humanity_protocol::pq_crypto::{build_org_pass, derive_dilithium_seed, DilithiumKeypair};

const T0: u64 = 1_800_000_000_000;
const DAY: i64 = 20_800;
const AUD: &str = "united-humanity.us";

/// A person: their BIP39 seed (what passes, serials and tags are made from) and their keypair.
struct Who {
    seed: Vec<u8>,
    kp: DilithiumKeypair,
}

impl Who {
    fn new(n: u8) -> Who {
        let seed = vec![n; 32];
        let kp = DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed));
        Who { seed, kp }
    }
    fn hex(&self) -> String {
        hex::encode(self.kp.public_key())
    }
    fn key(&self) -> Vec<u8> {
        self.kp.public_key()
    }
}

/// An organisation's objects, signed the way the apps sign.
struct Log {
    org: String,
    objects: Vec<Object>,
    clock: u64,
}

impl Log {
    fn found(owner: &Who) -> Log {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
        let roles = role_book_from_json(&std::fs::read_to_string(path).unwrap()).unwrap().roles;
        let f = Founding { name: "Cart crew".into(), about: String::new(), directory: Directory::Members, roles };
        let o = build_founding(&owner.kp, &f, T0).unwrap();
        Log { org: o.object_id().unwrap().to_hex(), objects: vec![o], clock: T0 }
    }
    fn state(&self) -> OrgState {
        fold(&self.org, &self.objects, self.clock).unwrap()
    }
    fn sign(&mut self, by: &Who, act: Act) -> String {
        let prev = self.state().heads;
        self.clock += 1000;
        let o = build_entry(&by.kp, &self.org, &act, &prev, self.clock).unwrap();
        let id = o.object_id().unwrap().to_hex();
        self.objects.push(o);
        id
    }
    fn invite(&mut self, by: &Who, who: &Who) -> String {
        self.sign(by, Act::Invite { who: who.key(), role: MEMBER.into(), until: self.clock + 86_400_000 })
    }
    fn join(&mut self, by: &Who, who: &Who, role: &str) -> String {
        let inv = self.sign(by, Act::Invite { who: who.key(), role: role.into(), until: self.clock + 86_400_000 });
        self.sign(who, Act::Accept { invite: inv })
    }
    /// An organisation founded with one more role beside the house ones: "lead", rank 30, which may
    /// remove members (so an admin outranks a lead, and a lead a member).
    fn found_with_lead(owner: &Who) -> Log {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
        let mut roles = role_book_from_json(&std::fs::read_to_string(path).unwrap()).unwrap().roles;
        roles.push(humanity_protocol::org::Role { id: "lead".into(), name: "Lead".into(), rank: 30, perms: vec!["members.remove".into()] });
        let f = Founding { name: "Cart crew".into(), about: String::new(), directory: Directory::Members, roles };
        let o = build_founding(&owner.kp, &f, T0).unwrap();
        Log { org: o.object_id().unwrap().to_hex(), objects: vec![o], clock: T0 }
    }
    /// An entry signed at `at` following exactly `prev` (concurrent entries: each made without
    /// having seen the others).
    fn sign_on(&mut self, by: &Who, act: Act, prev: &[String], at: u64) -> String {
        let o = build_entry(&by.kp, &self.org, &act, prev, at).unwrap();
        let id = o.object_id().unwrap().to_hex();
        self.objects.push(o);
        self.clock = self.clock.max(at);
        id
    }
}

/// No stored order: the fold's order names the newest keeping entry.
fn no_order() -> BTreeMap<String, Vec<String>> {
    BTreeMap::new()
}

/// The entry ids of `objects` in the order they were stored.
fn stored_ids(objects: &[Object]) -> Vec<String> {
    objects.iter().map(|o| o.object_id().unwrap().to_hex()).collect()
}

/// A pass `issuer` gives `grantee` for `org`, through `until`, minted on relay day DAY.
fn pass(issuer: &Who, grantee: &Who, org: &str, until: i64) -> String {
    build_org_pass(&issuer.seed, AUD, &issuer.hex(), &grantee.hex(), &serial(&crate::net::keys::IdentityKeys::from_seed(&issuer.seed).unwrap(), org, &grantee.hex()), until, DAY).unwrap()
}

/// PASSES RIDE IN THE NOTE (D4): a note's bundle gains `passes`, which rung 2's reader ignores (the
/// objects still read), and a note carrying passes alone reads with no objects.
/// Seen red 2026-12-09 with `with_passes` returning the text unchanged: "assertion `left == right`
/// failed: the passes read back / left: [] / right: [NotePass { from: None, to: None, pass: .. }]".
#[test]
fn passes_ride_in_the_note_and_rung_two_still_reads_it() {
    let (owner, ann) = (Who::new(1), Who::new(2));
    let log = Log::found(&owner);
    let carried = vec![
        NotePass { from: None, to: None, pass: pass(&owner, &ann, &log.org, DAY + 30) },
        NotePass { from: Some(ann.hex()), to: Some(owner.hex()), pass: "{}".into() },
    ];
    let text = with_passes(&crate::gui::org_mail::note_texts(&log.org, &log.objects)[0], &carried);
    assert_eq!(passes_of(&text), carried, "the passes read back");
    let (org, objs) = crate::gui::org_mail::parse_note(&text).expect("rung 2 still reads the note");
    assert_eq!((org, objs.len()), (log.org.clone(), 1));
    let alone = with_passes(&crate::gui::org_mail::bare_note(&log.org), &carried);
    assert_eq!(crate::gui::org_mail::parse_note(&alone).map(|(_, o)| o.len()), Some(0), "a note of passes alone");
    assert_eq!(passes_of(&alone).len(), 2);
}

/// WHO LOSES MEMBERSHIP (D4, D5): a removed member is lost and its keeping entry is the removal;
/// a member who left is not lost (leaving withdraws nothing); an invitee whose invitation was
/// withdrawn before they accepted never held membership, so it is not lost either.
/// Seen red 2026-12-09 with `left` reading any void as leaving: "assertion `left == right` failed:
/// a member who left is not lost, nor an invitee who never joined / left: [<one key>] / right:
/// [<another key>]".
#[test]
fn removal_loses_membership_leaving_does_not() {
    let (owner, bo, cy, di) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4));
    let mut log = Log::found(&owner);
    log.join(&owner, &bo, ADMIN);
    log.join(&owner, &cy, MEMBER);
    let inv_di = log.invite(&owner, &di);
    let before = log.state();
    let removal = log.sign(&owner, Act::Remove { who: bo.key() });
    log.sign(&cy, Act::Leave);
    log.sign(&owner, Act::Withdraw { invite: inv_di });
    let after = log.state();
    assert_eq!(turned_lost(&before, &after, &owner.key()), vec![bo.key()], "a member who left is not lost, nor an invitee who never joined");
    assert!(is_lost(&after, &bo.key()));
    assert!(!is_lost(&after, &cy.key()) && !is_lost(&after, &di.key()));
    assert_eq!(keeping_entries(&after, &bo.key(), &[]).first(), Some(&removal), "the removal keeps Bo out");
    // Back in through a new invitation: no longer lost.
    log.join(&owner, &bo, MEMBER);
    assert!(!is_lost(&log.state(), &bo.key()), "a member again");
}

/// THE GATE (D3): a self-copy is taken; a note of organisation Q through the pass given for R is
/// dropped; a switched-off member's notes are dropped; a current member's taken; a lost member's
/// dropped and its serial marked; after leaving, door notes are dropped; before joining, a note of
/// the organisation whose invitation I hold is taken.
/// Seen red 2026-12-09 with the serial check taken out: "assertion `left == right` failed: a note of
/// organisation Q through R's pass is dropped / left: Drop(\"not_a_member\") / right:
/// Drop(\"another_org\")".
#[test]
fn the_gate_takes_only_the_organisation_and_members_its_pass_was_for() {
    let (me, bo, cy, di) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4));
    let mut r = Log::found(&me);
    r.join(&me, &bo, ADMIN);
    r.join(&me, &cy, MEMBER);
    let q = Log::found(&bo);
    let rec = DoorRecord::default();
    let st = r.state();
    let bo_serial = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &r.org, &bo.hex());
    let g = |rec: &DoorRecord, st: &OrgState, org: &str, from: &Who, pass: Option<&str>, me_: &Who, now: u64| gate(rec, &crate::net::keys::IdentityKeys::from_seed(&me_.seed).unwrap(), &me_.hex(), org, Some(st), &from.hex(), pass, now);
    assert_eq!(g(&rec, &st, &r.org, &me, None, &me, r.clock), Gate::Take, "a self-copy");
    assert_eq!(g(&rec, &q.state(), &q.org, &bo, Some(&bo_serial), &me, r.clock), Gate::Drop("another_org"), "a note of organisation Q through R's pass is dropped");
    assert_eq!(g(&rec, &st, &r.org, &bo, Some(&bo_serial), &me, r.clock), Gate::Take, "a current member");
    assert_eq!(g(&rec, &st, &r.org, &bo, None, &me, r.clock), Gate::Drop("no_pass"));
    let mut off = DoorRecord::default();
    off.off.insert((r.org.clone(), bo.hex()));
    assert_eq!(g(&off, &st, &r.org, &bo, Some(&bo_serial), &me, r.clock), Gate::Drop("switched_off"));
    r.sign(&me, Act::Remove { who: cy.key() });
    let cy_serial = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &r.org, &cy.hex());
    assert_eq!(g(&rec, &r.state(), &r.org, &cy, Some(&cy_serial), &me, r.clock), Gate::DropAndMark, "a lost member's note marks its serial");
    // Bo leaves: Bo's app drops door notes of R from then on.
    r.sign(&bo, Act::Leave);
    let me_serial_at_bo = serial(&crate::net::keys::IdentityKeys::from_seed(&bo.seed).unwrap(), &r.org, &me.hex());
    assert_eq!(g(&rec, &r.state(), &r.org, &me, Some(&me_serial_at_bo), &bo, r.clock), Gate::Drop("not_a_member"), "door notes after leaving are dropped");
    // Di, invited and not yet joined, takes a note from a member.
    r.invite(&me, &di);
    let at_di = serial(&crate::net::keys::IdentityKeys::from_seed(&di.seed).unwrap(), &r.org, &me.hex());
    assert_eq!(g(&rec, &r.state(), &r.org, &me, Some(&at_di), &di, r.clock), Gate::Take, "before joining, from the inviter");
}

fn rows(list: &[(&str, &str, i64, Option<&str>)]) -> Vec<Row> {
    list.iter().map(|(s, k, u, t)| Row { serial: s.to_string(), kind: k.to_string(), org_until: *u, tag: t.map(str::to_string) }).collect()
}

/// RECONCILING (D5): a removal row for a member current here whose tag names an entry this device
/// holds is deleted (a stale row cleared by the device holding the undoing); one whose tag names
/// nothing it holds is left, and no pass is renewed under it (a device behind on a removal); a row
/// for a member lost here stays; a key that turned lost with no row gets its removal row, the tag
/// naming its keeping entry.
/// Seen red 2026-12-09 with the tag match skipped (a row restored whenever any keeping entry is
/// held): "a row whose tag names nothing held stays".
#[test]
fn reconciling_keeps_clears_and_writes_removal_rows_by_their_tags() {
    let (me, bo, cy) = (Who::new(1), Who::new(2), Who::new(3));
    let mut log = Log::found(&me);
    log.join(&me, &bo, ADMIN);
    log.join(&me, &cy, MEMBER);
    let removal = log.sign(&me, Act::Remove { who: bo.key() });
    log.join(&me, &bo, MEMBER); // Bo is back
    let st = log.state();
    let (bo_s, cy_s) = (serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &log.org, &bo.hex()), serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &log.org, &cy.hex()));
    let held_tag = org_pass_tag(&me.seed, &removal, &bo.hex());
    let mut rec = DoorRecord::default();
    let orgs = vec![(log.org.clone(), st.clone())];
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&bo_s, "removal", DAY + 100, Some(&held_tag))]), DAY);
    assert_eq!(plan.restore, vec![(bo_s.clone(), "removal".to_string())], "a stale row cleared by the device holding the undoing");
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&bo_s, "removal", DAY + 100, Some(&"0".repeat(32)))]), DAY);
    assert!(plan.restore.is_empty(), "a row whose tag names nothing held stays");
    assert!(plan.blocked.contains(&bo_s) && !plan.mint.iter().any(|(_, w, _)| w == &bo.hex()), "and no pass is renewed under it");
    // Cy is removed here: the row is written once, naming the removal.
    let cy_out = log.sign(&me, Act::Remove { who: cy.key() });
    rec.lost.insert((log.org.clone(), cy.hex()));
    let orgs = vec![(log.org.clone(), log.state())];
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY);
    assert_eq!(plan.revoke, vec![(cy_s.clone(), "removal".to_string(), Some(org_pass_tag(&me.seed, &cy_out, &cy.hex())))], "a key that turned lost gets its removal row");
    assert!(rec.lost.is_empty(), "written once");
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&cy_s, "removal", DAY + 187, Some("t"))]), DAY);
    assert!(plan.restore.is_empty() && plan.revoke.is_empty(), "a row for a member lost here stays");
}

/// A DROPPED NOTE WRITES A ROW AT THE NEXT READ (D5, *Reconciling*), naming a keeping entry not
/// named before, at most once per tag, never with 4,096 rows on record, and not once the key is no
/// longer lost; a row already there clears the mark and spends nothing.
/// Seen red 2026-12-09 with `named` never consulted (the first keeping entry always taken):
/// "assertion `left == right` failed: at most once for each tag / left: [(<serial>, \"removal\",
/// Some(<tag>))] / right: []".
#[test]
fn a_dropped_note_writes_one_row_per_keeping_entry() {
    let (me, bo) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&me);
    log.join(&me, &bo, ADMIN);
    let removal = log.sign(&me, Act::Remove { who: bo.key() });
    let orgs = vec![(log.org.clone(), log.state())];
    let s = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &log.org, &bo.hex());
    let mark = |rec: &mut DoorRecord| {
        let m = rec.marks.entry(s.clone()).or_insert_with(|| Mark { org: orgs[0].0.clone(), who: bo.hex(), ..Mark::default() });
        m.pending = true;
    };
    let mut rec = DoorRecord::default();
    mark(&mut rec);
    let full: Vec<Row> = (0..ROWS_MAX).map(|i| Row { serial: format!("{i:032x}"), kind: "switch".into(), org_until: DAY + 100, tag: None }).collect();
    assert!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &full, DAY).revoke.iter().all(|(x, _, _)| x != &s), "never with 4,096 rows on record");
    mark(&mut rec);
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY);
    assert_eq!(plan.revoke, vec![(s.clone(), "removal".into(), Some(org_pass_tag(&me.seed, &removal, &bo.hex())))]);
    assert_eq!(rec.marks[&s].named, vec![removal.clone()]);
    // The record survives a restart (its JSON), named tags and all.
    let mut rec = DoorRecord::from_json(&rec.to_json()).expect("the record reads back");
    mark(&mut rec);
    assert_eq!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY).revoke, vec![], "at most once for each tag");
    // A row there clears the mark and spends nothing.
    mark(&mut rec);
    assert!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&s, "removal", DAY + 9, Some("t"))]), DAY).revoke.is_empty());
    assert!(!rec.marks[&s].pending);
}

/// SWITCHES AGAINST THE ROWS (D5, *One record*): a switch row another device of mine wrote turns
/// the door off here too; one with under 90 days left is withdrawn again; a switch this device
/// holds off that the relay never confirmed is written; one the relay held before and no longer
/// does was turned back on by another device.
/// Seen red 2026-12-09 with `confirmed` never set: "turned back on by another device".
#[test]
fn switches_follow_the_rows() {
    let (me, bo) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&me);
    log.join(&me, &bo, ADMIN);
    let orgs = vec![(log.org.clone(), log.state())];
    let s = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &log.org, &bo.hex());
    let mut rec = DoorRecord::default();
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&s, "switch", DAY + 80, None)]), DAY);
    assert!(rec.is_off(&log.org, &bo.hex()), "another device's switch turns the door off here");
    assert_eq!(plan.revoke, vec![(s.clone(), "switch".to_string(), None)], "under 90 days left: withdrawn again");
    reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY);
    assert!(!rec.is_off(&log.org, &bo.hex()), "turned back on by another device");
    rec.off.insert((log.org.clone(), bo.hex()));
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY);
    assert_eq!(plan.revoke, vec![(s, "switch".to_string(), None)], "a switch the relay never held is written");
}

/// RENEW AND RESEND (D4): a member with no pass of mine is minted one; one with fewer than 90 days
/// left is renewed under the same serial; a pass not yet used goes again after 7 days and not
/// before; a used one does not go again.
/// Seen red 2026-12-09 with the 7-day test reversed: "sent 3 days ago: not yet".
#[test]
fn passes_are_renewed_and_sent_again_until_used() {
    let (me, bo) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&me);
    log.join(&me, &bo, ADMIN);
    let orgs = vec![(log.org.clone(), log.state())];
    let s = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &log.org, &bo.hex());
    let k = (log.org.clone(), bo.hex());
    let mut rec = DoorRecord::default();
    assert_eq!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY).mint, vec![(log.org.clone(), bo.hex(), ORG_PASS_DAYS)], "a member with no pass of mine");
    rec.given.insert(k.clone(), Given { serial: s.clone(), until: DAY + 120, pass: "p".into(), sent_day: DAY - 3, used: false, sends: 0 });
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY);
    assert!(plan.mint.is_empty() && plan.resend.is_empty(), "sent 3 days ago: not yet");
    rec.given.get_mut(&k).unwrap().sent_day = DAY - 7;
    assert_eq!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY).resend, vec![k.clone()], "7 days on, unused: again");
    rec.used(&log.org, &bo.hex(), &s, DAY + 120);
    assert!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY).resend.is_empty(), "used: not again");
    rec.given.get_mut(&k).unwrap().until = DAY + 80;
    assert_eq!(reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY).mint.len(), 1, "fewer than 90 days left: renewed");
}

/// HELD PASSES ARE CHECKED (D1): a pass is kept only when it verifies for me as grantee on the
/// relay's day, and a later `until` replaces an earlier one.
/// Seen red 2026-12-09 with `keep_held` only parsing the pass, never verifying it: "a pass made out
/// to someone else is not kept".
#[test]
fn held_passes_are_checked_before_they_are_kept() {
    let (ann, me, cy) = (Who::new(1), Who::new(2), Who::new(3));
    let org = "a".repeat(64);
    let mut rec = DoorRecord::default();
    assert!(!rec.keep_held(&org, &ann.hex(), &me.hex(), &pass(&ann, &cy, &org, DAY + 30), DAY), "a pass made out to someone else is not kept");
    assert!(rec.keep_held(&org, &ann.hex(), &me.hex(), &pass(&ann, &me, &org, DAY + 30), DAY));
    assert!(rec.keep_held(&org, &ann.hex(), &me.hex(), &pass(&ann, &me, &org, DAY + 180), DAY));
    assert_eq!(rec.held_for(&org, &ann.hex(), DAY).map(|h| h.until), Some(DAY + 180), "the later pass stands");
    assert!(rec.held_for(&org, &ann.hex(), DAY + 181).is_none(), "and not past its day");
}

/// THE RECORD IS ITS OWN FILE (D5): saved beside the organisations file, it opens again after a
/// restart even when the organisations file did not open (set aside), its marks and named tags
/// intact.
/// Seen red 2026-12-09 with `door_edit` not writing the file: "assertion `left == right` failed:
/// the record survives a restart / left: DoorRecord { .., marks: {}, .. } / right: DoorRecord { ..,
/// marks: {\"abab..\": Mark { org: \"o\", who: \"w\", pending: true, named: [\"e1\"] }}, .. }".
#[test]
fn the_record_survives_a_restart_beside_an_unreadable_copy() {
    use crate::gui::orgs_store::OrgStore;
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let path = std::env::temp_dir().join(format!("hum-door-test-{nanos}.orgs"));
    let seed = [5u8; 32];
    let mut store = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
    store.door_edit(|r| {
        r.marks.insert("ab".repeat(16), Mark { org: "o".into(), who: "w".into(), pending: true, named: vec!["e1".into()] });
    });
    // Saved with the batch it came in (BUG-494): a mailbox page, or the person's own act, flushes.
    store.flush();
    let want = store.door().clone();
    std::fs::write(&path, b"not an organisations file").unwrap();
    let again = OrgStore::load_at(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), Some(path.clone()));
    assert!(again.problem().is_some(), "the organisations file did not open");
    assert_eq!(again.door(), &want, "the record survives a restart");
    let _ = std::fs::remove_file(path.with_extension("door"));
    if let Some(humanity_core::sealed_file::Problem::KeptAside(p)) = again.problem() {
        let _ = std::fs::remove_file(p);
    }
}

/// KEEPING ENTRIES ARE EXACTLY D5'S LIST (BUG-495): a removal since undone by a rejoin is not one,
/// nor a reassignment of the inviter while the joining it made stands; the removal in force is.
/// Seen red 2026-12-09 with the build's list (every removal or reassignment of the key or of an
/// inviter of it): "assertion `left == right` failed: only the removal in force keeps Bo out /
/// left: [<X2>, <Y>, <X1>] / right: [<X2>]" (the entry ids abbreviated).
#[test]
fn keeping_entries_are_exactly_the_losses_in_force() {
    let (owner, al, bo) = (Who::new(1), Who::new(2), Who::new(3));
    let mut log = Log::found(&owner);
    log.join(&owner, &al, ADMIN);
    log.join(&al, &bo, MEMBER); // Al invites Bo
    log.sign(&owner, Act::Remove { who: bo.key() }); // X1, undone below
    log.join(&owner, &bo, MEMBER); // Bo is back
    log.sign(&owner, Act::Assign { who: al.key(), role: MEMBER.into() }); // Y: the inviter demoted
    let x2 = log.sign(&owner, Act::Remove { who: bo.key() });
    assert_eq!(keeping_entries(&log.state(), &bo.key(), &[]), vec![x2], "only the removal in force keeps Bo out");
}

/// A VOID OF A VOID (D5, *Removal rows*; D10): Wy (a lead, who may remove members) removes Kai while
/// Vi (an admin) removes Wy and Uma (the owner) removes Vi, all three made without seeing the others.
/// A device holding Wy's removal of Kai and Vi's removal of Wy has Kai current (Vi's checkpoint
/// against Wy voids Wy's removal); a device holding all three has Kai lost (Uma's removal of Vi
/// comes first, so Vi's is refused and Wy's stands), and Kai's keeping entries are the loss and the
/// void of its voiding. The row it writes names the newest it stored, Uma's, which the device that
/// lacks it does not hold, so that device leaves the row in place.
/// Seen red 2026-12-09 with the void-of-void loop taken out: "assertion `left == right` failed: the
/// loss and the void of its voiding / left: [<R1>] / right: [<C2>, <R1>]".
#[test]
fn a_void_of_a_void_keeps_the_loss_and_the_row() {
    let (uma, vi, wy, kai) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4));
    let mut log = Log::found_with_lead(&uma);
    log.join(&uma, &vi, ADMIN);
    log.join(&uma, &wy, "lead");
    log.join(&uma, &kai, MEMBER);
    let h0 = log.state().heads;
    let base = log.clock;
    let r1 = log.sign_on(&wy, Act::Remove { who: kai.key() }, &h0, base + 1000);
    let c2 = log.sign_on(&uma, Act::Remove { who: vi.key() }, &h0, base + 2000);
    let c1 = log.sign_on(&vi, Act::Remove { who: wy.key() }, &h0, base + 3000);
    let full = log.state();
    assert!(is_lost(&full, &kai.key()), "with all three, Kai is lost");
    // This device stored Uma's removal last.
    let objs = &log.objects;
    let n = objs.len();
    let mut d2_order: Vec<Object> = objs[..n - 3].to_vec();
    d2_order.extend([objs[n - 3].clone(), objs[n - 1].clone(), objs[n - 2].clone()]);
    let kept = keeping_entries(&full, &kai.key(), &stored_ids(&d2_order));
    assert_eq!(kept, vec![c2.clone(), r1.clone()], "the loss and the void of its voiding");
    // The device that holds Wy's removal and Vi's, not Uma's.
    let partial: Vec<Object> = objs.iter().filter(|o| o.object_id().unwrap().to_hex() != c2).cloned().collect();
    let st1 = fold(&log.org, &partial, log.clock).unwrap();
    assert!(is_member(&st1, &kai.key()), "without Uma's removal, Kai is current");
    let _ = c1;
    let s = serial(&crate::net::keys::IdentityKeys::from_seed(&uma.seed).unwrap(), &log.org, &kai.hex());
    let tag = org_pass_tag(&uma.seed, &kept[0], &kai.hex());
    let mut rec = DoorRecord::default();
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&uma.seed).unwrap(), &uma.hex(), &[(log.org.clone(), st1)], &no_order(), &rows(&[(&s, "removal", DAY + 100, Some(&tag))]), DAY);
    assert!(plan.restore.is_empty(), "a device behind on the void of the void leaves the row");
}

/// JOINED AND LOST IN ONE MERGE (D5: "even when it stores the joining and the loss together",
/// BUG-501): a key whose acceptance and removal arrive together turned lost.
/// Seen red 2026-12-09 with `turned_lost` over `before`'s members only: "assertion `left == right`
/// failed: a key joined and removed in one merge turned lost / left: [] / right: [<Bo>]".
#[test]
fn a_key_joined_and_removed_in_one_merge_turned_lost() {
    let (owner, bo) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&owner);
    let before = log.state();
    log.join(&owner, &bo, MEMBER);
    let removal = log.sign(&owner, Act::Remove { who: bo.key() });
    let after = log.state();
    assert_eq!(turned_lost(&before, &after, &owner.key()), vec![bo.key()], "a key joined and removed in one merge turned lost");
    // And its removal row is written at the next read (engine/org_mail.rs marks it lost).
    let mut rec = DoorRecord::default();
    rec.lost.insert((log.org.clone(), bo.hex()));
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&owner.seed).unwrap(), &owner.hex(), &[(log.org.clone(), after)], &no_order(), &[], DAY);
    assert_eq!(plan.revoke, vec![(serial(&crate::net::keys::IdentityKeys::from_seed(&owner.seed).unwrap(), &log.org, &bo.hex()), "removal".to_string(), Some(org_pass_tag(&owner.seed, &removal, &bo.hex())))], "the row is written");
}

/// A SWITCH ROW THAT RAN OUT IS WRITTEN AGAIN (BUG-496): the relay dropped it at its `org_until`
/// while this device was away; this device still holds the door off and writes the row again,
/// rather than reading its absence as another device turning it back on.
/// Seen red 2026-12-09 with the last seen `org_until` ignored (a missing row after one was seen read
/// as another device turning the door back on, the build): "still off here".
#[test]
fn a_switch_row_that_ran_out_is_written_again() {
    let (me, bo) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&me);
    log.join(&me, &bo, ADMIN);
    let orgs = vec![(log.org.clone(), log.state())];
    let s = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &log.org, &bo.hex());
    let mut rec = DoorRecord::default();
    rec.set_switch(&log.org, &bo.hex(), true, &[]);
    reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&s, "switch", DAY + 120, None)]), DAY);
    assert_eq!(rec.confirmed.get(&(log.org.clone(), bo.hex())), Some(&(DAY + 120)), "the row's last day is kept");
    // Away past the row's last day: the relay holds none.
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY + 121);
    assert!(rec.is_off(&log.org, &bo.hex()), "still off here");
    assert_eq!(plan.revoke, vec![(s, "switch".to_string(), None)], "a switch row that ran out is written again");
    assert!(!plan.mint.iter().any(|(_, w, _)| w == &bo.hex()), "and no pass is minted for Bo");
}

/// "ALL" OFF WRITES EACH MEMBER'S ROW; BACK ON DELETES THOSE, NOT ONE OFF BY NAME (BUG-497,
/// BUG-505; D5, *Kinds*): Bo is switched off by name, then the whole organisation: the "all" row and
/// Cy's own row (marked as from "all": no pass carries the "all" serial, so the relay refuses by the
/// member's row) are written. The whole organisation back on deletes the "all" row and Cy's, and Bo
/// stays off. Another device of mine reading the rows agrees: Bo's own switch row stands after the
/// "all" row is gone.
/// Seen red 2026-12-09 with turning "all" on clearing every member's switch (the build's loop):
/// "assertion failed: Bo stays off". Seen red 2026-12-10 with "all" writing its own row alone (the
/// build): "assertion `left == right` failed: "all" off writes Cy's row too, from "all" / left:
/// [("all", true)] / right: [("all", true), (<Cy>, true)]".
#[test]
fn turning_all_back_on_keeps_a_switch_turned_off_by_name() {
    let (me, bo, cy) = (Who::new(1), Who::new(2), Who::new(3));
    let mut log = Log::found(&me);
    log.join(&me, &bo, MEMBER);
    log.join(&me, &cy, MEMBER);
    let org = log.org.clone();
    let members = vec![bo.hex(), cy.hex()];
    let mut rec = DoorRecord::default();
    assert_eq!(rec.set_switch(&org, &bo.hex(), true, &members), vec![(bo.hex(), true)]);
    assert_eq!(rec.set_switch(&org, ORG_PASS_ALL, true, &members), vec![(ORG_PASS_ALL.to_string(), true), (cy.hex(), true)], "\"all\" off writes Cy's row too, from \"all\"");
    assert!(rec.is_off(&org, &cy.hex()));
    assert_eq!(rec.set_switch(&org, ORG_PASS_ALL, false, &members), vec![(ORG_PASS_ALL.to_string(), false), (cy.hex(), false)], "and back on deletes the \"all\" row and Cy's, never Bo's");
    assert!(rec.is_off(&org, &bo.hex()), "Bo stays off");
    assert!(!rec.is_off(&org, &cy.hex()), "Cy is back on");
    // A member who joins while "all" is off gets a row from "all" at the next read.
    rec.set_switch(&org, ORG_PASS_ALL, true, &members);
    let di = Who::new(4);
    log.join(&me, &di, MEMBER);
    let plan = reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &[(org.clone(), log.state())], &no_order(), &[], DAY);
    let di_s = serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &org, &di.hex());
    assert!(plan.revoke.iter().any(|(s, k, _)| s == &di_s && k == "switch"), "a member joining while \"all\" is off gets its own row");
    assert!(!plan.mint.iter().any(|(_, w, _)| w == &di.hex()), "and no pass");
    assert_eq!(rec.set_switch(&org, ORG_PASS_ALL, false, &[bo.hex(), cy.hex(), di.hex()]).len(), 3, "back on: the \"all\" row, Cy's and Di's");
    assert!(rec.is_off(&org, &bo.hex()) && !rec.is_off(&org, &di.hex()));
    // Another device of mine: it reads Bo's row and the "all" row, then Bo's alone (the "all" row
    // deleted by this device before its day).
    let orgs = vec![(org.clone(), log.state())];
    let (bo_s, all_s) = (serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &org, &bo.hex()), serial(&crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &org, ORG_PASS_ALL));
    let mut other = DoorRecord::default();
    reconcile(&mut other, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&bo_s, "switch", DAY + 150, None), (&all_s, "switch", DAY + 150, None)]), DAY);
    assert!(other.is_off(&org, &cy.hex()), "the other device holds the organisation off");
    let plan = reconcile(&mut other, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &rows(&[(&bo_s, "switch", DAY + 150, None)]), DAY);
    assert!(other.is_off(&org, &bo.hex()) && !other.is_off(&org, &cy.hex()), "there too, Bo stays off and Cy is on");
    assert!(plan.restore.is_empty() && plan.revoke.is_empty(), "and nothing is written");
}

/// THE GATE TAKES ONLY WHAT D3 ALLOWS (BUG-498): a member who left is dropped (not marked: leaving
/// withdraws nothing), a key never seen is taken (its joining may not have reached me yet; rung 2's
/// judge parks it), and before I am a member a pass holder is taken only when it is my inviter, a
/// member in my copy or a forwarder whose pass I hold.
/// Seen red 2026-12-09 with the old member branch (any key not lost taken): "assertion `left ==
/// right` failed: a member who left is dropped / left: Take / right: Drop(\"not_a_member\")"; and
/// with the old invitee branch (any pass holder taken): "left: Take / right:
/// Drop(\"not_from_the_organisation\")".
#[test]
fn the_gate_drops_who_left_and_strangers_before_joining() {
    let (me, bo, cy, di, ed) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4), Who::new(5));
    let mut log = Log::found(&me);
    log.join(&me, &bo, MEMBER);
    log.sign(&bo, Act::Leave);
    let rec = DoorRecord::default();
    let st = log.state();
    let (org, now) = (log.org.clone(), log.clock + 60_000);
    let g = |st: &OrgState, from: &Who, at: &Who, rec: &DoorRecord| gate(rec, &crate::net::keys::IdentityKeys::from_seed(&at.seed).unwrap(), &at.hex(), &org, Some(st), &from.hex(), Some(&serial(&crate::net::keys::IdentityKeys::from_seed(&at.seed).unwrap(), &org, &from.hex())), now);
    assert_eq!(g(&st, &bo, &me, &rec), Gate::Drop("not_a_member"), "a member who left is dropped");
    assert_eq!(g(&st, &cy, &me, &rec), Gate::Take, "a key never seen is taken");
    // Di, invited by me, not yet a member: my note is taken, Ed's (a pass holder, not a member) is
    // not, nor Bo's (who left); a forwarder whose pass Di holds is.
    log.invite(&me, &di);
    let st = log.state();
    assert_eq!(g(&st, &me, &di, &rec), Gate::Take, "from the inviter");
    assert_eq!(g(&st, &ed, &di, &rec), Gate::Drop("not_from_the_organisation"), "a stranger with a pass");
    assert_eq!(g(&st, &bo, &di, &rec), Gate::Drop("not_from_the_organisation"), "one who left");
    let mut held = DoorRecord::default();
    held.held.insert((log.org.clone(), ed.hex()), Held { pass: String::new(), serial: String::new(), until: DAY + 30 });
    assert_eq!(g(&st, &ed, &di, &held), Gate::Take, "a forwarder whose pass I hold");
}

/// THE ORDINARY PATH OBEYS THE DOOR (BUG-492): an organisation note that came as an ordinary sealed
/// DM (a friend, or a member reachable by anyone) from a sender I switched off, or one lost in my
/// copy, is dropped; one from a lost key invited back is not; one from a key I do not know goes on
/// to rung 2's judge.
/// Seen red 2026-12-09 with `screens_dm` taking every note as before (no gate on that path), the
/// engine's test; here with `ordinary_gate` answering Take always: "assertion `left == right`
/// failed: a switched-off sender's note is dropped on the ordinary path / left: Take / right:
/// Drop(\"switched_off\")".
#[test]
fn the_ordinary_path_drops_switched_off_and_lost_senders() {
    let (me, bo, cy, di) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4));
    let mut log = Log::found(&me);
    log.join(&me, &bo, MEMBER);
    log.join(&me, &cy, MEMBER);
    log.sign(&me, Act::Remove { who: cy.key() });
    let st = log.state();
    let mut rec = DoorRecord::default();
    rec.set_switch(&log.org, &bo.hex(), true, &[]);
    let (org, now) = (log.org.clone(), log.clock + 60_000);
    let og = |rec: &DoorRecord, st: &OrgState, from: &Who| ordinary_gate(rec, &me.hex(), &org, Some(st), &from.hex(), now);
    assert_eq!(og(&rec, &st, &bo), Gate::Drop("switched_off"), "a switched-off sender's note is dropped on the ordinary path");
    assert_eq!(og(&rec, &st, &cy), Gate::DropAndMark, "a lost sender's too");
    assert_eq!(og(&rec, &st, &di), Gate::Take, "a key not known goes on to the judge");
    assert_eq!(og(&rec, &st, &me), Gate::Take, "my own copy");
    log.invite(&me, &cy);
    assert_eq!(og(&rec, &log.state(), &cy), Gate::Take, "a lost key invited back");
    let mut all = DoorRecord::default();
    all.set_switch(&log.org, ORG_PASS_ALL, true, &[]);
    assert_eq!(og(&all, &st, &di), Gate::Drop("switched_off"), "an organisation switched off for everyone");
}

/// THE RESERVE COUNTS AGAINST THE STATED ALLOWANCE (BUG-499; D4 of the round-8 design, v16): with
/// `door_day_mib` stated at 64 in `dm_batch`, the reserve is a quarter of it, 16 MiB, not 64 MiB of
/// an assumed 256; at the default 256 it is 64 MiB.
/// Seen red 2026-12-09 with the stated budget ignored: "assertion failed: 49 MiB spent of a 64 MiB
/// allowance is within the reserve".
#[test]
fn the_reserve_counts_against_the_stated_allowance() {
    const MIB: u64 = 1024 * 1024;
    let mut live = DoorLive { budget: Some(64 * MIB), ..DoorLive::default() };
    live.spend(DAY, 40 * MIB);
    assert!(!live.in_reserve(DAY, 256 * MIB), "40 MiB of 64: not yet");
    live.spend(DAY, 9 * MIB);
    assert!(live.in_reserve(DAY, 256 * MIB), "49 MiB spent of a 64 MiB allowance is within the reserve");
    let default = DoorLive { spent: (DAY, 150 * MIB), ..DoorLive::default() };
    assert!(!default.in_reserve(DAY, 256 * MIB), "with none stated, the default stands");
    let at_default = DoorLive { spent: (DAY, 193 * MIB), ..DoorLive::default() };
    assert!(at_default.in_reserve(DAY, 256 * MIB), "at the default, the reserve is 64 MiB");
}

// ── The v16 delivery critic's review of the built door (2026-12-10, docs/reference/research/
// 2026-12-08-org-round8/reviews/org-round8-v16-delivery-review.md, findings 1 to 15) ────────────

/// A VOIDED ACCEPTANCE NAMES ONLY THE LOSSES AFTER IT (finding 14, BUG-503; D5): K joins, is
/// removed, rejoins (Accept1), is removed again, and accepts a third invitation (Accept2) while
/// another device of the owner, which saw only up to Accept1, removes K dated after Accept2. That
/// removal voids Accept2 (a checkpoint against K that had not seen it) and is then refused itself
/// (K no member). So a voided acceptance IS reachable through the fold, and K's keeping entry is
/// the second removal alone: the first was undone by Accept1.
/// Seen red 2026-12-10 with the build's Voided branch (every applied removal of K in the whole log):
/// "assertion `left == right` failed: only the removal in force keeps K out / left: [<Remove1>,
/// <Remove0>] / right: [<Remove1>]".
#[test]
fn a_voided_acceptance_names_only_the_removals_after_it() {
    let (owner, k) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&owner);
    log.join(&owner, &k, MEMBER);
    let _remove0 = log.sign(&owner, Act::Remove { who: k.key() });
    log.join(&owner, &k, MEMBER);
    let seen = log.state().heads;
    let remove1 = log.sign(&owner, Act::Remove { who: k.key() });
    let inv2 = log.invite(&owner, &k);
    let accept2 = log.sign(&k, Act::Accept { invite: inv2 });
    let at = log.clock + 5_000;
    let late = log.sign_on(&owner, Act::Remove { who: k.key() }, &seen, at);
    log.clock += 10_000;
    let st = log.state();
    let refused = |id: &str| st.log.iter().find(|l| l.entry_id == id).unwrap().refused;
    assert_eq!(refused(&accept2), Some(humanity_protocol::org::Refusal::Voided), "set up: the third acceptance is voided");
    assert_eq!(refused(&late), Some(humanity_protocol::org::Refusal::NotAMember), "set up: the late removal is then refused");
    assert!(is_lost(&st, &k.key()), "set up: K is lost");
    assert_eq!(keeping_entries(&st, &k.key(), &[]), vec![remove1], "only the removal in force keeps K out");
}

/// THE FORWARDER LEAVES THE INVITER ONCE A MEMBER ANSWERED (finding 1, BUG-502; D4): Nel, invited
/// by Ana, holds Ana's pass: Ana forwards. Once Mo answered (a door note of his came through the
/// pass Nel gave him, and Nel holds his), Mo forwards, and with Mae answered too, each resend takes
/// the next of them; never Ana again.
/// Seen red 2026-12-10 with the build's forwarder (the inviter whenever her pass is held): "assertion
/// `left == right` failed: then the member who answered / left: Some(<Ana>) / right: Some(<Mo>)".
#[test]
fn the_forwarder_leaves_the_inviter_once_a_member_answered() {
    let (ana, mo, mae, nel) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4));
    let mut log = Log::found(&ana);
    log.join(&ana, &mo, MEMBER);
    log.join(&ana, &mae, MEMBER);
    log.join(&ana, &nel, MEMBER);
    let (st, org) = (log.state(), log.org.clone());
    let held = |until| Held { pass: "p".into(), serial: "s".into(), until };
    let answered = || Given { serial: "s".into(), until: DAY + 180, pass: "p".into(), sent_day: DAY, used: true, sends: 0 };
    let mut rec = DoorRecord::default();
    rec.held.insert((org.clone(), ana.hex()), held(DAY + 30));
    assert_eq!(forwarder(&rec, &org, &st, &nel.key(), DAY, 0), Some(ana.hex()), "the inviter first");
    rec.held.insert((org.clone(), mo.hex()), held(DAY + 180));
    rec.given.insert((org.clone(), mo.hex()), Given { used: false, ..answered() });
    assert_eq!(forwarder(&rec, &org, &st, &nel.key(), DAY, 1), Some(ana.hex()), "a member whose pass I hold who has not answered is not yet one");
    rec.given.insert((org.clone(), mo.hex()), answered());
    assert_eq!(forwarder(&rec, &org, &st, &nel.key(), DAY, 1), Some(mo.hex()), "then the member who answered");
    rec.held.insert((org.clone(), mae.hex()), held(DAY + 180));
    rec.given.insert((org.clone(), mae.hex()), answered());
    let turns: BTreeSet<String> = (0..4).filter_map(|t| forwarder(&rec, &org, &st, &nel.key(), DAY, t)).collect();
    assert_eq!(turns, [mo.hex(), mae.hex()].into_iter().collect::<BTreeSet<_>>(), "rotating among those who answered, never back to the inviter");
}

/// A PASS ON ITS LAST DAY HAS NOT RUN OUT (finding 12, BUG-506): the relay takes `until == today`,
/// so a reach refusal that day means the pass was withdrawn, and the note must not go round the
/// ordinary way.
/// Seen red 2026-12-10 with `<=` (the build): "on its last day the relay still takes it".
#[test]
fn a_pass_on_its_last_day_has_not_run_out() {
    let (owner, bo) = (Who::new(1), Who::new(2));
    let log = Log::found(&owner);
    let mut rec = DoorRecord::default();
    rec.held.insert((log.org.clone(), bo.hex()), Held { pass: "p".into(), serial: "s".into(), until: DAY });
    assert!(!rec.ran_out(&log.org, &bo.hex(), DAY), "on its last day the relay still takes it");
    assert!(rec.ran_out(&log.org, &bo.hex(), DAY + 1), "the day after, it ran out");
    assert!(!rec.ran_out(&log.org, &owner.hex(), DAY + 1), "none held: nothing ran out");
}

/// THE ORDINARY PATH DROPS WHO LEFT, AS THE DOOR DOES (finding 11, BUG-507; D3 "Every path", B8):
/// while I am a member, an organisation note by the ordinary path from a key that left (seen in my
/// copy, no member now) is dropped unread; a key never seen goes on (its joining may not have
/// reached me; the judge parks it), a current member's is taken.
/// Seen red 2026-12-10 with `ordinary_gate` taking any sender not lost (the build): "assertion
/// `left == right` failed: a member who left is dropped on the ordinary path too / left: Take /
/// right: Drop(\"not_a_member\")".
#[test]
fn the_ordinary_path_drops_who_left_as_the_door_does() {
    let (me, bo, cy, di) = (Who::new(1), Who::new(2), Who::new(3), Who::new(4));
    let mut log = Log::found(&me);
    log.join(&me, &bo, MEMBER);
    log.join(&me, &cy, MEMBER);
    log.sign(&bo, Act::Leave);
    let st = log.state();
    let rec = DoorRecord::default();
    let now = log.clock + 60_000;
    let og = |from: &Who| ordinary_gate(&rec, &me.hex(), &log.org, Some(&st), &from.hex(), now);
    assert_eq!(og(&bo), Gate::Drop("not_a_member"), "a member who left is dropped on the ordinary path too");
    assert_eq!(og(&cy), Gate::Take, "a current member's is taken");
    assert_eq!(og(&di), Gate::Take, "a key never seen goes on to the judge");
}

/// THE RESERVE RECKONS FROM THE RELAY'S COUNT FOR THE KEY (finding 5, BUG-504; D4): this device sent
/// 10 MiB, but the relay states 200 MiB spent by the key today (another device of mine streamed a
/// join): less than the 64 MiB reserve is left of 256, so histories wait here too.
/// Seen red 2026-12-10 with the count held per device (the build): "200 MiB spent by the key leaves
/// less than the reserve".
#[test]
fn the_reserve_reckons_from_the_relays_count_for_the_key() {
    const MIB: u64 = 1024 * 1024;
    let mut live = DoorLive::default();
    live.spend(DAY, 10 * MIB);
    assert!(!live.in_reserve(DAY, 256 * MIB), "set up: 10 MiB of this device's own");
    live.spent_at_relay(DAY, 200 * MIB);
    assert!(live.in_reserve(DAY, 256 * MIB), "200 MiB spent by the key leaves less than the reserve");
    live.spent_at_relay(DAY + 1, 0);
    assert!(!live.in_reserve(DAY + 1, 256 * MIB), "a new relay day starts at the relay's count");
}

/// ONLY THE DEVICE THAT SIGNED THE INVITATION STREAMS THE JOIN (finding 5, BUG-504; X3): device A of
/// Ana signs Nel's invitation; Nel accepts. A streams; device B of Ana does not while A has signed
/// within a day, and does once a day passes with nothing signed by another device.
/// Seen red 2026-12-10 with every device streaming (the build): "another device does not while the
/// inviting one signed within a day".
#[test]
fn only_the_device_that_signed_the_invitation_streams_the_join() {
    let (ana, nel) = (Who::new(1), Who::new(4));
    let mut log = Log::found(&ana);
    let inv = log.invite(&ana, &nel);
    log.sign(&nel, Act::Accept { invite: inv.clone() });
    let (st, org) = (log.state(), log.org.clone());
    let now = log.clock + 60_000;
    let (mut a, b) = (DoorRecord::default(), DoorRecord::default());
    a.note_signed(&org, &inv, now + 86_400_000, now);
    assert!(a.streams_join(&org, &inv, &st, &ana.key(), now), "the device that signed it streams");
    assert!(!b.streams_join(&org, &inv, &st, &ana.key(), now), "another device does not while the inviting one signed within a day");
    assert!(b.streams_join(&org, &inv, &st, &ana.key(), now + 2 * 86_400_000), "and does once that device signed nothing for a day");
}

/// THE MEMBERS I CANNOT REACH YET, AND UNTIL WHEN (finding 15, BUG-508; D4 "Send my pass again",
/// LV14): a device holding no pass of Bo's (a restored install, or a newcomer not yet answered)
/// lists Bo from the first read, with the day by which Bo's renewal reaches it at the latest (90
/// days on); a later read keeps that day; once Bo's pass is held, Bo is off the list.
/// Seen red 2026-12-10 with nothing recorded (the build): "assertion `left == right` failed: Bo is
/// listed from the first read / left: [] / right: [(<Bo>, 20890)]".
#[test]
fn a_member_i_cannot_reach_is_listed_until_their_pass_reaches_me() {
    let (me, bo) = (Who::new(1), Who::new(2));
    let mut log = Log::found(&me);
    log.join(&me, &bo, MEMBER);
    let orgs = vec![(log.org.clone(), log.state())];
    let mut rec = DoorRecord::default();
    reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY);
    assert_eq!(rec.unreached_until(&log.org), vec![(bo.hex(), DAY + RENEW_UNDER_DAYS)], "Bo is listed from the first read");
    reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY + 5);
    assert_eq!(rec.unreached_until(&log.org), vec![(bo.hex(), DAY + RENEW_UNDER_DAYS)], "a later read keeps the first day");
    rec.held.insert((log.org.clone(), bo.hex()), Held { pass: "p".into(), serial: "s".into(), until: DAY + 180 });
    reconcile(&mut rec, &crate::net::keys::IdentityKeys::from_seed(&me.seed).unwrap(), &me.hex(), &orgs, &no_order(), &[], DAY + 6);
    assert!(rec.unreached_until(&log.org).is_empty(), "with Bo's pass held, Bo is off the list");
}
