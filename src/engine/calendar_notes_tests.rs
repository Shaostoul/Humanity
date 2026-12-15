// Child of engine/calendar_notes.rs (#[path]): organisations rung 3b's gates on the desktop
// (docs/design/organisations.md section 8c.10, the 3b row), with the app state and a recording
// socket, no screen. Each test was seen failing once on purpose; what it saw red is at the test.

use super::*;
use crate::engine::put_answer::tests::{app, frames, identity, open};
use crate::net::dm_pq::{build_signed_inner, open_v2, parse_verify_inner, DmPqKeypair};
use humanity_protocol::calendar_remind::Rang;

/// A signed-in app (put_answer_tests' `app`) whose own events are ready (under a test `sync` only
/// marks them ready: no file is read or written).
fn app_with_calendar(seed: &[u8], me: &str, tag: &str) -> (GuiState, std::sync::mpsc::Receiver<String>) {
    let (mut gs, sent) = app(seed, me, tag, &[]);
    calendar_mine::sync(&mut gs);
    assert!(calendar_mine::ready(&gs), "my events are open");
    (gs, sent)
}

fn tidy(gs: &GuiState) {
    crate::engine::put_answer::tests::tidy(gs);
}

/// One of my own events: a timed one at the garden, with a reminder.
fn garden(id: char, title: &str) -> Event {
    let mut e = Event::gone(&id.to_string().repeat(32), 0);
    e.deleted = false;
    e.title = title.into();
    e.at = Some(1_797_703_200_000);
    e.until = Some(1_797_710_400_000);
    e.place = "Allotment 14, Mill Lane".into();
    e.details = "Bring the seedling trays".into();
    e.remind = Some(60);
    e
}

/// THE WORDS NEVER REACH A SERVER: making and deleting an event of my own sends only sealed
/// `dm_put`s to my own mailbox, and no frame holds any word of it; opened with my own key they are
/// my calendar notes, carrying the events alone. With no server connected nothing is sent and the
/// change goes on the next connection's member list. Red: written at the end of this file.
#[test]
fn my_events_words_never_reach_a_server() {
    let (seed, me) = identity(41);
    let (mut gs, sent) = app_with_calendar(seed.secret(), &me, "cal-words");
    gs.tools.calendar.save_event(garden('a', "Plant the leeks"), 1_000).expect("kept");
    pump(&mut gs);
    pump(&mut gs);
    let out = frames(&sent);
    assert_eq!(out.len(), 1, "one note for the change, and one try: {out:?}");
    let f = &out[0];
    let text = f.to_string();
    // Words of six letters or more: a shorter one turns up in base64 by chance.
    for word in ["leeks", "Allotment", "Mill Lane", "seedling", "trays", "remind", "events"] {
        assert!(!text.contains(word), "a frame to the server carries {word}");
    }
    assert_eq!(f["type"], "dm_put", "only sealed notes go out");
    assert_eq!(f["to"].as_str(), Some(me.as_str()), "to my own mailbox only");
    let env: serde_json::Value = serde_json::from_str(f["content"].as_str().unwrap()).unwrap();
    assert_eq!(env["v"], 2, "a sealed v2 envelope");
    let inner = open(f, seed.secret());
    assert_eq!((inner.from.as_str(), inner.to.as_str()), (me.as_str(), me.as_str()), "from me, to me");
    let records = calendar_mine::parse_note(&inner.text);
    assert_eq!(records.len(), 1);
    assert_eq!((records[0].title.as_str(), records[0].place.as_str(), records[0].remind), ("Plant the leeks", "Allotment 14, Mill Lane", Some(60)));
    assert!(gs.tools.calendar.unsent().is_empty(), "the mark cleared once it went");

    // A deletion travels as its marker.
    assert!(gs.tools.calendar.delete(&"a".repeat(32), 2_000));
    pump(&mut gs);
    let gone = calendar_mine::parse_note(&open(&frames(&sent)[0], seed.secret()).text);
    assert_eq!((gone[0].deleted, gone[0].title.as_str()), (true, ""), "a deletion carries no words");

    // No server connected: kept, and sent on the next connection.
    gs.chat.ws_client = None;
    gs.tools.calendar.save_event(garden('b', "Cart day"), 3_000).expect("kept");
    pump(&mut gs);
    assert_eq!(gs.tools.calendar.unsent(), ["b".repeat(32)], "kept for the next connection");
    let (client, sent2) = crate::net::ws_client::WsClient::recording();
    gs.chat.ws_client = Some(client);
    pump(&mut gs);
    assert!(frames(&sent2).is_empty(), "one try a change: nothing goes until the next member list");
    flush(&mut gs);
    let out2 = frames(&sent2);
    assert_eq!(out2.len(), 1, "it went on the next connection");
    assert!(!out2[0].to_string().contains("Cart"));
    assert_eq!(calendar_mine::parse_note(&open(&out2[0], seed.secret()).text)[0].id, "b".repeat(32));
    assert!(gs.tools.calendar.unsent().is_empty());
    tidy(&gs);
}

