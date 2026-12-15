//! The bottom of every app page: the unfinished-software warning, and the chat footer above it
//! ([`chat_footer`], 2026-11-15) (docs/design/app-bottom-strip.md, 2026-10-30).
//!
//! The operator, 2026-10-30: "I feel we should slap an anchored warning somewhere on the menu
//! pages not fps mode camera, that explains this software is wip and not to trust it with your
//! life at the moment ... Until v1.0 I want to make it obvious it is still WIP. It could be
//! anchored to the bottom of the screen. The footer chat would go above the WIP Warning visually.
//! We could include a link on the wip warning to a page about more details about the warning and
//! development."
//!
//! THE STACK, bottom up: the warning, then the update line when there is a new version to offer
//! ([`update_offer`], 2026-11-27), then the chat footer (rungs 2 and 3), then the page.
//! egui stacks bottom panels in the order they are added, the first one outermost, so [`draw`]
//! adds the warning first and anything above it after. lib.rs calls [`draw`] once a frame, after
//! the top menu and BEFORE the page draws, so the page's own bottom panels (the crafting queue,
//! the construction palette) sit above the strip and its side panels end where the strip begins.
//!
//! WHERE IT SHOWS: on every page a person reads, the title screen included, and never in the
//! first-person world (`GuiPage::None`, [`shown_on`]). An in-world wall screen draws its page
//! through `dispatch::draw_tool_page`, which does not call this, so a monitor in the world never
//! carries the strip: it is part of the world, not of the app.
//!
//! UNTIL VERSION 1.0, decided by the version and nothing else ([`wip_shown`]): there is no setting
//! for it, so it cannot be left on or switched off by a forgotten flag. Every 0.x version shows it,
//! and so does a pre-release of 1.0 (`1.0.0-rc.1`); a version it cannot read shows it too.
//!
//! MUTED FOR A WHILE (2026-11-02, [`mute`]): the person can hide it for this session, one day or
//! one week, from its Mute or from Settings > Notifications > Muted. A mute ends at its time, at the
//! next launch for this session's, and with every new version; the title screen and the warning's
//! own Library page show the bar whatever the mute. Muted, it takes no room ([`height`] is 0).
//!
//! THE WORDS are the dated finding's (`docs/reference/findings/2026-10-30-wip-warning-and-
//! liability.md`): what the software is, what not to rely on it for, and that it comes as is with
//! no warranty, which is what the licence says. Its link opens the Library's page about it
//! (`docs/user/rights/unfinished_software.md`, [`DETAILS_SLUG`]); during the first-run setup the
//! same page opens in a window over the setup instead, so the link is never a way out of the setup
//! before the person has an identity. The website draws the same strip from the same keys
//! (`web/shared/shell.js`, `#hos-wip-strip`).
//!
//! COST: one panel holding four labels, laid out each frame the app already draws; it reads no
//! file (the mute's choices are read once for the run, when its menu first opens), keeps nothing
//! between frames (but, while the setup's details window or the mute's menu is open, that it is),
//! and never asks for a repaint, so an idle app stays idle.
//! Colours are theme tokens (`warning_bg`, `warning`, `text_primary`, `text_muted`; their contrast
//! is checked in scripts/tests/contrast.test.js).

use egui::{Align, Layout, RichText, Stroke};

use humanity_core::i18n::{t, t_marked, tf};
use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState, VERSION};

pub mod mute;
pub use mute::WipMute;
pub mod chat_footer;
pub mod update_offer;

/// The Library document the warning's link opens (`docs/user/rights/unfinished_software.md`; the
/// slug is its file name, `scripts/build-library.js` `slugOf`). A test checks the shipped Library has it.
pub const DETAILS_SLUG: &str = "unfinished-software";

/// The warning's panel, by id. The chat footer has its own (chat_footer.rs), added after this one.
const WARNING_PANEL: &str = "hos_wip_strip";

