//! The line for the shared world (world_line.rs): its order, that neither a person nor an address can take it over,
//! what it says about the time, and who steps out. Every clock is the test's own.

use super::*;
use crate::relay::storage::Storage;

/// The shipped numbers with `people` places, and a line this long at most, open to everybody.
fn line(people: u32, most_waiting: u32, t0: Instant) -> WorldLine {
    WorldLine::new(Rules { people, most_waiting, who: Who::Everybody, ..Rules::from_file() }, t0)
}

fn secs(t0: Instant, s: u64) -> Instant {
    t0 + Duration::from_secs(s)
}

fn new(line: &mut WorldLine, key: &str, address: &str, now: Instant) -> Answer {
    line.ask(key, address, Tier::New, now)
}

fn place(answer: Answer) -> Place {
    match answer {
        Answer::Wait { place, .. } => place,
        other => panic!("not waiting: {other:?}"),
    }
}

fn ticket(answer: Answer) -> KeyId {
    match answer {
        Answer::Wait { ticket, .. } | Answer::Turn { ticket, .. } => ticket,
        other => panic!("no ticket: {other:?}"),
    }
}

/// The world as the door sees it once a second: everybody in it but `gone`, each standing where they did.
fn a_second(line: &mut WorldLine, gone: &[&str], now: Instant) -> Vec<Quiet> {
    let keys: Vec<(String, _)> = line.inside.iter().filter(|(k, _)| !gone.contains(&k.as_str())).map(|(k, i)| (k.clone(), i.at)).collect();
    line.tick(&keys.iter().map(|(k, at)| (k.as_str(), *at)).collect(), now)
}

/// Fill the world with `n` people, each from an address of their own.
fn fill(line: &mut WorldLine, n: usize, now: Instant) {
    for i in 0..n {
        assert_eq!(line.enter(&format!("in{i}"), &format!("home{i}"), Tier::New, now), Answer::In, "{i}");
    }
}

/// Let one place after another go, and give the order in which `keys` come in.
fn as_they_come_in(line: &mut WorldLine, keys: &[&str], now: Instant) -> Vec<String> {
    let mut came = Vec::new();
    for n in 0..keys.len() {
        a_second(line, &[&format!("in{n}")], now);
        let next = keys.iter().filter(|k| !came.contains(&k.to_string())).find(|k| line.enter(k, "", Tier::New, now) == Answer::In);
        came.push(next.expect("somebody is next").to_string());
    }
    came
}

/// AN ADDRESS WITH A CROWD GETS ONE PLACE A ROUND, and nobody at an address of their own is overtaken by somebody who
/// came later. The crowd's c1 to c4 come first, then ada and ben, each from home.
#[test]
fn an_address_with_a_crowd_gets_one_place_a_round() {
    let now = Instant::now();
    let mut l = line(20, 100, now);
    fill(&mut l, 20, now);
    for c in ["c1", "c2", "c3", "c4"] {
        new(&mut l, c, "crowd", now);
    }
    assert_eq!(place(new(&mut l, "ada", "ada's", now)).place, 2, "behind the crowd's first alone");
    assert_eq!(place(new(&mut l, "ben", "ben's", now)).place, 3);
    assert_eq!(place(new(&mut l, "ada", "ada's", now)).place, 2, "a later one overtook her");
    assert_eq!(as_they_come_in(&mut l, &["c1", "c2", "c3", "c4", "ada", "ben"], now), ["c1", "ada", "ben", "c2", "c3", "c4"]);
}

/// NOBODY WAITS FOR EVER BEHIND NEW ADDRESSES: the crowd's second person goes in although somebody from a new address
/// comes for every place that is let go.
#[test]
fn nobody_waits_for_ever_behind_new_addresses() {
    let now = Instant::now();
    let mut l = line(20, 100, now);
    fill(&mut l, 20, now);
    new(&mut l, "c1", "crowd", now);
    new(&mut l, "c2", "crowd", now);
    let mut waiting = vec!["c1".to_string(), "c2".to_string()];
    for n in 0..10 {
        let late = format!("late{n}");
        new(&mut l, &late, &late, now);
        waiting.push(late);
        a_second(&mut l, &[&format!("in{n}")], now);
        let next = waiting.iter().position(|k| l.enter(k, k, Tier::New, now) == Answer::In).expect("somebody is next");
        if waiting.remove(next) == "c2" {
            assert!(n <= 2, "it took until the {n}th place");
            return;
        }
    }
    panic!("the second person of an address never got in");
}

