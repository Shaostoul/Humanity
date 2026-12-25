//! The month's traffic (traffic.rs): what is counted, when staff hear of it, and that it lasts. Every clock and every
//! counter is the test's own.

use super::*;

/// 1 January 2027, 00:00 UTC.
fn new_year() -> i64 {
    days_from_civil(2027, 1, 1) * DAY_S
}

fn rules(allowance_gb: u32) -> Rules {
    Rules { allowance_gb, ..Rules::from_file() }
}

fn seen(run: &str, sent_gb: f64) -> Counters {
    Counters { run: run.into(), sent: (sent_gb * GB) as u64, came: (sent_gb * GB / 10.0) as u64 }
}

fn gb(m: &Month) -> f64 {
    (m.used as f64 / GB * 10.0).round() / 10.0
}

/// WHAT THE CARDS COUNTED BEFORE THE FIRST LOOK IS NOT OURS, and nothing is lost or counted twice when this server or
/// the machine starts again.
#[test]
fn the_count_goes_on_over_a_restart_of_the_server_and_of_the_machine() {
    let (r, t0) = (rules(0), new_year());
    let mut m = Month::default();
    m.look(&r, &seen("boot 1", 700.0), 0, 0, t0);
    assert_eq!(gb(&m), 0.0, "what the machine sent before");
    m.look(&r, &seen("boot 1", 702.0), 0, 0, t0 + 10);
    // This server was away for an hour, and the machine went on sending.
    let mut m: Month = serde_json::from_str(&json!(m).to_string()).unwrap();
    m.look(&r, &seen("boot 1", 703.0), 0, 0, t0 + 3600);
    assert_eq!(gb(&m), 3.0);
    // The machine started again, and has sent more since than it had when we last looked.
    m.look(&r, &seen("boot 2", 710.0), 0, 0, t0 + 7200);
    assert_eq!(gb(&m), 713.0, "a card counts from zero after a start");
    // What came in counts only where the host counts it: a tenth of it here.
    m.look(&Rules { count_incoming: true, ..r }, &seen("boot 2", 720.0), 0, 0, t0 + 7300);
    assert_eq!(gb(&m), 724.0);
}

/// THE COUNT BEGINS AGAIN ON THE DAY THE HOST'S DOES, and on no other: not when the owner changes that day.
#[test]
fn the_count_begins_again_when_the_hosts_month_does() {
    let day = |y, m, d| days_from_civil(y, m, d);
    for (today, begins_on, ends) in [((2026, 12, 23), 1, (2027, 1, 1)), ((2026, 12, 23), 28, (2026, 12, 28)), ((2026, 12, 28), 28, (2027, 1, 28)), ((2027, 1, 31), 1, (2027, 2, 1))] {
        let (y, m, d) = today;
        let (ey, em, ed) = ends;
        assert_eq!(month_ends(day(y, m, d), begins_on), day(ey, em, ed), "{today:?}, from the {begins_on}.");
    }
    let r = rules(100);
    let mut m = Month::default();
    let end = days_from_civil(2027, 2, 1) * DAY_S;
    m.look(&r, &seen("a", 0.0), 0, 0, end - 7200);
    assert_eq!(m.look(&r, &seen("a", 60.0), 0, 0, end - 3600), Some(50));
    m.look(&Rules { begins_on: 15, ..r.clone() }, &seen("a", 61.0), 0, 0, end - 10);
    assert_eq!(gb(&m), 61.0, "the owner changed the day");
    m.look(&r, &seen("a", 61.0), 0, 0, end - 5);
    m.look(&r, &seen("a", 62.0), 0, 0, end + 5);
    assert_eq!(gb(&m), 1.0);
    assert_eq!(m.look(&r, &seen("a", 115.0), 0, 0, end + 15), Some(50), "and staff hear of the new month's half");
}

