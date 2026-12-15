// Child of pages/calendar.rs (#[path]): the Calendar page drawn headless and used as a person uses
// it, by clicks and typing: an event added, edited and deleted (organisations rung 3a, 2026-12-10),
// the page locked without an identity, and the layout stacked on a phone. Plus the date helpers.
// No file is touched: under a test my events are kept in memory (calendar_mine::sync).
//
// Red first, 2026-12-10, by deliberate breaks of calendar.rs (compiled and run, then put back):
// written at each test.

use super::*;
use crate::gui::calendar_mine::Keep;

fn ctx_and_theme() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| s.animation_time = 0.0);
    (ctx, theme)
}

/// An unlocked identity holding `events`, the calendar on 21 June 2026.
fn unlocked(events: Vec<Event>) -> GuiState {
    let mut s = GuiState::default();
    s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
    s.profile.profile_public_key = "ab12cd34".into();
    s.tools.calendar = Keep::in_memory_for("ab12cd34", events);
    s.tools.cal_year = 2026;
    s.tools.cal_month = 6;
    s.tools.cal_selected_day = 21;
    s
}

struct Page {
    ctx: egui::Context,
    theme: Theme,
    size: egui::Vec2,
}

impl Page {
    fn new(size: egui::Vec2) -> Page {
        reset_form_for_tests();
        let (ctx, theme) = ctx_and_theme();
        Page { ctx, theme, size }
    }