/// ONE ADDRESS CANNOT FILL THE WORLD OR THE LINE. In the world it holds a tenth (never fewer than 5): the next one
/// there is told their place among their own, and the others pass them by. In a full line it loses its last place to
/// somebody from elsewhere, and only a line with one from each address is full for a newcomer. And a crowd behind
/// one address asks less often than one address may (20 requests a second, ip_limit.rs).
#[test]
fn one_address_cannot_fill_the_world_or_the_line() {
    let now = Instant::now();
    let mut l = line(200, 1_000, now);
    for n in 0..20 {
        assert_eq!(l.enter(&format!("c{n}"), "crowd", Tier::New, now), Answer::In, "{n}");
    }
    let mut asked = 0.0;
    for n in 20..1_020 {
        let p = place(new(&mut l, &format!("c{n}"), "crowd", now));
        assert_eq!((p.place, p.of, p.address), (n - 19, n - 19, true));
        asked += 1.0 / p.again_s as f64;
    }
    assert!(asked < 5.0, "{asked} a second from one address");
    assert_eq!(new(&mut l, "c1020", "crowd", now), Answer::Full, "its own next one");
    assert_eq!(l.enter("ada", "ada's", Tier::New, now), Answer::In, "held up by an address that has all it may");
    let mut each = line(5, 1_000, now);
    fill(&mut each, 5, now);
    for n in 0..1_000 {
        new(&mut each, &format!("c{n}"), "crowd", now);
    }
    assert_eq!(place(new(&mut each, "ben", "ben's", now)).place, 2, "somebody else");
    assert!(!each.waiting.contains_key(&key_id("c999")) && each.waiting.contains_key(&key_id("c998")) && each.waiting.len() == 1_000);
    let mut full = line(5, 50, now);
    fill(&mut full, 5, now);
    for n in 0..50 {
        new(&mut full, &format!("n{n}"), &format!("a{n}"), now);
    }
    assert_eq!(new(&mut full, "n50", "a50", now), Answer::Full);
}

/// WHOEVER IS AWAY IS PASSED BY AND KEEPS THEIR PLACE for five minutes; after that it is gone. Asking keeps it for as
/// long as it takes.
#[test]
fn whoever_is_away_is_passed_by_and_keeps_their_place() {
    let t0 = Instant::now();
    let mut l = line(5, 100, t0);
    fill(&mut l, 5, t0);
    let ada = ticket(new(&mut l, "ada", "ada's", t0));
    for s in (0..60).step_by(5) {
        assert_eq!(place(new(&mut l, "ben", "ben's", secs(t0, s))).place, 2, "at {s} s");
    }
    // A place comes free while ada is away: it is ben's. She is still first of the rest.
    a_second(&mut l, &["in0"], secs(t0, 61));
    assert_eq!(l.enter("ben", "ben's", Tier::New, secs(t0, 62)), Answer::In, "held up by somebody who is away");
    new(&mut l, "cid", "cid's", secs(t0, 63));
    assert_eq!(place(l.ask_again(&ada, secs(t0, 299)).expect("her place is kept")).place, 1);
    for s in (299..2_000).step_by(100) {
        assert!(l.ask_again(&ada, secs(t0, s)).is_some(), "at {s} s");
    }
    assert!(l.ask_again(&ada, secs(t0, 2_400)).is_none(), "kept for ever");
}

/// A PLACE IN THE WORLD OUTLASTS A DROPPED CONNECTION by the same five minutes, however long the line; somebody who
/// steps out of the world gives it up at once.
#[test]
fn a_place_in_the_world_outlasts_a_dropped_connection() {
    let t0 = Instant::now();
    let mut l = line(5, 100, t0);
    fill(&mut l, 5, t0);
    new(&mut l, "ada", "ada's", t0);
    l.keep("in0", t0);
    a_second(&mut l, &["in0"], secs(t0, 1));
    assert_eq!(place(new(&mut l, "ada", "ada's", secs(t0, 250))).place, 1, "their place was given away");
    assert_eq!(l.enter("in0", "home0", Tier::New, secs(t0, 251)), Answer::In, "back, and sent to the end of the line");
    a_second(&mut l, &["in0"], secs(t0, 252));
    assert!(matches!(new(&mut l, "ada", "ada's", secs(t0, 253)), Answer::Turn { .. }), "a place given up is nobody's");
    // And nobody holds one for ever.
    l.keep("in1", secs(t0, 253));
    a_second(&mut l, &["in1"], secs(t0, 552));
    assert!(l.inside.contains_key("in1"));
    a_second(&mut l, &["in1"], secs(t0, 553));
    assert!(!l.inside.contains_key("in1"));
}

