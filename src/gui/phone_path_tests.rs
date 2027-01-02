//! Every page a tester meets on a phone is usable there (2026-11-27; docs/design/phone-tester-path.md).
//!
//! WHY. The operator, 2026-11-27: "We still want to work on the phone since we need it to be usable
//! to have people test it for us." Testers with an Android phone use this app; it has to fit the
//! phone, take a finger and keep a text box above the keyboard on every page they walk through,
//! from the first open to sending a bug report.
//!
//! WHAT. One sweep over the tester's path (the first-run card's steps, the passphrase window, the
//! guided tour, and every page the phone's top menu offers, Settings' sections each on their own),
//! drawn headless (no GPU) at the operator's phone (a OnePlus 9 Pro, 412 x 915 points) upright and
//! turned sideways, with Android's bars taken off the screen the way the frame loop takes them
//! (`visible_area::apply`), laid out as a phone lays it out (the sweep's thread is in the phone
//! preview, so the theme sets the phone's touch sizes, `Theme::touch_style`, and the top menu and
//! the pages draw a phone's layout). Three kinds of fault are measured on what egui actually laid out:
//! - FIT: a word drawn past the side of the visible area, or cut off by the edge of what holds it
//!   (no sideways scrolling on a phone);
//! - TAP: a control a finger cannot hit, the top menu's rows included: smaller than the theme's
//!   `touch_target` (44 points) either way. 44 points is Apple's minimum ("Provide ample touch targets for interactive elements. Try
//!   to maintain a minimum tappable area of 44x44 pt for all controls", Human Interface Guidelines,
//!   Accessibility, read 2026-11-27) and WCAG 2.2's 2.5.5 Target Size (Enhanced), 44 by 44 CSS
//!   pixels; Android's own is 48 dp (Material Design, "Touch targets", about 7 to 10 mm). egui
//!   draws a control and takes a tap on the same rectangle, so the rectangle is the target;
//! - KEYBOARD: a text box tapped with the keyboard down, then the keyboard coming up over it: the
//!   box must end up above the keyboard (`visible_area::keep_in_view`).
//!
//! The first-run steps, the passphrase, the tour, Settings > Account, Profile and Bugs (what a
//! tester cannot test without: making a key, writing down its phrase, the passphrase, a name,
//! joining a server, sending a report) are held at NO fault, and so is the release-hold form drawn
//! on its own in a phone's width (never on a phone, but it fits a narrow window). Whether the
//! release key is on the machine running the sweep changes nothing: each scene looks for it at a
//! path of the test's own (`release_update::set_release_key_path_here`). Nor does the network: the
//! pages are drawn as a tester connected to united-humanity.us sees them, but a lib test reaches
//! this machine only (`net::http::config`, BUG-526), so each page that asks the server on open is
//! given its answer before it is drawn (`server_answers`, `seed_files`) and asks nothing; a
//! refusal printed in the sweep's output names one that still asks. Every other page the menu offers is
//! held to its count in `tests/fixtures/phone-path-budget.txt`, which only goes down (a rise fails
//! with the new faults listed; a fall fails asking for the lower number). The same two write modes
//! as the words ratchet (tests/i18n_lint.rs): `PHONE_PATH_RATCHET_WRITE=1` locks a win in (lowers
//! counts, never raises one); `PHONE_PATH_RATCHET_WRITE=init` writes the current counts, raising
//! included, which is for installing the ratchet (2026-11-27) and for an operator decision recorded
//! in the commit message, never to make red go green. Held scenes fail in every mode.
//! `PHONE_PATH_ONLY=<prefix>` runs only the scenes whose names start with it and lists each one's
//! faults (`just test-lib every_page_on_the_testers_path_fits_a_phone --nocapture`). The chat page
//! is phonechat's lane and left out here, except its People list and My code (2026-11-30, held).

use crate::gui::theme::Theme;
use crate::gui::visible_area::{self, Covered};
use crate::gui::{GuiPage, GuiState};

/// The operator's phone upright, in points.
const PORTRAIT: egui::Vec2 = egui::vec2(412.0, 915.0);
/// The same phone turned sideways.
const LANDSCAPE: egui::Vec2 = egui::vec2(915.0, 412.0);

/// One way the phone is held, and what of Android's covers the screen then (gui/visible_area.rs).
#[derive(Clone, Copy)]
struct View {
    name: &'static str,
    screen: egui::Vec2,
    /// The bars alone: the status bar and the navigation bar's buttons.
    bars: Covered,
    /// The bars and the keyboard up (about 330 points upright and 190 sideways, as on his phone).
    keyboard: Covered,
}

const VIEWS: [View; 2] = [
    View {
        name: "upright",
        screen: PORTRAIT,
        bars: Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 48.0 },
        keyboard: Covered { left: 0.0, top: 24.0, right: 0.0, bottom: 330.0 + 48.0 },
    },
    View {
        name: "sideways",
        screen: LANDSCAPE,
        bars: Covered { left: 0.0, top: 24.0, right: 48.0, bottom: 0.0 },
        keyboard: Covered { left: 0.0, top: 24.0, right: 48.0, bottom: 190.0 },
    },
];

/// Frames drawn before a scene is measured: long enough for egui's animated scrolling to finish (at
/// most 0.3 s, `style::ScrollAnimation`; a headless frame is 1/60 s), so a Settings scene is measured
/// at its own section. Measured after 5 frames (2026-11-27), each Settings scene stood part of the
/// way down the long page, where that depended on the height of every section above (some show
/// live state other tests change), so `just verify` counted settings_updates 12 where the sweep run
/// alone counted 11, and settings_controls listed Appearance's theme rows as its own.
const SETTLE: usize = 24;

/// The files "not used this run" Settings > Data lists while the sweep draws it: a fixed sample
/// (data_folder.rs `not_used_here`, `not_used_sample`), so its count is the page's. The process's own
/// list (`embedded_data::unused_files`) is filled by the data loaders' own tests with their
/// temp folders' broken files: in `just verify` (2026-11-27) it counted 19 faults where the sweep alone
/// counted 8, so the scene was held to no number until 2026-11-29 (the critic's third look: then its
/// phone layout went unmeasured; data_folder.rs also measures those lines at a phone's width, wherever
/// the scene's scroll leaves them).

/// One thing a tester meets: its name, how the app gets there, and what is drawn each frame. Shared
/// with the click-trap sweep (click_trap_tests.rs), which draws the same scenes at a desktop's size.
pub(super) struct Scene {
    pub(super) name: String,
    /// Held at no fault (the path a tester cannot test without).
    held: bool,
    setup: Box<dyn Fn(&mut GuiState)>,
    pub(super) draw: Box<dyn Fn(&egui::Context, &mut Theme, &mut GuiState)>,
}

/// This thread laid out as a phone (`device::set_phone_preview_here`), back to the process's answer
/// when the sweep ends, failed or not.
pub(super) struct PhoneHere;
impl Drop for PhoneHere {
    fn drop(&mut self) {
        humanity_core::platform::device::set_phone_preview_here(None);
        crate::release_update::set_release_key_path_here(None);
        crate::gui::pages::settings::data_folder::not_used_here(None);
        crate::gui::pages::maps::set_clock_for_snapshot(None);
        crate::gui::pages::calendar::set_today_for_tests(None);
        crate::gui::pages::settings::map_packs::packs_here(None);
    }
}

/// The moment the Maps page is drawn at, as the snapshots pin it (engine/crossing_tests/
/// ui_snapshots.rs): it draws the sky as of the clock, so on the real clock its planets' labels and
/// its list of sky events moved between runs, and its count with them (2026-11-28: 39 and 40 against
/// a budget of 38 written the day before).
const MAPS_CLOCK: f64 = 843_782_400.0;

/// The same moment's date for the Calendar (2026-09-27, the day MAPS_CLOCK falls on): since BUG-429
/// the page opens on today's month, whose days are its day cells, each a control the sweep measures
/// (44 x 40 points then, under a finger's 44; a finger's height on a phone since 2026-12-10), so on the
/// clock its count would follow the month's length.
/// Before BUG-429 it never moved only because the page opened on 1 March 2026 whatever the date.
const CALENDAR_TODAY: (i32, u32, u32) = (2026, 9, 27);

