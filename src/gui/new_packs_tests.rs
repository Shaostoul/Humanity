//! New packs by themselves, over parts that stand in for the app's own (nothing is fetched).

use super::*;

/// The app's parts as a test has them: what is published, what is here, and what the test makes of a press.
#[derive(Default)]
struct Stand {
    lacking: Vec<Pack>,
    download: Option<(What, Now)>,
    pressed: Vec<(What, bool)>,
    /// Every Download button this module pressed, and whether for a person's request.
    presses: Vec<(What, bool)>,
    stops: Vec<What>,
    removed_before: bool,
}

impl Parts for Stand {
    fn missing(&self) -> Vec<Pack> {
        self.lacking.clone()
    }
    fn downloads(&self) -> Vec<(What, Now)> {
        self.download.iter().cloned().collect()
    }
    fn pressed(&self) -> Vec<(What, bool)> {
        self.pressed.clone()
    }
    fn press(&mut self, what: &What, asked: bool) {
        self.presses.push((what.clone(), asked));
        self.download = Some((what.clone(), Now::Running(0, 1)));
    }
    fn stop(&mut self, what: &What) {
        self.stops.push(what.clone());
        self.download = Some((what.clone(), Now::Failed(End::Later)));
    }
    fn removed_before(&self, _: &What) -> bool {
        self.removed_before
    }
}

impl Stand {
    /// The one under way is in.
    fn arrives(&mut self) {
        let (what, _) = self.download.take().expect("one is under way");
        self.lacking.retain(|p| p.what != what);
    }
}

const GB: u64 = 1024 * 1024 * 1024;

fn pack(what: What, bytes: u64) -> Pack {
    Pack { name: what.key(), what, bytes }
}

fn three() -> Vec<Pack> {
    vec![pack(What::Glow, 100), pack(What::Instruments("kits".into()), 4), pack(What::Clothes("2k".into()), 250)]
}

fn on() -> Choice {
    Choice { on: true, ..Default::default() }
}

const HOME: Look = Look { metered: Some(false), free: Some(500 * GB) };

/// One frame at `at` seconds.
fn frame(s: &mut NewPacks, choice: &mut Choice, parts: &mut Stand, look: Look, t0: Instant, at: f64) -> bool {
    step(s, choice, parts, &mut || Some(look), t0 + Duration::from_secs_f64(at))
}

/// Off, and off for everybody until they turn it on, nothing is fetched and nothing is even asked of the
/// connection.
///
/// Seen red 2026-12-23 with the switch not looked at: "nobody asked for anything".
#[test]
fn nothing_comes_until_somebody_turns_it_on() {
    let (mut s, mut parts) = (NewPacks::default(), Stand { lacking: three(), ..Default::default() });
    assert!(!crate::config::AppConfig::default().new_packs);
    let mut off = Choice::default();
    for i in 0..50 {
        step(&mut s, &mut off, &mut parts, &mut || panic!("nobody asked for anything"), Instant::now() + Duration::from_secs(i * 60));
    }
    assert!(parts.presses.is_empty());
}

/// On, each comes after the other and the smallest first, and none while a download runs that somebody else
/// started.
///
/// Seen red 2026-12-23 with other downloads not looked at: "somebody's own download is under way".
#[test]
fn they_come_one_at_a_time_the_smallest_first() {
    let (t0, mut s, mut choice) = (Instant::now(), NewPacks::default(), on());
    let mut parts = Stand { lacking: three(), download: Some((What::Stars, Now::Running(1, 2))), ..Default::default() };
    let mut at = 0.0;
    for _ in 0..20 {
        frame(&mut s, &mut choice, &mut parts, HOME, t0, at);
        at += 30.0;
    }
    assert!(parts.presses.is_empty(), "somebody's own download is under way");
    parts.download = None;
    while !parts.lacking.is_empty() {
        let before = parts.presses.len();
        for _ in 0..5 {
            frame(&mut s, &mut choice, &mut parts, HOME, t0, at);
            at += 30.0;
        }
        assert_eq!(parts.presses.len(), before + 1, "one, and no second beside it");
        parts.arrives();
        assert!(at < 3600.0);
    }
    let order: Vec<String> = parts.presses.iter().map(|(w, _)| w.key()).collect();
    assert_eq!(order, ["instruments:kits", "glow", "clothes:2k"]);
    frame(&mut s, &mut choice, &mut parts, HOME, t0, at);
    assert_eq!(s.ended.values().filter(|e| **e == End::Here).count(), 3);
}