/// A TURN IS HELD FOR TWO MINUTES to say yes, however often it is asked about, then the next one gets it. Whoever
/// missed one keeps their place for the usual minutes, and whoever missed two is out of the line.
#[test]
fn a_turn_is_held_and_then_goes_to_the_next() {
    let t0 = Instant::now();
    let mut l = line(5, 100, t0);
    fill(&mut l, 5, t0);
    let ada = ticket(new(&mut l, "ada", "ada's", t0));
    let ben = ticket(new(&mut l, "ben", "ben's", t0));
    a_second(&mut l, &["in0"], t0);
    assert_eq!(l.ask_again(&ada, t0), Some(Answer::Turn { seconds: 120, ticket: ada }));
    assert!(l.connections().1.contains(&key_id("ada")), "a connection for her, whatever else is full");
    assert_eq!(place(l.ask_again(&ben, secs(t0, 1)).unwrap()).place, 1, "the place is hers, so he is next");
    assert_eq!(l.ask_again(&ada, secs(t0, 90)), Some(Answer::Turn { seconds: 30, ticket: ada }), "asking held it for longer");
    assert_eq!(l.ask_again(&ben, secs(t0, 121)), Some(Answer::Turn { seconds: 120, ticket: ben }), "a turn nobody took goes to nobody");
    assert_eq!(place(l.ask_again(&ada, secs(t0, 122)).unwrap()).place, 1, "she is next again");
    assert_eq!(l.enter("ben", "ben's", Tier::New, secs(t0, 200)), Answer::In);
    a_second(&mut l, &["in1"], secs(t0, 201));
    assert!(matches!(l.ask_again(&ada, secs(t0, 202)), Some(Answer::Turn { .. })));
    assert!(l.ask_again(&ada, secs(t0, 330)).is_none(), "two turns missed");
}

/// WHOEVER STILL GETS THE APP HOLDS NO SEAT, AND IS NEXT ONCE IT RUNS (BUG-NEW-2, 2027-01-01). The website told people to
/// stand in line while the app downloads, and with an empty line gave them a turn of two minutes at once, gone long
/// before 750 MB are there. Now whoever stands there is told they are next and for how long, the others go in past them,
/// and when their app asks they go in ahead of everybody who came after them.
#[test]
fn whoever_still_gets_the_app_holds_no_seat_and_is_next_once_it_runs() {
    let t0 = Instant::now();
    let mut l = line(5, 100, t0);
    fill(&mut l, 4, t0);
    let next = |answer: Answer| match answer {
        Answer::Next { seconds, ticket, .. } => (seconds, ticket),
        other => panic!("not next: {other:?}"),
    };
    let (kept, slow) = next(l.ask_from("slow", "slow's", Tier::New, true, t0));
    assert_eq!(kept, 3_600);
    assert_eq!(l.enter("ben", "ben's", Tier::New, t0), Answer::In, "the one free place is not held for somebody who cannot come yet");
    assert_eq!(place(l.ask_again(&slow, secs(t0, 60)).unwrap()).place, 1, "it is full, and they are first in line");
    assert_eq!(place(new(&mut l, "cy", "cy's", secs(t0, 60))).place, 2);
    // The time runs from when it was their turn first, however often they ask, and without the page too.
    a_second(&mut l, &["in0"], secs(t0, 600));
    assert_eq!(next(l.ask_from("slow", "slow's", Tier::New, true, secs(t0, 600))).0, 3_000);
    assert_eq!(l.enter("dora", "dora's", Tier::New, secs(t0, 600)), Answer::In);
    assert_eq!(place(new(&mut l, "cy", "cy's", secs(t0, 601))).place, 2);
    // Their app runs while the world is full: the next free place is theirs, not cy's, who came later.
    assert!(matches!(l.enter("slow", "slow's", Tier::New, secs(t0, 602)), Answer::Wait { .. }));
    a_second(&mut l, &["in1"], secs(t0, 603));
    assert!(matches!(new(&mut l, "cy", "cy's", secs(t0, 603)), Answer::Wait { .. }));
    assert_eq!(l.enter("slow", "slow's", Tier::New, secs(t0, 604)), Answer::In);
    // Somebody whose app has asked is given a turn as before, whatever the website asks afterwards.
    a_second(&mut l, &["in2"], secs(t0, 605));
    assert!(matches!(l.ask_from("cy", "cy's", Tier::New, true, secs(t0, 606)), Answer::Turn { .. }));
}