fn headless() -> (egui::Context, Theme) {
    headless_as(true)
}

/// [`headless`] laid out as a phone (`phone`) or as a desktop (the click-trap sweep's), with the same
/// fixed clock, release key, data files and map packs either way.
pub(super) fn headless_as(phone: bool) -> (egui::Context, Theme) {
    // The phone's layout and its touch sizes, as on a phone, through this thread's own phone
    // preview, so the tests beside the sweep keep their view: the theme turns the touch sizes on
    // (`Theme::touch_style`) and every page and the top menu draw what a phone draws. (2026-11-28:
    // with only the touch sizes set, the top menu drew the desktop's second row, its More and all,
    // and the sweep measured a menu no phone shows.)
    humanity_core::platform::device::set_phone_preview_here(Some(phone));
    crate::gui::pages::maps::set_clock_for_snapshot(Some(MAPS_CLOCK));
    crate::gui::pages::calendar::set_today_for_tests(Some(CALENDAR_TODAY));
    // No release key, whatever the machine running the sweep holds (2026-11-29): the release-hold
    // form's place under Settings > Updates was drawn, and counted, only on the computer whose
    // checkout has `release-signing-key.enc` (9 faults there against a budget of 2 written where it
    // is absent). A path that is never made; a scene that wants the key gives its own (`standin_key`).
    let absent = humanity_core::test_temp::path("no_release_key");
    crate::release_update::set_release_key_path_here(Some(absent.join("release-signing-key.enc")));
    // Settings > Data's data files not used this run from a fixed list, not the process-wide one, which
    // other tests fill with their temp folders' paths (BUG-432, 2026-11-29: its lines moved the counts
    // of the scenes near Settings > Data from run to run, once those scenes were laid out within the
    // phone).
    crate::gui::pages::settings::data_folder::not_used_here(Some(crate::gui::pages::settings::data_folder::not_used_sample()));
    // Settings > Data > Map packs over a fixed sample of this thread's own (the seam review, 2026-12-09),
    // not the process-wide state other tests change: two packs, one held, on Wi-Fi, so the phone's
    // subsection (its Download, Remove and Wi-Fi setting) is drawn and measured the same every run.
    crate::gui::pages::settings::map_packs::packs_here(Some(crate::gui::pages::settings::map_packs::packs_sample()));
    let ctx = crate::gui::headless::context();
    crate::gui::fonts::install_font_fallbacks(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    (ctx, theme)
}

/// A stand-in for the release key's vault at a temporary path of the test's own, removed when
/// dropped: a few plain words, never the real key or a copy of it. Only whether a file is there is
/// asked (`release_update::release_key_here`); nothing is unlocked with it.
fn standin_key() -> humanity_core::test_temp::TempPath {
    let key = humanity_core::test_temp::file("release_key_standin", "enc");
    std::fs::write(&key, b"a stand-in for the release key's vault, not a key").expect("writes the stand-in key file");
    key
}

/// One headless frame of `scene` on `view`'s screen with `covered` taken off it.
fn frame(ctx: &egui::Context, theme: &mut Theme, state: &mut GuiState, scene: &Scene, view: View, covered: Covered) -> egui::FullOutput {
    let mut input = egui::RawInput { screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, view.screen)), ..Default::default() };
    visible_area::apply(ctx, &mut input, covered);
    ctx.run_pass(input, |ctx| (scene.draw)(ctx, theme, state))
}

/// The Files page as a tester finds it on a server with a few things shared: its list answered, so
/// the page asks nothing of the server. Kinds with a mark of their own, not pictures, which would be
/// fetched from the server too (files/list.rs `row`).
fn seed_files(s: &mut GuiState) {
    use crate::gui::pages::files::{self, api::Item};
    files::sync_server(s);
    let item = |id: i64, title: &str, kind: &str, stored: &str, size_bytes: i64| Item {
        id,
        title: title.into(),
        kind: kind.into(),
        stored: stored.into(),
        original_name: stored.into(),
        url: format!("/uploads/{stored}"),
        visibility: "public".into(),
        size_bytes,
        uploader_key: "k2".into(),
        uploader_name: "Ann".into(),
        ..Default::default()
    };
    s.tools.files.list.items = vec![
        item(1, "Seed saving guide for the community garden", "file", "seed-saving.pdf", 2_400_000),
        item(2, "Rain barrel build, start to finish", "video", "rain-barrel.mp4", 48_000_000),
        item(3, "Planter box, printable parts", "model", "planter-box.glb", 900_000),
    ];
    s.tools.files.list.media_visibility = "public".into();
    s.tools.files.requested = true;
    s.tools.files.answered = true;
    s.tools.files.list_place = files::list_owner(s);
}

/// A scene's state: a fresh one, the server's answers ([`server_answers`]), then the scene's own setup.
pub(super) fn scene_state(scene: &Scene) -> GuiState {
    scene_state_from(GuiState::default(), scene)
}

/// [`scene_state`] from `state` in place of a fresh one: the click-trap sweep starts each scene
/// from the snapshots' demo state (the app's data loaded), so its rows and cards are there to press.
pub(super) fn scene_state_from(mut state: GuiState, scene: &Scene) -> GuiState {
    server_answers(&mut state);
    (scene.setup)(&mut state);
    state
}

/// What the pages that ask the server on first view would have been answered, given before any
/// scene is drawn, so no page asks (BUG-526: a lib test reaches this machine only, so unseeded each
/// would show the refusal, or still be asking, by how fast its worker ran, and until 2026-12-15 each
/// asked united-humanity.us itself). Found by the refusals the sweep printed: the Humanity page's
/// live numbers (drawn by page_humanity, and under join_link_ask's and first_minutes' windows), the
/// Votes page's proposals (none, as on united-humanity.us that day), the Bugs page's list and
/// the Market's signed directory (rows, as united-humanity.us has; its snapshot rows, kept on this
/// thread). The Files page is seeded in its own scene (`seed_files`): its list belongs to the
/// server the scene connects to. Since 2026-12-17 the live numbers are the Mission page's
/// (page_mission), and the Devlog, the Roadmap and the Rules page ask too (`seed_releases_and_rules`);
/// since 2026-12-19 the People page asks for its counts, who looks after the server and the directory
/// (`people::tests::seed`, the page's own tests' answers).
fn server_answers(s: &mut GuiState) {
    seed_civilization(s);
    seed_releases_and_rules(s);
    crate::gui::pages::people::tests::seed(s);
    s.governance.votes_fetched_for = s.servers.server_url.trim_end_matches('/').to_string();
    seed_bugs();
    crate::gui::pages::market_directory::seed_for_snapshot();
}

/// The Mission page's live numbers (Where we stand, mission.rs `poll_stats`) as a server answers
/// them, so the page asks nothing (BUG-526).
fn seed_civilization(s: &mut GuiState) {
    s.governance.civ_stats = Some(crate::gui::GuiCivStats {
        total_members: 1284,
        online_now: 37,
        new_this_week: 52,
        channels: 14,
        voice_channels: 3,
        projects: 9,
        total_messages: 48_213,
        messages_today: 316,
        active_listings: 27,
        total_reviews: 64,
        total_tasks: 230,
        tasks_completed: 141,
        tasks_in_progress: 38,
        tasks_open: 51,
        total_dms: 905,
        most_active_channel: "general".into(),
        peak_online: 88,
    });
    s.governance.civ_stats_loaded = true;
}

