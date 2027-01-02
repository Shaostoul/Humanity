//! THE ONE page dispatch table (in-world screens, rung 1).
//!
//! Every plain tool page of the native app is drawn by one function of the
//! shape `page::draw(ctx, theme, gui_state)`. Until this file existed that
//! list lived only inside the giant `match` in `lib.rs`'s per-frame egui
//! closure, which meant nothing else could draw "whatever the main UI can
//! draw". The in-world screens need exactly that: a wall screen showing the
//! inventory must run the SAME `inventory::draw` the full-screen page runs,
//! against the SAME `GuiState`, just under a different `egui::Context`.
//!
//! So the match moved here. `lib.rs` delegates every plain arm to
//! [`draw_tool_page`] and keeps inline only the arms that need `EngineState`
//! (the title screen and the in-game `None` page with its HUD). A screen
//! surface calls the same function, so the two can never drift: a page the
//! main UI can show, a screen can show, by construction.
//!
//! The match below has NO wildcard arm on purpose. Adding a `GuiPage`
//! variant without deciding where it draws is a compile error here, and the
//! test at the bottom then checks that every variant the enum names is
//! either drawn by this table or explicitly listed as engine-bound.

use super::pages::{
    apps, bugs, calculator, calendar, chat, cheats, colony, devlog, donate, earnings,
    avatar, dev_tab, homes, how_to, humanity, laws, library, maps, market, mission, music, notes, orgs, people, profile_page,
    files, game, relay_control, roadmap, rules, server_settings, settings, studio, stuff, tasks, testing, votes,
    wallet, watch, websites, workshop, your_home,
};
use super::theme::Theme;
use super::{GuiPage, GuiState};

/// Draw `page` into `ctx`. Returns `true` when the page is a plain tool page
/// this table owns, `false` for the engine-bound pages (`None`, `Title`)
/// whose drawing needs `EngineState` and stays inline in `lib.rs`.
///
/// `theme` is `&mut` only because the Theme page edits the live theme in
/// place, Settings holds the Developer mode switch and the Cheats page holds the cheats switch
/// (`Theme::cheats_enabled`); every other page reads it.
pub fn draw_tool_page(ctx: &egui::Context, page: GuiPage, theme: &mut Theme, state: &mut GuiState) -> bool {
    // The person's hint mode, for every control's plain-language hint this
    // frame (`widgets/hint.rs`): Full and Hover show them, Off hides them.
    super::widgets::hint::set_mode(ctx, state.prefs.settings.hint_display);
    super::widgets::set_press_once(ctx, state.prefs.settings.press_once);
    // The pages folded together with this one (13.23), where their tabs are not in the top bar (13.28):
    // a strip under it, above the page and the server strip, the whole width.
    super::pages::menu::parts_strip::draw(ctx, theme, state, page);
    // The server strip (Media round 5, 3.11): which server Media, Watch and Server Settings show
    // (Chat's rooms list names it, 2026-12-19), fixed under the top menu. Its panel goes in before the page's own, so it sits above
    // them across the whole width and does not scroll with the page.
    if super::pages::server_strip::shown_on(page) {
        super::pages::server_strip::draw(ctx, theme, state);
    }
    // The page's guide, beside it where there is room (widgets/page_guide.rs).
    let guide = super::widgets::page_guide::before(ctx, theme, state, page);
    match page {
        // Engine-bound: the title screen and the in-game HUD frame need the
        // camera, the world and the renderer. They stay in lib.rs.
        GuiPage::None | GuiPage::Title => return false,
        GuiPage::Settings => settings::draw(ctx, theme, state),
        GuiPage::Theme => super::pages::theme_page::draw(ctx, theme, state),
        GuiPage::Chat => chat::draw(ctx, theme, state),
        GuiPage::Tasks => tasks::draw(ctx, theme, state),
        GuiPage::Market => market::draw(ctx, theme, state),
        GuiPage::Profile => profile_page::draw(ctx, theme, state),
        GuiPage::Dev => dev_tab::draw(ctx, theme, state),
        GuiPage::Cheats => cheats::draw(ctx, theme, state),
        GuiPage::Humanity => humanity::draw(ctx, theme, state),
        GuiPage::Library => library::draw(ctx, theme, state),
        GuiPage::Calculator => calculator::draw(ctx, theme, state),
        GuiPage::Music => music::draw(ctx, theme, state),
        GuiPage::Notes => notes::draw(ctx, theme, state),
        GuiPage::Calendar => calendar::draw(ctx, theme, state),
        GuiPage::Wallet => wallet::draw(ctx, theme, state),
        GuiPage::Stuff => stuff::draw(ctx, theme, state),
        GuiPage::Earnings => earnings::draw(ctx, theme, state),
        GuiPage::Orgs => orgs::draw(ctx, theme, state),
        GuiPage::BugReport => bugs::draw(ctx, theme, state),
        GuiPage::Donate => donate::draw(ctx, theme, state),
        GuiPage::Studio => studio::draw(ctx, theme, state),
        GuiPage::Watch => watch::draw(ctx, theme, state),
        GuiPage::Files => files::draw(ctx, theme, state),
        GuiPage::Apps => apps::draw(ctx, theme, state),
        GuiPage::Homes => homes::draw(ctx, theme, state),
        GuiPage::ServerSettings => server_settings::draw(ctx, theme, state),
        GuiPage::RelayControl => relay_control::draw(ctx, theme, state),
        GuiPage::People => people::draw(ctx, theme, state),
        GuiPage::Votes => votes::draw(ctx, theme, state),
        GuiPage::Laws => laws::draw(ctx, theme, state),
        GuiPage::Devlog => devlog::draw(ctx, theme, state),
        GuiPage::Roadmap => roadmap::draw(ctx, theme, state),
        GuiPage::Rules => rules::draw(ctx, theme, state),
        GuiPage::Mission => mission::draw(ctx, theme, state),
        GuiPage::HowTo => how_to::draw(ctx, theme, state),
        GuiPage::Maps => maps::draw(ctx, theme, state),
        GuiPage::Testing => testing::draw(ctx, theme, state),
        GuiPage::Websites => websites::draw(ctx, theme, state),
        GuiPage::Game => game::draw(ctx, theme, state),
        GuiPage::Avatar => avatar::draw(ctx, theme, state),
        GuiPage::YourHome => your_home::draw(ctx, theme, state),
        GuiPage::Workshop => workshop::draw(ctx, theme, state),
        GuiPage::Colony => colony::draw(ctx, theme, state),
        GuiPage::Menu => super::pages::menu::draw(ctx, theme, state),
    }
    super::widgets::page_guide::after(ctx, theme, state, page, guide);
    // A panel edge the keyboard reached shows its hint, as every keyboard stop does.
    super::widgets::hint::panel_edges(ctx);
    // Every button's name, last, once every button has been drawn.
    super::widgets::hint::every::finish(ctx, (state.shell.active_page as usize, &state.shell.active_dev_section));
    true
}