/// NOBODY CAN BLOCK THE WORLD BY STANDING IN LINE WITHOUT THE APP: forty who never come, from forty addresses, in front of everybody. Every free
/// place goes to whoever comes with the app, nobody in the world is put out for doing nothing, no connection is
/// kept for the forty, and after an hour they are gone.
#[test]
fn nobody_can_block_the_world_by_standing_in_line_without_the_app() {
    let t0 = Instant::now();
    let mut l = line(20, 100, t0);
    fill(&mut l, 10, t0);
    for i in 0..40 {
        assert!(matches!(l.ask_from(&format!("bot{i}"), &format!("far{i}"), Tier::New, true, t0), Answer::Next { .. }));
    }
    assert_eq!((l.connections().0, l.turns.len()), (0, 0));
    assert!(a_second(&mut l, &[], secs(t0, 1_700)).is_empty(), "nobody waits who could go in");
    for i in 0..10 {
        assert_eq!(l.enter(&format!("real{i}"), &format!("real{i}'s"), Tier::New, secs(t0, 1_701)), Answer::In, "{i}");
    }
    let places = l.places();
    let mut after = line(21, 100, t0);
    after.restore(&places, secs(t0, 1_702));
    assert!(matches!(after.ask_from("bot0", "far0", Tier::New, true, secs(t0, 1_702)), Answer::Next { .. }), "a restart does not give them a turn");
    assert_eq!(l.status()["waiting"], 0);
    assert_eq!(l.status()["getting_app"], 40);
    a_second(&mut l, &[], secs(t0, 3_601));
    assert!(l.waiting.is_empty(), "{} are still there", l.waiting.len());
}

/// WHO GOES AHEAD IS THE OWNER'S TO SAY. As shipped a moderator goes in at once, over the limit, and a member waits
/// like anybody; with the settings turned round the moderator waits and the member stands before the others.
#[test]
fn who_goes_ahead_is_the_owners_to_say() {
    let now = Instant::now();
    let mut l = line(5, 100, now);
    fill(&mut l, 5, now);
    new(&mut l, "ada", "ada's", now);
    assert_eq!(l.enter("mod", "m", Tier::Mod, now), Answer::In);
    assert_eq!(l.inside.len(), 6);
    assert_eq!(place(l.enter("member", "b", Tier::Verified, now)).place, 2);
    l.rules = Rules { staff_go_ahead: false, members_go_ahead: true, ..l.rules.clone() };
    assert_eq!(place(l.enter("admin", "a", Tier::Admin, now)).place, 1);
    assert_eq!(place(new(&mut l, "ada", "ada's", now)).place, 2);
    // Whoever is in the world stays in it, whatever the number says; and 0 is no limit.
    l.rules.people = 1;
    assert_eq!(l.enter("in3", "home3", Tier::New, now), Answer::In);
    l.rules.people = 0;
    assert_eq!(l.enter("ada", "ada's", Tier::New, now), Answer::In);
}

/// VISITORS NEVER KEEP OUT WHOEVER LIVES HERE (2027-01-01): together they hold no more than their share of the places, whoever is verified
/// stands before all of them in line, and while only visitors wait nobody who lives here leaves for having gone away from the keyboard.
#[test]
fn visitors_take_no_place_from_whoever_lives_here() {
    let t0 = Instant::now();
    let mut l = line(5, 100, t0);
    (l.rules.who, l.rules.visitors_share_percent) = (Who::Visitors, 60); // three of the five places
    fill(&mut l, 3, t0);
    assert_eq!(place(new(&mut l, "v3", "v3's", t0)).place, 1, "a fourth visitor waits, with two places free");
    assert!(matches!(l.ask("vera", "vera's", Tier::Verified, t0), Answer::Turn { .. }), "and somebody who lives here walks in");
    assert_eq!(l.enter("vera", "vera's", Tier::Verified, t0), Answer::In);
    assert_eq!(l.enter("mo", "mo's", Tier::Verified, t0), Answer::In);
    assert_eq!(place(new(&mut l, "v4", "v4's", t0)).place, 2);
    assert_eq!(place(l.ask("finn", "finn's", Tier::Verified, t0)).place, 1, "before every visitor");

    // There is room for one more: it is Finn's. Now only visitors wait, for a visitor's place.
    l.rules.people = 6;
    assert!(matches!(new(&mut l, "v3", "v3's", t0), Answer::Wait { .. }));
    assert_eq!(l.enter("finn", "finn's", Tier::Verified, t0), Answer::In);
    let later = secs(t0, 14 * 60);
    new(&mut l, "v3", "v3's", later);
    let mut asked: Vec<String> = a_second(&mut l, &[], later).into_iter().map(|q| match q { Quiet::Ask { key, .. } | Quiet::Out { key } => key }).collect();
    asked.sort();
    assert_eq!(asked, ["in0", "in1", "in2"], "only a visitor is asked whether they are there");
    // One of the visitors inside is verified: that is a visitor's place, and somebody else's turn.
    assert!(l.visits("in0", false) && !l.visits("in0", false));
    (l.rules.people, l.rules.visitors_share_percent) = (7, 43); // still three of theirs
    assert!(matches!(new(&mut l, "v3", "v3's", later), Answer::Turn { .. }), "a place of theirs is free");
}