/// Where the strip notes its height for the frame it drew in: (the context's pass number, height).
fn height_key() -> egui::Id {
    egui::Id::unique(WARNING_PANEL).with("height")
}

/// How tall the bottom strip is on this frame, in points: the warning, the update line and the chat
/// footer on it together, and under them the four corners' bottom bar when the top menu is the four
/// corners (pages/menu/corners.rs, which adds its height before the strip draws); 0 when none drew (the first-person world, a 1.0 build or a mute in force
/// with no update to offer and the footer off, or a phone with a text box typed in and the footer
/// folded) or the strip has not drawn yet this frame.
///
/// For a window or area anchored to the bottom of the screen (2026-10-30): egui anchors to the
/// whole screen (`screen_rect`), not to the room the bottom panels leave, so such a window adds
/// this to its offset to stand on the strip instead of running into it. lib.rs draws the strip
/// before the page and before the windows over it, so they read this frame's height.
pub fn height(ctx: &egui::Context) -> f32 {
    let pass = ctx.cumulative_pass_nr();
    ctx.data(|d| d.get_temp::<(u64, f32)>(height_key()))
        .filter(|(at, _)| *at == pass)
        .map_or(0.0, |(_, h)| h)
}

/// The screen above the bottom strip: where a window kept clear of it may go.
pub fn room_above(ctx: &egui::Context) -> egui::Rect {
    let mut r = ctx.content_rect();
    r.max.y -= height(ctx);
    r
}

/// Whether the bottom strip belongs on this page: every page except the first-person world.
pub fn shown_on(page: GuiPage) -> bool {
    page != GuiPage::None
}

/// Whether the unfinished-software warning shows for this version: before 1.0 it does.
///
/// Semantic versions: the major number below 1 shows it, and so does any pre-release (the part
/// after a `-`, as in `1.0.0-rc.1`), because a release candidate is not the finished thing.
/// Build metadata (after a `+`) is not a pre-release. A version it cannot read shows the warning:
/// failing toward the warning is the safe direction.
pub fn wip_shown(version: &str) -> bool {
    let v = version.trim().trim_start_matches('v');
    let v = v.split('+').next().unwrap_or("");
    let (core, pre_release) = match v.split_once('-') {
        Some((core, pre)) => (core, !pre.is_empty()),
        None => (v, false),
    };
    // Digits only: `u64::from_str` alone would also take "+1", which the website's rule does not.
    let major = core.split('.').next().unwrap_or("");
    if major.is_empty() || !major.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    match major.parse::<u64>() {
        Ok(major) => major < 1 || pre_release,
        Err(_) => true,
    }
}

/// Draw the bottom strip for the page that is open. Called once a frame by lib.rs, before the page.
pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    draw_for_version(ctx, theme, state, VERSION);
}

/// [`draw`] with the version given, so a snapshot can pin it (the title screen's snapshot pins its
/// version the same way; unpinned, the picture would change with every release).
pub(crate) fn draw_for_version(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, version: &str) {
    draw_at(ctx, theme, state, version, mute::now_secs());
}

