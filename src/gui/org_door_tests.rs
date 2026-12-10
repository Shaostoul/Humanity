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
}

/// A pass `issuer` gives `grantee` for `org`, through `until`, minted on relay day DAY.
fn pass(issuer: &Who, grantee: &Who, org: &str, until: i64) -> String {
    build_org_pass(&issuer.seed, AUD, &issuer.hex(), &grantee.hex(), &serial(&issuer.seed, org, &grantee.hex()), until, DAY).unwrap()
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
    assert_eq!(keeping_entries(&after, &bo.key()).first(), Some(&removal), "the removal keeps Bo out");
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
    let bo_serial = serial(&me.seed, &r.org, &bo.hex());
    let g = |rec: &DoorRecord, st: &OrgState, org: &str, from: &Who, pass: Option<&str>, me_: &Who, now: u64| gate(rec, &me_.seed, &me_.hex(), org, Some(st), &from.hex(), pass, now);
    assert_eq!(g(&rec, &st, &r.org, &me, None, &me, r.clock), Gate::Take, "a self-copy");
    assert_eq!(g(&rec, &q.state(), &q.org, &bo, Some(&bo_serial), &me, r.clock), Gate::Drop("another_org"), "a note of organisation Q through R's pass is dropped");
    assert_eq!(g(&rec, &st, &r.org, &bo, Some(&bo_serial), &me, r.clock), Gate::Take, "a current member");
    assert_eq!(g(&rec, &st, &r.org, &bo, None, &me, r.clock), Gate::Drop("no_pass"));
    let mut off = DoorRecord::default();
    off.off.insert((r.org.clone(), bo.hex()));
    assert_eq!(g(&off, &st, &r.org, &bo, Some(&bo_serial), &me, r.clock), Gate::Drop("switched_off"));
    r.sign(&me, Act::Remove { who: cy.key() });
    let cy_serial = serial(&me.seed, &r.org, &cy.hex());
    assert_eq!(g(&rec, &r.state(), &r.org, &cy, Some(&cy_serial), &me, r.clock), Gate::DropAndMark, "a lost member's note marks its serial");
    // Bo leaves: Bo's app drops door notes of R from then on.
    r.sign(&bo, Act::Leave);
    let me_serial_at_bo = serial(&bo.seed, &r.org, &me.hex());
    assert_eq!(g(&rec, &r.state(), &r.org, &me, Some(&me_serial_at_bo), &bo, r.clock), Gate::Drop("not_a_member"), "door notes after leaving are dropped");
    // Di, invited and not yet joined, takes a note from a member.
    r.invite(&me, &di);
    let at_di = serial(&di.seed, &r.org, &me.hex());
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
    let (bo_s, cy_s) = (serial(&me.seed, &log.org, &bo.hex()), serial(&me.seed, &log.org, &cy.hex()));
    let held_tag = org_pass_tag(&me.seed, &removal, &bo.hex());
    let mut rec = DoorRecord::default();
    let orgs = vec![(log.org.clone(), st.clone())];
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &rows(&[(&bo_s, "removal", DAY + 100, Some(&held_tag))]), DAY);
    assert_eq!(plan.restore, vec![(bo_s.clone(), "removal".to_string())], "a stale row cleared by the device holding the undoing");
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &rows(&[(&bo_s, "removal", DAY + 100, Some(&"0".repeat(32)))]), DAY);
    assert!(plan.restore.is_empty(), "a row whose tag names nothing held stays");
    assert!(plan.blocked.contains(&bo_s) && !plan.mint.iter().any(|(_, w, _)| w == &bo.hex()), "and no pass is renewed under it");
    // Cy is removed here: the row is written once, naming the removal.
    let cy_out = log.sign(&me, Act::Remove { who: cy.key() });
    rec.lost.insert((log.org.clone(), cy.hex()));
    let orgs = vec![(log.org.clone(), log.state())];
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY);
    assert_eq!(plan.revoke, vec![(cy_s.clone(), "removal".to_string(), Some(org_pass_tag(&me.seed, &cy_out, &cy.hex())))], "a key that turned lost gets its removal row");
    assert!(rec.lost.is_empty(), "written once");
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &rows(&[(&cy_s, "removal", DAY + 187, Some("t"))]), DAY);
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
    let s = serial(&me.seed, &log.org, &bo.hex());
    let mark = |rec: &mut DoorRecord| {
        let m = rec.marks.entry(s.clone()).or_insert_with(|| Mark { org: orgs[0].0.clone(), who: bo.hex(), ..Mark::default() });
        m.pending = true;
    };
    let mut rec = DoorRecord::default();
    mark(&mut rec);
    let full: Vec<Row> = (0..ROWS_MAX).map(|i| Row { serial: format!("{i:032x}"), kind: "switch".into(), org_until: DAY + 100, tag: None }).collect();
    assert!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &full, DAY).revoke.iter().all(|(x, _, _)| x != &s), "never with 4,096 rows on record");
    mark(&mut rec);
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY);
    assert_eq!(plan.revoke, vec![(s.clone(), "removal".into(), Some(org_pass_tag(&me.seed, &removal, &bo.hex())))]);
    assert_eq!(rec.marks[&s].named, vec![removal.clone()]);
    // The record survives a restart (its JSON), named tags and all.
    let mut rec = DoorRecord::from_json(&rec.to_json()).expect("the record reads back");
    mark(&mut rec);
    assert_eq!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY).revoke, vec![], "at most once for each tag");
    // A row there clears the mark and spends nothing.
    mark(&mut rec);
    assert!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &rows(&[(&s, "removal", DAY + 9, Some("t"))]), DAY).revoke.is_empty());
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
    let s = serial(&me.seed, &log.org, &bo.hex());
    let mut rec = DoorRecord::default();
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &rows(&[(&s, "switch", DAY + 80, None)]), DAY);
    assert!(rec.is_off(&log.org, &bo.hex()), "another device's switch turns the door off here");
    assert_eq!(plan.revoke, vec![(s.clone(), "switch".to_string(), None)], "under 90 days left: withdrawn again");
    reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY);
    assert!(!rec.is_off(&log.org, &bo.hex()), "turned back on by another device");
    rec.off.insert((log.org.clone(), bo.hex()));
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY);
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
    let s = serial(&me.seed, &log.org, &bo.hex());
    let k = (log.org.clone(), bo.hex());
    let mut rec = DoorRecord::default();
    assert_eq!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY).mint, vec![(log.org.clone(), bo.hex(), ORG_PASS_DAYS)], "a member with no pass of mine");
    rec.given.insert(k.clone(), Given { serial: s.clone(), until: DAY + 120, pass: "p".into(), sent_day: DAY - 3, used: false });
    let plan = reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY);
    assert!(plan.mint.is_empty() && plan.resend.is_empty(), "sent 3 days ago: not yet");
    rec.given.get_mut(&k).unwrap().sent_day = DAY - 7;
    assert_eq!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY).resend, vec![k.clone()], "7 days on, unused: again");
    rec.used(&log.org, &bo.hex(), &s, DAY + 120);
    assert!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY).resend.is_empty(), "used: not again");
    rec.given.get_mut(&k).unwrap().until = DAY + 80;
    assert_eq!(reconcile(&mut rec, &me.seed, &me.hex(), &orgs, &[], DAY).mint.len(), 1, "fewer than 90 days left: renewed");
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
    let mut store = OrgStore::load_at(&seed, Some(path.clone()));
    store.door_edit(|r| {
        r.marks.insert("ab".repeat(16), Mark { org: "o".into(), who: "w".into(), pending: true, named: vec!["e1".into()] });
    });
    let want = store.door().clone();
    std::fs::write(&path, b"not an organisations file").unwrap();
    let again = OrgStore::load_at(&seed, Some(path.clone()));
    assert!(again.problem().is_some(), "the organisations file did not open");
    assert_eq!(again.door(), &want, "the record survives a restart");
    let _ = std::fs::remove_file(path.with_extension("door"));
    if let Some(crate::gui::orgs_store::StoreProblem::KeptAside(p)) = again.problem() {
        let _ = std::fs::remove_file(p);
    }
}