/// A connection paid by the amount is never used by itself, and a disk is never filled past the room the
/// rules keep, for the archive and what is unpacked from it.
///
/// Seen red 2026-12-23 with the connection's answer the wrong way round: fetched (None, 1).
#[test]
fn a_paid_connection_and_a_full_disk_are_left_alone() {
    let (t0, mut s, mut choice) = (Instant::now(), NewPacks::default(), on());
    let mut parts = Stand { lacking: vec![pack(What::Glow, GB)], ..Default::default() };
    frame(&mut s, &mut choice, &mut parts, Look { metered: Some(true), ..HOME }, t0, 0.0);
    assert_eq!((s.waits, parts.presses.len()), (Some(Waits::Metered), 0));
    let keep = keep_free_bytes();
    assert!(keep >= GB);
    frame(&mut s, &mut choice, &mut parts, Look { free: Some(keep + 2 * GB - 1), ..HOME }, t0, 60.0);
    assert_eq!((s.waits, parts.presses.len()), (Some(Waits::Disk), 0));
    frame(&mut s, &mut choice, &mut parts, Look { free: Some(keep + 2 * GB), ..HOME }, t0, 120.0);
    assert_eq!((s.waits, parts.presses.len()), (None, 1));
    // A system that cannot say is not held up (the page says that it cannot).
    assert_eq!(may(GB, Look { metered: None, free: None }, false, keep), Ok(()));
}

/// A DOWNLOAD UNDER WAY IS STOPPED WHEN THE CONNECTION BECOMES ONE THAT IS PAID BY THE AMOUNT, or when the switch is
/// turned off, and goes on from what arrived once it may again. One that a person asked for is left alone.
///
/// Seen red 2026-12-23 with the download not told to stop: no stop, and begun again and again.
#[test]
fn one_under_way_stops_on_a_paid_connection() {
    let (t0, mut s, mut choice) = (Instant::now(), NewPacks::default(), on());
    let paid = Look { metered: Some(true), ..HOME };
    let mut parts = Stand { lacking: vec![pack(What::Stars, 100)], ..Default::default() };
    for at in 0..300 {
        frame(&mut s, &mut choice, &mut parts, HOME, t0, f64::from(at));
    }
    assert_eq!((parts.presses.len(), parts.stops.len()), (1, 0), "at home it runs on");
    for at in 300..900 {
        frame(&mut s, &mut choice, &mut parts, paid, t0, f64::from(at));
    }
    assert_eq!((parts.presses.len(), parts.stops.len(), s.waits), (1, 1, Some(Waits::Metered)), "stopped once, and not begun again");
    frame(&mut s, &mut choice, &mut parts, HOME, t0, 960.0);
    assert_eq!((parts.presses.len(), s.waits), (2, None), "and at home again it goes on at once, not held off as a broken one");
    choice.on = false;
    frame(&mut s, &mut choice, &mut parts, HOME, t0, 961.0);
    assert_eq!((parts.stops.len(), s.waits), (2, None), "the switch turned off stops it too");
    for at in 962..1200 {
        frame(&mut s, &mut choice, &mut parts, HOME, t0, f64::from(at));
    }
    assert_eq!(parts.presses.len(), 2);

    let (mut s, mut parts) = (NewPacks::default(), Stand { lacking: vec![pack(What::Stars, 100)], ..Default::default() });
    s.ask_for(&parts.lacking.clone());
    for at in 0..300 {
        frame(&mut s, &mut choice, &mut parts, paid, t0, f64::from(at));
    }
    assert_eq!((parts.presses.len(), parts.stops.len()), (1, 0), "a person said yes to its size");
}

