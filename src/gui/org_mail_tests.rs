// Child of gui/org_mail.rs (#[path]): organisations rung 2's delivery rules, no socket. Each test
// was seen failing once on purpose, recorded at the test.

use super::*;
use humanity_protocol::org::{build_entry, build_founding, fold, role_book_from_json, Directory, Founding, Listing, ADMIN, MEMBER};
use humanity_protocol::pq_crypto::DilithiumKeypair;
use crate::gui::org_door::{passes_of, NotePass};

const T0: u64 = 1_800_000_000_000;

fn key(n: u8) -> DilithiumKeypair {
    DilithiumKeypair::from_seed(&[n; 32])
}

/// An organisation's objects, signed the way the apps sign (each entry following the heads).
struct Log {
    org: String,
    objects: Vec<Object>,
    clock: u64,
}

impl Log {
    fn found(owner: &DilithiumKeypair) -> Log {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data/orgs/roles.json");
        let roles = role_book_from_json(&std::fs::read_to_string(path).unwrap()).unwrap().roles;
        let f = Founding { name: "Cart crew".into(), about: String::new(), directory: Directory::Members, roles };
        let o = build_founding(owner, &f, T0).unwrap();
        Log { org: o.object_id().unwrap().to_hex(), objects: vec![o], clock: T0 }
    }
    fn state(&self) -> OrgState {
        fold(&self.org, &self.objects, self.clock).unwrap()
    }
    fn sign(&mut self, kp: &DilithiumKeypair, act: Act) -> String {
        let prev = self.state().heads;
        self.clock += 1000;
        let o = build_entry(kp, &self.org, &act, &prev, self.clock).unwrap();
        let id = o.object_id().unwrap().to_hex();
        self.objects.push(o);
        id
    }
    fn join(&mut self, by: &DilithiumKeypair, who: &DilithiumKeypair, role: &str) -> String {
        let inv = self.sign(by, Act::Invite { who: who.public_key(), role: role.into(), until: self.clock + 86_400_000 });
        self.sign(who, Act::Accept { invite: inv })
    }
}

/// A change goes in whole notes no longer than the limit (one object alone may be), and reads back
/// as the same objects in any order.
///
/// Red first, 2026-11-15: with the limit in `note_texts` made a hundred times larger, every object
/// went in one note and "seven objects of about 7 KB do not fit one note" failed. (2026-12-09: the
/// limit counts bytes as the sealed payload carries them, D6, so nineteen objects now.)
#[test]
fn a_change_goes_in_whole_notes_and_reads_back() {
    let (owner, a) = (key(1), key(2));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    for n in 0..16 {
        log.sign(&a, Act::Listing { name: format!("Al {n}"), level: Listing::Members });
    }
    let notes = note_texts(&log.org, &log.objects);
    assert!(notes.len() >= 3, "nineteen objects of about 7 KB do not fit two notes");
    let mut back = Vec::new();
    for n in &notes {
        assert!(is_note(n));
        let (org, objs) = parse_note(n).expect("a note reads");
        assert_eq!(org, log.org);
        assert!(!objs.is_empty(), "every note carries an object");
        assert!(carried_bytes(n) <= NOTE_BYTES_MAX || objs.len() == 1, "a note is within the limit unless one object is alone");
        back.extend(objs);
    }
    let ids = |v: &[Object]| v.iter().map(|o| o.object_id().unwrap().to_hex()).collect::<Vec<_>>();
    assert_eq!(ids(&back), ids(&log.objects));
}