/// A FRIEND GOES AHEAD ONLY AS FAR AS THE OWNER SAYS (2026-12-24): nobody as shipped. Where it is allowed, somebody in the
/// world brings one ahead who waits, or who comes within the hour; two an hour each; and never more at one time than a
/// share of the places, so that friends of friends cannot keep the world to themselves.
#[test]
fn a_friend_goes_ahead_only_as_far_as_the_owner_says() {
    let t0 = Instant::now();
    let mut l = line(10, 100, t0);
    fill(&mut l, 10, t0);
    for who in ["ada", "ben", "fay"] {
        new(&mut l, who, who, t0);
    }
    assert_eq!(l.bring("in0", key_id("fay"), t0), Err(NotAhead::Off), "as shipped nobody goes ahead");
    assert_eq!(place(new(&mut l, "fay", "fay", t0)).friend, None);
    l.rules.friends_share_percent = 20; // two of the ten places
    assert_eq!(l.bring("ada", key_id("fay"), t0), Err(NotAhead::Outside), "nobody in the line brings anybody");

    assert_eq!(l.bring("in0", key_id("fay"), t0), Ok(()));
    let fay = place(new(&mut l, "fay", "fay", t0));
    assert_eq!((fay.place, fay.friend), (1, Some(true)));
    let ada = place(new(&mut l, "ada", "ada", t0));
    assert_eq!((ada.place, ada.friend), (2, Some(false)));

    // Somebody who is not in line yet: the same answer, and the hour to come in.
    assert_eq!(l.bring("in0", key_id("guy"), t0), Ok(()));
    assert_eq!(l.bring("in0", key_id("ben"), t0), Err(NotAhead::Enough), "two an hour each");
    assert_eq!(place(new(&mut l, "guy", "guy", secs(t0, 60))).place, 2, "behind fay, before ada");
    assert_eq!(l.bring("in1", key_id("ben"), t0), Err(NotAhead::Full), "fay and guy hold the two places for friends");
    assert_eq!(place(new(&mut l, "ben", "ben", t0)).place, 4);

    // In the world they still hold them, over a restart of the server too; and whoever leaves makes room for another.
    let mut after = line(10, 100, t0);
    after.rules.friends_share_percent = 20;
    after.restore(&l.places(), t0);
    assert_eq!(after.friends_now(), 2);
    a_second(&mut l, &["in5"], secs(t0, 61));
    assert_eq!(l.enter("fay", "fay", Tier::New, secs(t0, 61)), Answer::In);
    assert_eq!(l.bring("in1", key_id("ben"), secs(t0, 61)), Err(NotAhead::Full));
    a_second(&mut l, &["fay"], secs(t0, 62));
    assert_eq!(l.bring("in1", key_id("ben"), secs(t0, 62)), Ok(()));
    assert_eq!(place(new(&mut l, "fay", "fay", secs(t0, 63))).friend, Some(false), "brought once, not for ever");
    assert_eq!(l.enter("guy", "guy", Tier::New, secs(t0, 63)), Answer::In, "the place fay left is guy's");

    // An invitation nobody used is over after the hour.
    l.rules.friends_share_percent = 50;
    assert_eq!(l.bring("in2", key_id("late"), secs(t0, 64)), Ok(()));
    a_second(&mut l, &[], secs(t0, 3_665));
    assert_eq!(place(new(&mut l, "late", "late", secs(t0, 3_665))).friend, Some(false));
    assert!(l.invited.keys().all(|who| *who != key_id("late")));
}