/// ONE THAT HAS ARRIVED IS SAID TO BE HERE, seen through the app's own parts: between its last byte and the moment its
/// part has taken note, it is still under way, not one that never came.
///
/// Seen red 2026-12-23 with a finished download counted as none: ended, "the sky has not taken note yet".
#[test]
fn one_that_arrived_is_not_called_missing() {
    /// The app's own parts, but for the buttons, which other tests press.
    struct Real(GuiState);
    impl Parts for Real {
        fn missing(&self) -> Vec<Pack> {
            missing(&self.0)
        }
        fn downloads(&self) -> Vec<(What, Now)> {
            downloads(&self.0)
        }
        fn pressed(&self) -> Vec<(What, bool)> {
            Vec::new()
        }
        fn press(&mut self, _: &What, _: bool) {}
        fn stop(&mut self, _: &What) {}
        fn removed_before(&self, _: &What) -> bool {
            false
        }
    }
    let (t0, mut s, mut off) = (Instant::now(), NewPacks::default(), Choice::default());
    let mut app = Real(GuiState::default());
    let stars = missing(&app.0).into_iter().find(|p| p.what == What::Stars).expect("the stars are not here");
    s.ask_for([&stars]);
    s.running = Some((What::Stars, stars.name.clone()));
    app.0.world.star_catalog_dl = Some((StarCatalogTier::Ultra, std::sync::Arc::new(std::sync::Mutex::new((9, 9, SkyDownload::Done)))));
    step(&mut s, &mut off, &mut app, &mut || None, t0);
    assert_eq!((s.arriving(), s.ended.len()), (Some(stars.name.as_str()), 0), "the sky has not taken note yet");
    app.0.world.star_catalog_dl = None;
    app.0.world.star_catalog_installed[StarCatalogTier::Ultra.index()] = Some(9);
    step(&mut s, &mut off, &mut app, &mut || None, t0);
    assert_eq!((s.arriving(), s.ended.get(&stars.name)), (None, Some(&End::Here)));
    assert!(!s.is_asked(&stars));
}

/// The button brings what it named, once, with the switch off, on any connection.
///
/// Seen red 2026-12-23 with the connection's answer the wrong way round: nothing was fetched.
#[test]
fn the_button_brings_what_it_named_and_nothing_after() {
    let (t0, mut s, mut choice) = (Instant::now(), NewPacks::default(), Choice::default());
    let mut parts = Stand { lacking: three(), ..Default::default() };
    s.ask_for(parts.lacking.iter().filter(|p| p.what == What::Glow));
    let paid = Look { metered: Some(true), ..HOME };
    for i in 0..4 {
        frame(&mut s, &mut choice, &mut parts, paid, t0, f64::from(i));
    }
    assert_eq!(parts.presses, [(What::Glow, true)]);
    parts.arrives();
    for i in 1..20 {
        frame(&mut s, &mut choice, &mut parts, paid, t0, f64::from(i) * 60.0);
    }
    assert_eq!(parts.presses.len(), 1, "the others were not asked for");
}

