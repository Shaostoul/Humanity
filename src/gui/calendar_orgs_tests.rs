// Child of gui/calendar_orgs.rs (#[path]): organisations' events in the one Calendar, without
// drawing. Two people, each a GuiState of their own; what one signs reaches the other as the
// organisation's latest text (the delivery itself is engine/org_mail_tests.rs's).
//
// Red first, 2026-12-10, by deliberate breaks of calendar_orgs.rs (compiled and run, then put
// back): written at each test.

use super::*;
use humanity_protocol::org::{Directory, MEMBER};
use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

use crate::gui::calendar_month::{build, grid_first};

/// A person with an unlocked identity from seed `n`, their organisations' store open (in memory).
pub(crate) fn person(n: u8) -> GuiState {
    let seed = vec![n; 32];
    let mut gs = GuiState::default();
    gs.profile.profile_public_key = hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&seed)).public_key());
    gs.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
    let me = gs.profile.profile_public_key.clone();
    assert!(gs.chat.orgs_page.ensure_store_with(&me, gs.identity.identity_keys.clone().as_ref()));
    calendar_mine::sync(&mut gs);
    gs
}

pub(crate) fn now() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0)
}

pub(crate) fn key(gs: &GuiState) -> Vec<u8> {
    hex::decode(&gs.profile.profile_public_key).unwrap()
}

pub(crate) fn seed(gs: &GuiState) -> crate::net::keys::IdentityKeys {
    gs.identity.identity_keys.clone().unwrap()
}

/// `from` shares the organisation's latest with `to` (as the Organisations page's text does).
pub(crate) fn share(from: &GuiState, to: &mut GuiState, org: &str) {
    let text = from.chat.orgs_page.latest_text(org).expect("the latest");
    let me = key(to);
    to.chat.orgs_page.open_text(&text, &me).expect("opens");
}

/// `owner` founds `name` with `guest` a member (invited, accepted, both apps up to date).
pub(crate) fn org_of_two(owner: &mut GuiState, guest: &mut GuiState, name: &str) -> String {
    let org = owner.chat.orgs_page.found(&seed(owner), name, "", Directory::Members).expect("founds");
    let (inv, refused) = owner.chat.orgs_page.sign(&seed(owner), &org, Act::Invite { who: key(guest), role: MEMBER.into(), until: now() + 86_400_000 }).unwrap();
    assert_eq!(refused, None);
    share(owner, guest, &org);
    let (_, refused) = guest.chat.orgs_page.sign(&seed(guest), &org, Act::Accept { invite: inv.object_id().unwrap().to_hex() }).unwrap();
    assert_eq!(refused, None);
    share(guest, owner, &org);
    share(owner, guest, &org);
    org
}