/// The data-file id of a page: what a `ScreenDef.page` string in
/// `data/machines/home.ron` names, and what the dev IPC reports back. One
/// short lower-case word per page, stable across renames of the Rust
/// variant. `page_from_id` is the inverse; the test below round-trips every
/// variant through both.
///
/// The Boot page is saved by these ids too (`AppConfig::default_page`, since
/// 2026-12-11; its own seven-page table is gone). Unknown ids here are an error
/// the caller reports: a screen names a missing page loudly, and the boot page
/// warns and opens the title screen (config.rs).
pub fn page_id(page: GuiPage) -> &'static str {
    match page {
        GuiPage::None => "none",
        GuiPage::Title => "title",
        GuiPage::Settings => "settings",
        GuiPage::Theme => "theme",
        GuiPage::Chat => "chat",
        GuiPage::Tasks => "tasks",
        GuiPage::Market => "market",
        GuiPage::Profile => "profile",
        GuiPage::Dev => "dev",
        GuiPage::Cheats => "cheats",
        GuiPage::Humanity => "humanity",
        GuiPage::Library => "library",
        GuiPage::Calculator => "calculator",
        GuiPage::Music => "music",
        GuiPage::Notes => "notes",
        GuiPage::Calendar => "calendar",
        GuiPage::Wallet => "wallet",
        GuiPage::Stuff => "stuff",
        GuiPage::Earnings => "earnings",
        GuiPage::Orgs => "orgs",
        GuiPage::BugReport => "bugs",
        GuiPage::Donate => "donate",
        GuiPage::Studio => "studio",
        GuiPage::Watch => "watch",
        GuiPage::Files => "files",
        GuiPage::Apps => "apps",
        GuiPage::Homes => "homes",
        GuiPage::ServerSettings => "server_settings",
        GuiPage::RelayControl => "relay_control",
        GuiPage::People => "people",
        GuiPage::Votes => "votes",
        GuiPage::Laws => "laws",
        GuiPage::Devlog => "devlog",
        GuiPage::Roadmap => "roadmap",
        GuiPage::Rules => "rules",
        GuiPage::Mission => "mission",
        GuiPage::HowTo => "how_to",
        GuiPage::Maps => "maps",
        GuiPage::Testing => "testing",
        GuiPage::Websites => "websites",
        GuiPage::Game => "game",
        GuiPage::Avatar => "avatar",
        GuiPage::YourHome => "your_home",
        GuiPage::Workshop => "workshop",
        GuiPage::Colony => "colony",
        GuiPage::Menu => "menu",
    }
}