    fn frame(&self, state: &mut GuiState, later: f64, events: Vec<egui::Event>) -> egui::FullOutput {
        let time = Some(self.ctx.input(|i| i.time) + later);
        let input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.size)), time, events, ..Default::default() };
        self.ctx.run_pass(input, |ctx| draw(ctx, &self.theme, state))
    }

    fn settled(&self, state: &mut GuiState) -> egui::FullOutput {
        for _ in 0..3 {
            self.frame(state, 0.0, Vec::new());
        }
        self.frame(state, 0.0, Vec::new())
    }

    fn click_at(&self, state: &mut GuiState, pos: egui::Pos2) {
        let m = egui::Modifiers::default();
        self.frame(state, 1.0, vec![egui::Event::PointerMoved(pos)]);
        self.frame(state, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
        self.frame(state, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
    }

    /// Click the LOWEST place `text` is drawn (a button below a heading of the same words).
    fn click(&self, state: &mut GuiState, text: &str) {
        let out = self.settled(state);
        let pos = all_at(&out, text).into_iter().max_by(|a, b| a.center().y.total_cmp(&b.center().y)).unwrap_or_else(|| panic!("{text:?} is drawn")).center();
        self.click_at(state, pos);
    }

    /// Click the box showing `shown` (its words or its placeholder; the lowest, as the form is below
    /// the cards) and type `typed` at the end of what it holds (the click puts the cursor where it
    /// lands, the middle of the words, so End first, as a person would).
    fn type_into(&self, state: &mut GuiState, shown: &str, typed: &str) {
        let out = self.settled(state);
        let pos = all_at(&out, shown).into_iter().max_by(|a, b| a.center().y.total_cmp(&b.center().y)).unwrap_or_else(|| panic!("{shown:?} is drawn")).center();
        self.click_at(state, pos);
        let key = |pressed| egui::Event::Key { key: egui::Key::End, physical_key: None, pressed, repeat: false, modifiers: egui::Modifiers::default() };
        self.frame(state, 0.0, vec![key(true), key(false)]);
        self.frame(state, 0.0, vec![egui::Event::Text(typed.into())]);
    }
}

/// Every place exactly `text` is drawn.
fn all_at(out: &egui::FullOutput, text: &str) -> Vec<egui::Rect> {
    fn visit(shape: &egui::Shape, text: &str, out: &mut Vec<egui::Rect>) {
        match shape {
            egui::Shape::Text(t) if t.galley.text() == text => out.push(t.galley.rect.translate(t.pos.to_vec2())),
            egui::Shape::Vec(v) => v.iter().for_each(|s| visit(s, text, out)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        visit(&cs.shape, text, &mut found);
    }
    found
}

fn drawn(out: &egui::FullOutput, text: &str) -> bool {
    !all_at(out, text).is_empty()
}

fn event(id: char, title: &str) -> Event {
    let mut e = Event::gone(&id.to_string().repeat(32), 5);
    e.deleted = false;
    e.title = title.into();
    e
}

/// The Unix ms of a wall time on 21 June 2026 in the zone the page shows (UTC in the lib tests).
fn june_21(mins: i64) -> u64 {
    let local = rules::days_from_civil(2026, 6, 21) * DAY_MS + mins * 60_000;
    rules::utc_of_local(local, &zone_offset) as u64
}

/// ADD: typed into the form and kept with a click, the event is a record of my own with every
/// field, the form empties, and its card shows on its day. Seen red with `keep_form` never
/// handing the event to the store: "one event kept" found none.
#[test]
fn an_event_is_added_by_typing_and_a_click() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut s = unlocked(Vec::new());
    p.type_into(&mut s, t("calendar.title_placeholder"), "Harvest lettuce");
    p.type_into(&mut s, t("calendar.start_time_example"), "09:00");
    p.type_into(&mut s, t("calendar.end_time_example"), "10:30");
    p.type_into(&mut s, t("calendar.place_placeholder"), "Tower B");
    p.click(&mut s, t("calendar.repeat_weekly"));
    p.type_into(&mut s, t("calendar.date_example"), "2026-08-01");
    p.click(&mut s, &remind_label(10));
    p.click(&mut s, t("calendar.add_event"));

    let kept: Vec<&Event> = s.tools.calendar.events().collect();
    assert_eq!(kept.len(), 1, "one event kept");
    let e = kept[0];
    assert_eq!((e.title.as_str(), e.place.as_str()), ("Harvest lettuce", "Tower B"));
    assert_eq!((e.at, e.until, e.day.as_deref()), (Some(june_21(9 * 60)), Some(june_21(10 * 60 + 30)), None), "09:00 to 10:30 on the 21st");
    assert_eq!((e.repeat, e.repeat_until.as_deref(), e.remind), (Some(Repeat::Weekly), Some("2026-08-01"), Some(10)));
    assert!(e.color.as_deref().is_some_and(rules::is_color) && e.updated_at > 0, "a colour and a time: {e:?}");
    assert!(!unsent_event(), "the form emptied");
    let out = p.settled(&mut s);
    assert!(drawn(&out, "Harvest lettuce") && drawn(&out, "09:00 to 10:30"), "its card on the 21st");
    assert!(drawn(&out, &tf("calendar.repeats_until", &[("repeat", &t("calendar.repeats_weekly")), ("day", &date_short(rules::parse_date("2026-08-01").unwrap()))])));
}

/// A form that cannot make an event says what to fix and keeps nothing.
#[test]
fn a_form_that_cannot_make_an_event_says_what_to_fix() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut s = unlocked(Vec::new());
    p.click(&mut s, t("calendar.add_event"));
    assert!(drawn(&p.settled(&mut s), t("calendar.bad_title")), "a title first");
    p.type_into(&mut s, t("calendar.title_placeholder"), "Market");
    p.type_into(&mut s, t("calendar.start_time_example"), "25:00");
    p.click(&mut s, t("calendar.add_event"));
    assert!(drawn(&p.settled(&mut s), t("calendar.bad_time")), "a time that is not one");
    assert_eq!(s.tools.calendar.events().count(), 0, "nothing kept");
}

/// EDIT: Edit on a card fills the form, a change typed and saved is a new version of the same event
/// (the same id, a later time), and the card shows it. Seen red with Edit's click not filling the
/// form (`form_from` not used): "the form holds its title" failed; and with `keep_form` not saving:
/// the place, still "Tower B", and no repeat.
#[test]
fn an_event_is_edited_from_its_card() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut harvest = event('a', "Harvest lettuce");
    harvest.day = Some("2026-06-21".into());
    harvest.place = "Tower B".into();
    let mut s = unlocked(vec![harvest]);
    p.click(&mut s, t("calendar.edit"));
    let out = p.settled(&mut s);
    assert!(drawn(&out, t("calendar.edit_event")) && all_at(&out, "Harvest lettuce").len() == 2, "the form holds its title, beside its card");
    p.type_into(&mut s, "Tower B", ", shelf 2");
    p.click(&mut s, t("calendar.repeat_monthly"));
    p.click(&mut s, t("calendar.save_changes"));

    let kept: Vec<&Event> = s.tools.calendar.events().collect();
    assert_eq!(kept.len(), 1, "still one event");
    assert_eq!(kept[0].id, "a".repeat(32), "the same event");
    assert_eq!((kept[0].place.as_str(), kept[0].repeat, kept[0].day.as_deref()), ("Tower B, shelf 2", Some(Repeat::Monthly), Some("2026-06-21")));
    assert!(kept[0].updated_at > 5, "a later version");
    let out = p.settled(&mut s);
    assert!(drawn(&out, "Tower B, shelf 2") && drawn(&out, t("calendar.add_event")), "the card shows the change and the form is a new one again");
}

