// Child of engine/reminders.rs (#[path]): the Calendar's reminders on the GUI state alone, through
// THE notification rule with the shipped data file, at made-up moments in UTC. Files go in folders
// of their own under the temp directory, never the person's data folder.
//
// Red first, 2026-12-14, by deliberate breaks of reminders.rs and gui/calendar_mine.rs (compiled and
// run, then put back): written at each test.

use super::*;
use humanity_protocol::calendar::Event;
use humanity_protocol::org::{Act, OrgEvent};

use crate::gui::calendar_mine::{save_if_changed_at, sync_at, Save};
use crate::gui::calendar_orgs::tests::{all_day, org_of_two, person, seed, share};

/// 2026-12-19 18:00 UTC: when the events below start.
const T: i64 = 1_797_703_200_000;
const MIN: i64 = 60_000;

fn utc(_: i64) -> i64 {
    0
}

fn temp_dir(tag: &str) -> std::path::PathBuf {
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
    let d = std::env::temp_dir().join(format!("hum-reminders-{tag}-{nanos}"));
    std::fs::create_dir_all(&d).expect("a test folder");
    d
}

/// An unlocked person whose server's switches arrived (no quiet hours), my events not read yet.
fn unlocked(seed: u8) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&vec![seed; 32]);
    s.profile.profile_public_key = format!("{seed:02x}").repeat(32);
    s.chat.notif_prefs_loaded = true;
    s
}

/// My own event `id` at T for two hours, with a reminder `remind` minutes before.
fn mine_at_t(id: char, title: &str, remind: Option<u32>) -> Event {
    let mut e = Event::gone(&id.to_string().repeat(32), 0);
    e.deleted = false;
    e.title = title.into();
    e.at = Some(T as u64);
    e.until = Some((T + 120 * MIN) as u64);
    e.remind = remind;
    e
}

/// An organisation's event `id` at T for two hours.
fn org_at_t(id: char, title: &str) -> OrgEvent {
    OrgEvent { day: None, at: Some(T as u64), until: Some((T + 120 * MIN) as u64), ..all_day(id, title, "2026-12-19") }
}

/// One look at `now`, the local minute 600 (10:00, outside every quiet window below), the window
/// not focused: the conversations rung.
fn look(gs: &mut GuiState, now: i64, org_default: Option<u32>) -> Vec<String> {
    look_at(gs, now, 600, org_default)
}

fn look_at(gs: &mut GuiState, now: i64, minute: u16, org_default: Option<u32>) -> Vec<String> {
    step(gs, now, minute, false, &utc, org_default)
        .into_iter()
        .map(|(c, out)| {
            assert_eq!((c.kind.as_str(), c.server.as_str(), out.why), (KIND, "", n::Why::Notify), "a reminder, from no server, let through");
            c.conversation
        })
        .collect()
}