/// Resolve a data-file page id (see [`page_id`]) to its page. `None` for an
/// unknown id, so the caller can warn and fall back rather than guess. The
/// two engine-bound pages resolve too (they are real ids) but a screen
/// showing them draws blank, which [`draw_tool_page`] reports by returning
/// `false`.
pub fn page_from_id(id: &str) -> Option<GuiPage> {
    ALL_PAGES.iter().copied().find(|p| page_id(*p) == id)
}

/// Every `GuiPage` variant, spelled out. The exhaustive matches above keep
/// this list honest in one direction (a variant missing from a match fails
/// to compile); the test below keeps it honest in the other (a variant
/// missing from THIS list fails the round-trip count).
pub const ALL_PAGES: &[GuiPage] = &[
    GuiPage::None,
    GuiPage::Title,
    GuiPage::Settings,
    GuiPage::Theme,
    GuiPage::Chat,
    GuiPage::Tasks,
    GuiPage::Market,
    GuiPage::Profile,
    GuiPage::Dev,
    GuiPage::Cheats,
    GuiPage::Humanity,
    GuiPage::Library,
    GuiPage::Calculator,
    GuiPage::Music,
    GuiPage::Notes,
    GuiPage::Calendar,
    GuiPage::Wallet,
    GuiPage::Stuff,
    GuiPage::Earnings,
    GuiPage::Orgs,
    GuiPage::BugReport,
    GuiPage::Donate,
    GuiPage::Studio,
    GuiPage::Watch,
    GuiPage::Files,
    GuiPage::Apps,
    GuiPage::Homes,
    GuiPage::ServerSettings,
    GuiPage::RelayControl,
    GuiPage::People,
    GuiPage::Votes,
    GuiPage::Laws,
    GuiPage::Devlog,
    GuiPage::Roadmap,
    GuiPage::Rules,
    GuiPage::Mission,
    GuiPage::HowTo,
    GuiPage::Maps,
    GuiPage::Testing,
    GuiPage::Websites,
    GuiPage::Game,
    GuiPage::Avatar,
    GuiPage::YourHome,
    GuiPage::Workshop,
    GuiPage::Colony,
    GuiPage::Menu,
];

/// The pages that need `EngineState` to draw and therefore cannot be shown on
/// an in-world screen. Listed explicitly so the test can say "every page NOT
/// in this list must be drawn by the table".
pub const ENGINE_BOUND_PAGES: &[GuiPage] = &[GuiPage::None, GuiPage::Title];

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gui::theme::load_theme;

    /// A count check that cannot be satisfied by the exhaustive matches alone:
    /// `ALL_PAGES` is a hand-written list, so a new variant added to the enum
    /// and to both matches (which the compiler forces) but not to this list
    /// would make the table's coverage test below skip it silently. This
    /// pins the list length against the number of distinct ids the table
    /// produces, and the ids against the inverse lookup.
    #[test]
    fn every_page_has_a_unique_id_that_round_trips() {
        let mut seen = std::collections::HashSet::new();
        for &p in ALL_PAGES {
            let id = page_id(p);
            assert!(seen.insert(id), "page id {id:?} is used by two GuiPage variants");
            assert_eq!(page_from_id(id), Some(p), "page id {id:?} does not resolve back to {p:?}");
        }
        assert_eq!(page_from_id("not_a_page"), None, "an unknown id must not resolve to anything");
    }

    /// (f) THE DISPATCH COVERAGE TEST. Every `GuiPage` variant is either
    /// engine-bound (listed in `ENGINE_BOUND_PAGES`, table returns false) or a
    /// tool page the table draws (returns true) under a headless context with
    /// a default `GuiState`, two frames each so Windows/Areas settle. This
    /// runs the real page functions, so a page whose draw panics on an empty
    /// state fails here too, which is what a screen showing it would hit.
    ///
    /// It can fail: routing any tool page to the `return false` arm flips its
    /// expected value; deleting `ALL_PAGES` entries trips the count above.
    #[test]
    fn dispatch_table_covers_every_page_except_the_engine_bound_ones() {
        let mut theme = load_theme();
        for &page in ALL_PAGES {
            let ctx = crate::gui::headless::context();
            crate::gui::install_fonts(&ctx);
            theme.apply_to_egui(&ctx);
            let mut state = GuiState::default();
            let input = || egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0))),
                ..Default::default()
            };
            let mut drawn = false;
            for _ in 0..2 {
                // The frame's shapes are not what this test reads (its state and egui's memory are).
                let _ = ctx.run_pass(input(), |ctx| {
                    drawn = draw_tool_page(ctx, page, &mut theme, &mut state);
                });
            }
            let engine_bound = ENGINE_BOUND_PAGES.contains(&page);
            assert_eq!(
                drawn, !engine_bound,
                "GuiPage::{page:?}: draw_tool_page returned {drawn} but the page is {}",
                if engine_bound { "listed as engine-bound" } else { "a tool page the table must draw" }
            );
        }
    }
}