/// [`draw_for_version`] at a given time, `now` in seconds since 1970, so a test can stand on either
/// side of a mute's end.
pub(crate) fn draw_at(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, version: &str, now: i64) {
    // Not on the first-person world; nor while a phone's Chat is typed in on a screen too short for
    // it (the phone turned, the keyboard up: pages/chat/phone.rs), until the keyboard goes down.
    if !shown_on(state.shell.active_page) || crate::gui::pages::chat::typing_on_short_screen(ctx, theme, state.shell.active_page) {
        return;
    }
    // A mute hides it, except on the title screen and on its own page (mute::always_here).
    let muted = mute::muted(state.calls.wip_mute.as_ref(), version, now) && !mute::always_here(state);
    // On a phone, while a text box is typed in, the keyboard takes half the screen (most of it turned
    // sideways): the warning steps aside until the box is left, so the box shows (2026-11-27,
    // docs/design/phone-tester-path.md; the website's strip does the same, web/shared/theme.css).
    let typing_on_phone = crate::gui::widgets::touch::target(ctx).is_some() && ctx.egui_wants_keyboard_input();
    // With the four corners the warning stands as the WIP badge on System's corner instead, on every
    // page that draws them (docs/design/navigation-redesign.md 13.11, pages/menu/wip_badge.rs): the
    // title screen keeps the strip, as a phone and the other top bars do.
    let badge = state.shell.active_page != GuiPage::Title && crate::gui::pages::menu::corners::on(state);
    if wip_shown(version) && !muted && !badge {
        if typing_on_phone {
            step_aside(ctx);
        } else {
            draw_warning(ctx, theme, state, version, now);
        }
    }
    // A new version of HumanityOS, when there is one to offer (update_offer.rs, 2026-11-27): on
    // the warning, under the chat footer. On a phone it steps aside with the warning while a text box
    // is typed in, in every step of it (2026-11-28; red without it, update_offer_tests.rs: sideways
    // with the keyboard up, a waiting update's line took about half the room left above it).
    let offer = update_offer::draw(ctx, theme, state, typing_on_phone);
    add_height(ctx, offer);
    // The chat footer stands on the warning (on the window's bottom while the warning is muted).
    // Folded, it holds no text box, so on a phone it steps aside with the warning while a box on
    // the page is typed in, as the website's footer tab does (web/shared/theme.css); unfolded, it
    // holds its own box and stays. Red without it (gui/phone_path_tests.rs, a joined tester's
    // state, 2026-11-27): turned sideways with the keyboard up, the folded line took the room the
    // Bugs page's form needed, and its description box showed only 56 of its 72 points.
    let footer_aside = typing_on_phone && state.chat.chat_footer.mode == chat_footer::Mode::Folded;
    let footer = if footer_aside {
        if chat_footer::shows(state) {
            step_aside(ctx);
        }
        0.0
    } else {
        chat_footer::draw(ctx, theme, state)
    };
    add_height(ctx, footer);
    if details_window_open(ctx) {
        if in_first_run_setup(state) {
            draw_details_window(ctx, theme, state);
        } else {
            // The setup finished (or was left) with the window open: it belongs to the setup.
            close_details_window(ctx);
        }
    }
}

/// A panel of the strip stepping aside while a phone's text box is typed in still counts, for the
/// widgets added after it, as one panel drawn. egui numbers the widgets that carry no id of their
/// own (most text boxes among them) in the order panels and widgets are added to the window's root
/// `Ui` (since egui 0.34 every panel stands on that one root), so a panel left out renumbered every
/// such widget on the page under it: the box typed in lost the keyboard's focus the frame after the
/// tap, because the box with its number was no longer drawn (2026-12-06, gui/phone_path_tests.rs,
/// KEYBOARD). A panel takes one number from its parent, and egui's own hidden panels skip that one
/// (`Panel::show_collapsible`).
fn step_aside(ctx: &egui::Context) {
    ctx.root_ui(|root| root.skip_ahead_auto_ids(1));
}