/// A TEN-MINUTE REMINDER RINGS ONCE AT ITS TIME, AND NOT AGAIN AFTER A RESTART: due from ten minutes
/// before the start, rung once, remembered in my events' sealed file, so the same device started
/// again does not ring it a second time; the notice says the event and its time. Seen red 2026-12-14
/// with `sync_at` reading `rang` as none (`Vec::new()` for `remind::read_rang`): panicked at
/// reminders_tests.rs:100, "not again after a restart".
#[test]
fn a_ten_minute_reminder_rings_once_at_its_time_and_not_again_after_a_restart() {
    let dir = temp_dir("restart");
    let mut a = unlocked(41);
    assert!(look(&mut a, T - 10 * MIN, None).is_empty(), "nothing rings before my events are read");
    sync_at(&mut a, &dir);
    a.tools.calendar.save_event(mine_at_t('a', "Cart day", Some(10)), 1_000).expect("kept");
    a.tools.calendar.save_event(mine_at_t('b', "No reminder", None), 1_001).expect("kept");
    assert!(look(&mut a, T - 10 * MIN - 1, None).is_empty(), "not a millisecond early");
    let rung = step(&mut a, T - 10 * MIN, 600, false, &utc, None);
    assert_eq!(rung.len(), 1, "the one with a reminder rings at its time");
    let c = &rung[0].0;
    assert_eq!(c.conversation, "cal:mine/2026-12-19/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/0");
    // A click on it opens my calendar on that day (gui/pages/chat/notices.rs open_entry).
    let day = humanity_protocol::calendar::parse_date("2026-12-19").unwrap();
    assert_eq!(crate::gui::calendar_orgs::reminder_day(&c.conversation), Some(("mine", day)), "the day a click opens");
    assert_eq!(crate::gui::calendar_orgs::reminder_day("cal:../2026-12-19/x/0"), None, "only a calendar's id");
    assert_eq!((c.sender.as_str(), c.text.as_str()), (t("calendar.reminder_mine"), "Cart day, December 19 at 18:00"));
    assert!(rung[0].1.toast && rung[0].1.sound && rung[0].1.list, "a notice with its sound, and in the bell's list");
    assert!(look(&mut a, T - 9 * MIN, None).is_empty(), "once");
    assert_eq!(save_if_changed_at(&mut a, &dir), Save::Written, "what rang is saved with my events");

    let mut b = unlocked(41);
    sync_at(&mut b, &dir);
    assert!(look(&mut b, T - 9 * MIN, None).is_empty(), "not again after a restart");
    assert!(look(&mut b, T + MIN, None).is_empty(), "nor once it has started");
    // A day later what rang is forgotten (it can no longer be due).
    look(&mut b, T + 24 * 60 * MIN + MIN, None);
    assert!(!b.tools.calendar.has_rung(&Rang { cal: MINE.into(), event: "a".repeat(32), n: 0, start: T as u64 }), "forgotten a day on");
    let _ = std::fs::remove_dir_all(&dir);
}

/// AN ORGANISATION'S EVENT RINGS ONLY AFTER GOING OR MAYBE, at the default until a time is picked
/// on its card, then at that time; No reminder picked never rings. Seen red 2026-12-14 with the answer
/// check skipped (`if false && !matches!(..)`): panicked at reminders_tests.rs:121, "not before I
/// answer".
#[test]
fn an_organisations_event_rings_only_after_going_or_maybe() {
    let (mut me, mut bo) = (person(73), person(74));
    me.chat.notif_prefs_loaded = true;
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    for event in [org_at_t('c', "Rehearsal"), org_at_t('d', "Concert"), org_at_t('e', "Social")] {
        bo.chat.orgs_page.sign(&seed(&bo), &choir, Act::Event { event }).unwrap();
    }
    share(&bo, &mut me, &choir);
    let (rehearsal, concert, social) = ("c".repeat(32), "d".repeat(32), "e".repeat(32));
    assert!(look(&mut me, T - 60 * MIN, Some(60)).is_empty(), "not before I answer");
    calendar_orgs::answer(&mut me, &choir, &rehearsal, 0, Say::No).unwrap();
    assert!(look(&mut me, T - 60 * MIN, Some(60)).is_empty(), "not for Can't go");
    calendar_orgs::answer(&mut me, &choir, &rehearsal, 0, Say::Maybe).unwrap();
    let rung = step(&mut me, T - 60 * MIN, 600, false, &utc, Some(60));
    assert_eq!(rung.iter().map(|(c, _)| c.conversation.clone()).collect::<Vec<_>>(), vec![format!("cal:{choir}/2026-12-19/{rehearsal}/0")], "Maybe: the default hour before");
    assert_eq!(rung[0].0.sender, "Choir", "the notice names the organisation");
    assert!(look(&mut me, T - 59 * MIN, Some(60)).is_empty(), "once");

    // A time picked on the card: the concert at ten minutes, the social never.
    calendar_orgs::answer(&mut me, &choir, &concert, 0, Say::Yes).unwrap();
    calendar_orgs::answer(&mut me, &choir, &social, 0, Say::Yes).unwrap();
    assert!(me.tools.calendar.set_org_remind(&choir, &concert, Some(10)));
    assert!(me.tools.calendar.set_org_remind(&choir, &social, None));
    assert!(look(&mut me, T - 30 * MIN, Some(60)).is_empty(), "the concert waits for its ten minutes; the social has no reminder");
    assert_eq!(look(&mut me, T - 10 * MIN, Some(60)), vec![format!("cal:{choir}/2026-12-19/{concert}/0")], "Going, ten minutes before");
    // Bo's answers are his: his device rings only what he answered (nothing here).
    assert!(look(&mut bo, T - 10 * MIN, Some(60)).is_empty(), "Bo answered nothing");
}

