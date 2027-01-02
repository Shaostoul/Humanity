//! The update line (gui/bottom_strip/update_offer.rs, 2026-11-27): drawn for real under a headless
//! context, it takes room at the bottom of a page when there is a new version to offer and none
//! otherwise; Not now hides that offer; and its words are the ones Settings > Updates shows.

use super::*;
use crate::gui::bottom_strip::draw_for_version;
use crate::gui::GuiPage;

/// A 1.0 version, so the unfinished-software warning takes no room and the line is measured alone.
const FINISHED: &str = "1.0.0";

/// Where the page's room ends after the bottom strip drew, with the updater as `set` leaves it.
fn page_ends_at(set: impl Fn(&mut GuiState)) -> f32 {
    let theme = crate::gui::theme::load_theme();
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(412.0, 900.0));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.shell.active_page = GuiPage::Humanity;
    set(&mut state);
    let mut bottom = 0.0;
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let _ = ctx.run_pass(input, |ctx| {
            draw_for_version(ctx, &theme, &mut state, FINISHED);
            bottom = ctx.root_ui(|r| r.available_rect_before_wrap()).bottom();
        });
    }
    bottom
}

fn offer(state: &mut GuiState) {
    state.updates.updater.state = UpdateState::Available {
        version: "v0.1580.0".into(),
        download_url: "https://example.invalid/HumanityOS-android-arm64.apk".into(),
        release_notes: String::new(),
        asset_size: 91_234_567,
    };
}

/// THE LINE OFFERS A NEW VERSION ON THE PAGE, measured where the page's room ends (a phone's width):
/// an offer takes a line or two at the bottom; nothing to offer, a failed check, or an offer the
/// person said Not now to takes none; a download they started shows again.
///
/// Seen red 2026-11-27 with bottom_strip::draw_at not drawing the line: "an offer took no room on
/// the page: it ends at 900".
#[test]
fn the_line_takes_room_only_when_there_is_something_to_offer() {
    let screen_bottom = 900.0;
    let with_offer = page_ends_at(offer);
    assert!(with_offer < screen_bottom - 20.0, "an offer took no room on the page: it ends at {with_offer}");
    assert!(with_offer > screen_bottom - 200.0, "the line is taller than a few lines: the page ends at {with_offer}");
    assert_eq!(page_ends_at(|_| {}), screen_bottom, "the line drew with nothing to offer");
    assert_eq!(page_ends_at(|s| s.updates.updater.state = UpdateState::UpToDate), screen_bottom, "the line drew for an up-to-date app");
    assert_eq!(page_ends_at(|s| s.updates.updater.state = UpdateState::Error("offline".into())), screen_bottom, "a failed check showed on the page");
    let hidden = page_ends_at(|s| {
        offer(s);
        s.updates.updater.hide_offer();
    });
    assert_eq!(hidden, screen_bottom, "Not now did not hide the offer");
    let downloading = page_ends_at(|s| {
        offer(s);
        s.updates.updater.hide_offer();
        s.updates.updater.state = UpdateState::Downloading { version: "v0.1580.0".into(), progress: 0.4 };
    });
    assert!(downloading < screen_bottom - 20.0, "a download the person started did not show: the page ends at {downloading}");
}