/// PACKING BY BYTES, PASSES COUNTED (D6; BUG-491): real signed entries and real organisation passes
/// (about 4,500 bytes each, the grantee's whole key in hex) packed together: every note stays within
/// [`NOTE_BYTES_MAX`] as the sealed payload carries it, every pass goes exactly once, the objects
/// read back in order, and passes for a forwarder alone go in bare notes of their own. At most a
/// burst of notes goes for one delivery; the passes beyond it wait.
/// Seen red 2026-12-09 with the old packer (every pass in the first note): "a note carrying passes
/// stays within the limit: 196881 bytes".
#[test]
fn notes_are_packed_by_bytes_with_their_passes() {
    use humanity_protocol::pq_crypto::{build_org_pass, derive_dilithium_seed, org_pass_serial};
    let (owner, a) = (key(1), key(2));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    for n in 0..16 {
        log.sign(&a, Act::Listing { name: format!("Al {n}"), level: Listing::Members });
    }
    // Real passes: twelve members' passes for one newcomer, as a forwarder carries them.
    let person = |n: u8| {
        let seed = vec![n; 32];
        let hex = hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key());
        (seed, hex)
    };
    let (_, newcomer) = person(90);
    let passes: Vec<NotePass> = (0..12u8)
        .map(|i| {
            let (seed, issuer) = person(100 + i);
            let serial = org_pass_serial(&seed, &log.org, &newcomer);
            let pass = build_org_pass(&seed, "united-humanity.us", &issuer, &newcomer, &serial, 20_830, 20_800).unwrap();
            NotePass { from: Some(issuer), to: Some(newcomer.clone()), pass }
        })
        .collect();
    assert!(passes[0].pass.len() > 4_000, "a pass with the grantee's key is about 4,500 bytes");
    let notes = pack_notes(&log.org, &log.objects, &passes);
    let mut back = Vec::new();
    let mut carried = Vec::new();
    for n in &notes {
        let (_, objs) = parse_note(&n.text).expect("a note reads");
        let ps = passes_of(&n.text);
        let bytes = carried_bytes(&n.text);
        assert!(bytes <= NOTE_BYTES_MAX || (objs.len() == 1 && ps.is_empty()), "a note carrying passes stays within the limit: {bytes} bytes");
        assert_eq!(n.carries, !ps.is_empty(), "a note is marked as carrying passes exactly when it does");
        back.extend(objs);
        carried.extend(ps);
    }
    let ids = |v: &[Object]| v.iter().map(|o| o.object_id().unwrap().to_hex()).collect::<Vec<_>>();
    assert_eq!(ids(&back), ids(&log.objects), "the objects read back in order");
    assert_eq!(carried.len(), passes.len(), "every pass goes once");
    assert!(passes.iter().all(|p| carried.contains(p)));
    // A forwarder's note of passes alone: bare notes, each within the limit (one note of ten passes
    // was a 139,930-byte frame, and the relay ended the connection).
    let alone = pack_notes(&log.org, &[], &passes);
    assert!(alone.len() >= 2, "twelve passes do not fit one note");
    assert!(alone.iter().all(|n| carried_bytes(&n.text) <= NOTE_BYTES_MAX && n.carries));
    // At most one note for this step: the passes that would need a second wait.
    let step = pack_step(&log.org, &[], &passes, &[], &[], 1);
    assert!(step.notes.len() == 1 && step.passes < passes.len(), "the passes past the burst wait");
    assert_eq!(step.notes[0].passes, passes[..step.passes].to_vec(), "and what goes is the first passes, in the one note");
}