/// The warning: one line on a dark amber ground across the whole width, its words on the left, What
/// this means, Mute and the version on the right. On a narrow window the words wrap onto a second
/// line rather than being cut off, since a warning cut short says less than it should; on a phone
/// held upright the controls go on a row under the words.
fn draw_warning(ctx: &egui::Context, theme: &Theme, state: &mut GuiState, version: &str, now: i64) {
    let size = theme.font_size_small;
    let panel = ctx.root_ui(|root| egui::Panel::bottom(WARNING_PANEL)
        .frame(egui::Frame::NONE.fill(theme.warning_bg()).inner_margin(egui::Margin::symmetric(8, 3)))
        // Its own edge in the warning colour, not the panel's grey separator.
        .show_separator_line(false)
        .resizable(false)
        .show(root, |ui| {
            let edge = ui.max_rect().expand2(egui::vec2(8.0, 3.0));
            ui.painter().hline(edge.x_range(), edge.top() + 0.5, Stroke::new(1.0_f32, theme.warning()));
            // On a narrow window (a phone held upright: under window_fit::SMALL points) the words
            // take the whole width and the controls a row under them. Beside them, the controls left
            // the words a column about 65 points wide on the operator's phone, 15 lines, and the
            // strip took 166 to 245 of its 915 points on every page (2026-11-27,
            // tests/snapshots/phone_settings.png; the test below).
            if ui.available_width() < widgets::window_fit::SMALL {
                ui.horizontal(|ui| warning_words(ui, theme, size));
                ui.horizontal(|ui| {
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| warning_controls(ui, theme, state, version, now, size));
                });
            } else {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    warning_controls(ui, theme, state, version, now, size);
                    ui.add_space(theme.spacing_md);
                    ui.with_layout(Layout::left_to_right(Align::Center), |ui| warning_words(ui, theme, size));
                });
            }
        }));
    add_height(ctx, panel.response.rect.height());
}

/// The warning's words: the sign and the line, wrapping in the width they are given. The four
/// corners' WIP badge shows them too, when it is opened (pages/menu/wip_badge.rs).
pub(crate) fn warning_words(ui: &mut egui::Ui, theme: &Theme, size: f32) {
    // The warning sign is one of the glyphs the app's font draws (tests/icon_glyph_lint.rs).
    ui.label(RichText::new("⚠").size(size).color(theme.warning()));
    widgets::glossary_words(ui, theme, t_marked("wip.line"), size, theme.text_primary());
}

/// The warning's controls, laid out right to left: the version, Mute, What this means.
fn warning_controls(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, version: &str, now: i64, size: f32) {
    ui.label(RichText::new(tf("wip.version", &[("version", &version)])).size(size).color(theme.text_muted()));
    ui.add_space(theme.spacing_md);
    // Not during the first-run setup: a person who has just arrived is still setting up, and the
    // setup's screen shows the bar whatever the mute.
    if !in_first_run_setup(state) {
        mute::draw_control(ui, theme, state, version, now, size);
        ui.add_space(theme.spacing_md);
    }
    let more_hint = if in_first_run_setup(state) { "wip.more_setup_hint" } else { "wip.more_hint" };
    let more = widgets::touch::link(ui, RichText::new(t("wip.more")).size(size).color(theme.warning()).underline())
        .on_hover_cursor(egui::CursorIcon::PointingHand)
        .hint(more_hint);
    if more.clicked() {
        let ctx = ui.ctx().clone();
        open_details(&ctx, state);
    }
}

/// Add a layer's height to the strip's for this frame ([`height`]): the four corners' bottom bar
/// (pages/menu/corners.rs, drawn first, so outermost), then the warning's, then the footer's.
pub(crate) fn add_height(ctx: &egui::Context, h: f32) {
    let total = height(ctx) + h;
    let pass = ctx.cumulative_pass_nr();
    ctx.data_mut(|d| d.insert_temp(height_key(), (pass, total)));
}

/// The window that shows a Library page over the first-run setup (the warning's, or since
/// 2026-12-08 the welcome step's "What is protected, and what is not"), by id.
const DETAILS_WINDOW: &str = "hos_wip_details";

/// The first-run setup: the title screen before `onboarding_complete` (name, server, identity and
/// the 24 words). Nothing may lead out of it before the person has an identity.
fn in_first_run_setup(state: &GuiState) -> bool {
    state.shell.active_page == GuiPage::Title && !state.shell.onboarding_complete
}