/// MY OTHER DEVICE, AND NOBODY ELSE'S: an event made on my laptop reaches my phone (the same
/// recovery phrase) through my mailbox, and so do its change and its deletion; none is ever
/// stored, listed or shown as a message, and nothing is sent back. Someone else cannot open the
/// note, a calendar note they write to me is dropped unread, and they cannot sign one as me. Red:
/// written at the end of this file.
#[test]
fn an_event_made_on_one_device_arrives_on_my_other_device_and_never_on_anyone_elses() {
    let (seed, me) = identity(42);
    let (mut laptop, sent) = app_with_calendar(seed.secret(), &me, "cal-laptop");
    let (mut phone, phone_sent) = app_with_calendar(seed.secret(), &me, "cal-phone");
    let (eve_seed, eve) = identity(43);
    let id = "a".repeat(32);

    laptop.tools.calendar.save_event(garden('a', "Renew the passport"), 1_000).expect("kept");
    pump(&mut laptop);
    let put = frames(&sent).remove(0);
    let inner = open(&put, seed.secret());
    assert!(!crate::engine::dm::ingest_dm(&mut phone, &inner), "a calendar note is never a message");
    assert_eq!(phone.tools.calendar.get(&id).map(|e| e.title.as_str()), Some("Renew the passport"), "my phone has it");
    assert!(phone.chat.dm_store.as_ref().unwrap().conversation(&me).is_empty(), "and did not store it as a message");
    assert!(phone.chat.dm_store.as_ref().unwrap().conversations().is_empty(), "nor list a conversation for it");
    pump(&mut phone);
    assert!(frames(&phone_sent).is_empty(), "what arrived is not sent back");

    laptop.tools.calendar.save_event(garden('a', "Renew the passport at the post office"), 2_000).expect("changed");
    pump(&mut laptop);
    crate::engine::dm::ingest_dm(&mut phone, &open(&frames(&sent).remove(0), seed.secret()));
    assert_eq!(phone.tools.calendar.get(&id).map(|e| e.title.as_str()), Some("Renew the passport at the post office"), "the change too");
    // The older note delivered again changes nothing (the merge).
    crate::engine::dm::ingest_dm(&mut phone, &inner);
    assert_eq!(phone.tools.calendar.get(&id).map(|e| e.title.as_str()), Some("Renew the passport at the post office"), "an older note arriving late changes nothing");

    assert!(laptop.tools.calendar.delete(&id, 3_000));
    pump(&mut laptop);
    crate::engine::dm::ingest_dm(&mut phone, &open(&frames(&sent).remove(0), seed.secret()));
    assert!(phone.tools.calendar.get(&id).is_none(), "the deletion reached my phone too");
    crate::engine::dm::ingest_dm(&mut phone, &inner);
    assert!(phone.tools.calendar.get(&id).is_none(), "and the first note again cannot bring it back");

    // Eve cannot open my note: it is sealed to my key.
    let eve_kp = DmPqKeypair::from_bip39_seed(eve_seed.secret()).unwrap();
    assert!(open_v2(&eve_kp, put["content"].as_str().unwrap()).is_err(), "someone else cannot open it");
    // A calendar note Eve writes to me is dropped unread.
    let mut planted = garden('e', "Planted by Eve");
    planted.updated_at = 9;
    let text = calendar_mine::note_texts(&[planted]).remove(0);
    assert_eq!(calendar_mine::parse_note(&text).len(), 1, "her note reads: only who sent it keeps it out");
    let from_eve = parse_verify_inner(&build_signed_inner(&eve_seed, &eve, &me, 9, &text).unwrap()).unwrap();
    let before = laptop.tools.calendar.records().len();
    assert!(!crate::engine::dm::ingest_dm(&mut laptop, &from_eve), "never shown either");
    assert_eq!(laptop.tools.calendar.records().len(), before, "a calendar note from someone else changes nothing");
    assert!(laptop.chat.dm_store.as_ref().unwrap().conversation(&eve).is_empty(), "nor is it kept as her message");
    // And Eve cannot sign a note as me: the signature check refuses it before anything reads it.
    assert!(parse_verify_inner(&build_signed_inner(&eve_seed, &me, &me, 10, &text).unwrap()).is_err());
    tidy(&laptop);
    tidy(&phone);
}