/// ANSWERS COUNTED IN THE NOTE'S BYTES (rung 3e, docs/design/organisations.md section 8c.2): real
/// signed entries, real-sized passes and 1,500 answers (`humanity_protocol::org_answers`) packed
/// together: every note stays within [`NOTE_BYTES_MAX`] as the sealed payload carries it and holds
/// at most `org_answers::NOTE_MAX` answers (what the reader takes), every answer goes once and in
/// order, the objects and passes read back as before, and a step that stops at its burst says how
/// many answers it took. The website's packer is held to the same in
/// scripts/tests/org-mail-web.test.js.
///
/// Red first, 2026-12-13: with each answer's size left out of `pack_step`'s count (`add` of the
/// answers' loop 0), "a note carrying answers stays within the limit: 94900 bytes" failed.
#[test]
fn answers_are_counted_in_the_notes_bytes() {
    use humanity_protocol::org_answers::{of_note, Rsvp, Say, NOTE_MAX};
    let (owner, a) = (key(1), key(2));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    for n in 0..16 {
        log.sign(&a, Act::Listing { name: format!("Al {n}"), level: Listing::Members });
    }
    let passes: Vec<NotePass> = (0..3)
        .map(|i| NotePass { from: None, to: None, pass: format!("{{\"v\":1,\"serial\":\"{i:032x}\",\"sig\":\"{}\"}}", "S".repeat(4412)) })
        .collect();
    let answers: Vec<Rsvp> = (0..1_500u64).map(|n| Rsvp { event: format!("{:032x}", n / 3), n: n % 3, say: Say::ALL[(n % 3) as usize], at: T0 + n }).collect();
    let step = pack_step(&log.org, &log.objects, &passes, &answers, &[], usize::MAX);
    let (mut objs, mut ps, mut rs) = (Vec::new(), Vec::new(), Vec::new());
    for n in &step.notes {
        let bytes = carried_bytes(&n.note.text);
        let got = of_note(&n.note.text);
        assert!(bytes <= NOTE_BYTES_MAX, "a note carrying answers stays within the limit: {bytes} bytes");
        assert!(got.len() <= NOTE_MAX, "a note carries at most {NOTE_MAX} answers, as the reader takes them");
        assert_eq!(got, n.rsvp, "the note carries the answers the step says");
        objs.extend(parse_note(&n.note.text).unwrap().1);
        ps.extend(passes_of(&n.note.text));
        rs.extend(got);
    }
    let ids = |v: &[Object]| v.iter().map(|o| o.object_id().unwrap().to_hex()).collect::<Vec<_>>();
    assert_eq!(ids(&objs), ids(&log.objects), "the objects read back in order");
    assert_eq!(ps, passes, "every pass goes once");
    assert_eq!(rs, answers, "every answer goes once, in order");
    assert_eq!((step.objects, step.passes, step.rsvp), (log.objects.len(), passes.len(), answers.len()));
    // A burst of one note: the answers it took are the first ones; the rest wait.
    let one = pack_step(&log.org, &[], &[], &answers, &[], 1);
    assert_eq!(one.notes.len(), 1);
    assert!(one.rsvp > 0 && one.rsvp < answers.len(), "the answers past the burst wait");
    assert_eq!(one.notes[0].rsvp, answers[..one.rsvp].to_vec());
    assert!(!one.notes[0].note.carries, "answers alone do not mark a note as carrying passes");
}

/// PACKING IS LINEAR IN THE PASSES WAITING; A STEP PACKS ONLY THE NOTES IT CAN SEND (the delivery
/// critic's finding 6, BUG-513; D6): 1,000 waiting passes of the real size (4,500-byte passes, keys
/// of 3,904 characters) pack in well under a second, and one step packs its 6 notes and stops,
/// every note within the limit, the passes it took the first ones in order.
/// Seen red 2026-12-10 with the build's packer (first-fit, re-serialising a whole note for every
/// pass it tries; a debug build): "1,000 waiting passes packed in 739271 ms".
#[test]
fn a_thousand_waiting_passes_pack_in_linear_time() {
    let org = "a".repeat(64);
    let one = |i: usize| NotePass {
        from: Some("k".repeat(3904)),
        to: None,
        pass: format!("{{\"v\":1,\"aud\":\"united-humanity.us\",\"serial\":\"{:032x}\",\"until\":20980,\"sig\":\"{}\"}}", i, "S".repeat(4412)),
    };
    let passes: Vec<NotePass> = (0..1_000).map(one).collect();
    let t = std::time::Instant::now();
    let step = pack_step(&org, &[], &passes, &[], &[], 6);
    let all = pack_notes(&org, &[], &passes);
    let ms = t.elapsed().as_millis();
    // Under a second in a release build. The test run is a debug build (unoptimised serde_json),
    // where the linear packer took 1,585 to 2,603 ms for both calls and the build's packer 739,271
    // ms, so a debug run allows 10 s: still 70 times under the quadratic packer.
    let allowed = if cfg!(debug_assertions) { 10_000 } else { 1_000 };
    assert!(ms < allowed, "1,000 waiting passes packed in {ms} ms");
    assert_eq!(step.notes.len(), 6, "a step packs only the notes it can send");
    let taken: Vec<NotePass> = step.notes.iter().flat_map(|n| n.passes.clone()).collect();
    assert_eq!(taken, passes[..step.passes].to_vec(), "the step took the first passes, in order");
    for n in step.notes.iter().map(|n| &n.note).chain(all.iter()) {
        assert!(carried_bytes(&n.text) <= NOTE_BYTES_MAX && n.carries, "every note within the limit");
    }
    assert_eq!(all.iter().map(|n| passes_of(&n.text).len()).sum::<usize>(), 1_000, "every pass goes once");
}