/// How much of the visible screen the bottom strip takes on the operator's phone turned sideways
/// (915 x 412 points, the phone's touch sizes on, Android's bars taken off as the frame loop takes
/// them: gui/visible_area.rs, as gui/phone_path_tests.rs models it), with the updater as `set`
/// leaves it; `typing`: a text box on the page has the keyboard, which then covers the bottom 190
/// points too (867 x 198 left).
fn phone_sideways_strip(set: impl Fn(&mut GuiState), typing: bool) -> f32 {
    use crate::gui::visible_area::{self, Covered};
    let theme = crate::gui::theme::load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    theme.touch_style(&ctx);
    let mut state = GuiState::default();
    state.shell.active_page = GuiPage::Humanity;
    set(&mut state);
    let covered = Covered { left: 0.0, top: 24.0, right: 48.0, bottom: if typing { 190.0 } else { 0.0 } };
    let a_box = egui::Id::unique("a bug report's description");
    if typing {
        ctx.memory_mut(|m| m.request_focus(a_box));
    }
    let mut text = String::from("It crashed when");
    let mut taken = 0.0;
    for _ in 0..3 {
        let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(915.0, 412.0))), ..Default::default() };
        visible_area::apply(&ctx, &mut input, covered);
        let _ = ctx.run_pass(input, |ctx| {
            draw_for_version(ctx, &theme, &mut state, FINISHED);
            taken = ctx.content_rect().bottom() - ctx.root_ui(|r| r.available_rect_before_wrap()).bottom();
            ctx.root_ui(|root| egui::CentralPanel::default().show(root, |ui| {
                ui.add(egui::TextEdit::multiline(&mut text).id(a_box));
            }));
        });
    }
    assert_eq!(ctx.egui_wants_keyboard_input(), typing, "the box's focus is not what the test set up");
    taken
}

/// ON A PHONE THE LINE STEPS ASIDE WHILE A TEXT BOX IS TYPED IN, in every step of it, as the
/// unfinished-software warning does (and the folded chat footer did; 2026-11-28, the phone tester path's
/// finding and the batch critic's): a tester typing a bug report sideways, with an update downloaded
/// and not installed, lost a line or two of the 198 points the keyboard leaves. With the keyboard
/// down it takes its room again.
///
/// Seen red 2026-11-28 with bottom_strip::draw_at not passing the typing to the line: "typing on a
/// phone, the line of an offer still takes 52 points of the 198 left".
#[test]
fn on_a_phone_the_line_steps_aside_while_a_box_is_typed_in() {
    let steps: [(&str, fn(&mut GuiState)); 4] = [
        ("an offer", offer),
        ("a download under way", |s: &mut GuiState| s.updates.updater.state = UpdateState::Downloading { version: "v0.1580.0".into(), progress: 0.4 }),
        ("a version waiting for Install", |s: &mut GuiState| {
            s.updates.updater.target = UpdateTarget::Phone;
            s.updates.updater.state = UpdateState::Ready { version: "v0.1580.0".into() };
        }),
        ("a stopped download", |s: &mut GuiState| {
            s.updates.updater.state = UpdateState::Failed { version: "v0.1580.0".into(), key: "app_update.failed_download", detail: "offline".into() }
        }),
    ];
    for (step, set) in steps {
        let shown = phone_sideways_strip(set, false);
        assert!(shown > 20.0, "with the keyboard down, the line of {step} takes no room: {shown}");
        let typing = phone_sideways_strip(set, true);
        assert!(typing < 0.5, "typing on a phone, the line of {step} still takes {typing:.0} points of the 198 left");
    }
}

/// NOT NOW HIDES EACH STEP OF THE LINE UNTIL THE NEXT START (2026-11-28, the batch critic's): the
/// offer as before, and now a version downloaded and waiting for Install and a stopped download too
/// (before, those stayed on every page for the whole run). A step the person did not hide shows; a
/// download under way always shows.
///
/// Seen red 2026-11-28 with Not now hiding only an offer: "Not now did not hide a version waiting
/// for Install: the page ends at 798".
#[test]
fn not_now_hides_each_step_until_the_next_start() {
    let screen_bottom = 900.0;
    let waiting = |s: &mut GuiState| {
        s.updates.updater.target = UpdateTarget::Phone;
        s.updates.updater.state = UpdateState::Ready { version: "v0.1580.0".into() };
    };
    let stopped = |s: &mut GuiState| s.updates.updater.state = UpdateState::Failed { version: "v0.1580.0".into(), key: "app_update.failed_download", detail: String::new() };
    let hidden_waiting = page_ends_at(|s| {
        waiting(s);
        s.updates.updater.hide_offer();
    });
    assert_eq!(hidden_waiting, screen_bottom, "Not now did not hide a version waiting for Install: the page ends at {hidden_waiting}");
    let hidden_stopped = page_ends_at(|s| {
        stopped(s);
        s.updates.updater.hide_offer();
    });
    assert_eq!(hidden_stopped, screen_bottom, "Not now did not hide a stopped download: the page ends at {hidden_stopped}");
    let next_step = page_ends_at(|s| {
        waiting(s);
        s.updates.updater.hide_offer();
        stopped(s);
    });
    assert!(next_step < screen_bottom - 20.0, "hiding the waiting version hid the stop that came after it: the page ends at {next_step}");
}