/// The release cards the Devlog and the Roadmap's newest three show (GET /api/releases), and who
/// receives legal notices on the Rules page (GET /api/server-operator), as a server answers them, so
/// none of the three asks (BUG-526) and the update cards are measured on a phone: long headlines, a
/// signed one, and Load older releases at the Devlog's end. Each is taken as this visit's (drawn a
/// moment ago, from the scene's server), so no page asks again.
fn seed_releases_and_rules(s: &mut GuiState) {
    use crate::gui::pages::devlog::DevlogState;
    use crate::gui::widgets::update_card::Update;
    let server = s.servers.server_url.trim_end_matches('/').to_string();
    let card = |version: &str, title: &str, signed: bool| Update {
        version: version.into(),
        title: title.into(),
        url: format!("https://github.com/Shaostoul/Humanity/releases/tag/v{version}"),
        at: 1_766_000_000_000,
        signed,
    };
    let cards = vec![
        card("0.1591.0", "The Donate page's questions open on the desktop; the HOS coin on the Donate page", true),
        card("0.1590.0", "Getting started explains the top bar and the tray icon, and the cloud project's first changes", false),
        card("0.1589.0", "The base service keeps the servers connected while the game is closed", true),
    ];
    s.governance.devlog = DevlogState { cards: cards.clone(), next: Some(1), started: true, server: server.clone(), drawn_at: f64::MIN_POSITIVE, ..Default::default() };
    s.governance.roadmap.updates = DevlogState { cards, next: None, started: true, server, drawn_at: f64::MIN_POSITIVE, ..Default::default() };
    let mut said = crate::gui::pages::server_settings::operator::Served::default();
    said.operator.responsible = "River Co-op".into();
    said.operator.contact = "notices@example.org".into();
    let rules = &mut s.governance.rules;
    rules.server = s.servers.server_url.clone();
    rules.notices = Some(Ok(said));
    rules.drawn_at = f64::MIN_POSITIVE;
}

/// The Bugs page's list as a server answers it: three reports, one of them with a long title and a
/// description, so the page asks nothing (BUG-526) and its rows are measured.
fn seed_bugs() {
    use crate::gui::pages::bugs::{answered_for_test, sample_report};
    answered_for_test(Some(vec![
        sample_report(41, "Map labels overlap", "", "low", "open", 0),
        sample_report(
            40,
            "The keyboard covers the message box when I reply in a room on my phone",
            "Happens every time in a busy room; turning the phone sideways and back fixes it.",
            "high",
            "in_progress",
            3,
        ),
        sample_report(37, "Crash when closing the Files page", "", "critical", "fixed", 12),
    ]));
}

/// A page as the app draws it: the top menu, the bottom strip, the page (engine/frame_ui_run.rs).
fn page_draw(page: GuiPage) -> Box<dyn Fn(&egui::Context, &mut Theme, &mut GuiState)> {
    Box::new(move |ctx, theme, state| {
        state.shell.active_page = page;
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-phone");
        crate::gui::dispatch::draw_tool_page(ctx, page, theme, state);
    })
}

/// Settings with every group of it open (widgets/fold.rs).
fn settings_draw() -> Box<dyn Fn(&egui::Context, &mut Theme, &mut GuiState)> {
    Box::new(|ctx, theme, state| {
        crate::gui::widgets::fold::open_all(ctx, true);
        (page_draw(GuiPage::Settings))(ctx, theme, state);
    })
}

/// The first-run card as a phone shows it (the title screen, no top menu).
fn first_run_draw() -> Box<dyn Fn(&egui::Context, &mut Theme, &mut GuiState)> {
    Box::new(|ctx, theme, state| {
        state.shell.active_page = GuiPage::Title;
        crate::gui::bottom_strip::draw_for_version(ctx, theme, state, "0.0.0-phone");
        crate::gui::pages::title::draw(ctx, theme, state);
        if state.identity.passphrase_needed {
            crate::gui::pages::passphrase_modal::draw(ctx, theme, state);
        }
    })
}

fn first_run(name: &str, setup: impl Fn(&mut GuiState) + 'static) -> Scene {
    Scene {
        name: name.into(),
        held: true,
        setup: Box::new(move |s| {
            s.shell.onboarding_complete = false;
            setup(s);
        }),
        draw: first_run_draw(),
    }
}