/// DELETE: Delete asks first; Keep it keeps the event; Delete it leaves a deletion marker and the
/// card goes. Seen red with Delete it's click not deleting: "deleted" found the event still live (1, not 0).
#[test]
fn an_event_is_deleted_after_asking() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut swap = event('b', "Seed swap");
    swap.day = Some("2026-06-21".into());
    let mut s = unlocked(vec![swap]);
    p.click(&mut s, t("calendar.delete"));
    assert!(drawn(&p.settled(&mut s), t("calendar.delete_confirm")), "asks first");
    p.click(&mut s, t("calendar.keep"));
    assert_eq!(s.tools.calendar.events().count(), 1, "kept");
    p.click(&mut s, t("calendar.delete"));
    p.click(&mut s, t("calendar.delete_yes"));
    assert_eq!(s.tools.calendar.events().count(), 0, "deleted");
    assert!(s.tools.calendar.records()[0].deleted && s.tools.calendar.records()[0].updated_at > 5, "a deletion marker, later than the event");
    assert!(!drawn(&p.settled(&mut s), "Seed swap"), "its card is gone");
}

/// A repeating event shows on the days it comes back, called off ones struck through and named.
#[test]
fn repeats_show_on_their_days() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut rent = event('c', "Rent due");
    rent.day = Some("2026-01-31".into());
    rent.repeat = Some(Repeat::Monthly);
    rent.cancelled = true;
    let mut s = unlocked(vec![rent]);
    s.tools.cal_month = 5;
    s.tools.cal_selected_day = 31;
    let out = p.settled(&mut s);
    assert!(drawn(&out, "Rent due") && drawn(&out, t("calendar.cancelled")), "on 31 May, called off");
    s.tools.cal_month = 6;
    s.tools.cal_selected_day = 30;
    assert!(!drawn(&p.settled(&mut s), "Rent due"), "June has no 31st, and the 30th is not it");
}