/// A removed member stops receiving: the removal itself goes to them (so they learn it), nothing
/// after it does, and a note from them is no longer taken by a member's app.
///
/// Red first, 2026-11-15: with `recipients` also listing everyone ever invited, the change after the
/// removal still went to C ("nothing after the removal goes to C" failed); with `judge` answering
/// Merge for every sender, the owner's app took C's note after the removal.
#[test]
fn a_removed_member_stops_receiving() {
    let (owner, a, c) = (key(1), key(2), key(4));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    log.join(&a, &c, MEMBER);
    let removal = Act::Remove { who: c.public_key() };
    log.sign(&a, removal.clone());
    let st = log.state();
    assert!(recipients(&st, &a.public_key(), &removal).contains(&c.public_key()), "the removal itself goes to C");
    let after = Act::Settings { name: Some("Cans".into()), about: None, directory: None };
    log.sign(&owner, after.clone());
    assert!(!recipients(&log.state(), &owner.public_key(), &after).contains(&c.public_key()), "nothing after the removal goes to C");
    // C, removed, signs a change; the owner's app does not merge C's note (parked, never merged).
    let late = build_entry(&c, &log.org, &Act::Listing { name: "C".into(), level: Listing::Members }, &log.state().heads, log.clock + 1000).unwrap();
    assert_eq!(judge(&log.org, &log.objects, &[late], &owner.public_key(), &c.public_key(), log.clock + 2000), Take::Park);
    // And C's own app, holding the removal, takes nothing more from the members.
    let next = build_entry(&owner, &log.org, &Act::Settings { name: Some("Cans 2".into()), about: None, directory: None }, &log.state().heads, log.clock + 3000).unwrap();
    assert_eq!(judge(&log.org, &log.objects, &[next], &c.public_key(), &owner.public_key(), log.clock + 4000), Take::Drop("not_mine"));
}

/// Only my own devices, fellow members and invitations are taken; a stranger's note is not; a
/// note from someone not yet known as a member waits parked until the log that proves them comes.
///
/// Red first, 2026-11-15: with `judge` answering Merge for every sender, the stranger's note to an
/// organisation I hold read Merge where Park is right.
#[test]
fn only_my_devices_members_and_invitations_are_taken() {
    let (owner, a, b, stranger) = (key(1), key(2), key(3), key(9));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    let entry = log.objects.last().unwrap().clone();
    let now = log.clock + 1000;
    // My own key: another device of mine.
    assert_eq!(judge(&log.org, &log.objects, &[entry.clone()], &a.public_key(), &a.public_key(), now), Take::Merge);
    // A fellow member.
    assert_eq!(judge(&log.org, &log.objects, &[entry.clone()], &a.public_key(), &owner.public_key(), now), Take::Merge);
    // A stranger, to an organisation I hold: parked until a log proves them, never merged.
    assert_eq!(judge(&log.org, &log.objects, &[entry.clone()], &a.public_key(), &stranger.public_key(), now), Take::Park);
    // A stranger's note about an organisation I do not hold: dropped.
    assert_eq!(judge(&log.org, &[], &[entry], &b.public_key(), &stranger.public_key(), now), Take::Drop("not_invited"));
    // An invitation for me from its inviter: taken, though I hold nothing of it.
    let inv = log.sign(&a, Act::Invite { who: b.public_key(), role: MEMBER.into(), until: log.clock + 86_400_000 });
    let st = log.state();
    let chain: Vec<String> = std::iter::once(log.org.clone()).chain(st.invites[&inv].support.iter().cloned()).chain(std::iter::once(inv.clone())).collect();
    let carried: Vec<Object> = log.objects.iter().filter(|o| chain.contains(&o.object_id().unwrap().to_hex())).cloned().collect();
    assert_eq!(judge(&log.org, &[], &carried, &b.public_key(), &a.public_key(), log.clock), Take::Merge);
    // The same invitation relayed by someone who did not make it: dropped.
    assert_eq!(judge(&log.org, &[], &carried, &b.public_key(), &owner.public_key(), log.clock), Take::Drop("not_invited"));
}