/// Every scene on the tester's path.
pub(super) fn scenes() -> Vec<Scene> {
    let mut out = vec![
        // The language step, first of all (2026-12-08, gap C10 (b) of docs/design/mobile-pilot.md).
        first_run("first_run_language", |s| s.shell.onboarding_step = crate::gui::pages::title::language::STEP),
        first_run("first_run_welcome", |s| s.shell.onboarding_step = 0),
        // The welcome's "What is protected, and what is not" (2026-12-08, gap F3): the Library's
        // page in a window over the setup.
        Scene {
            name: "first_run_what_is_protected".into(),
            held: true,
            setup: Box::new(|s| {
                s.shell.active_page = GuiPage::Title;
                s.shell.onboarding_complete = false;
                s.shell.onboarding_step = 0;
                s.tools.library = crate::gui::load_library(std::path::Path::new("data")).sections;
            }),
            draw: Box::new(|ctx, theme, state| {
                crate::gui::bottom_strip::open_library_doc(ctx, state, crate::gui::pages::title::PROTECTED_SLUG, "protected_page.body");
                (first_run_draw())(ctx, theme, state);
            }),
        },
        first_run("first_run_server", |s| s.shell.onboarding_step = 1),
        first_run("first_run_identity", |s| s.shell.onboarding_step = 2),
        first_run("first_run_phrase", |s| {
            s.shell.onboarding_step = 2;
            s.prefs.settings.seed_phrase_visible = true;
            s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            s.profile.profile_public_key = "ab".repeat(32);
        }),
        first_run("first_run_restore", |s| {
            s.shell.onboarding_step = 2;
            s.prefs.settings.seed_phrase_show_recover = true;
        }),
        first_run("first_run_passphrase", |s| {
            s.shell.onboarding_step = 2;
            s.prefs.settings.seed_phrase_visible = true;
            s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            s.identity.passphrase_needed = true;
            s.identity.passphrase_mode = crate::gui::PassphraseMode::SetNew;
        }),
        first_run("first_run_ready", |s| s.shell.onboarding_step = 3),
        // The offer of staying connected while closed (2026-11-30, gap C1): a phone, a server chosen.
        first_run("first_run_stay_connected", |s| {
            s.servers.server_connected = true;
            s.shell.onboarding_step = crate::gui::pages::title::stay::STEP;
        }),
        // A server's join link asking "Join <name>?" (2026-11-30, gap C10), over a page and over the
        // first run, a long village name and address included.
        Scene {
            name: "join_link_ask".into(),
            held: true,
            setup: Box::new(|s| {
                s.shell.onboarding_complete = true;
                s.tools.links.join_ask = Some(crate::links::join::Ask {
                    server: "https://barangay-san-isidro-village-chat.example.ph".into(),
                    name: "Barangay San Isidro Community Server".into(),
                    named_by_link: true,
                });
            }),
            draw: Box::new(|ctx, theme, state| {
                (page_draw(GuiPage::Humanity))(ctx, theme, state);
                crate::links::join::draw(ctx, theme, state);
            }),
        },
        Scene {
            name: "join_link_ask_first_run".into(),
            held: true,
            setup: Box::new(|s| {
                s.shell.onboarding_complete = false;
                s.shell.onboarding_step = 0;
                s.tools.links.join_ask = Some(crate::links::join::Ask { server: "https://village.example".into(), name: "village.example".into(), named_by_link: false });
            }),
            draw: Box::new(|ctx, theme, state| {
                (first_run_draw())(ctx, theme, state);
                crate::links::join::draw(ctx, theme, state);
            }),
        },
        Scene {
            name: "first_minutes".into(),
            held: true,
            setup: Box::new(|s| {
                s.shell.onboarding_complete = true;
                s.shell.first_minutes.start();
            }),
            draw: Box::new(|ctx, theme, state| {
                (page_draw(GuiPage::Humanity))(ctx, theme, state);
                crate::gui::first_minutes::draw(ctx, theme, state);
            }),
        },
    ];
    // Settings, each section on its own.
    for &(name, cat) in crate::gui::pages::settings::SECTIONS {
        out.push(Scene {
            name: format!("settings_{}", name.to_lowercase()),
            held: cat == crate::gui::SettingsCategory::Account,
            // Each scene shows its own section, with every group of it open.
            setup: Box::new(move |s| {
                s.prefs.settings.front = false;
                s.prefs.settings.category = cat;
                s.prefs.settings.scroll_to_section = Some(cat);
            }),
            draw: settings_draw(),
        });
    }
    // Settings > Updates on the computer that holds the release key (2026-11-29), the key a stand-in
    // file at the test's own temporary path (nothing secret is read or copied): the release-hold form
    // is never drawn at a phone's layout, so this scene counts what settings_updates counts, on every
    // machine. Red with the form drawn there: 9 faults against settings_updates' 2.
    let key = standin_key();
    out.push(Scene {
        name: "settings_updates_release_key".into(),
        held: false,
        setup: Box::new(move |s| {
            crate::release_update::set_release_key_path_here(Some(key.to_path_buf()));
            s.prefs.settings.category = crate::gui::SettingsCategory::Updates;
            s.prefs.settings.scroll_to_section = Some(crate::gui::SettingsCategory::Updates);
        }),
        draw: page_draw(GuiPage::Settings),
    });
    // The release-hold form itself in a phone's width, with a finger's sizes (2026-11-29): never drawn
    // on a phone, it still fits any narrow window (its words wrap, its boxes take the width given,
    // a finger's height, above the keyboard once tapped), held at no fault. A release list to pick
    // from and a long failure line, so the picks wrap and the words under the buttons do too. Drawn
    // on its own, not inside Settings: Settings' content is laid out about 1,380 points wide on a
    // phone with the form or without it (BUG-432), which no form can fit. Seen red 2026-11-29 with
    // the old boxes (a fixed 140-point version box, both added plainly): 6 faults, the boxes 21
    // points high and, sideways, under the keyboard.
    let vault = standin_key();
    out.push(Scene {
        name: "settings_release_hold_form".into(),
        held: true,
        setup: Box::new(|s| {
            // Nothing above the form: FIT is measured from the top of the screen.
            s.shell.active_page = GuiPage::Title;
            s.updates.updater.available_releases = ["v0.1582.0", "v0.1581.2", "v0.1581.1", "v0.1581.0", "v0.1580.0", "v0.1579.3"]
                .iter()
                .map(|tag| crate::updater::ReleaseInfo {
                    tag_name: tag.to_string(),
                    name: String::new(),
                    body: String::new(),
                    published_at: String::new(),
                    assets: Vec::new(),
                    prerelease: false,
                    draft: false,
                })
                .collect();
            s.updates.updater.hold_form.last = Some(Err(
                "gh release upload v0.1582.0 release-hold.json release-hold.json.sig.json: HTTP 404: Not Found (https://uploads.github.com/repos/Shaostoul/Humanity/releases)".into(),
            ));
        }),
        // Held as Settings holds its sections (pages/settings.rs): a panel with a 16-point margin, one
        // vertical scroll, each section in a frame with the card's padding.
        draw: Box::new(move |ctx, theme, state| {
            ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    egui::Frame::NONE.inner_margin(theme.card_padding).show(ui, |ui| {
                        crate::gui::pages::settings::release_hold::form(ui, theme, state, vault.to_path_buf());
                    });
                });
            }));
        }),
    });
    // The chat's People list and My code (2026-11-30, chat/people.rs, docs/design/chat-layout.md,
    // "Finding and adding people"): what a villager opens to find and add someone, held at no fault.
    // Whether each is open lives in egui's memory, so the draw opens it each frame.
    let village = |s: &mut GuiState| {
        s.chat.connected_server_url = "https://united-humanity.us".into();
        s.servers.server_url = "https://united-humanity.us".into();
        s.servers.server_connected = true;
        s.chat.chat_active_channel = "general".into();
        s.profile.profile_public_key = "ab".repeat(32);
        s.profile.user_name = "Tester".into();
        s.chat.chat_users = ["Ana Reyes", "Ben", "Corazon Dela Cruz", "Dan"]
            .iter()
            .enumerate()
            .map(|(i, n)| crate::gui::ChatUser { name: n.to_string(), public_key: format!("{:02x}", i + 2).repeat(32), role: String::new(), status: if i % 2 == 0 { "online".into() } else { "offline".into() } })
            .collect();
        s.go(GuiPage::Chat, crate::gui::How::Replace);
    };
    out.push(Scene {
        name: "chat_people".into(),
        held: true,
        setup: Box::new(village),
        draw: Box::new(|ctx, theme, state| {
            crate::gui::pages::chat::people::set_shown(ctx, true);
            (page_draw(GuiPage::Chat))(ctx, theme, state);
        }),
    });
    out.push(Scene {
        name: "chat_my_code".into(),
        held: true,
        setup: Box::new(village),
        draw: Box::new(|ctx, theme, state| {
            crate::gui::pages::chat::people::my_code::open(ctx);
            (page_draw(GuiPage::Chat))(ctx, theme, state);
        }),
    });
    // The chat's "Send a file" with a picture chosen (2026-12-01, chat/attach_step.rs): its size at
    // phone size, why, and that none of its hidden details go, held at no fault. The operator's phone
    // ran those lines and the file name's end off the right edge (BUG-452). Seen red 2026-12-01 on
    // the code before the fix, 12 faults: "upright: FIT: \"Goes at phone size: 202 KB, 716 by 1600 \"
    // at x 43..432 runs off the screen's 0..412", the why line, the hidden-details line and the file
    // name the same, and "TAP: ... is 14 x 14 points" (the title bar's X) and 16 x 16 (the box).
    out.push(Scene {
        name: "chat_send_a_picture".into(),
        held: true,
        setup: Box::new(move |s| {
            village(s);
            s.tools.files_flow.step = Some(crate::gui::pages::chat::attach_step::phone_size_sample("general"));
        }),
        draw: page_draw(GuiPage::Chat),
    });
    // Server Settings > Who runs this server (2026-11-30, pages/server_settings/operator.rs) in a
    // phone's width as its owner sees it, held at no fault: a server that says nothing (the words
    // saying so, the owner's form near the top, its boxes above the keyboard once tapped), and a
    // filled one with the whole notice open. Drawn on its own as the release-hold form is: the
    // page's other topics hold tables wider than a phone (BUG-432). Seen red 2026-11-30
    // with `.touch(ui)` taken off the form's text boxes: 5 faults, "upright: TAP: \"A person's or a
    // group's name\" is 362 x 21 points (a finger needs 44 x 44)" among them.
    for (name, filled) in [("server_operator_unfilled_owner", false), ("server_operator_filled_owner", true)] {
        out.push(Scene {
            name: name.into(),
            held: true,
            setup: Box::new(move |s| {
                s.shell.active_page = GuiPage::Title;
                s.servers.admin_console.operator.view = Some(Ok(crate::gui::pages::server_settings::operator::sample(filled)));
                s.servers.admin_console.operator.keeps_open = filled;
            }),
            draw: Box::new(|ctx, theme, state| {
                ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
                    egui::ScrollArea::vertical().show(ui, |ui| {
                        crate::gui::pages::server_settings::operator::draw(ui, theme, state, "owner");
                    });
                }));
            }),
        });
    }
    // Every other page the phone's top menu offers (the menu is the desktop's: escape_menu.rs).
    let menu = crate::gui::navigation::menu();
    let mut seen: Vec<GuiPage> = vec![GuiPage::Settings, GuiPage::Chat, GuiPage::None, GuiPage::Title];
    for cat in &menu.desktop {
        for b in std::iter::once(&cat.button).chain(cat.items.iter()) {
            if seen.contains(&b.page) {
                continue;
            }
            seen.push(b.page);
            let page = b.page;
            let held = matches!(page, GuiPage::Profile | GuiPage::BugReport);
            out.push(Scene {
                name: format!("page_{}", crate::gui::dispatch::page_id(page)),
                held,
                // A tester who has joined a server: connected, a room open, so the chat footer
                // (folded, its default) stands at the bottom of every page as it does on his phone.
                setup: Box::new(move |s| {
                    s.chat.connected_server_url = "https://united-humanity.us".into();
                    s.servers.server_connected = true;
                    s.chat.chat_active_channel = "general".into();
                    s.go(page, crate::gui::How::Replace);
                    // The How-to page reads its library on a worker: read it here, so the sweep
                    // measures the page a person uses and not its "loading" line. (Raced until
                    // 2026-12-13: on a CI runner 1.7 times slower than usual the worker finished
                    // inside the frames, and the rail counted 10 faults against a budget of 2 set
                    // while it was still loading.)
                    if page == GuiPage::HowTo {
                        crate::gui::pages::how_to::load_now(s);
                    }
                    // The Files page asks the server for its list: give it one here, so the sweep
                    // never reaches the live server and measures the same rows on every computer.
                    // (Until 2026-12-13 it asked united-humanity.us itself, and the count was 2 or 0
                    // by whether the live answer came back inside the frames.)
                    // The other pages that ask on open are answered before every scene
                    // (`server_answers`).
                    if page == GuiPage::Files {
                        seed_files(s);
                    }
                    // The Calculator with a long sum on its display and a past one to tap.
                    if page == GuiPage::Calculator {
                        for key in "2 + 3 * 4 = C 1 2 3 4 5 * ( 6 7 8 9 + sqrt( 1 6 ) ) - 2 5 0 0 0 / 7 8 9".split(' ') {
                            s.tools.calc.press(key);
                        }
                    }
                    // The Notes page shows the notes only for an unlocked identity (kept encrypted
                    // per identity since BUG-533; locked, it is one notice): unlock one, so the sweep
                    // measures the notes and their editor (under a test the page reads no file).
                    if page == GuiPage::Notes {
                        s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
                        s.profile.profile_public_key = "ab".repeat(32);
                    }
                }),
                draw: page_draw(page),
            });
        }
    }
    // The Calendar with my own events open (organisations rung 3a, 2026-12-10): the sweep's page_calendar
    // has no identity, so it shows the month and the locked notice only; here an unlocked identity and two
    // events on the sweep's today, their cards with Edit and Delete, and the form below, stacked at a
    // phone's width, held at no fault.
    out.push(Scene {
        name: "page_calendar_my_events".to_string(),
        held: true,
        setup: Box::new(|s| {
            use humanity_protocol::calendar::{Event, Repeat};
            let (y, m, d) = CALENDAR_TODAY;
            let event = |id: char, title: &str| {
                let mut e = Event::gone(&id.to_string().repeat(32), 5);
                e.deleted = false;
                e.title = title.into();
                e
            };
            let mut harvest = event('a', "Harvest the lettuce in tower B before the market opens");
            harvest.at = Some(1_790_496_000_000); // 2026-09-27 08:00 UTC, the sweep's zone
            harvest.until = Some(1_790_501_400_000);
            harvest.place = "Community garden, tower B, second shelf from the top".into();
            harvest.details = "Bring the crates and the scale.".into();
            harvest.remind = Some(60);
            let mut volunteer = event('b', "Volunteer at the food bank");
            volunteer.day = Some(format!("{y:04}-{m:02}-{:02}", d - 6));
            volunteer.repeat = Some(Repeat::Weekly);
            s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            s.profile.profile_public_key = "ab".repeat(32);
            s.tools.calendar = crate::gui::calendar_mine::Keep::in_memory_for(&"ab".repeat(32), vec![harvest, volunteer]);
            s.go(GuiPage::Calendar, crate::gui::How::Replace);
        }),
        draw: page_draw(GuiPage::Calendar),
    });
    // The Votes page with two proposals and the form for a new one open, held at no fault. Seen red 2027-01-01 on the page with
    // its choices ("Open now" at x 358..437), its buttons and each proposal's title on one line, and the same day with the lines
    // mended: 5 faults, its boxes 22 points tall and under the keyboard, a proposal opening by an arrow of 18 x 14.
    out.push(Scene {
        name: "page_votes_form".to_string(),
        held: true,
        setup: Box::new(|s| {
            use crate::gui::pages::votes::{ProposalKind, ProposalView, TallyView};
            let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as i64);
            let day = 86_400_000_i64;
            let proposal = |id: &str, scope: &str, title: &str| ProposalView {
                id: id.into(),
                proposer_did: "did:hum:ExampleProposer".into(),
                proposal_type: "local_rule".into(),
                scope: scope.into(),
                opens_at: now - day,
                closes_at: now + 5 * day,
                title: title.into(),
                body: "Powered tools stay off from 22:00 to 06:00.".into(),
                tally: Some(TallyView { yes_weight: 2.35, total_weight: 2.35, vote_count: 5, quorum_met: Some(true), passing: Some(true), ..Default::default() }),
            };
            s.servers.server_connected = true;
            s.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
            s.governance.votes_show_propose = true;
            s.governance.votes_kinds = vec![ProposalKind { id: "accord_amendment".into(), scope: "civilization".into(), description: String::new(), default_duration_ms: 30 * day }];
            s.governance.votes_new_kind = "accord_amendment".into();
            s.governance.votes_proposals = vec![proposal("prop_hours", "local", "Quiet hours in the shared workshop beside the sleeping rooms"), proposal("prop_cap", "civilization", "A larger upload cap")];
            s.go(GuiPage::Votes, crate::gui::How::Replace);
        }),
        draw: page_draw(GuiPage::Votes),
    });
    // The Calendar with organisations' events (rung 3d, 2026-12-10): the ticks above the month (Mine and
    // two organisations with long names, wrapping at a phone's width), an organisation's card I may
    // change (Edit, Cancel event) and one I may only read, and the form's Calendar choice; held at no
    // fault.
    out.push(Scene {
        name: "page_calendar_org_events".to_string(),
        held: true,
        setup: Box::new(|s| {
            use crate::gui::calendar_orgs::tests::{all_day, org_of_two, person, seed, share};
            use humanity_protocol::org::{Act, OrgEvent};
            let (y, m, d) = CALENDAR_TODAY;
            let today = format!("{y:04}-{m:02}-{d:02}");
            let (mut me, mut them) = (person(17), person(18));
            let garden = org_of_two(&mut me, &mut them, "Community garden on Fifth Street");
            let bank = org_of_two(&mut them, &mut me, "Kitsap food bank volunteers");
            let party = OrgEvent { place: Some("The shed behind the greenhouse".into()), ..all_day('a', "Work party: compost, beds and the new rain barrels", &today) };
            me.chat.orgs_page.sign(&seed(&me), &garden, Act::Event { event: party }).unwrap();
            let shift = OrgEvent { day: None, at: Some(1_790_506_800_000), until: Some(1_790_517_600_000), ..all_day('b', "Saturday sorting shift", &today) };
            them.chat.orgs_page.sign(&seed(&them), &bank, Act::Event { event: shift }).unwrap();
            share(&them, &mut me, &bank);
            // Rung 3e: my answer on each card, so Going, Maybe, Can't go, the counts and Who answered show.
            use humanity_protocol::org_answers::Say;
            me.chat.orgs_page.answer(&seed(&me), &garden, &"a".repeat(32), 0, Say::Yes).unwrap();
            me.chat.orgs_page.answer(&seed(&me), &bank, &"b".repeat(32), 0, Say::Maybe).unwrap();
            s.chat.orgs_page = std::mem::take(&mut me.chat.orgs_page);
            s.identity.identity_keys = me.identity.identity_keys.clone();
            s.profile.profile_public_key = me.profile.profile_public_key.clone();
            s.tools.calendar = crate::gui::calendar_mine::Keep::in_memory_for(&me.profile.profile_public_key, Vec::new());
            s.go(GuiPage::Calendar, crate::gui::How::Replace);
        }),
        draw: page_draw(GuiPage::Calendar),
    });
    // Earth's Colony page (2026-12-21, docs/design/colonies.md rung 3): the sweep's page_colony shows the
    // colony new homes start in, which has no market; here Earth is chosen and milk's details are open,
    // so the market's tables, a pressed row and the details stand at a phone's width.
    out.push(Scene {
        name: "page_colony_earth".to_string(),
        held: true,
        setup: Box::new(|s| {
            s.chat.connected_server_url = "https://united-humanity.us".into();
            s.servers.server_connected = true;
            s.go(GuiPage::Colony, crate::gui::How::Replace);
        }),
        draw: Box::new(|ctx, theme, state| {
            crate::gui::pages::colony::choose(ctx, "earth".to_string());
            crate::gui::pages::colony::market::open(ctx, "milk");
            page_draw(GuiPage::Colony)(ctx, theme, state)
        }),
    });
    // The Menu page (2026-11-30, docs/design/navigation-redesign.md section 4), opened over Notes:
    // where a phone finds every page, so held at no fault.
    out.push(Scene {
        name: "page_menu".to_string(),
        held: true,
        setup: Box::new(|s| {
            s.chat.connected_server_url = "https://united-humanity.us".into();
            s.servers.server_connected = true;
            s.chat.chat_active_channel = "general".into();
            s.go(GuiPage::Notes, crate::gui::How::Replace);
            s.go(GuiPage::Menu, crate::gui::How::From);
        }),
        draw: page_draw(GuiPage::Menu),
    });
    // "Send my log" with its panel open (2026-12-03, pages/send_log.rs): the text under "Look at it
    // first" and the people under "Send to...", one of them with a long name and chosen, so the
    // Send button's words are at their longest. What a villager in trouble uses, so held at no
    // fault. Drawn on its own as the release-hold form is (Settings lays its sections out wider
    // than a phone, BUG-432); the panel is opened for the frame and closed after it, so the
    // Settings > Data and Bugs scenes measure the block as a person first meets it, closed.
    out.push(Scene {
        name: "send_log_panel".into(),
        held: true,
        setup: Box::new(|s| {
            s.shell.active_page = GuiPage::Title;
            s.servers.server_url = "https://chat.example".into();
            s.chat.upload_token = Some(("https://chat.example".into(), "tok".into()));
            for (key, name) in [("a", "Ana"), ("b", "Bartholomew Maximilian Featherstonehaugh the Third"), ("c", "")] {
                s.chat.chat_dms.push(crate::gui::ChatDm { user_name: name.into(), user_key: key.repeat(64), last_message: String::new(), timestamp: String::new(), unread: false });
            }
        }),
        draw: Box::new(|ctx, theme, state| {
            ctx.root_ui(|root| egui::CentralPanel::default().frame(egui::Frame::NONE.fill(theme.bg_panel()).inner_margin(16.0)).show(root, |ui| {
                egui::ScrollArea::vertical().show(ui, |ui| {
                    crate::gui::pages::send_log::open_for_test(true);
                    crate::gui::widgets::card(ui, theme, |ui| crate::gui::pages::send_log::draw_block(ui, theme, state));
                    crate::gui::pages::send_log::open_for_test(false);
                });
            }));
        }),
    });
    out
}

