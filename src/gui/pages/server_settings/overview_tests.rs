// Child of pages/server_settings/overview.rs: what the first page says of a server, and the way to the five jobs.

use egui::Vec2;

use super::*;
use crate::gui::widgets::icons;
use crate::gui::pages::apps::tests::{at, exact};
use crate::gui::pages::server_settings::contents::tests::{as_a, said, Shown};
use crate::relay::storage::server_operator::ServerOperator;

const DESKTOP: Vec2 = Vec2::new(1600.0, 1000.0);
/// Tall, so a topic's last part is on the screen too.
const TALL: Vec2 = Vec2::new(1600.0, 6000.0);
const PHONE: Vec2 = Vec2::new(412.0, 2600.0);

/// A server that does well: 60 members, two fifths of its disk used, a backup two hours old in two places.
fn well() -> RelayAdminStats {
    RelayAdminStats {
        user_count: 60,
        watchdog_state: "up".into(),
        disk_used_pct: Some(38),
        disk_avail_bytes: Some(31_000_000_000),
        backup_age_secs: Some(2 * 3600),
        copies_away: "up_to_date".into(),
        ..Default::default()
    }
}

/// The page of somebody of this `role` on such a server: warnings go to a phone, nobody has reported anything, it
/// is said who runs it, and the month's traffic lasts.
fn on_a_good_day(role: &str, size: Vec2) -> Shown {
    let mut p = as_a(role, size);
    p.state.servers.server_settings_overview.stats = Some(well());
    p.state.chat.reports.answered = true;
    let c = &mut p.state.servers.admin_console;
    c.alerts = Some(json!({ "channels": [{ "index": 0, "enabled": true }] }));
    c.traffic = Some(json!({ "used_gb": 1500.0, "percent": 50, "lasts": "month", "rules": { "allowance_gb": 3000 } }));
    let operator = ServerOperator { responsible: "Robin".into(), contact: "robin@example.org".into(), ..Default::default() };
    c.operator.view = Some(Ok(Served { operator, ..Default::default() }));
    p
}

/// The ids of what needs somebody of this `role`, in the page's order.
fn needed(p: &Shown, role: &str) -> Vec<&'static str> {
    needs(&known(&p.state, role)).iter().map(|n| n.id).collect()
}

fn topic_name(id: &str) -> &'static str {
    t_dyn(&format!("server_settings.topics.{id}.name"))
}

/// IT OPENS HERE, AND SAYS IN WORDS HOW THE SERVER DOES: each number with what it counts, and that nothing needs
/// anybody. A member has no such page: theirs opens at themselves.
/// Seen red 2026-12-25 with the sentence for a bad day.
#[test]
fn a_good_day_is_said_in_words() {
    let mut p = on_a_good_day("admin", DESKTOP);
    let out = p.settled();
    for words in [
        t("server_settings.overview.well").to_string(),
        "1".into(),
        tn("server_settings.overview.people", 1, &[]),
        tn("server_settings.overview.members", 60, &[]),
        t("server_settings.overview.reports_none").into(),
        "38%".into(),
        tf("server_settings.overview.disk_free", &[("free", &"31 GB")]),
        "1.5 TB".into(),
        tf("server_settings.overview.traffic_of", &[("all", &"3 TB")]),
        widgets::keep_time::words(120),
        t("server_settings.overview.backup_two").into(),
        t("server_settings.overview.nothing").into(),
    ] {
        assert!(exact(&out, &words), "{words:?} is said: {:?}", said(&out));
    }
    let out = as_a("member", DESKTOP).settled();
    assert!(!exact(&out, topic_name("overview")) && exact(&out, t("chat.disconnect_server")), "a member's opens at You: {:?}", said(&out));
}