/// The inviter's app sees which members joined through its own invitations, with their acceptance.
///
/// Red first, 2026-11-15: with the `i.by == me` test removed, the owner's app also claimed A's
/// invitee ("only the inviter forwards" failed).
#[test]
fn the_inviter_forwards_an_acceptance_of_its_invitation() {
    let (owner, a, b) = (key(1), key(2), key(3));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    let before = log.state();
    let accept = log.join(&a, &b, MEMBER);
    let after = log.state();
    assert_eq!(joined_by_my_invitation(&before, &after, &a.public_key()), vec![(b.public_key(), accept)]);
    assert!(joined_by_my_invitation(&before, &after, &owner.public_key()).is_empty(), "only the inviter forwards");
    // What a signed invitation queues: my devices, every other member, and the invitation to B.
    let inv = log.sign(&a, Act::Invite { who: key(5).public_key(), role: MEMBER.into(), until: log.clock + 86_400_000 });
    let st = log.state();
    let act = Act::Invite { who: key(5).public_key(), role: MEMBER.into(), until: 0 };
    let items = deliveries(&st, &a.public_key(), &inv, &act, Some(&[log.org.clone(), inv.clone()]));
    let to: BTreeSet<String> = items.iter().map(|i| i.to.clone()).collect();
    let want: BTreeSet<String> = [&a, &owner, &b, &key(5)].iter().map(|k| hex::encode(k.public_key())).collect();
    assert_eq!(to, want);
}

/// The very note texts of one delivery, written and signed by the WEBSITE
/// (scripts/tests/fixtures/org-note-v1.json, from scripts/gen-org-note-fixture.mjs), taken through
/// this app's arrival rule and folded: the state written by hand there, as
/// scripts/tests/org-mail-web.test.js reaches with the website's rules. One set of bytes, one answer.
///
/// Red first, 2026-11-15: with the invitation path of `judge` removed (an organisation this device
/// does not hold always dropped), "every note is taken" failed on the invitation.
#[test]
fn the_notes_of_one_delivery_apply_as_recorded() {
    use base64::Engine;
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-note-v1.json");
    let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the note fixture")).unwrap();
    let org_id = fx["org"].as_str().unwrap();
    let now = fx["now"].as_u64().unwrap();
    let key = |who: &str| base64::engine::general_purpose::STANDARD.decode(fx["keys"][who].as_str().unwrap()).unwrap();
    let notes = fx["notes"].as_array().unwrap();
    // The inviter's own log starts with what it signed itself: the founding and the invitation.
    let mut logs: std::collections::BTreeMap<&str, Vec<Object>> = [("a", parse_note(notes[0]["text"].as_str().unwrap()).unwrap().1), ("b", Vec::new())].into_iter().collect();
    for n in notes {
        let (to, from) = (n["to"].as_str().unwrap(), n["from"].as_str().unwrap());
        let (org, objects) = parse_note(n["text"].as_str().unwrap()).expect("a note reads");
        assert_eq!(org, org_id);
        let mine = logs[to].clone();
        assert_eq!(judge(org_id, &mine, &objects, &key(to), &key(from), now), Take::Merge, "every note is taken: {}", n["why"]);
        org::merge(org_id, logs.get_mut(to).unwrap(), objects);
    }
    let st = fold(org_id, &logs["b"], now).unwrap();
    let e = &fx["expect"];
    assert_eq!(st.name, e["name"].as_str().unwrap());
    let members: serde_json::Map<String, serde_json::Value> = st.members.values().map(|m| (m.did.clone(), serde_json::json!(m.role))).collect();
    assert_eq!(serde_json::Value::Object(members), e["members"]);
    assert_eq!(st.held as u64, e["held"].as_u64().unwrap());
    let applied: Vec<serde_json::Value> = st.log.iter().skip(1).filter(|l| l.refused.is_none()).map(|l| serde_json::json!(l.entry_id)).collect();
    assert_eq!(serde_json::Value::from(applied), e["entries"]);
}