/// WHEN THE MONTH'S TRAFFIC WOULD NOT LAST THE WORLD TAKES FEWER (2026-12-23, traffic.rs): nobody in it is put out, a
/// place that comes free is not given again until the number fits, and one address still gets no more than its share of
/// the smaller number. Near the month's end it takes nobody new, and says until when; staff still go in.
#[test]
fn fewer_go_in_when_the_months_traffic_would_not_last() {
    let now = Instant::now();
    let mut l = line(100, 100, now);
    fill(&mut l, 10, now);
    l.allowed.people = Some(9);
    assert_eq!(place(l.enter("ada", "ada's", Tier::New, now)).place, 1);
    assert_eq!(l.enter("in3", "home3", Tier::New, now), Answer::In, "whoever is in the world stays in it");
    a_second(&mut l, &["in0"], now);
    assert!(matches!(l.enter("ada", "ada's", Tier::New, now), Answer::Wait { .. }), "nine are inside, and nine is the most");
    a_second(&mut l, &["in1"], secs(now, 1));
    assert_eq!(l.enter("ada", "ada's", Tier::New, secs(now, 1)), Answer::In);
    l.allowed.people = Some(50);
    for n in 0..5 {
        assert_eq!(l.enter(&format!("crowd{n}"), "one address", Tier::New, now), Answer::In, "{n}");
    }
    assert!(place(l.enter("crowd5", "one address", Tier::New, now)).address, "a tenth of fifty is the address's share");
    let id = ticket(new(&mut l, "crowd5", "one address", now));
    let until = humanity_protocol::calendar::days_from_civil(2027, 1, 1);
    l.allowed = Allowed { people: Some(0), closed_until: Some(until) };
    assert_eq!(l.enter("ben", "ben's", Tier::New, now), Answer::Closed { until });
    assert_eq!(l.ask_again(&id, now), Some(Answer::Closed { until }), "whoever waits is told");
    assert_eq!((Answer::Closed { until }).json()["until"], "2027-01-01");
    assert_eq!(l.waiting.len(), 0);
    assert_eq!(l.enter("in3", "home3", Tier::New, now), Answer::In);
    assert_eq!(l.enter("mod", "m", Tier::Mod, now), Answer::In);
    l.allowed = Allowed::default();
    assert_eq!(l.enter("ben", "ben's", Tier::New, now), Answer::In);
}

/// THE TIME IS FROM THE PLACES THAT REALLY CAME FREE in the last quarter of an hour: none is "nobody can tell", a few
/// a range, many one number.
#[test]
fn the_time_is_from_the_places_that_came_free() {
    let t0 = Instant::now();
    let mut l = line(100, 5_000, t0);
    fill(&mut l, 100, t0);
    let mut last = None;
    for n in 0..300 {
        last = Some(new(&mut l, &format!("w{n}"), &format!("a{n}"), t0));
    }
    assert_eq!(place(last.take().unwrap()).minutes, None, "no place came free, so nobody can tell");
    // Four in the quarter of an hour before `at`: the 296th place comes in 1,110 minutes at that rate, give or take half.
    let at = secs(t0, 900);
    for n in 0..4 {
        a_second(&mut l, &[&format!("in{n}")], secs(t0, 880 + n));
    }
    // Everybody but the last has been away for too long by now, so they come afresh.
    for n in 0..300 {
        last = Some(new(&mut l, &format!("v{n}"), &format!("b{n}"), at));
    }
    let p = place(last.take().unwrap());
    assert_eq!((p.place, p.minutes), (296, Some((720, 2_220))), "296 places at 4 in 15 minutes: 740 to 2,220");
    // Sixty in the last quarter of an hour, four a minute: the 300th in about 75 minutes.
    let mut l = line(100, 5_000, t0);
    fill(&mut l, 100, t0);
    for n in 0..60 {
        a_second(&mut l, &[&format!("in{n}")], secs(t0, 1_000 + 10 * n));
        assert_eq!(l.enter(&format!("x{n}"), &format!("x{n}"), Tier::New, secs(t0, 1_000 + 10 * n)), Answer::In);
    }
    for n in 0..300 {
        last = Some(new(&mut l, &format!("w{n}"), &format!("a{n}"), secs(t0, 1_700)));
    }
    assert_eq!(place(last.take().unwrap()).minutes, Some((75, 75)));
    for (m, says) in [(0.2, 1), (7.4, 7), (23.0, 25), (100.0, 105), (500.0, 480)] {
        assert_eq!(round_minutes(m), says, "{m}");
    }
}