/// What a person removes stays away, also with the switch on, until they download it themselves; so do maps
/// removed before there was a switch.
///
/// Seen red 2026-12-23 with what was removed not looked at: fetched again.
#[test]
fn what_was_removed_stays_away() {
    let (t0, mut s, mut choice) = (Instant::now(), NewPacks::default(), on());
    let mut parts = Stand { lacking: vec![pack(What::Glow, 100)], pressed: vec![(What::Glow, true)], ..Default::default() };
    assert!(frame(&mut s, &mut choice, &mut parts, HOME, t0, 0.0), "it is saved");
    parts.pressed.clear();
    for i in 1..20 {
        frame(&mut s, &mut choice, &mut parts, HOME, t0, f64::from(i) * 60.0);
    }
    assert!(parts.presses.is_empty() && choice.left_out.contains("glow"));
    // They press its own Download, and a newer one comes by itself again.
    parts.pressed = vec![(What::Glow, false)];
    assert!(frame(&mut s, &mut choice, &mut parts, HOME, t0, 2000.0));
    assert!(choice.left_out.is_empty() && parts.presses.is_empty(), "their own press is theirs, and nothing is pressed over it");

    let mut maps = Stand { lacking: vec![pack(What::Maps, 100)], removed_before: true, ..Default::default() };
    let mut s = NewPacks::default();
    assert!(frame(&mut s, &mut choice, &mut maps, HOME, t0, 0.0));
    frame(&mut s, &mut choice, &mut maps, HOME, t0, 60.0);
    assert!(maps.presses.is_empty() && choice.left_out.contains("maps"));
}

/// One that breaks off is tried again after a while, each time a longer one, and lets the others through, but not for
/// ever; one that arrived as something else than was published, or that the disk did not take, is not fetched again in
/// this run.
///
/// Seen red 2026-12-23 with nothing held for the rest of a run: 28 tries for 10.
#[test]
fn a_broken_one_waits_and_a_wrong_one_is_not_fetched_again() {
    let (t0, mut s, mut choice) = (Instant::now(), NewPacks::default(), on());
    let mut parts = Stand { lacking: vec![pack(What::Glow, 100)], ..Default::default() };
    let mut tries = Vec::new();
    for at in 0..(12 * 3600) {
        let before = parts.presses.len();
        frame(&mut s, &mut choice, &mut parts, HOME, t0, f64::from(at));
        if parts.presses.len() > before {
            tries.push(at);
            parts.download = Some((What::Glow, Now::Failed(End::Later)));
        }
    }
    let waits: Vec<i32> = tries.windows(2).map(|w| w[1] - w[0]).collect();
    assert!(waits.len() >= 6 && waits.windows(2).all(|w| w[1] + 25 >= w[0]), "{waits:?}");
    assert!(waits[0] < 120 && waits.iter().all(|w| *w <= 3700) && waits.iter().any(|w| *w > 3000), "{waits:?}");
    assert_eq!(s.ended.get("glow"), Some(&End::Later));
    assert_eq!(tries.len(), rules().most_tries as usize);

    for how in [End::Refused, End::NotWritten] {
        let mut s = NewPacks::default();
        let mut parts = Stand { lacking: vec![pack(What::Glow, 100), pack(What::Stars, 200)], ..Default::default() };
        for at in 0..3600 {
            let before = parts.presses.len();
            frame(&mut s, &mut choice, &mut parts, HOME, t0, f64::from(at));
            if parts.presses.len() > before {
                parts.download = parts.download.take().map(|(w, _)| (w, Now::Failed(how)));
            }
        }
        assert_eq!(parts.presses, [(What::Glow, false), (What::Stars, false)], "each once, and the second was not held up by the first");
        assert_eq!(s.ended.get("glow"), Some(&how));
    }
}

/// The switch and what was removed are saved, and read back.
///
/// Seen red 2026-12-23 with the switch left out of the saved settings: false for true.
#[test]
fn the_switch_is_saved() {
    let mut state = GuiState::default();
    state.prefs.settings.new_packs = Choice { on: true, left_out: ["glow".to_string()].into() };
    let saved = crate::config::settings_now(&state).expect("the settings");
    assert_eq!((saved["new_packs"].clone(), saved["new_packs_left_out"].clone()), (true.into(), serde_json::json!(["glow"])));
    let mut again = GuiState::default();
    assert!(crate::config::change_settings(&mut again, &serde_json::json!({ "new_packs": true, "new_packs_left_out": ["glow"] })));
    assert_eq!(again.prefs.settings.new_packs, state.prefs.settings.new_packs);
}