/// Rung 3e (docs/design/organisations.md section 8c.2): the notes carrying answers, written and
/// signed by the WEBSITE (the `answers` part of scripts/tests/fixtures/org-note-v1.json), taken after
/// the delivery above through this app's arrival rule, then the answers' rule
/// (humanity_protocol::org_answers): the answers written by hand there, as
/// scripts/tests/org-answers-web.test.js keeps them with the website's rules. The event rides in the
/// same note as its organiser's answer; an invitee who has not joined has their note taken and their
/// answer dropped; a stranger's note is set aside; a refused list is dropped; my other device's answer
/// is taken; the larger `at` wins.
///
/// Red first, 2026-12-13: with `org_answers::take` keeping answers from any key that signed the note,
/// "b keeps what is recorded" failed (the stranger's answer, from the note set aside, kept).
#[test]
fn the_notes_with_answers_are_taken_as_recorded() {
    use base64::Engine;
    use humanity_protocol::org_answers::{self, Book};
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-note-v1.json");
    let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the note fixture")).unwrap();
    let org_id = fx["org"].as_str().unwrap();
    let now = fx["now"].as_u64().unwrap();
    let key = |who: &str| {
        let b64 = fx["keys"][who].as_str().or_else(|| fx["answers"]["keys"][who].as_str()).unwrap();
        base64::engine::general_purpose::STANDARD.decode(b64).unwrap()
    };
    let notes = fx["notes"].as_array().unwrap();
    let mut logs: std::collections::BTreeMap<&str, Vec<Object>> = [("a", parse_note(notes[0]["text"].as_str().unwrap()).unwrap().1), ("b", Vec::new())].into_iter().collect();
    for n in notes {
        let (to, from) = (n["to"].as_str().unwrap(), n["from"].as_str().unwrap());
        let (_, objects) = parse_note(n["text"].as_str().unwrap()).unwrap();
        let mine = logs[to].clone();
        if judge(org_id, &mine, &objects, &key(to), &key(from), now) == Take::Merge {
            org::merge(org_id, logs.get_mut(to).unwrap(), objects);
        }
    }
    let mut books: std::collections::BTreeMap<&str, Book> = [("a", Book::default()), ("b", Book::default())].into_iter().collect();
    for n in fx["answers"]["notes"].as_array().unwrap() {
        let (to, from, text) = (n["to"].as_str().unwrap(), n["from"].as_str().unwrap(), n["text"].as_str().unwrap());
        let (org, objects) = parse_note(text).expect("a note reads");
        assert_eq!(org, org_id);
        let mine = logs[to].clone();
        let verdict = match judge(org_id, &mine, &objects, &key(to), &key(from), now) {
            Take::Merge => "merge",
            Take::Park => "park",
            Take::Drop(_) => "drop",
        };
        assert_eq!(verdict, n["verdict"].as_str().unwrap(), "the arrival rule: {}", n["why"]);
        if verdict != "merge" {
            continue;
        }
        org::merge(org_id, logs.get_mut(to).unwrap(), objects);
        let st = fold(org_id, &logs[to], now).ok();
        org_answers::take(books.get_mut(to).unwrap(), st.as_ref(), &key(to), &key(from), &org_answers::of_note(text));
    }
    assert_eq!(books["a"].to_json(), fx["answers"]["expect"]["a"], "a keeps what is recorded");
    assert_eq!(books["b"].to_json(), fx["answers"]["expect"]["b"], "b keeps what is recorded");
    let st = fold(org_id, &logs["b"], now).unwrap();
    assert!(st.events.contains_key(fx["answers"]["event"].as_str().unwrap()), "the event rode in the note with the answer");
}