/// MY EVENTS TRAVEL (rung 3b, 2026-12-14): open, the page says in one line that my own events go to
/// my other devices and what a device away longer than its server keeps mail misses; locked, it
/// does not; and a change made on the page waits to go (its id marked unsent, for
/// engine/calendar_notes.rs to send). Red: at the end of gui/calendar_mine_tests.rs.
#[test]
fn the_page_says_my_events_travel_and_a_change_waits_to_go() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut swap = event('b', "Seed swap");
    swap.day = Some("2026-06-21".into());
    let mut s = unlocked(vec![swap]);
    let out = p.settled(&mut s);
    assert!(drawn(&out, t("calendar.travel")), "says so");
    assert!(t("calendar.travel").contains("30 days"), "with what a device away longer misses");
    assert!(s.tools.calendar.unsent().is_empty(), "nothing waits yet");
    p.click(&mut s, t("calendar.delete"));
    p.click(&mut s, t("calendar.delete_yes"));
    assert_eq!(s.tools.calendar.unsent(), ["b".repeat(32)], "the deletion waits to go");
    let mut locked = GuiState::default();
    assert!(!drawn(&p.settled(&mut locked), t("calendar.travel")), "locked, nothing to say");
}

/// LOCKED: the month shows, the page says my events open with the identity, and no form is drawn.
#[test]
fn locked_the_page_says_my_events_open_with_the_identity() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let mut s = GuiState::default();
    let out = p.settled(&mut s);
    assert!(drawn(&out, t("calendar.locked")), "says so");
    assert!(!drawn(&out, t("calendar.add_event")) && !drawn(&out, t("calendar.title_placeholder")), "no form");
    assert!(drawn(&out, "15"), "the month still shows");
}

/// ON A PHONE THE PAGE STACKS: at the operator's phone's width the day's column is below the month
/// and as wide as it; on a wide window they sit side by side. Seen red with the stacking left out
/// (always side by side): at 412 points "the day's column below the month" failed.
#[test]
fn on_a_phone_the_page_stacks() {
    let heading = |s: &GuiState| tf("calendar.events_for", &[("month", &month_name(s.tools.cal_month)), ("day", &s.tools.cal_selected_day), ("year", &s.tools.cal_year)]);
    let phone = Page::new(egui::vec2(412.0, 2000.0));
    let mut s = unlocked(Vec::new());
    let out = phone.settled(&mut s);
    let (day_30, head) = (all_at(&out, "30")[0], all_at(&out, &heading(&s))[0]);
    assert!(head.top() > day_30.bottom(), "the day's column below the month: {head:?} under {day_30:?}");
    let wide = Page::new(egui::vec2(1400.0, 1600.0));
    let out = wide.settled(&mut s);
    let (day_30, head) = (all_at(&out, "30")[0], all_at(&out, &heading(&s))[0]);
    assert!(head.left() > day_30.right() && head.top() < day_30.bottom(), "side by side when wide: {head:?} beside {day_30:?}");
}

/// THE CALENDAR OPENS ON TODAY (BUG-429): a fresh app's Calendar shows this month with today
/// picked. Seen red 2026-11-28 with GuiState's old defaults: "opens on (2026, 3, 1), today is
/// (2027, 2, 14)", the page opening on 1 March 2026 whatever the date.
#[test]
fn the_calendar_opens_on_today() {
    set_today_for_tests(Some((2027, 2, 14)));
    let s = GuiState::default();
    set_today_for_tests(None);
    let opens = (s.tools.cal_year, s.tools.cal_month, s.tools.cal_selected_day);
    assert_eq!(opens, (2027, 2, 14), "opens on {opens:?}, today is (2027, 2, 14)");
}

/// The clock's date is a real one: the day count of its own month holds it.
#[test]
fn the_clocks_date_is_a_date() {
    let (y, m, d) = current_date();
    assert!(y >= 2026 && (1..=12).contains(&m) && d >= 1 && d <= days_in_month(y, m), "({y}, {m}, {d})");
}