/// A control a finger could tap: what egui laid out last pass that takes a click and keyboard focus,
/// is enabled, has something left after clipping, and is the topmost thing at its centre (a button
/// under an open window is not offered). Its whole rectangle and the part not clipped away.
struct Target {
    id: egui::Id,
    rect: egui::Rect,
    shown: egui::Rect,
}

fn targets(ctx: &egui::Context) -> Vec<Target> {
    let mut raw: Vec<(egui::LayerId, egui::Id, egui::Rect, egui::Rect)> = Vec::new();
    ctx.viewport(|v| {
        for (layer, rects) in v.prev_pass.widgets.layers() {
            for w in rects {
                if w.enabled && w.sense.senses_click() && w.sense.is_focusable() && w.interact_rect.is_positive() {
                    raw.push((*layer, w.id, w.rect, w.interact_rect));
                }
            }
        }
    });
    let mut out = Vec::new();
    for (layer, id, rect, shown) in raw {
        let (rect, shown) = match ctx.layer_transform_to_global(layer) {
            Some(t) => (t * rect, t * shown),
            None => (rect, shown),
        };
        if ctx.layer_id_at(shown.center()).is_some_and(|top| top != layer) {
            continue;
        }
        if out.iter().any(|t: &Target| t.id == id) {
            continue;
        }
        out.push(Target { id, rect, shown });
    }
    out
}