/// STAFF HEAR ONCE of half, three quarters, nine tenths and the close, and of nothing where there is no limit.
#[test]
fn staff_hear_of_each_step_once() {
    let t0 = new_year();
    let heard = |r: &Rules| {
        let mut m = Month::default();
        (0..=100).filter_map(|n| m.look(r, &seen("a", f64::from(n)), 0, 0, t0 + i64::from(n) * 10)).collect::<Vec<_>>()
    };
    assert_eq!(heard(&rules(100)), [50, 75, 90, 95]);
    assert_eq!(heard(&rules(0)), [0u32; 0]);
    // The owner bought more: three quarters of that is news again.
    let mut m = Month::default();
    m.look(&rules(100), &seen("a", 0.0), 0, 0, t0);
    assert_eq!(m.look(&rules(100), &seen("a", 80.0), 0, 0, t0 + 10), Some(75));
    assert_eq!(m.look(&rules(1000), &seen("a", 90.0), 0, 0, t0 + 20), None);
    assert_eq!(m.look(&rules(1000), &seen("a", 760.0), 0, 0, t0 + 30), Some(75));
}

/// How a month went.
struct Went {
    month: Month,
    /// The fewest it let in while more wanted to be, if ever.
    cut_to: Option<u32>,
    /// The day it was used up, if it was.
    out: Option<i64>,
}

/// A month of a busy server, looked at every ten minutes: `crowd` is how many want to be in the shared world at an
/// hour of the day, each costing 8 KB a second, beside 20 GB a day of everything else.
fn a_month(r: &Rules, limited: bool, crowd: impl Fn(i64) -> u32) -> Went {
    let (mut m, t0) = (Month::default(), new_year());
    let (mut sent, mut inside, mut cut_to, mut out) = (0.0, 0u32, None, None);
    for look in 0..31 * 144 {
        let now = t0 + look * 600;
        let world = f64::from(inside) * 8_000.0 * 600.0;
        sent += world + 20.0 * GB / 144.0;
        m.look(r, &Counters { run: "a".into(), sent: sent as u64, came: 0 }, world as u64, inside as usize, now);
        if m.percent(r).is_some_and(|p| p >= 100.0) {
            out = out.or(Some(look / 144 + 1));
        }
        let wanted = crowd(look / 6 % 24);
        let may = m.world(r, now).people.filter(|_| limited).unwrap_or(200);
        inside = wanted.min(may);
        if inside < wanted {
            cut_to = Some(inside.min(cut_to.unwrap_or(inside)));
        }
    }
    Went { month: m, cut_to, out }
}

/// THE MONTH LASTS (the coordinator, 2026-12-23: "the line grows instead of the server going dark"). 200 people in the
/// world around the clock use 3,000 GB up in 19 days; with the limit following the pace it lasts, a hundred or so stay
/// in all the time, and what may be used is used. A crowd that comes only in the evening is let in whole every evening,
/// because then it lasts anyway.
#[test]
fn a_busy_month_lasts_and_a_quiet_one_is_left_alone() {
    let r = rules(3_000);
    let without = a_month(&r, false, |_| 200);
    assert_eq!(without.out, Some(19), "without the limit");
    let with = a_month(&r, true, |_| 200);
    assert_eq!(with.out, None);
    assert!(with.cut_to.is_some_and(|n| (85..120).contains(&n)), "as many as the days can carry: {:?}", with.cut_to);
    assert!((2_650.0..2_900.0).contains(&gb(&with.month)), "{} GB", gb(&with.month));
    let evenings = a_month(&r, true, |hour| if hour >= 16 { 200 } else { 20 });
    assert_eq!((evenings.cut_to, evenings.out), (None, None));
}

/// NEAR THE END NOBODY NEW, until the day the next month begins; and whatever is left, the world takes the fewest the
/// file says before that.
#[test]
fn near_the_end_the_world_takes_nobody_new() {
    let (r, t0) = (rules(1_000), new_year());
    let mut m = Month::default();
    m.look(&r, &seen("a", 0.0), 0, 0, t0);
    m.look(&r, &seen("a", 940.0), 0, 0, t0 + 4000);
    assert_eq!(m.world(&r, t0 + 4000), Allowed { people: Some(20), closed_until: None }, "nothing is left to share out");
    m.look(&r, &seen("a", 951.0), 0, 0, t0 + 4010);
    let february = days_from_civil(2027, 2, 1);
    assert_eq!(m.world(&r, t0 + 4010), Allowed { people: Some(0), closed_until: Some(february) });
    m.look(&r, &seen("a", 951.0), 0, 0, february * DAY_S + 5);
    assert_eq!(m.world(&r, february * DAY_S + 5).closed_until, None);
    assert_eq!(m.world(&rules(0), t0 + 4010), Allowed::default(), "no limit, nothing to hold back");
}