/// AFTER A START AN UPDATE MADE, THE LINE SAYS "Updated to" ONCE (2026-11-28): Android ends the app
/// to replace it and does not open it again, so the next start says what happened, until Close.
///
/// Seen red 2026-11-28 with offer_shown not asking about it: "the line did not say the app was
/// updated: the page ends at 900".
#[test]
fn after_an_update_the_line_says_updated_once() {
    let screen_bottom = 900.0;
    let updated = |s: &mut GuiState| s.updates.updater.updated_to = Some("0.1580.0".into());
    let shown = page_ends_at(updated);
    assert!(shown < screen_bottom - 20.0, "the line did not say the app was updated: the page ends at {shown}");
    let mut state = GuiState::default();
    updated(&mut state);
    let words = line_sentence(&state.updates.updater);
    assert!(words.contains("v0.1580.0") && !words.contains("app_update."), "the line's words: {words}");
    let closed = page_ends_at(|s| {
        updated(s);
        s.updates.updater.dismiss_updated();
    });
    assert_eq!(closed, screen_bottom, "Close did not hide the Updated line");
}

/// The line says the version and its size, and each step's sentence comes from data/i18n/en.json
/// (a missing key would show as itself).
#[test]
fn the_words_name_the_version_and_its_size() {
    let mut state = GuiState::default();
    offer(&mut state);
    let words = sentence(&state.updates.updater);
    assert!(words.contains("v0.1580.0") && words.contains("87.0 MB"), "the offer does not say the version and its size: {words}");
    assert!(!words.contains("app_update."), "a key showed instead of its words: {words}");
    for (target, st) in [
        (UpdateTarget::Phone, UpdateState::Ready { version: "v0.1580.0".into() }),
        (UpdateTarget::Desktop, UpdateState::Ready { version: "v0.1580.0".into() }),
        (UpdateTarget::Phone, UpdateState::Downloading { version: "v0.1580.0".into(), progress: 0.5 }),
        (UpdateTarget::Phone, UpdateState::Failed { version: "v0.1580.0".into(), key: "app_update.checksum_mismatch", detail: "x".into() }),
        (UpdateTarget::Desktop, UpdateState::Idle),
        (UpdateTarget::Desktop, UpdateState::Checking),
        (UpdateTarget::Desktop, UpdateState::UpToDate),
        (UpdateTarget::Desktop, UpdateState::Error("e".into())),
    ] {
        state.updates.updater.target = target;
        state.updates.updater.state = st.clone();
        let words = sentence(&state.updates.updater);
        assert!(!words.is_empty() && !words.contains("app_update."), "{target:?} {st:?} says no words of its own: {words:?}");
    }
}

/// Every text the bottom strip drew, with the updater as `set` leaves it (a desktop, a phone's width).
fn drawn(set: impl Fn(&mut GuiState)) -> String {
    let theme = crate::gui::theme::load_theme();
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(412.0, 900.0));
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    let mut state = GuiState::default();
    state.shell.active_page = GuiPage::Humanity;
    state.updates.updater.target = UpdateTarget::Desktop;
    set(&mut state);
    let mut words = String::new();
    for _ in 0..2 {
        let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
        let out = ctx.run_pass(input, |ctx| draw_for_version(ctx, &theme, &mut state, FINISHED));
        words = crate::gui::pages::apps::tests::texts(&out).into_iter().map(|(t, _)| t).collect::<Vec<_>>().join(" | ");
    }
    words
}