/// Every text drawn: its words, where, and the rectangle it is clipped to.
pub(super) fn texts(out: &egui::FullOutput) -> Vec<(String, egui::Rect, egui::Rect)> {
    fn walk(shape: &egui::Shape, clip: egui::Rect, found: &mut Vec<(String, egui::Rect, egui::Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                let words = t.galley.text().trim().to_string();
                if !words.is_empty() {
                    found.push((words, t.galley.rect.translate(t.pos.to_vec2()), clip));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, found)),
            _ => {}
        }
    }
    let mut found = Vec::new();
    for cs in &out.shapes {
        walk(&cs.shape, cs.clip_rect, &mut found);
    }
    found
}

/// The words drawn inside `rect` (to name a control in a fault), or its id.
fn name_of(texts: &[(String, egui::Rect, egui::Rect)], t: &Target) -> String {
    texts
        .iter()
        .find(|(_, r, _)| t.rect.contains(r.center()))
        .map(|(w, _, _)| w.chars().take(40).collect())
        .unwrap_or_else(|| format!("{:?}", t.id))
}

/// Whether `id` is a text box (egui keeps a text box's state under its id).
fn is_text_box(ctx: &egui::Context, id: egui::Id) -> bool {
    egui::text_edit::TextEditState::load(ctx, id).is_some()
}

/// The FIT and TAP faults of the last frame drawn (`out`) of a scene on a screen whose visible
/// part is `visible`. FIT is measured below the top menu's rows (`below`: the second row scrolls
/// sideways by design and the first puts what does not fit under More, docs/design/navigation.md
/// section 7); TAP everywhere, the rows included, since sliding a row sideways does not make its
/// tabs any bigger. (2026-11-28: TAP skipped the rows too, and the phone's top menu stood at 36 and
/// 30 points, under a finger's 44, with nothing to say so.)
fn layout_faults(ctx: &egui::Context, out: &egui::FullOutput, visible: egui::Rect, below: f32, touch: f32) -> Vec<String> {
    let mut faults = Vec::new();
    let words = texts(out);
    let all = targets(ctx);
    let boxes: Vec<egui::Rect> = all.iter().filter(|t| is_text_box(ctx, t.id)).map(|t| t.rect).collect();
    for (w, r, clip) in &words {
        if r.max.y <= below + 0.5 || r.height() <= 0.0 {
            continue;
        }
        // What is typed in a text box scrolls inside it by design.
        if boxes.iter().any(|b| b.expand(1.0).contains_rect(*clip) || b.expand(1.0).contains(r.center())) {
            continue;
        }
        let name: String = w.chars().take(40).collect();
        let shown_x = clip.intersect(visible);
        // Clipped out of sight vertically (a scroll area's rows below its end) is not a fault.
        if r.max.y < clip.min.y || r.min.y > clip.max.y {
            continue;
        }
        if r.min.x < visible.min.x - 1.0 || r.max.x > visible.max.x + 1.0 {
            faults.push(format!("FIT: {name:?} at x {:.0}..{:.0} runs off the screen's {:.0}..{:.0}", r.min.x, r.max.x, visible.min.x, visible.max.x));
        } else if r.min.x < shown_x.min.x - 1.0 || r.max.x > shown_x.max.x + 1.0 {
            faults.push(format!("FIT: {name:?} at x {:.0}..{:.0} is cut off at {:.0}..{:.0}", r.min.x, r.max.x, shown_x.min.x, shown_x.max.x));
        }
    }
    let bar = ctx.global_style().spacing.scroll.bar_width + 1.0;
    for t in &all {
        let in_rows = t.rect.max.y <= below + 0.5;
        // A scroll bar: a finger scrolls by dragging what is in the area (egui's drag to scroll),
        // not by holding the bar.
        if t.rect.width().min(t.rect.height()) <= bar && t.rect.width().max(t.rect.height()) >= 2.0 * touch {
            continue;
        }
        // A window or another area's own background, or a scroll area's surface a finger drags:
        // a holder of other controls, not a control.
        if ctx.memory(|m| m.area_rect(t.id)).is_some() || all.iter().any(|o| o.id != t.id && t.rect.contains_rect(o.rect)) {
            continue;
        }
        let name = name_of(&words, t);
        if !in_rows && (t.shown.min.x > t.rect.min.x + 1.0 || t.shown.max.x < t.rect.max.x - 1.0 || t.rect.max.x > visible.max.x + 1.0 || t.rect.min.x < visible.min.x - 1.0) {
            faults.push(format!("FIT: the control {name:?} at x {:.0}..{:.0} is cut off at the side", t.rect.min.x, t.rect.max.x));
        }
        // A control partly scrolled out of its area is measured by its whole rectangle; the top
        // menu's rows are measured like everything else.
        if t.rect.height() < touch - 0.5 || t.rect.width() < touch - 0.5 {
            faults.push(format!("TAP: {name:?} is {:.0} x {:.0} points (a finger needs {touch:.0} x {touch:.0})", t.rect.width(), t.rect.height()));
        }
    }
    faults
}