/// ONLY THE EVENTS TRAVEL: this device's ticks, the reminder picked for an organisation's event and
/// what rang stay here (8c.1, 8c.4). The note carries `events` and nothing else, a change to those
/// lists sends nothing, and my other device keeps its own lists as they were. Red: written at the
/// end of this file.
#[test]
fn the_ticks_reminder_choices_and_what_rang_stay_on_this_device() {
    let (seed, me) = identity(44);
    let (mut laptop, sent) = app_with_calendar(seed.secret(), &me, "cal-lists-laptop");
    let (mut phone, _phone_sent) = app_with_calendar(seed.secret(), &me, "cal-lists-phone");
    let org = "1".repeat(64);
    let event = "c".repeat(32);
    laptop.tools.calendar.set_shown(&org, false);
    laptop.tools.calendar.save_event(garden('a', "Cart day"), 1_000).expect("kept");
    pump(&mut laptop);
    let text = open(&frames(&sent).remove(0), seed.secret()).text;
    // With an event held: a tick, a reminder choice or a ring sends nothing (no note, not the event
    // again).
    laptop.tools.calendar.set_shown(&org, true);
    laptop.tools.calendar.set_shown(&org, false);
    assert!(laptop.tools.calendar.set_org_remind(&org, &event, Some(10)));
    laptop.tools.calendar.note_rang(Rang { cal: org.clone(), event: event.clone(), n: 0, start: 5 });
    pump(&mut laptop);
    flush(&mut laptop);
    assert!(frames(&sent).is_empty(), "a tick, a reminder choice or a ring sends nothing");

    let body: serde_json::Value = humanity_protocol::strict_json::parse(text.strip_prefix(crate::net::dm_pq::CTL_CAL).unwrap()).unwrap();
    assert_eq!(body.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>()), Some(vec!["events".to_string()]), "the note holds events alone");
    assert!(!text.contains(&org), "no organisation's id rides in it");

    crate::engine::dm::ingest_dm(&mut phone, &parse_verify_inner(&build_signed_inner(&seed, &me, &me, 11, &text).unwrap()).unwrap());
    assert!(phone.tools.calendar.get(&"a".repeat(32)).is_some(), "the event arrived");
    assert!(phone.tools.calendar.shows(&org), "the phone's ticks are its own");
    assert_eq!(phone.tools.calendar.org_remind(&org, &event), None, "its reminder choices too");
    assert!(!phone.tools.calendar.has_rung(&Rang { cal: org.clone(), event, n: 0, start: 5 }), "and what rang there");
    tidy(&laptop);
    tidy(&phone);
}

// Red first, 2026-12-14, in the same compile as gui/calendar_mine_tests.rs's breaks (each break
// tripping only its own test), then put back and the files touched:
//  - flush sending nothing: my_events_words_never_reach_a_server, "it went on the next connection"
//    (left: 0, right: 1).
//  - screens_dm without its from = me check: an_event_made_on_one_device_arrives_on_my_other_device_
//    and_never_on_anyone_elses, "a calendar note from someone else changes nothing" (left: 2,
//    right: 1).
//  - Keep::set_shown marking every held event unsent: the_ticks_reminder_choices_and_what_rang_stay_
//    on_this_device, "a tick, a reminder choice or a ring sends nothing".