/// WHOEVER DOES NOTHING WHILE OTHERS WAIT IS ASKED, AND STEPS OUT. Nobody is with nobody waiting; whoever moves, or says
/// they are there, stays; a moderator is not asked.
#[test]
fn whoever_does_nothing_while_others_wait_steps_out() {
    let t0 = Instant::now();
    let mut l = line(3, 100, t0);
    for (key, tier) in [("still", Tier::New), ("walks", Tier::New), ("answers", Tier::New), ("mod", Tier::Mod)] {
        l.enter(key, key, tier, t0);
    }
    // `walks` takes a step a second.
    let tick = |l: &mut WorldLine, s: u64| {
        let there: Vec<(String, _)> = l.inside.keys().map(|k| (k.clone(), ([if k == "walks" { s as f32 } else { 0.0 }, 0.0, 0.0], [0.0; 4]))).collect();
        l.tick(&there.iter().map(|(k, at)| (k.as_str(), *at)).collect(), secs(t0, s))
    };
    for s in 0..2_000 {
        assert!(tick(&mut l, s).is_empty(), "at {s} s, with nobody waiting");
    }
    new(&mut l, "ada", "ada's", secs(t0, 2_000));
    let mut asked = tick(&mut l, 2_000);
    asked.sort_by_key(|q| format!("{q:?}"));
    let ask = |key: &str| Quiet::Ask { key: key.into(), seconds: 60 };
    assert_eq!(asked, [ask("answers"), ask("still")]);
    l.here("answers", secs(t0, 2_030));
    for s in 2_001..2_060 {
        assert!(tick(&mut l, s).is_empty(), "at {s} s");
    }
    assert_eq!(tick(&mut l, 2_060), [Quiet::Out { key: "still".into() }]);
}

/// A RESTART OF THE SERVER DOES NOT EMPTY THE LINE: everybody's place and ticket are as they were, and what is kept
/// names nobody.
#[test]
fn a_restart_does_not_empty_the_line() {
    let t0 = Instant::now();
    let mut l = line(5, 100, t0);
    fill(&mut l, 5, t0);
    new(&mut l, "c1", "crowd", t0);
    let c2 = ticket(new(&mut l, "c2", "crowd", t0));
    new(&mut l, "zoe", "zoe's", t0);
    let kept = l.places();
    assert!(!kept.contains("zoe") && !kept.contains("crowd"), "{kept}");
    let mut after = line(5, 100, t0);
    fill(&mut after, 5, t0);
    after.restore(&kept, t0);
    assert_eq!(place(after.ask_again(&c2, t0).expect("the ticket still counts")).place, 3);
    assert_eq!(place(new(&mut after, "ben", "ben's", t0)).place, 3, "behind zoe, before the crowd's second");
    // Nor does it throw anybody out of a world for verified people: who has the badge is not in the list.
    let mut locked = line(5, 100, t0);
    fill(&mut locked, 5, t0);
    locked.rules.who = Who::Verified;
    locked.restore(&kept, t0);
    assert_eq!(place(locked.ask_again(&c2, t0).expect("the ticket still counts")).place, 3);
    assert_eq!(l.waiting.len(), 3);
    for key in ["c1", "c2", "zoe"] {
        l.leave(key);
    }
    assert!(l.places().is_empty() && l.here.is_empty() && l.tickets.is_empty() && l.order.is_empty());
}

/// STANDING IN LINE IS SIGNED FOR, asking again takes the ticket alone. A made-up signature gets no place, a banned
/// person none either, and a ticket that names no place is told so.
#[tokio::test]
async fn standing_in_line_is_signed_for() {
    use crate::relay::world_line_api::{ask_again, leave, stand, PURPOSE};
    use axum::extract::{Query, State};
    use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};

    let state = Arc::new(RelayState::new(Storage::open_temp("world_line_api")));
    let now = Instant::now();
    state.line().rules.people = 5;
    fill(&mut state.line(), 5, now);
    let ask = |seed: u8, purpose: &str| {
        let keys = DilithiumKeypair::from_seed(&derive_dilithium_seed(&[seed; 32]));
        let at = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let text = crate::relay::signed_request::request_preimage(crate::relay::audience::TEST_AUDIENCE, purpose, at);
        let body = json!({ "key": hex::encode(keys.public_key()), "timestamp": at, "sig": hex::encode(keys.sign(text.as_bytes())) });
        (body["key"].as_str().unwrap().to_string(), stand(State(state.clone()), Default::default(), axum::Json(serde_json::from_value(body).unwrap())))
    };
    assert!(ask(1, "something_else").1.await.is_err(), "a signature for something else got a place");
    assert_eq!(state.line().waiting.len(), 0);
    let (ada, asked) = ask(1, PURPOSE);
    let told = asked.await.expect("a place").0;
    assert_eq!((told["place"].clone(), told["of"].clone(), told["why"].clone(), told["minutes"].clone()), (json!(1), json!(1), json!("full"), Value::Null));
    assert!(!state.line().waiting[&key_id(&ada)].getting_app, "an app that asks is there");
    let ticket = |t: &str| Query(serde_json::from_value(json!({ "ticket": t })).unwrap());
    let hers = told["ticket"].as_str().unwrap().to_string();
    assert_eq!(ask_again(State(state.clone()), ticket(&hers)).await.expect("her place").0["place"], 1);
    for wrong in ["", "zz", &"0".repeat(32)] {
        assert_eq!(ask_again(State(state.clone()), ticket(wrong)).await.unwrap_err().0, 404, "{wrong:?}");
    }
    leave(State(state.clone()), ticket(&hers)).await;
    assert_eq!(ask_again(State(state.clone()), ticket(&hers)).await.unwrap_err().0, 404, "she left");
    state.db.game_ban(&ada, None, "test", "test").expect("a ban");
    tokio::time::sleep(Duration::from_millis(5)).await;
    assert_eq!(ask(1, PURPOSE).1.await.unwrap_err().0, 403, "somebody who may not go in waits for it");
}