/// The KEYBOARD faults of a scene on a view: each text box (at most the four lowest), tapped with
/// the keyboard down and the keyboard then coming up, must keep the focus and lie above the keyboard
/// once settled.
fn keyboard_faults(scene: &Scene, view: View) -> Vec<String> {
    let (ctx, mut theme) = headless();
    let mut state = scene_state(scene);
    for _ in 0..SETTLE {
        frame(&ctx, &mut theme, &mut state, scene, view, view.bars);
    }
    let mut boxes: Vec<(egui::Id, egui::Rect)> = targets(&ctx).into_iter().filter(|t| is_text_box(&ctx, t.id)).map(|t| (t.id, t.rect)).collect();
    boxes.sort_by(|a, b| b.1.max.y.total_cmp(&a.1.max.y));
    boxes.truncate(4);
    let mut faults = Vec::new();
    for (id, _) in boxes {
        let (ctx, mut theme) = headless();
        let mut state = scene_state(scene);
        for _ in 0..SETTLE {
            frame(&ctx, &mut theme, &mut state, scene, view, view.bars);
        }
        ctx.memory_mut(|m| m.request_focus(id));
        for _ in 0..2 {
            frame(&ctx, &mut theme, &mut state, scene, view, view.bars);
        }
        let mut visible = egui::Rect::NOTHING;
        for _ in 0..30 {
            frame(&ctx, &mut theme, &mut state, scene, view, view.keyboard);
            visible = ctx.content_rect();
        }
        // The box went away (a step that hides it): nothing to keep in view.
        let Some(resp) = ctx.read_response(id) else { continue };
        if !resp.has_focus() {
            // Still drawn, but the focus is gone: the keyboard would go down as soon as it came up.
            // This used to be skipped like a box that went away, so on 2026-12-06 (egui 0.34) every
            // page passed while no box kept the focus a frame: the strip stepping aside renumbered
            // the page's boxes (bottom_strip.rs `step_aside`) and the check measured nothing.
            faults.push(format!("KEYBOARD: the text box {id:?} lost the focus as the keyboard came up"));
            continue;
        }
        if !visible.expand(1.0).contains_rect(resp.rect) {
            faults.push(format!("KEYBOARD: the text box {id:?} at {:?} is not above the keyboard (visible {:?})", resp.rect, visible));
        } else if resp.interact_rect.height() < resp.rect.height() - 1.0 || resp.interact_rect.width() < resp.rect.width() - 1.0 {
            // Inside the screen is not enough: the box must show whole, not clipped by what holds it.
            // A scroll area given less room than egui's least scrolled height (64 points) overflows
            // its panel, and a box scrolled into that overflow lies inside the screen but is clipped
            // under whatever stands below. Red on 2026-11-27, Bugs turned sideways with the keyboard
            // up and the folded chat footer still showing, which passed the screen check alone:
            // "the text box 4E34 at [[13.0 112.2] - [854.0 184.3]] shows only [[13.0 116.0] - [854.0
            // 172.0]] above the keyboard (cut by what holds it)".
            faults.push(format!("KEYBOARD: the text box {id:?} at {:?} shows only {:?} above the keyboard (cut by what holds it)", resp.rect, resp.interact_rect));
        }
    }
    faults
}

/// All faults of `scene`, both views.
fn scene_faults(scene: &Scene) -> Vec<String> {
    let mut faults = Vec::new();
    for view in VIEWS {
        let (ctx, mut theme) = headless();
        let mut state = scene_state(scene);
        let mut out = None;
        for _ in 0..SETTLE {
            out = Some(frame(&ctx, &mut theme, &mut state, scene, view, view.bars));
        }
        let out = out.expect("frames ran");
        let visible = ctx.content_rect();
        let below = if matches!(state.shell.active_page, GuiPage::Title) { visible.min.y } else { visible.min.y + crate::gui::pages::escape_menu::rows_height(&ctx, &theme) };
        for f in layout_faults(&ctx, &out, visible, below, theme.touch_target) {
            faults.push(format!("{}: {f}", view.name));
        }
        for f in keyboard_faults(scene, view) {
            faults.push(format!("{}: {f}", view.name));
        }
    }
    faults.sort();
    faults.dedup();
    faults
}

fn budget_path() -> std::path::PathBuf {
    std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("tests").join("fixtures").join("phone-path-budget.txt")
}

fn read_budget() -> std::collections::BTreeMap<String, usize> {
    let mut out = std::collections::BTreeMap::new();
    if let Ok(text) = std::fs::read_to_string(budget_path()) {
        for line in text.lines() {
            let line = line.trim();
            if line.starts_with('#') || line.is_empty() {
                continue;
            }
            if let Some((n, name)) = line.split_once(' ') {
                if let Ok(n) = n.parse() {
                    out.insert(name.trim().to_string(), n);
                }
            }
        }
    }
    out
}

/// THE TESTER'S PATH ON A PHONE: every scene upright and sideways, the held ones at no fault, the
/// rest at no more than their budget (module notes).
#[test]
fn every_page_on_the_testers_path_fits_a_phone() {
    let _phone = PhoneHere;
    let budget = read_budget();
    let mode = std::env::var("PHONE_PATH_RATCHET_WRITE").unwrap_or_default();
    let mut counts = std::collections::BTreeMap::new();
    let mut failures = Vec::new();
    let mut report = Vec::new();
    // PHONE_PATH_ONLY=settings_ (a developer's aid, 2026-12-14): only the scenes whose names start
    // with it, each with its faults listed, so fixing one page takes a minute instead of the whole
    // sweep's ten. A scene it skips keeps its budget as it is, in a write too.
    let only = std::env::var("PHONE_PATH_ONLY").ok().filter(|p| !p.is_empty());
    for scene in scenes() {
        if only.as_deref().is_some_and(|p| !scene.name.starts_with(p)) {
            if let Some(&n) = budget.get(&scene.name) {
                counts.insert(scene.name.clone(), n);
            }
            continue;
        }
        let faults = scene_faults(&scene);
        let kind = if scene.held { "held" } else { "budget" };
        report.push(format!("{} {} ({kind})", faults.len(), scene.name));
        if only.is_some() {
            report.extend(faults.iter().map(|f| format!("    {f}")));
        }
        if scene.held {
            if !faults.is_empty() {
                failures.push(format!("{} (held at no fault):\n    {}", scene.name, faults.join("\n    ")));
            }
            continue;
        }
        let allowed = budget.get(&scene.name).copied().unwrap_or(0);
        if mode == "init" {
            counts.insert(scene.name.clone(), faults.len());
            continue;
        }
        if faults.len() > allowed {
            failures.push(format!("{}: {} faults, budget {allowed}:\n    {}", scene.name, faults.len(), faults.join("\n    ")));
        } else if faults.len() < allowed && mode != "1" {
            failures.push(format!("{}: {} faults, budget {allowed}: lower it to {} (PHONE_PATH_RATCHET_WRITE=1)", scene.name, faults.len(), faults.len()));
        }
        // Mode 1 never raises a count: a page over its budget keeps the budget (and failed above).
        counts.insert(scene.name.clone(), faults.len().min(allowed));
    }
    if mode == "1" || mode == "init" {
        let total: usize = counts.values().sum();
        let mut text = String::from(
            "# The phone ratchet (src/gui/phone_path_tests.rs): how many faults each page the phone's menu\n\
             # offers still has at 412 x 915 upright and sideways (FIT, TAP, KEYBOARD). Only goes DOWN; a\n\
             # page not listed has a budget of zero, and the tester's own path is held at zero in the test.\n",
        );
        text.push_str(&format!("# Faults: {total}\n"));
        for (name, n) in &counts {
            if *n > 0 {
                text.push_str(&format!("{n} {name}\n"));
            }
        }
        std::fs::write(budget_path(), text).expect("writes the budget");
    }
    println!("phone path:\n  {}", report.join("\n  "));
    assert!(failures.is_empty(), "pages a phone cannot use:\n  {}", failures.join("\n  "));
}

