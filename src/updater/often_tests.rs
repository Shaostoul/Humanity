//! "How often" (2026-11-29; src/updater/choices.rs, data/updater/check_every.json): how often the app
//! looks for a new version is a choice kept as data, each with its words; the hold on a bad release is
//! read every hour whatever is chosen.

use super::*;

fn repo_file(rel: &str) -> String {
    std::fs::read_to_string(std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

/// THE CHOICES ARE DATA, EACH WITH ITS WORDS AND HINT: data/updater/check_every.json parses, its
/// default is one of its choices, every choice's words and hint are in data/i18n/en.json, and it offers
/// every hour (the default before the setting) and only when the app starts.
#[test]
fn how_often_choices_are_data_with_their_words() {
    let file = choices::parse_check_every(&repo_file("data/updater/check_every.json")).expect("check_every.json parses");
    assert_eq!(file.default, "hourly", "the default must stay every hour, as before the setting");
    let en: serde_json::Value = serde_json::from_str(&repo_file("data/i18n/en.json")).unwrap();
    let has = |key: &str| key.split('.').try_fold(&en, |v, part| v.get(part)).is_some_and(|v| v.is_string());
    for c in &file.choices {
        assert!(has(&c.words) && has(&c.hint), "{}: its words {} or hint {} is not in en.json", c.id, c.words, c.hint);
    }
    assert!(file.choices.iter().any(|c| c.id == "hourly" && c.seconds == 3600));
    assert!(file.choices.iter().any(|c| c.seconds == 0), "no choice looks only at start");
    assert!(choices::parse_check_every(r#"{"default":"x","choices":[{"id":"a","seconds":1,"words":"w","hint":"h"}]}"#).is_err(), "a default that is not a choice must be refused");
}

/// EACH CHOICE SETS HOW OFTEN THE APP LOOKS: once a day is a day between looks, only at start is none
/// (the start's check still runs and nothing runs on the interval), and an id the file does not list
/// (a config from another build) looks as often as the default, every hour, and is kept.
///
/// Seen red 2026-11-29 with set_check_every keeping the default whatever was chosen: "once a day
/// looks every Some(3600s)".
#[test]
fn each_choice_sets_how_often_the_app_looks() {
    let mut u = Updater::new("0.1578.0");
    u.feed = || Ok(Vec::new());
    u.set_check_every("daily");
    assert_eq!(u.check_interval, Some(std::time::Duration::from_secs(86_400)), "once a day looks every {:?}", u.check_interval);
    assert_eq!(u.check_every, "daily");
    u.set_check_every("at_start");
    assert_eq!(u.check_interval, None, "only at start must look on no interval");
    u.poll();
    assert_eq!(u.state, UpdateState::Idle, "only at start looked on an interval: {:?}", u.state);
    u.check_at_start();
    assert_eq!(u.state, UpdateState::Checking, "only at start did not look at start");
    let mut u = Updater::new("0.1578.0");
    u.set_check_every("every_fortnight_from_another_build");
    assert_eq!((u.check_every.as_str(), u.check_interval), ("every_fortnight_from_another_build", Some(std::time::Duration::from_secs(3600))), "kept, and looking as often as the default");
}

static FEED_ASKED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn recording_feed() -> Result<Vec<ReleaseInfo>, String> {
    FEED_ASKED.store(true, std::sync::atomic::Ordering::SeqCst);
    Ok(Vec::new())
}

/// THE HOLD IS READ EVERY HOUR WHATEVER "HOW OFTEN" SAYS: with the app looking only at start, a
/// version waiting still has its hold read on the hour (here an hour of nothing), so a hold published
/// meanwhile is obeyed before the install.
///
/// Seen red 2026-11-29 with the hold read on the check's interval: "with How often at Only when it
/// starts, the hold was never read again".
#[test]
fn the_hold_is_read_every_hour_whatever_how_often_says() {
    let mut u = Updater::new("0.1578.0");
    u.target = UpdateTarget::Phone;
    u.feed = recording_feed;
    u.set_check_every("at_start");
    u.hold_read_every = std::time::Duration::ZERO;
    u.state = UpdateState::Ready { version: "v0.1599.9".into() };
    u.poll();
    let until = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while !FEED_ASKED.load(std::sync::atomic::Ordering::SeqCst) && std::time::Instant::now() < until {
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    assert!(FEED_ASKED.load(std::sync::atomic::Ordering::SeqCst), "with How often at Only when it starts, the hold was never read again");
}

/// "HOW OFTEN" IS KEPT ACROSS A RESTART, EVERY HOUR BY DEFAULT: a fresh install and a config from
/// before the setting look every hour, a choice is kept, and so is an id the file no longer lists.
///
/// Seen red 2026-11-29 with the choice left out of config.json: "How often came back as hourly after
/// a restart".
#[test]
fn how_often_is_kept_and_hourly_by_default() {
    assert_eq!(Updater::new("0.1578.0").check_every, "hourly");
    let mut state = crate::gui::GuiState::default();
    state.updates.updater.set_check_every("weekly");
    let json = serde_json::to_string(&crate::config::AppConfig::from_gui_state(&state)).expect("serialize the config");
    let reloaded: crate::config::AppConfig = serde_json::from_str(&json).expect("read it back");
    let mut fresh = crate::gui::GuiState::default();
    reloaded.apply_to_gui_state(&mut fresh);
    assert_eq!(fresh.updates.updater.check_every, "weekly", "How often came back as {} after a restart", fresh.updates.updater.check_every);
    assert_eq!(fresh.updates.updater.check_interval, Some(std::time::Duration::from_secs(604_800)));
    let old: crate::config::AppConfig = serde_json::from_str("{}").expect("a config from before the setting parses");
    assert_eq!(old.update_check_every, "hourly");
    let mut gone: crate::config::AppConfig = serde_json::from_str("{}").unwrap();
    gone.update_check_every = "every_fortnight".into();
    let mut s = crate::gui::GuiState::default();
    gone.apply_to_gui_state(&mut s);
    assert_eq!(s.updates.updater.check_every, "every_fortnight", "a choice this version does not list is kept");
}

/// HOW OFTEN HAS A FLOOR (2026-11-29, the critic's third look: a check_every.json edited to one second
/// asked GitHub's list every second): a choice under an hour is refused, the file falling back to its
/// built-in copy; 0 (only at start) and an hour are taken.
///
/// Seen red 2026-11-29 with no floor: "a choice of 1 second was taken".
#[test]
fn how_often_has_a_floor_of_an_hour() {
    let file = |seconds: u64| format!(r#"{{"default":"a","choices":[{{"id":"a","seconds":{seconds},"words":"w","hint":"h"}}]}}"#);
    assert!(choices::parse_check_every(&file(1)).is_err(), "a choice of 1 second was taken");
    assert!(choices::parse_check_every(&file(choices::MIN_CHECK_SECONDS - 1)).is_err(), "a choice just under an hour was taken");
    assert!(choices::parse_check_every(&file(0)).is_ok() && choices::parse_check_every(&file(choices::MIN_CHECK_SECONDS)).is_ok());
}

/// HOW MUCH THE INSTALL NEVER HAD COMES WITH AN UPDATE IS DATA (the operator, 2026-11-29): data/updater/
/// large_download.json parses, with a limit above zero; a file without one is refused (the built-in copy
/// then).
///
/// Seen red 2026-11-29 with the file's limit missing: "large_download.json does not parse".
#[test]
fn how_much_comes_with_an_update_is_data() {
    let file = choices::parse_large_download(&repo_file("data/updater/large_download.json")).expect("large_download.json does not parse");
    assert!(file.with_an_update_bytes > 0, "a limit of nothing leaves every file out of the update");
    assert!(choices::parse_large_download(r#"{"_about":"no limit"}"#).is_err(), "a file with no limit was taken");
}