/// TODAY IS THE LOCAL DATE: 00:30 UTC on 29 November 2026 is still the 28th in California (8 h
/// behind) and already the 29th in Tokyo (9 h ahead). Seen red 2026-11-28 with the offset left
/// out (the UTC date, as the page used): "in California, left: (2026, 11, 29), right: (2026,
/// 11, 28)".
#[test]
fn today_is_the_local_date() {
    let at = 1_795_912_200; // 2026-11-29 00:30 UTC
    assert_eq!(local_date(at, -8 * 3600), (2026, 11, 28), "in California");
    assert_eq!(local_date(at, 9 * 3600), (2026, 11, 29), "in Tokyo");
    assert_eq!(local_date(at, 0), (2026, 11, 29), "at UTC");
    // And a step back over a year's end.
    assert_eq!(local_date(1_798_761_600 + 1800, -5 * 3600), (2026, 12, 31), "New Year's Eve in New York at 00:30 UTC");
}

/// The weekday the grid starts on: 1 June 2026 was a Monday, 1 March 2026 a Sunday.
#[test]
fn the_weekday_is_counted_from_the_day_number() {
    assert_eq!(day_of_week(2026, 6, 1), 1);
    assert_eq!(day_of_week(2026, 3, 1), 0);
    assert_eq!(day_of_week(2000, 2, 29), 2);
}

/// Times typed into the form: hours and minutes, nothing else.
#[test]
fn times_are_read_as_hours_and_minutes() {
    assert_eq!(parse_hhmm("09:00"), Some(540));
    assert_eq!(parse_hhmm("9:05"), Some(545));
    assert_eq!(parse_hhmm("23:59"), Some(1439));
    for bad in ["24:00", "12:60", "9", "09:0x", ":30", "09:000", "-1:00"] {
        assert_eq!(parse_hhmm(bad), None, "{bad}");
    }
    assert_eq!(hhmm(rules::days_from_civil(2026, 6, 21) * DAY_MS + 545 * 60_000), "09:05");
}

// ── Organisations' events (rung 3d) ──────────────────────────────────────────────────────────

use crate::gui::calendar_orgs::tests::{all_day, org_of_two, person, seed, share};

/// Me with Bo: my own Allotment (I founded it, so I hold calendar.edit; Bo is a member) and Bo's
/// Choir (I am a member without calendar.edit), whose rehearsal is on the 21st. The calendar on
/// 21 June 2026. (my state, the Allotment's id, the Choir's id, Bo's key)
fn me_with_orgs(n: u8) -> (GuiState, String, String, String) {
    let (mut me, mut bo) = (person(n), person(n + 1));
    let allotment = org_of_two(&mut me, &mut bo, "Allotment");
    let choir = org_of_two(&mut bo, &mut me, "Choir");
    bo.chat.orgs_page.sign(&seed(&bo), &choir, humanity_protocol::org::Act::Event { event: all_day('c', "Rehearsal", "2026-06-21") }).unwrap();
    share(&bo, &mut me, &choir);
    me.tools.cal_year = 2026;
    me.tools.cal_month = 6;
    me.tools.cal_selected_day = 21;
    (me, allotment, choir, bo.profile.profile_public_key.clone())
}

/// AN ORGANISATION'S EVENT IN THE ONE CALENDAR: its card names its calendar, and for a member
/// without calendar.edit says only the organisers change it, with no Edit or Cancel event; the
/// form's Calendar choice offers mine and the Allotment, never the Choir. Seen red with every
/// organisation's calendar marked editable (`edit: true` in `calendars`): "only the organisers
/// change it" failed.
#[test]
fn an_organisations_event_is_read_only_without_calendar_edit() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let (mut me, ..) = me_with_orgs(81);
    let out = p.settled(&mut me);
    assert!(drawn(&out, "Rehearsal"), "the Choir's rehearsal shows on its day");
    assert!(drawn(&out, &tf("calendar.in_calendar", &[("name", &"Choir")])), "its card names its calendar");
    assert!(drawn(&out, t("calendar.org_read_only")), "only the organisers change it");
    assert!(!drawn(&out, t("calendar.edit")) && !drawn(&out, t("calendar.org_cancel")), "no Edit, no Cancel event");
    assert!(drawn(&out, t("calendar.field_calendar")), "the Calendar choice, as I organise the Allotment");
    assert_eq!(all_at(&out, "Allotment").len(), 2, "the Allotment: its tick and its choice");
    assert_eq!(all_at(&out, "Choir").len(), 1, "the Choir: its tick only, never a choice");
}