/// THE RELEASE-HOLD FORM IS NEVER AT A PHONE'S LAYOUT (2026-11-29): with the release key here (a
/// stand-in at the test's own path, `standin_key`), Settings > Updates draws the form on a desktop and
/// not in the phone preview, judged by `device::phone()` as every page is, not by the updater's
/// target (the phone only on an Android build). The desktop half proves the check sees the form at
/// all. Seen red 2026-11-29 with the form gated on the updater's target alone (as before): drawn in
/// the phone preview.
#[test]
fn the_release_hold_form_is_never_drawn_at_a_phones_layout() {
    let _phone = PhoneHere;
    let key = standin_key();
    let passphrase_box = egui::Id::unique(crate::gui::pages::settings::release_hold::PASSPHRASE_BOX).with("secret_field");
    let scene = Scene {
        name: "settings_updates_release_key".into(),
        held: false,
        setup: Box::new(|_| {}),
        draw: page_draw(GuiPage::Settings),
    };
    // Tall enough that the form, under the Updates card, is on the screen either way.
    let view = View { name: "tall", screen: egui::vec2(1280.0, 4000.0), bars: Covered::default(), keyboard: Covered::default() };
    for phone in [false, true] {
        let (ctx, mut theme) = headless();
        humanity_core::platform::device::set_phone_preview_here(Some(phone));
        crate::release_update::set_release_key_path_here(Some(key.to_path_buf()));
        let mut state = GuiState::default();
        state.prefs.settings.category = crate::gui::SettingsCategory::Updates;
        state.prefs.settings.scroll_to_section = Some(crate::gui::SettingsCategory::Updates);
        for _ in 0..SETTLE {
            frame(&ctx, &mut theme, &mut state, &scene, view, view.bars);
        }
        let drawn = ctx.read_response(passphrase_box).is_some();
        let layout = if phone { "in the phone preview" } else { "on a desktop" };
        assert_eq!(drawn, !phone, "the release-hold form drawn {layout}: {drawn}");
    }
}

/// THE SWEEP SEES SETTINGS > DATA > MAP PACKS WHOLE (the seam review, 2026-12-09). The section asked
/// `cfg!(target_os = "android")` where every page asks `device::phone()`, so the phone preview drew
/// the desktop's section, without the Wi-Fi setting; and it drew the process's own map packs state,
/// which no test fills (the engine's tick does), so it stopped after its title. Drawn from a fixed
/// sample on this thread now (`map_packs::packs_here`, set by `headless`), as Settings > Data's files
/// not used are, so every row the phone shows is laid out and measured (`settings_is_laid_out_no_
/// wider_than_a_phone` measures the whole page's width, these rows now among it). Drawn on a phone's
/// width, jumped to Data as the sweep's scene is, on a screen tall enough for the whole Data section
/// (the subsection is below a phone's first screenful of it), so what is checked is what the section
/// draws, not where a screen ends.
///
/// Seen red 2026-12-09 against the section as merged, on a phone's own height (where the title was on
/// the screen in that run): "the phone's Settings > Data does not show the map packs' Wi-Fi setting".
#[test]
fn settings_data_shows_the_map_packs_section_whole_on_a_phone() {
    use humanity_core::i18n::t;
    let _phone = PhoneHere;
    let scene = Scene {
        name: "settings_data_map_packs".into(),
        held: false,
        setup: Box::new(|_| {}),
        draw: settings_draw(),
    };
    let (ctx, mut theme) = headless();
    let mut state = GuiState::default();
    state.prefs.settings.category = crate::gui::SettingsCategory::Data;
    state.prefs.settings.scroll_to_section = Some(crate::gui::SettingsCategory::Data);
    let view = View { name: "phone, the whole Data section", screen: egui::vec2(VIEWS[0].screen.x, 6_000.0), bars: Covered::default(), keyboard: Covered::default() };
    let mut out = None;
    for _ in 0..SETTLE {
        out = Some(frame(&ctx, &mut theme, &mut state, &scene, view, view.bars));
    }
    let drawn = texts(out.as_ref().unwrap());
    let words: Vec<&str> = drawn.iter().map(|(w, _, _)| w.as_str()).collect();
    let find = |want: &dyn Fn(&str) -> bool| drawn.iter().find(|(w, _, _)| want(w)).map(|(_, r, _)| *r);
    assert!(find(&|w| w == t("map_packs.title")).is_some(), "the map packs section is not on the phone's Settings > Data: {words:?}");
    let wifi = find(&|w| w == t("map_packs.on_wifi_setting"));
    assert!(wifi.is_some(), "the phone's Settings > Data does not show the map packs' Wi-Fi setting");
    let download = t("map_packs.download").replace("({{size}})", "(");
    assert!(find(&|w| w.starts_with(&download)).is_some(), "the phone's Settings > Data does not offer the download");
    assert!(find(&|w| w == t("map_packs.remove")).is_some(), "the phone's Settings > Data does not offer Remove for the pack it holds");
    let right = wifi.unwrap().right();
    assert!(right <= view.screen.x, "the Wi-Fi setting runs past the phone's edge: x {right} on a {}-point screen", view.screen.x);
}

/// SETTINGS IS LAID OUT NO WIDER THAN A PHONE (BUG-432, 2026-11-29): its scroll content, the tallest
/// thing the page lays out, ends inside the screen, upright and sideways. Before, Settings > Graphics'
/// grids laid a level's long description on one line, egui's grid remembered that width from frame to
/// frame, and the whole page was laid out 1,383 points wide on a 412-point phone (880 with the grids
/// fixed, from the colour rows' long names and the Widgets section's two columns), every line of every
/// section cut off at the edge; the sweep counted only what each scene's scroll position showed.
/// Sideways (2026-12-06), the Animations rows' choice buttons ran past a 610-point column beside their
/// labels (`widgets::settings_row`'s wide form did not wrap them), and every row after them was laid
/// out to x 1,068 on an 867-point screen. Measured on the first section, Account, where the page starts.
/// When it fails, it names the topmost thing past the edge: one row laid out wider than the room
/// widens egui's region for every row after it, so the first is the one to fix.
///
/// Seen red 2026-11-29 with the grids, the colour rows and the Widgets columns as they were: "Settings
/// is laid out 1383 points wide on a 412-point phone". Measured red 2026-12-06 sideways with
/// `settings_row`'s controls not wrapping: the same tallest rectangle, the scroll content, at x
/// 196..1068 on the 867-point screen.
#[test]
fn settings_is_laid_out_no_wider_than_a_phone() {
    let _phone = PhoneHere;
    let scene = Scene { name: "settings_width".into(), held: false, setup: Box::new(|_| {}), draw: settings_draw() };
    // Its front, then each of its parts with every group open (2027-01-01: one long page until then).
    let parts = std::iter::once(None).chain(crate::gui::pages::settings::groups::all().iter().map(Some));
    let mut tall = false;
    for (view, part) in parts.flat_map(|p| VIEWS.iter().map(move |v| (*v, p))) {
        let (ctx, mut theme) = headless();
        let mut state = GuiState::default();
        state.prefs.settings.front = part.is_none();
        if let Some(part) = part {
            state.prefs.settings.category = part.sections[0];
        }
        let shown = part.map_or("its front", |p| p.id.as_str());
        for _ in 0..SETTLE {
            frame(&ctx, &mut theme, &mut state, &scene, view, view.bars);
        }
        let visible = ctx.content_rect();
        let mut content = egui::Rect::NOTHING;
        let mut past = Vec::new();
        ctx.viewport(|v| {
            for (_layer, rects) in v.prev_pass.widgets.layers() {
                for w in rects {
                    if w.rect.height() > content.height() {
                        content = w.rect;
                    }
                    if w.rect.max.x > visible.max.x + 1.0 && w.rect.height() < visible.height() {
                        past.push(w.rect);
                    }
                }
            }
        });
        past.sort_by(|a, b| a.min.y.total_cmp(&b.min.y));
        tall |= content.height() > visible.height();
        assert!(
            content.max.x <= visible.max.x + 1.0,
            "{}, {shown}: Settings is laid out {:.0} points wide on a {:.0}-point screen; the topmost thing past the edge: {:?}",
            view.name,
            content.max.x,
            visible.width(),
            past.first()
        );
    }
    assert!(tall, "the measure did not find any part's scroll content");
}