/// Rung 3c (docs/design/organisations.md section 8c.2): an event at every field limit, and an
/// announcement at its limit, each following the most entries an entry may name (16) and written in
/// four-byte characters (the most bytes a character takes), packs into ONE note within
/// [`NOTE_BYTES_MAX`] as the sealed payload carries it. Delivery is unchanged: this holds the limits
/// to what one note carries. The website's packer is held to the same in
/// scripts/tests/org-log-web.test.js.
///
/// Red first, 2026-12-10: with `org::DETAILS_MAX` raised to 12,000 (the event built at it), "the
/// event at its limits packs into one note within the limit" failed: one note of 74,502 carried
/// bytes (the website's packer the same, run the same way).
#[test]
fn an_event_at_the_field_limits_packs_into_one_note() {
    use humanity_protocol::org::{OrgEvent, Repeat, ANNOUNCE_MAX, DETAILS_MAX, PLACE_MAX, PREV_MAX, TITLE_MAX};
    let admin = key(2);
    let org_id = "0f".repeat(32);
    let prev: Vec<String> = (0..PREV_MAX).map(|n| format!("{n:02x}").repeat(32)).collect();
    let wide = |n: usize| "\u{1F96B}".repeat(n); // a tin can: one character, four bytes in UTF-8
    let full = OrgEvent {
        id: "ff".repeat(16),
        title: wide(TITLE_MAX),
        day: None,
        last_day: None,
        at: Some(T0),
        until: Some(T0 + 3_600_000),
        repeat: Some(Repeat::Monthly),
        repeat_until: Some("2099-12-31".into()),
        place: Some(wide(PLACE_MAX)),
        details: Some(wide(DETAILS_MAX)),
        color: Some("#abcdef".into()),
        cancelled: true,
    };
    assert_eq!(org::event_problem(&full), None, "the event is at its limits, not over them");
    let event = build_entry(&admin, &org_id, &Act::Event { event: full }, &prev, T0).unwrap();
    let announcement = build_entry(&admin, &org_id, &Act::Announce { id: "fe".repeat(16), text: wide(ANNOUNCE_MAX), withdrawn: true }, &prev, T0).unwrap();
    for (what, entry) in [("the event at its limits", event), ("the announcement at its limit", announcement)] {
        let notes = pack_notes(&org_id, std::slice::from_ref(&entry), &[]);
        assert_eq!(notes.len(), 1, "{what} packs into one note");
        let bytes = carried_bytes(&notes[0].text);
        assert!(bytes <= NOTE_BYTES_MAX, "{what} packs into one note within the limit: {bytes} carried bytes");
        let (_, back) = parse_note(&notes[0].text).expect("the note reads");
        assert_eq!(org::parse_act(&back[0]), org::parse_act(&entry), "and reads back as signed");
    }
}

/// RUNG 3G: CHAT LINES ARE COUNTED IN THE NOTE'S BYTES (docs/design/organisations.md section 8c.3):
/// five short lines share one note; 600 lines of the most characters a line may hold (each four
/// bytes in UTF-8), with entries and passes, pack so that every note stays within [`NOTE_BYTES_MAX`]
/// as the sealed payload carries it and holds at most `org_chat::NOTE_MAX` lines (what the reader
/// takes), every line once and in order; a step that stops at its burst says how many lines it took.
/// The website's packer is held to the same in scripts/tests/org-chat-web.test.js.
///
/// Red first, 2026-12-14: with each line's size left out of `pack_step`'s count, "a note carrying
/// lines stays within the limit: 4176614 bytes" failed.
#[test]
fn lines_are_counted_in_the_notes_bytes() {
    use humanity_protocol::org_chat::{of_note, Line, NOTE_MAX, TEXT_MAX};
    let (owner, a) = (key(1), key(2));
    let mut log = Log::found(&owner);
    log.join(&owner, &a, ADMIN);
    let short: Vec<Line> = (0..5u8).map(|n| Line::new([n; 16], T0 + n as u64, &format!("Line {n}"), None).unwrap()).collect();
    let five = pack_step(&log.org, &[], &[], &[], &short, usize::MAX);
    assert_eq!((five.notes.len(), five.say), (1, 5), "five lines share one note");
    assert_eq!(of_note(&five.notes[0].note.text), short);
    let passes: Vec<NotePass> = (0..3)
        .map(|i| NotePass { from: None, to: None, pass: format!("{{\"v\":1,\"serial\":\"{i:032x}\",\"sig\":\"{}\"}}", "S".repeat(4412)) })
        .collect();
    let wide = "\u{1F96B}".repeat(TEXT_MAX); // a tin can: one character, four bytes in UTF-8
    let lines: Vec<Line> = (0..600u32).map(|n| { let mut id = [0u8; 16]; id[..4].copy_from_slice(&n.to_be_bytes()); Line::new(id, T0 + n as u64, &wide, None).unwrap() }).collect();
    let step = pack_step(&log.org, &log.objects, &passes, &[], &lines, usize::MAX);
    let (mut objs, mut ls) = (0, Vec::new());
    for n in &step.notes {
        let bytes = carried_bytes(&n.note.text);
        let got = of_note(&n.note.text);
        assert!(bytes <= NOTE_BYTES_MAX, "a note carrying lines stays within the limit: {bytes} bytes");
        assert!(got.len() <= NOTE_MAX, "a note carries at most {NOTE_MAX} lines, as the reader takes them");
        assert_eq!(got, n.say, "the note carries the lines the step says");
        objs += parse_note(&n.note.text).unwrap().1.len();
        ls.extend(got);
    }
    assert_eq!(objs, log.objects.len(), "the entries still go");
    assert_eq!(ls, lines, "every line goes once, in order");
    assert_eq!((step.objects, step.passes, step.say), (log.objects.len(), passes.len(), lines.len()));
    let one = pack_step(&log.org, &[], &[], &[], &lines, 1);
    assert_eq!(one.notes.len(), 1);
    assert!(one.say > 0 && one.say < lines.len(), "the lines past the burst wait");
    assert_eq!(one.notes[0].say, lines[..one.say].to_vec());
    assert!(!one.notes[0].note.carries, "lines alone do not mark a note as carrying passes");
}