/// AN ORGANISER ADDS AN EVENT FROM THE FORM AND CALLS IT OFF: the event goes into the organisation
/// (signed, queued for Bo and my own mailbox), not into my own events, shows with its calendar's
/// name, and Cancel event after asking signs it called off, struck through with Put it back on.
/// Seen red with `keep_form` keeping every event as my own (`state.calendar.save_event` whatever
/// the calendar): "kept in the Allotment" found nothing.
#[test]
fn an_organiser_adds_an_event_to_the_organisation_and_calls_it_off() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let (mut me, allotment, _, bo) = me_with_orgs(83);
    p.click(&mut me, "Allotment");
    p.type_into(&mut me, t("calendar.title_placeholder"), "Dig day");
    p.type_into(&mut me, t("calendar.start_time_example"), "09:00");
    p.type_into(&mut me, t("calendar.end_time_example"), "11:00");
    let before = me.chat.orgs_page.outbox_len();
    p.click(&mut me, t("calendar.add_event"));
    let st = me.chat.orgs_page.state_of(&allotment).unwrap().clone();
    let rec = st.events.values().find(|r| r.event.title == "Dig day").expect("kept in the Allotment");
    assert_eq!((rec.event.at, rec.event.until), (Some(june_21(9 * 60)), Some(june_21(11 * 60))));
    assert_eq!(me.tools.calendar.events().count(), 0, "not in my own events");
    let mut to: Vec<String> = (before..me.chat.orgs_page.outbox_len()).filter_map(|i| me.chat.orgs_page.outbox_item(i)).filter(|o| o.ids.contains(&rec.entry)).map(|o| o.to).collect();
    to.sort();
    let mut want = vec![me.profile.profile_public_key.clone(), bo];
    want.sort();
    assert_eq!(to, want, "queued for Bo and my own mailbox");
    let out = p.settled(&mut me);
    assert!(drawn(&out, "Dig day") && drawn(&out, &tf("calendar.in_calendar", &[("name", &"Allotment")])));

    p.click(&mut me, t("calendar.org_cancel"));
    assert!(drawn(&p.settled(&mut me), t("calendar.org_cancel_confirm")), "asked first");
    p.click(&mut me, t("calendar.org_cancel_yes"));
    let id = rec.event.id.clone();
    assert!(me.chat.orgs_page.state_of(&allotment).unwrap().events[&id].event.cancelled, "signed called off");
    let out = p.settled(&mut me);
    assert!(drawn(&out, t("calendar.cancelled")) && drawn(&out, t("calendar.org_uncancel")), "struck through, with Put it back on");
}

/// THE TICKS: ticking the Choir off hides its events, and the choice is kept with my own events.
/// Seen red with the tick's change not handed to the store (`set_shown` left out): "ticked off,
/// kept with my own events" failed.
#[test]
fn ticking_a_calendar_off_hides_its_events() {
    let p = Page::new(egui::vec2(1400.0, 1600.0));
    let (mut me, _, choir, _) = me_with_orgs(85);
    let out = p.settled(&mut me);
    let name = all_at(&out, "Choir").into_iter().min_by(|a, b| a.top().total_cmp(&b.top())).expect("the Choir's tick");
    // The box is just left of its name.
    let gap = p.ctx.global_style().spacing.item_spacing.x;
    p.click_at(&mut me, egui::pos2(name.left() - gap - p.theme.checkbox_size / 2.0, name.center().y));
    assert!(!me.tools.calendar.shows(&choir), "ticked off, kept with my own events");
    assert!(!drawn(&p.settled(&mut me), "Rehearsal"), "its events hidden");
}