pub(crate) fn all_day(id: char, title: &str, day: &str) -> OrgEvent {
    OrgEvent {
        id: id.to_string().repeat(32),
        title: title.into(),
        day: Some(day.into()),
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

/// The titles shown on `day` (YYYY-MM-DD), with their calendar's name.
fn shown_on(gs: &mut GuiState, day: &str) -> Vec<(String, String)> {
    let cals = calendars(gs);
    let d = rules::parse_date(day).unwrap();
    let month = build(sources(gs, &cals), grid_first(d - 14), d, &|_| 0);
    month.picked.iter().map(|i| (i.event.title.clone(), cals[i.cal].name.clone())).collect()
}

/// A MEMBER SEES THE ORGANISATION'S EVENT, A NON-MEMBER DOES NOT; the calendars are mine first,
/// then each organisation I belong to, A to Z, each saying whether I may change it. Seen red with
/// `calendars` keeping every organisation the device holds (`st.member(&me)` not checked): "mine,
/// then A to Z" listed the Book club I was never in.
#[test]
fn a_member_sees_the_organisations_events_and_a_non_member_does_not() {
    let (mut me, mut bo) = (person(61), person(62));
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    let mine = org_of_two(&mut me, &mut bo, "allotment");
    bo.chat.orgs_page.sign(&seed(&bo), &choir, Act::Event { event: all_day('c', "Rehearsal", "2026-06-21") }).unwrap();
    share(&bo, &mut me, &choir);
    let club = bo.chat.orgs_page.found(&seed(&bo), "Book club", "", Directory::Members).unwrap();
    bo.chat.orgs_page.sign(&seed(&bo), &club, Act::Event { event: all_day('d', "Club night", "2026-06-21") }).unwrap();
    share(&bo, &mut me, &club);
    assert!(me.chat.orgs_page.org_ids().contains(&club), "my device holds the club's log");

    let cals = calendars(&mut me);
    let rows: Vec<(&str, bool)> = cals.iter().map(|c| (c.name.as_str(), c.edit)).collect();
    assert_eq!(rows, vec![(t("calendar.mine"), true), ("allotment", true), ("Choir", false)], "mine, then A to Z; calendar.edit only in my own");
    assert_eq!(cals[1].id, mine);
    assert_eq!(shown_on(&mut me, "2026-06-21"), vec![("Rehearsal".to_string(), "Choir".to_string())], "the choir's, never the club's");
    assert_eq!(shown_on(&mut bo, "2026-06-21").len(), 2, "Bo, in both, sees both");
}

/// A CALENDAR TICKED OFF SHOWS NOTHING, and Coming up's "Open in the Calendar" opens that day with
/// the organisation ticked on. Seen red with `open_day` not ticking it (`set_shown` left out): "the
/// organisation is shown" failed.
#[test]
fn a_calendar_ticked_off_shows_nothing_and_open_day_shows_it_on_that_day() {
    let (mut me, mut bo) = (person(63), person(64));
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    bo.chat.orgs_page.sign(&seed(&bo), &choir, Act::Event { event: all_day('c', "Rehearsal", "2026-06-21") }).unwrap();
    share(&bo, &mut me, &choir);
    me.tools.calendar.set_shown(&choir, false);
    assert_eq!(shown_on(&mut me, "2026-06-21"), vec![], "ticked off");
    assert!(!calendars(&mut me)[1].shown);
    open_day(&mut me, &choir, rules::parse_date("2026-06-21").unwrap());
    assert!(me.tools.calendar.shows(&choir), "the organisation is shown");
    assert_eq!((me.tools.cal_year, me.tools.cal_month, me.tools.cal_selected_day), (2026, 6, 21), "on that day");
    assert_eq!(me.shell.active_page, crate::gui::GuiPage::Calendar, "in the Calendar");
    assert_eq!(shown_on(&mut me, "2026-06-21").len(), 1);
}

/// ONLY AN ORGANISER CHANGES IT: an organiser's new event is signed as an `event` entry, kept, and
/// queued for every other member and my own mailbox; a member without calendar.edit who signs one
/// anyway is refused by the fold, with words saying so. Seen red with `sign_event` keeping the event
/// in my own calendar instead (`state.calendar.save_event`): "kept in the organisation" found
/// nothing.
#[test]
fn an_organisers_event_is_signed_and_queued_for_every_member_and_my_own_mailbox() {
    let (mut me, mut bo) = (person(65), person(66));
    let mine = org_of_two(&mut me, &mut bo, "Allotment");
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    let before = me.chat.orgs_page.outbox_len();
    let mut dig = all_day('a', "Dig day", "2026-06-21");
    dig.place = Some("Plot 4".into());
    sign_event(&mut me, &mine, dig.clone()).expect("signed");
    let rec = me.chat.orgs_page.state_of(&mine).unwrap().events.get(&dig.id).cloned().expect("kept in the organisation");
    assert_eq!(rec.event, dig);
    let mut to: Vec<String> = (before..me.chat.orgs_page.outbox_len()).filter_map(|i| me.chat.orgs_page.outbox_item(i)).filter(|o| o.ids.contains(&rec.entry)).map(|o| o.to).collect();
    to.sort();
    let mut want = vec![me.profile.profile_public_key.clone(), bo.profile.profile_public_key.clone()];
    want.sort();
    assert_eq!(to, want, "queued for Bo and my own mailbox, once each");
    assert_eq!(me.tools.calendar.events().count(), 0, "not in my own events");

    // Calling it off: the same event, cancelled, every other field kept.
    set_cancelled(&mut me, &mine, &dig.id, true).expect("called off");
    let now = me.chat.orgs_page.state_of(&mine).unwrap().events.get(&dig.id).cloned().unwrap();
    assert!(now.event.cancelled && now.event.place.as_deref() == Some("Plot 4"));

    // Without calendar.edit: refused by the fold, and the words say why.
    let err = sign_event(&mut me, &choir, all_day('b', "My own idea", "2026-06-22")).expect_err("refused");
    assert!(err.contains(t("orgs.refused.lacks_permission")), "the words say why: {err}");
    assert!(me.chat.orgs_page.state_of(&choir).unwrap().events.is_empty(), "nothing applied");
    // A timed event with no end is not an organisation's event (one of the three rules kept).
    let mut open_ended = all_day('e', "Open ended", "2026-06-21");
    open_ended.day = None;
    open_ended.at = Some(1_781_000_000_000);
    assert_eq!(sign_event(&mut me, &mine, open_ended).expect_err("refused"), t("calendar.org_bad_when"));
}

/// COMING UP: the next three not ended, soonest first, a called-off one kept (shown struck through),
/// a repeat's next time rather than its first. Seen red with the `not_ended` check dropped: the
/// event that ended this morning came first.
#[test]
fn coming_up_lists_the_next_three_not_ended() {
    let (mut me, mut bo) = (person(67), person(68));
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    let ms = |d: u32, h: i64| (rules::days_from_civil(2026, 6, d) * rules::DAY_MS + h * 3_600_000) as u64;
    let timed = |id: char, title: &str, start: u64, end: u64| OrgEvent { day: None, at: Some(start), until: Some(end), ..all_day(id, title, "2026-06-21") };
    let mut weekly = timed('5', "Weekly", ms(1, 18), ms(1, 19));
    weekly.repeat = Some(rules::Repeat::Weekly);
    let mut off = all_day('4', "Called off", "2026-06-23");
    off.cancelled = true;
    for ev in [
        all_day('1', "Yesterday", "2026-06-20"),
        timed('2', "This morning", ms(21, 9), ms(21, 10)),
        timed('3', "Going on now", ms(21, 11), ms(21, 13)),
        off,
        weekly,
        all_day('6', "Next year", "2027-03-01"),
    ] {
        bo.chat.orgs_page.sign(&seed(&bo), &choir, Act::Event { event: ev }).unwrap();
    }
    let st = bo.chat.orgs_page.state_of(&choir).unwrap().clone();
    let utc = |_| 0;
    let next = coming_up(&st, ms(21, 12) as i64, 3, &utc);
    let titles: Vec<&str> = next.iter().map(|(_, f)| f.title).collect();
    assert_eq!(titles, vec!["Going on now", "Weekly", "Called off"]);
    assert_eq!(next[1].0.first_day, rules::days_from_civil(2026, 6, 22), "the repeat's next time");
    assert_eq!(coming_up(&st, ms(21, 12) as i64, 10, &utc).len(), 4, "next year's is found too");
}