/// RUNG 3G: THE NOTES CARRYING CHAT LINES IN scripts/tests/fixtures/org-note-v1.json (its `say`
/// part) are taken through this app's arrival rule, then the chat's rule
/// (humanity_protocol::org_chat), after the delivery and the answers above: each receiver keeps
/// exactly the lines written by hand in the generator, oldest first, as
/// scripts/tests/org-chat-web.test.js keeps them with the website's rules. The organiser's line and a
/// member's two (one answering it) are kept, the same note twice once; an invitee who has not joined
/// has their note taken and their line dropped; a stranger's note is set aside; my own other device's
/// line is taken; a list with a key too many is refused whole; line breaks and a tab are kept.
///
/// Red first, 2026-12-14: with `org_chat::take` keeping lines from any key that signed the note, "b
/// keeps what is recorded" failed (the invitee's line kept).
#[test]
fn the_notes_with_lines_are_taken_as_recorded() {
    use base64::Engine;
    use humanity_protocol::org_chat::{self, Chat};
    let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/tests/fixtures/org-note-v1.json");
    let fx: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(path).expect("the note fixture")).unwrap();
    let org_id = fx["org"].as_str().unwrap();
    let now = fx["now"].as_u64().unwrap();
    let key = |who: &str| {
        let b64 = fx["keys"][who].as_str().or_else(|| fx["answers"]["keys"][who].as_str()).unwrap();
        base64::engine::general_purpose::STANDARD.decode(b64).unwrap()
    };
    let notes = fx["notes"].as_array().unwrap();
    let mut logs: std::collections::BTreeMap<&str, Vec<Object>> = [("a", parse_note(notes[0]["text"].as_str().unwrap()).unwrap().1), ("b", Vec::new())].into_iter().collect();
    let mut chats: std::collections::BTreeMap<&str, Chat> = [("a", Chat::default()), ("b", Chat::default())].into_iter().collect();
    let all = notes.iter().chain(fx["answers"]["notes"].as_array().unwrap()).chain(fx["say"]["notes"].as_array().unwrap());
    for (i, n) in all.enumerate() {
        let (to, from, text) = (n["to"].as_str().unwrap(), n["from"].as_str().unwrap(), n["text"].as_str().unwrap());
        let (_, objects) = parse_note(text).expect("a note reads");
        let mine = logs[to].clone();
        let verdict = match judge(org_id, &mine, &objects, &key(to), &key(from), now) {
            Take::Merge => "merge",
            Take::Park => "park",
            Take::Drop(_) => "drop",
        };
        if let Some(want) = n["verdict"].as_str() {
            assert_eq!(verdict, want, "the arrival rule, note {i}: {}", n["why"]);
        }
        if verdict != "merge" {
            continue;
        }
        org::merge(org_id, logs.get_mut(to).unwrap(), objects);
        let st = fold(org_id, &logs[to], now).ok();
        org_chat::take(chats.get_mut(to).unwrap(), st.as_ref(), &key(to), &key(from), &org_chat::of_note(text), now);
    }
    for who in ["a", "b"] {
        let kept: Vec<serde_json::Value> = chats[who].lines().iter().map(|k| serde_json::json!({ "from": k.from, "line": k.line.to_json() })).collect();
        assert_eq!(serde_json::Value::Array(kept), fx["say"]["expect"][who], "{who} keeps what is recorded");
    }
}