/// IT SAYS NOTHING IT CANNOT KNOW: how long the traffic lasts is told after an hour of counting, not before.
#[test]
fn how_long_it_lasts_is_told_after_an_hour() {
    let (r, t0) = (rules(1_000), new_year());
    let mut m = Month::default();
    m.look(&r, &seen("a", 0.0), 0, 0, t0);
    m.look(&r, &seen("a", 1.0), 0, 0, t0 + 3000);
    assert_eq!((m.runs_out(&r, t0 + 3000), m.world(&r, t0 + 3000)), (None, Allowed::default()));
    // 10 GB in two hours: 1,000 are gone on the ninth day.
    m.look(&r, &seen("a", 10.0), 0, 0, t0 + 7200);
    assert_eq!(m.runs_out(&r, t0 + 7200).map(|d| d.map(date_string)), Some(Some("2027-01-09".into())));
    m.look(&r, &seen("a", 10.0), 0, 0, t0 + 22 * 3600);
    assert_eq!(m.runs_out(&r, t0 + 22 * 3600), Some(None), "it lasts the month");
    assert_eq!(m.runs_out(&rules(0), t0 + 22 * 3600), None);
}

/// THE NETWORK CARDS ARE READ FROM LINUX'S OWN FILES: the real ones only, or whatever there is but the loopback one.
#[test]
fn the_real_network_cards_are_read() {
    let root = std::env::temp_dir().join(format!("hos_traffic_{}_{}", std::process::id(), unix_s()));
    assert_eq!(cards(&root), None, "another system");
    let card = |name: &str, sent: u64, came: u64, real: bool| {
        let dir = root.join("sys/class/net").join(name);
        std::fs::create_dir_all(dir.join("statistics")).unwrap();
        std::fs::write(dir.join("statistics/tx_bytes"), format!("{sent}\n")).unwrap();
        std::fs::write(dir.join("statistics/rx_bytes"), format!("{came}\n")).unwrap();
        if real {
            std::fs::create_dir_all(dir.join("device")).unwrap();
        }
    };
    std::fs::create_dir_all(root.join("proc/sys/kernel/random")).unwrap();
    std::fs::write(root.join("proc/sys/kernel/random/boot_id"), "one-boot\n").unwrap();
    card("lo", 5, 5, false);
    card("docker0", 100, 30, false);
    let read = |sent, came| Some(Counters { run: "one-boot".into(), sent, came });
    assert_eq!(cards(&root), read(100, 30));
    card("eth0", 7_000, 900, true);
    assert_eq!(cards(&root), read(7_000, 900), "a bridge counts the same bytes again");
    let _ = std::fs::remove_dir_all(&root);
}

/// WHAT THE HOST SAYS IS USED ALREADY, AND THE COUNT, ARE KEPT: over a restart, in the owner's own numbers. And without
/// the cards' counters this server counts what it sends itself.
#[test]
fn the_owners_numbers_and_the_count_are_kept() {
    let db = Storage::open_temp("traffic_kept");
    let t = Traffic::load(&db);
    assert_eq!(t.status()["rules"]["allowance_gb"], 0, "as shipped there is no limit");
    t.change(&db, &[("allowance_gb".to_string(), json!(3000))].into_iter().collect(), Some(1500)).unwrap();
    let t = Traffic::load(&db);
    let now = t.status();
    assert_eq!((&now["used_gb"], &now["percent"], &now["lasts"]), (&json!(1500.0), &json!(50.0), &Value::Null));
    let look = |at: i64| t.look(Rules::load(&db), None, 1, at);
    let at = unix_s();
    assert!(look(at).1.unwrap().starts_with("This server has used 50% of this month's traffic: 1500 of 3000 GB."), "the first look");
    for _ in 0..1_000 {
        t.sent(999_910);
        t.sent_of_the_world(999_910);
    }
    assert_eq!(look(at + 10), (Allowed::default(), None));
    let now = t.status();
    assert_eq!((&now["used_gb"], &now["counts"]), (&json!(1501.0), &json!("server")));
    assert!(t.change(&db, &[("alowance_gb".to_string(), json!(1))].into_iter().collect(), None).is_err(), "a name that is no number of ours");
}