/// The Library page open in its window over the setup, if one is: its slug, and the key of the
/// words shown should the shipped Library lack it. Kept in egui's memory: it lasts only while the
/// setup shows, so it is not app state.
fn details_window_doc(ctx: &egui::Context) -> Option<(String, &'static str)> {
    ctx.data(|d| d.get_temp::<(String, &'static str)>(egui::Id::unique(DETAILS_WINDOW)))
}

fn details_window_open(ctx: &egui::Context) -> bool {
    details_window_doc(ctx).is_some()
}

fn close_details_window(ctx: &egui::Context) {
    ctx.data_mut(|d| d.remove::<(String, &'static str)>(egui::Id::unique(DETAILS_WINDOW)));
}

/// A Library page in a window over the first-run setup (2026-10-30, the warning's; any page since
/// 2026-12-08): the Library's document, from the copy already loaded, with Close. It reads nothing
/// from disk and opens no browser, so it works offline and the person never leaves the setup.
fn draw_details_window(ctx: &egui::Context, theme: &Theme, state: &GuiState) {
    let Some((slug, missing_words)) = details_window_doc(ctx) else { return };
    let doc = state
        .tools.library
        .iter()
        .flat_map(|s| s.categories.iter())
        .flat_map(|c| c.entries.iter())
        .find(|e| e.slug == slug);
    let title = doc.map_or_else(|| t("wip.more").to_string(), |d| d.title.clone());
    let mut open = true;
    let mut close = false;
    crate::gui::widgets::dialog::dialog_scrolling(ctx, theme, DETAILS_WINDOW, &title, &mut open, |ui| {
        // A column of at most 640 points. On a phone, never wider than the window has: there the
        // window is fitted to the screen (widgets/window_fit.rs), and a width taken from the screen
        // widened the body past it, so every line ran off the right edge (2026-12-08, the phone
        // path's first_run_what_is_protected; the same fault as BUG-452's Send a file). On a desktop
        // the width is taken from the screen, as before: the window only grows to what its words
        // ask for, so the window's own width would keep it at egui's narrow first size.
        let width = if crate::gui::widgets::window_fit::small(ctx) {
            ui.available_width().min(640.0)
        } else {
            640.0_f32.min(ctx.content_rect().width() - 80.0).max(240.0)
        };
        ui.set_max_width(width);
        match doc {
            Some(d) => crate::gui::widgets::markdown::render_markdown(ui, theme, &d.body),
            // Only when data/library/ is missing the page (each page's test keeps it shipped): the
            // words the opener named (the warning's own line, for the warning's page).
            None => {
                widgets::glossary_words(ui, theme, humanity_core::i18n::t_marked_dyn(missing_words), theme.font_size_body, theme.text_primary());
            }
        }
        ui.add_space(theme.spacing_md);
        if widgets::Button::primary(t("common.close")).hint("wip.details_close_hint").show(ui, theme) {
            close = true;
        }
    });
    // Over the setup's own windows, which are drawn after the strip in the same frame: they are the
    // title screen's page (layer 40), and gui/layers.rs `arrange` keeps every popup over them.
    if !open || close {
        close_details_window(ctx);
    }
}

/// The setup's details window open, for the snapshot that photographs it (it has no cursor).
#[cfg(test)]
pub(crate) fn open_details_for_snapshot(ctx: &egui::Context, state: &mut GuiState) {
    open_details(ctx, state);
}

/// The slug of the Library page open in its window over the setup, for a test.
#[cfg(test)]
pub(crate) fn setup_window_slug(ctx: &egui::Context) -> Option<String> {
    details_window_doc(ctx).map(|(slug, _)| slug)
}

/// What this means: the Library, open on the page about the warning ([`open_library_doc`]), from the
/// strip or from the four corners' WIP badge (pages/menu/wip_badge.rs).
pub(crate) fn open_details(ctx: &egui::Context, state: &mut GuiState) {
    open_library_doc(ctx, state, DETAILS_SLUG, "wip.line");
}

/// Open the Library on the page `slug`. During the first-run setup the same page opens in a window
/// over the setup instead: the Library page carries the top menu, a way into the whole app before
/// the person has an identity (the seams review, 2026-10-30). `missing_words` is the key of the
/// words that window shows should the shipped Library lack the page (a test keeps each slug
/// shipped). The warning's What this means, and since 2026-12-08 the welcome step's "What is
/// protected, and what is not" (docs/user/what_is_protected.md), open their pages through it.
pub(crate) fn open_library_doc(ctx: &egui::Context, state: &mut GuiState, slug: &str, missing_words: &'static str) {
    if in_first_run_setup(state) {
        ctx.data_mut(|d| d.insert_temp(egui::Id::unique(DETAILS_WINDOW), (slug.to_string(), missing_words)));
        return;
    }
    if !crate::gui::pages::library::show_doc(state, slug) {
        // Only when data/library/ is missing the page; each page's test keeps its slug shipped.
        log::warn!("the Library has no {slug:?} document; opening the Library as it is");
    }
    state.go(GuiPage::Library, crate::gui::How::From);
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The versions that show the warning, from the list the website's test reads too
    /// (scripts/tests/fixtures/wip-versions.json, scripts/tests/wip-strip-web.test.js), so the two
    /// apps cannot disagree about which builds are unfinished.
    #[test]
    fn the_warning_shows_before_one_point_oh_and_not_after() {
        let text = std::fs::read_to_string("scripts/tests/fixtures/wip-versions.json").expect("read the shared version list");
        let list: serde_json::Value = serde_json::from_str(&text).expect("the version list is JSON");
        let of = |k: &str| -> Vec<String> {
            list[k].as_array().unwrap_or_else(|| panic!("the version list has no {k:?}")).iter().map(|v| v.as_str().unwrap().to_string()).collect()
        };
        let (shown, hidden) = (of("shown"), of("hidden"));
        assert!(shown.len() >= 5 && hidden.len() >= 3, "the shared version list is nearly empty");
        for v in &shown {
            assert!(wip_shown(v), "{v:?} is unfinished, so the warning must show");
        }
        for v in &hidden {
            assert!(!wip_shown(v), "{v:?} is a finished release, so the warning must not show");
        }
    }

    #[test]
    fn the_running_version_shows_the_warning_until_one_point_oh() {
        // Pins today's state so a reader sees which way the build is: 0.x shows it. The day the
        // version reaches 1.0 this test fails on purpose, to make that a decision and not a surprise:
        // delete it then, with the warning, in the same piece of work.
        assert!(wip_shown(VERSION), "version {VERSION} hides the warning: is this 1.0?");
    }

    #[test]
    fn the_strip_is_on_every_app_page_and_never_in_the_world() {
        assert!(!shown_on(GuiPage::None), "the first-person world must not carry the strip");
        for &page in crate::gui::dispatch::ALL_PAGES {
            if page != GuiPage::None {
                assert!(shown_on(page), "{page:?} is a page a person reads, so the strip belongs on it");
            }
        }
    }

    /// Drawn for real under a headless context: on a page the strip takes room at the bottom of the
    /// window (what is left for the page ends above it); in the world, or on a 1.0 build, it takes none.
    #[test]
    fn the_strip_takes_room_on_a_page_and_none_in_the_world_or_after_one_point_oh() {
        let theme = crate::gui::theme::load_theme();
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        let left_for_page = |page: GuiPage, version: &str| -> f32 {
            let ctx = crate::gui::headless::context();
            crate::gui::install_fonts(&ctx);
            theme.apply_to_egui(&ctx);
            let mut state = GuiState::default();
            state.shell.active_page = page;
            let mut bottom = 0.0;
            for _ in 0..2 {
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let _ = ctx.run_pass(input, |ctx| {
                    draw_for_version(ctx, &theme, &mut state, version);
                    bottom = ctx.root_ui(|r| r.available_rect_before_wrap()).bottom();
                });
            }
            bottom
        };
        let on_page = left_for_page(GuiPage::Humanity, "0.1547.0");
        assert!(on_page < screen.bottom() - 10.0, "the warning took no room on a page: the page ends at {on_page}");
        assert!(on_page > screen.bottom() - 80.0, "the warning is taller than a line or two: the page ends at {on_page}");
        assert_eq!(left_for_page(GuiPage::None, "0.1547.0"), screen.bottom(), "the warning drew in the first-person world");
        assert_eq!(left_for_page(GuiPage::Humanity, "1.0.0"), screen.bottom(), "the warning drew on a 1.0 build");
    }

    /// Windows over a page stand on the warning, never over it (2026-10-30): `height` is the
    /// strip's real height on a page and 0 in the world, a tall dialog is kept above it
    /// (`widgets::dialog`, constrained to `room_above`), and the lowest toast stands its 48 points
    /// above it. Drawn for real, headless, in lib.rs's order: the strip, then the windows.
    ///
    /// Seen red 2026-10-30 with `height` answering 0 (egui's own anchoring, as before): the dialog
    /// ran into the strip and the toast stood 24 points above it.
    #[test]
    fn windows_stand_on_the_strip() {
        let theme = crate::gui::theme::load_theme();
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        let run = |page: GuiPage| -> (f32, f32, egui::Rect, egui::Rect) {
            let ctx = crate::gui::headless::context();
            crate::gui::install_fonts(&ctx);
            theme.apply_to_egui(&ctx);
            let mut state = GuiState::default();
            state.shell.active_page = page;
            state.shell.pending_toasts.push(("Saved".into(), crate::gui::ToastKind::Info));
            let (mut strip_top, mut h) = (0.0, 0.0);
            for _ in 0..3 {
                let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
                let _ = ctx.run_pass(input, |ctx| {
                    draw_for_version(ctx, &theme, &mut state, "0.0.0-test");
                    strip_top = ctx.root_ui(|r| r.available_rect_before_wrap()).bottom();
                    h = height(ctx);
                    let mut open = true;
                    crate::gui::widgets::dialog::dialog_scrolling(ctx, &theme, "tall_dialog", "Tall", &mut open, |ui| {
                        for i in 0..80 {
                            ui.label(format!("line {i}"));
                        }
                    });
                    crate::gui::widgets::draw_toasts(ctx, &theme, &mut state);
                });
            }
            let dialog = ctx.memory(|m| m.area_rect(egui::Id::unique("tall_dialog"))).expect("the dialog drew");
            let toast = *crate::gui::widgets::toast_rects(&ctx).first().expect("the toast drew");
            (strip_top, h, dialog, toast)
        };
        let (strip_top, h, dialog, toast) = run(GuiPage::Humanity);
        assert!(strip_top < screen.bottom() - 10.0, "the strip drew on a page");
        let toast_wrong = toast.bottom() > strip_top - 47.5;
        assert!(dialog.bottom() <= strip_top + 0.5, "the dialog ({dialog:?}) runs into the strip at {strip_top} (and the toast is {})", if toast_wrong { "too low too" } else { "fine" });
        assert!(!toast_wrong, "the toast ({toast:?}) stands less than 48 above the strip at {strip_top}");
        assert!((screen.bottom() - strip_top - h).abs() < 0.5, "height {h} is the strip's (its top at {strip_top})");
        // In the world there is no strip, so nothing moves.
        let (world_bottom, world_h, _, world_toast) = run(GuiPage::None);
        assert_eq!(world_h, 0.0);
        assert_eq!(world_bottom, screen.bottom());
        assert!((world_toast.bottom() - (screen.bottom() - 48.0)).abs() < 0.5, "{world_toast:?}");
    }

    /// The link must lead somewhere: the shipped Library has the page it opens.
    #[test]
    fn what_this_means_opens_a_document_the_library_ships() {
        let lib = crate::gui::load_library(std::path::Path::new("data"));
        let found = lib
            .sections
            .iter()
            .flat_map(|s| s.categories.iter())
            .flat_map(|c| c.entries.iter())
            .any(|e| e.slug == DETAILS_SLUG);
        assert!(found, "data/library/ has no {DETAILS_SLUG:?}: run node scripts/build-library.js, or fix the slug");
        let mut state = GuiState::default();
        state.tools.library = lib.sections;
        state.shell.active_page = GuiPage::Humanity;
        let ctx = crate::gui::headless::context();
        open_details(&ctx, &mut state);
        assert_eq!(state.shell.active_page, GuiPage::Library);
        assert_eq!(crate::gui::pages::library::shown_doc(&state).as_deref(), Some(DETAILS_SLUG));
    }

    /// During the first-run setup (the title screen before `onboarding_complete`) What this means
    /// must not lead out of it: the Library page carries the top menu, a way into the whole app
    /// before the person has an identity. It opens the same document in a window over the setup
    /// instead, and Close puts the setup back as it was.
    ///
    /// Seen red 2026-10-30: the link pushed the Library page from the setup.
    #[test]
    fn what_this_means_stays_inside_the_first_run_setup() {
        let lib = crate::gui::load_library(std::path::Path::new("data"));
        let mut state = GuiState::default();
        state.tools.library = lib.sections;
        state.shell.active_page = GuiPage::Title;
        state.shell.onboarding_complete = false;
        let ctx = crate::gui::headless::context();
        open_details(&ctx, &mut state);
        assert_eq!(state.shell.active_page, GuiPage::Title, "the setup is still what shows");
        assert!(state.shell.history.is_empty(), "and nothing was made a step to come back to");
        assert!(details_window_open(&ctx), "the document opened in a window over the setup");
        // Drawn headless: the window shows the document's own words, then Close shuts it.
        let theme = crate::gui::theme::load_theme();
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1280.0, 720.0));
        for _ in 0..2 {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| draw_for_version(ctx, &theme, &mut state, "0.0.0-test"));
        }
        assert!(ctx.memory(|m| m.area_rect(egui::Id::unique(DETAILS_WINDOW))).is_some(), "the window drew");
        close_details_window(&ctx);
        assert!(!details_window_open(&ctx));
        // Once the setup is done the link is the Library page again (the test above).
        state.shell.onboarding_complete = true;
        open_details(&ctx, &mut state);
        assert_eq!(state.shell.active_page, GuiPage::Library);
    }

    /// On a phone held upright (the operator's, 412 points wide, the phone's touch sizes on) the
    /// warning stays a few lines tall: its words take the strip's width, its controls a row under
    /// them. Red on 2026-11-27 (tests/snapshots/phone_settings.png): the controls stood beside the
    /// words and left them a column about 65 points wide, 15 lines, and the strip took about 245 of
    /// the phone's 915 points on every page.
    #[test]
    fn on_a_phone_held_upright_the_warning_stays_a_few_lines_tall() {
        let theme = crate::gui::theme::load_theme();
        let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(412.0, 915.0));
        let ctx = crate::gui::headless::context();
        crate::gui::install_fonts(&ctx);
        theme.apply_to_egui(&ctx);
        theme.touch_style(&ctx);
        let mut state = GuiState::default();
        state.shell.onboarding_complete = true;
        state.shell.active_page = GuiPage::Settings;
        let mut bottom = 0.0;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(screen), ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| {
                draw_for_version(ctx, &theme, &mut state, "0.1547.0");
                bottom = ctx.root_ui(|r| r.available_rect_before_wrap()).bottom();
            });
        }
        let taken = screen.bottom() - bottom;
        // Four lines of its words, a finger-tall row of controls and the margins: about 120 points,
        // under a seventh of the phone's height.
        assert!(taken > 10.0, "the warning took no room on a phone: {taken}");
        assert!(taken <= 130.0, "the warning takes {taken:.0} of the phone's 915 points (at most 130: its words the whole width, its controls under them)");
    }
}