/// QUIET HOURS AND MUTE EVERYTHING HOLD A REMINDER BACK, AND IT RINGS WHEN THE HOLD ENDS while it
/// is still due; no server, room or conversation mute holds it, nor a server out of reach. Seen red
/// 2026-12-14 with `step` remembering a reminder as rung whatever the rule said: "rings once quiet
/// hours end (07:00)", left 0, right 1.
#[test]
fn quiet_hours_hold_a_reminder_back_and_it_rings_when_they_end() {
    let mut g = unlocked(43);
    crate::gui::calendar_mine::sync(&mut g);
    g.tools.calendar.save_event(mine_at_t('a', "Cart day", Some(60)), 1_000).expect("kept");
    g.chat.notif_dnd_start = Some("22:00".into());
    g.chat.notif_dnd_end = Some("07:00".into());
    assert!(look_at(&mut g, T - 60 * MIN, 1380, None).is_empty(), "held in quiet hours (23:00)");
    assert!(look_at(&mut g, T - 59 * MIN, 1381, None).is_empty(), "still held a minute on");
    assert_eq!(look_at(&mut g, T - 30 * MIN, 420, None).len(), 1, "rings once quiet hours end (07:00)");

    let mut h = unlocked(44);
    crate::gui::calendar_mine::sync(&mut h);
    h.tools.calendar.save_event(mine_at_t('a', "Cart day", Some(60)), 1_000).expect("kept");
    let now_s = (T - 60 * MIN) / 1000;
    h.prefs.settings.notifications.mutes.mute_everything(now_s, 0);
    assert!(look(&mut h, T - 60 * MIN, None).is_empty(), "held while everything is muted");
    h.prefs.settings.notifications.mutes.unmute_everything();
    h.prefs.settings.notifications.mutes.mute_server("", now_s, 0);
    h.prefs.settings.notifications.mutes.mute_person("cal:mine/2026-12-19/aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa/0", now_s, 0);
    h.chat.notif_prefs_loaded = false;
    assert_eq!(look(&mut h, T - 50 * MIN, None).len(), 1, "unmuted: rings, whatever else is muted, the server's switches not here");
}

/// NO FRAME TO ANY SERVER CARRIES A REMINDER OR ITS TIME: my own and an organisation's ring with a
/// live connection open, and nothing is sent on it nor queued for the members. Seen red 2026-12-14
/// with `step` sending each reminder's start on the connection: "nothing sent" found two frames,
/// each `{"type":"remind","at":1797703200000}`.
#[test]
fn no_frame_to_any_server_carries_a_reminder_or_its_time() {
    let (mut me, mut bo) = (person(75), person(76));
    me.chat.notif_prefs_loaded = true;
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    bo.chat.orgs_page.sign(&seed(&bo), &choir, Act::Event { event: org_at_t('c', "Rehearsal") }).unwrap();
    share(&bo, &mut me, &choir);
    calendar_orgs::answer(&mut me, &choir, &"c".repeat(32), 0, Say::Yes).unwrap();
    me.tools.calendar.save_event(mine_at_t('a', "Cart day", Some(60)), 1_000).expect("kept");
    let (client, sent) = crate::net::ws_client::WsClient::recording();
    me.chat.ws_client = Some(client);
    let queued = me.chat.orgs_page.outbox_len();
    assert_eq!(look(&mut me, T - 60 * MIN, Some(60)).len(), 2, "both ring");
    let frames: Vec<String> = sent.try_iter().collect();
    assert!(frames.is_empty(), "nothing sent: {frames:?}");
    assert_eq!(me.chat.orgs_page.outbox_len(), queued, "nothing queued for the members");
}