/// THE FILE'S NUMBERS HOLD UNTIL SERVER SETTINGS CHANGES ONE, which is then kept in the database in its range, and a
/// number set back to the file's is the file's again.
#[test]
fn a_number_from_server_settings_wins_over_the_file() {
    let db = Storage::open_temp("world_line_rules");
    let file = Rules::from_file();
    assert_eq!((file.people, file.idle_minutes_always, file.idle_minutes_in_line), (0, 0, 15), "as shipped: no number of people is set by hand");
    assert_eq!(file.clone().in_range(), file, "a shipped number is out of its range");
    // (A test's server lets everybody in, storage/mod.rs `homes_open`; as shipped only verified people get in.)
    assert_eq!(file.who, Who::Verified, "as shipped, anybody at all may enter the shared world");
    assert_eq!(Rules::load(&db), Rules { who: Who::Everybody, ..file });
    let set = |name: &str, value: Value| Rules::change(&db, &[(name.to_string(), value)].into_iter().collect());
    assert_eq!(set("people", json!(80)).unwrap().people, 80);
    let now = set("turn_seconds", json!(5)).unwrap();
    assert_eq!((now.people, now.turn_seconds), (80, 20), "the first change was lost, or the second is out of its range");
    assert!(set("peeple", json!(1)).is_err(), "a name that is no number of ours");
    set("people", json!(0)).unwrap();
    assert_eq!(crate::relay::owner_rules::changed::<Rules>(&db).keys().collect::<Vec<_>>(), ["turn_seconds", "who"]);
    // A name from before, which the rules have no more, takes none of the others with it.
    db.set_state("world_line", r#"{"people":70,"verified_only":false}"#).unwrap();
    assert_eq!((Rules::load(&db).people, Rules::load(&db).who), (70, Who::Verified));
    assert_eq!(set("turn_seconds", json!(40)).map(|r| (r.people, r.turn_seconds)), Ok((70, 40)));
}

/// THE SERVER'S OWN LOOK AT IT IS THE LIMIT WHERE THE OWNER SET NONE (world_room.rs), and never more than theirs where they did; while
/// it fills, one address may have twenty.
#[test]
fn the_world_takes_as_many_as_the_server_has_room_for() {
    let now = Instant::now();
    let mut l = line(0, 1_000, now);
    l.room = Some(50);
    for n in 0..20 {
        assert_eq!(l.enter(&format!("c{n}"), "school", Tier::New, now), Answer::In, "{n}");
    }
    assert!(matches!(new(&mut l, "c20", "school", now), Answer::Wait { .. }), "an address has twenty at the most while it fills");
    fill(&mut l, 30, now);
    assert!(matches!(new(&mut l, "ada", "ada's", now), Answer::Wait { .. }), "the fifty-first");
    l.room = Some(60);
    a_second(&mut l, &[], secs(now, 1));
    assert_eq!(l.enter("ada", "ada's", Tier::New, secs(now, 1)), Answer::In, "there is room again");
    assert_eq!((l.status()["room_now"].as_u64(), l.status()["full"].as_bool()), (Some(60), Some(false)));

    let mut owners = line(5, 1_000, now);
    owners.room = Some(500);
    fill(&mut owners, 5, now);
    assert!(matches!(new(&mut owners, "ben", "ben's", now), Answer::Wait { .. }), "the owner's own number");
}