/// RESTART TO APPLY SHOWS ONLY WHILE THE VERSION WAITING MAY BE INSTALLED (2026-11-29, the critic's third
/// look): a desktop's swap done, with a hold of that version waiting to be read, offers no Restart and
/// says it waits; with nothing pending it offers Restart.
///
/// Seen red 2026-11-29 with Restart drawn for any waiting version: "Restart was offered while a hold of
/// the version waits to be read".
#[test]
fn restart_shows_only_while_the_version_may_be_installed() {
    let restart = humanity_core::i18n::t("app_update.restart");
    let ready = |s: &mut GuiState| s.updates.updater.state = UpdateState::Ready { version: "v0.1600.9".into() };
    let words = drawn(ready);
    assert!(words.contains(restart), "Restart was not offered for a version that may be installed: {words}");
    let words = drawn(|s| {
        ready(s);
        s.updates.updater.holds_pending = vec!["0.1600.9".into()];
    });
    assert!(!words.contains(restart), "Restart was offered while a hold of the version waits to be read: {words}");
    assert!(words.contains("could not be read"), "the line does not say the version waits: {words}");
}

/// A HELD VERSION ROLLED BACK SAYS SO, WITH RESTART; KEPT EDITS ARE SAID ONCE (2026-11-29): the line
/// names the held version and offers Restart (to the version before it) and Close; after an update's
/// files replaced files the person had edited, it says how many and where their copies are, with Close.
///
/// Seen red 2026-11-29 with offer_shown not asking about either: "the line did not say the held version
/// was rolled back".
#[test]
fn a_rolled_back_version_and_kept_edits_are_said() {
    let words = drawn(|s| s.updates.updater.rolled_back = Some("0.1600.9".into()));
    assert!(words.contains("v0.1600.9") && words.contains("held back"), "the line did not say the held version was rolled back: {words}");
    assert!(words.contains(humanity_core::i18n::t("app_update.restart")), "no Restart beside it: {words}");
    let words = drawn(|s| s.updates.updater.files_kept = Some((3, "C:/HumanityOS/kept-edits/v0.1600.9".into())));
    assert!(words.contains("3 files") && words.contains("kept-edits"), "the line did not say where the person's copies are: {words}");
    let closed = drawn(|s| {
        s.updates.updater.files_kept = Some((3, "C:/HumanityOS/kept-edits/v0.1600.9".into()));
        s.updates.updater.dismiss_kept();
    });
    assert!(!closed.contains("kept-edits"), "Close did not hide it: {closed}");
}

/// THE GAME'S WORLD ON ITS WAY HAS ITS OWN QUIET ROW (2027-01-01, world_files.rs): how much is left, with
/// Pause; once paused, Go on in its place; on a full disk, how much is missing; Close hides it for this run,
/// and once the last file is here it says so, also to somebody who had closed it.
#[test]
fn the_games_world_on_its_way_has_its_own_row() {
    use crate::updater::world_files::Choice;
    let word = humanity_core::i18n::t;
    let coming = |s: &mut GuiState| s.updates.updater.world.note = Some(crate::updater::desktop::LeftOut { version: "0.1600.9".into(), files: 936, bytes: 607 * 1024 * 1024 });
    let words = drawn(coming);
    assert!(words.contains("607") && words.contains(word("world_files.pause")) && words.contains(word("common.close")), "the line does not say how much is left, with Pause: {words}");
    let words = drawn(|s| {
        coming(s);
        s.updates.updater.world.pause();
    });
    assert!(words.contains("607") && words.contains(word("world_files.go_on")) && !words.contains(word("world_files.pause")), "paused, and no Go on: {words}");
    let words = drawn(|s| {
        coming(s);
        s.updates.updater.world.closed = true;
    });
    assert!(!words.contains("607"), "closed, and still there: {words}");
    let words = drawn(|s| s.updates.updater.world.just_came = true);
    assert!(words.contains(word("world_files.here")) && !words.contains(word("world_files.pause")), "it does not say the world is here: {words}");
    assert!(!drawn(|s| s.updates.updater.world.choice = Choice::Paused).contains(word("world_files.go_on")), "a row although nothing is missing");
}