/// WHAT NEEDS SOMEBODY, what matters most first, and only to who can do something about it; and what the server has
/// not said is neither a trouble nor a number.
/// Seen red 2026-12-25 with the least pressing first.
#[test]
fn what_needs_somebody_is_said_by_what_matters_most() {
    let mut p = on_a_good_day("owner", DESKTOP);
    assert_eq!(needed(&p, "owner"), [""; 0]);

    let bad = RelayAdminStats { watchdog_state: "suspect".into(), disk_used_pct: Some(96), backup_age_secs: Some(3 * 86_400), copies_away: "failing".into(), ..well() };
    p.state.servers.server_settings_overview.stats = Some(bad);
    p.state.chat.reports.list = vec![Default::default()];
    let c = &mut p.state.servers.admin_console;
    c.alerts = Some(json!({ "channels": [{ "index": 0, "enabled": false }] }));
    c.traffic = Some(json!({ "used_gb": 2800.0, "percent": 93, "lasts": "until", "until": "2026-12-28", "rules": { "allowance_gb": 3000 } }));
    c.operator.view = Some(Ok(Served::default()));
    p.state.chat.chat_channels[1].pinned_text = "Welcome.".into();
    let all = ["down", "backup_stopped", "disk", "reports", "backup_old", "traffic", "operator", "warnings", "pin"];
    assert_eq!(needed(&p, "owner"), all);
    assert_eq!(needed(&p, "admin"), all.into_iter().filter(|n| *n != "operator").collect::<Vec<_>>(), "only the owner can say who runs it");
    assert_eq!(needed(&p, "mod"), ["reports"], "a moderator has the reports");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.overview.wrong")), "{:?}", said(&out));
    assert!(exact(&out, &tf("server_settings.overview.needs.disk.what", &[("percent", &96)])), "{:?}", said(&out));

    let stats = |p: &mut Shown, s: RelayAdminStats| p.state.servers.server_settings_overview.stats = Some(s);
    p = on_a_good_day("admin", DESKTOP);
    stats(&mut p, RelayAdminStats { backup_age_secs: None, copies_away: "off".into(), ..well() });
    assert_eq!(needed(&p, "admin"), ["backup_none"]);
    stats(&mut p, RelayAdminStats { copies_away: "off".into(), ..well() });
    assert_eq!(needed(&p, "admin"), ["backup_here"]);

    p = as_a("admin", DESKTOP);
    assert_eq!(needed(&p, "admin"), [""; 0]);
    let out = p.settled();
    assert!(!exact(&out, t("server_settings.overview.well")), "an app that has heard nothing does not say all is well: {:?}", said(&out));
    assert!(!said(&out).iter().any(|w| w.contains('%')), "nor a number: {:?}", said(&out));
}

/// EVERY JOB LEADS SOMEWHERE THE PERSON SEES: its topic, and in it a part that names the setting.
/// Seen red 2026-12-25 with a job leading to a topic of an admin's.
#[test]
fn every_job_leads_to_a_place_its_person_sees() {
    let file = super::super::topics::read();
    assert!(!file.jobs.is_empty());
    for job in &file.jobs {
        let role = match job.who {
            Who::Everybody => "member",
            Who::Moderator => "mod",
            Who::Admin => "admin",
            Who::Owner => "owner",
        };
        let seen = file.seen_by(role);
        let topic = seen.iter().flat_map(|(_, topics)| topics).find(|t| t.id == job.topic).unwrap_or_else(|| panic!("{}: a {role} sees {}", job.id, job.topic));
        if job.at().is_some() {
            assert!(topic.parts_for(role).any(|p| p.id == job.part && p.settings.contains(&job.setting)), "{}: {} shows {}", job.id, job.part, job.setting);
        }
        assert!(icons::named(&job.icon).is_some(), "{}: its picture", job.id);
    }
}

/// THE FIVE JOBS (the Orchestrator, for the operator's "Just gotta make it tech illiterate friendly is the main
/// thing"): somebody who has never run a server finds each from the first page in at most three presses, by words
/// that need no explaining. The fifth, to hold a home for somebody, comes with the Homes part's own change.
/// Seen red 2026-12-25 with "Do something about somebody" leading elsewhere.
#[test]
fn the_five_jobs_take_three_presses_at_most() {
    let job = |id: &str| t_dyn(&format!("server_settings.overview.jobs.{id}.name"));
    // To see whether all is well: none.
    let out = on_a_good_day("admin", DESKTOP).settled();
    assert!(exact(&out, t("server_settings.overview.well")));

    // Change a channel's text: the job, the channel, its text's box.
    let mut p = on_a_good_day("admin", TALL);
    p.press(job("channel"));
    p.press("# garden");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.channels.pinned")), "its text can be typed: {:?}", said(&out));
    assert_eq!(p.state.servers.server_settings_channels.chosen, "garden");

    // Mute somebody: the job, their name, the switch that says they can write.
    let mut p = on_a_good_day("mod", TALL);
    p.state.chat.chat_users.push(crate::gui::ChatUser { name: "Ann".into(), public_key: "a1".into(), role: "member".into(), status: "online".into() });
    p.press(job("somebody"));
    p.press("Ann");
    let out = p.settled();
    assert!(exact(&out, t("server_settings.members.write")) && exact(&out, t("server_settings.members.write_on")), "{:?}", said(&out));

    // Make a backup: the job, the button, which it brought into sight.
    let mut p = on_a_good_day("admin", DESKTOP);
    p.press(job("backup"));
    let out = p.settled();
    let button = at(&out, t("server_settings.page.backup_now")).unwrap_or_else(|| panic!("{:?}", said(&out)));
    assert!(button.bottom() < DESKTOP.y, "in sight: {button:?}");
}

/// A PRESS ON WHAT NEEDS SOMEBODY OPENS THE PLACE, at the channel it is about; a press on a number opens what it
/// counts.
/// Seen red 2026-12-25 with the tile for files leading to Health.
#[test]
fn a_press_opens_the_place() {
    let mut p = on_a_good_day("admin", DESKTOP);
    p.state.chat.chat_channels[0].pinned_text = "Welcome.".into();
    p.press(t("server_settings.overview.needs.pin.go"));
    assert_eq!((p.topic(), p.state.servers.server_settings_channels.chosen.as_str()), ("channels", "global"));

    let mut p = on_a_good_day("admin", DESKTOP);
    p.press(t("server_settings.overview.disk"));
    assert_eq!(p.topic(), "keep");
}

/// ON A PHONE nothing stands past the window's edge, and the button of what needs somebody is under its words.
/// Seen red 2026-12-25 with two columns at every width.
#[test]
fn a_phone_has_all_of_it_in_its_width() {
    let mut p = on_a_good_day("admin", PHONE);
    p.state.chat.chat_channels[0].pinned_text = "Welcome.".into();
    let out = p.settled();
    let what = tf("server_settings.overview.needs.pin.what", &[("name", &"global")]);
    let place = |words: &str| at(&out, words).unwrap_or_else(|| panic!("{words:?} is drawn: {:?}", said(&out)));
    for words in [t("server_settings.overview.well"), &what, t("server_settings.overview.needs.pin.go"), t("server_settings.overview.jobs.reports.more"), t("server_settings.overview.backup_two")] {
        let r = place(words);
        assert!(r.left() >= 0.0 && r.right() <= PHONE.x, "{words:?} at {r:?}");
    }
    assert!(place(t("server_settings.overview.needs.pin.go")).top() > place(&what).bottom());
}

/// An amount of data and a time gone by, in round words.
/// Seen red 2026-12-25 with minutes only up to thirty.
#[test]
fn round_words() {
    assert_eq!((data_words(820.4), data_words(1_536.0)), ("820 GB".into(), "1.5 TB".into()));
    let said: Vec<String> = [20, 40 * 60, 3 * 3600 + 59 * 60, 26 * 3600, 3 * 86_400 + 7_000].map(age_words).into();
    assert_eq!(said, [1, 40, 180, 26 * 60, 3 * 1440].map(widgets::keep_time::words));
}
