//! Keyboard and screen-reader checks of the desktop app's pages (the WCAG 2.1 AA
//! audit, docs/design/wcag-audit-2026-10-23.md), run headless with no GPU.
//!
//! For each page converted by the ELI5 pass, press Tab over and over, the way a
//! person who cannot use a mouse moves through the page, and record every stop:
//!  - REACHABLE (2.1.1): Tab stops on the page's controls at all, and comes back
//!    round to the first one (no trap, 2.1.2).
//!  - NAMED (4.1.2): each stop tells assistive technology what it is
//!    (`OutputEvent::FocusGained` with a label, or, for a ComboBox with a label
//!    since egui 0.33, the label AccessKit names it by). A text box is named by the
//!    label beside it, which egui exposes only through AccessKit, so text boxes
//!    are counted apart.
//!  - HINTED ON FOCUS (1.4.13, and the ELI5 mandate): the control's plain-language
//!    hint shows while it has keyboard focus, not only under a mouse pointer.
//!
//! The counts are printed (`just test-lib a11y_ -- --nocapture`) and asserted
//! for the converted pages: every stop named, every named stop hinted.

use crate::gui::dispatch::draw_tool_page;
use crate::gui::theme::load_theme;
use crate::gui::{GuiPage, GuiState};

struct Stop {
    id: egui::Id,
    role: Option<egui::Role>,
    label: String,
    hinted: bool,
}

fn tab_walk(page: GuiPage, max: usize) -> Vec<Stop> {
    let mut state = GuiState::default();
    // The Notes page shows the notes only for an unlocked identity (they are kept encrypted per
    // identity since BUG-533); locked, it is one notice with nothing to reach. So it is walked
    // unlocked, the page a person with an identity uses (under a test the page reads no file).
    if page == GuiPage::Notes {
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.profile.profile_public_key = "ab".repeat(32);
    }
    tab_walk_of(max, state, |ctx, theme, state| {
        draw_tool_page(ctx, page, theme, state);
    })
}

/// [`tab_walk`] over whatever `draw` draws, from `state`.
fn tab_walk_of(max: usize, state: GuiState, mut draw: impl FnMut(&egui::Context, &mut crate::gui::theme::Theme, &mut GuiState)) -> Vec<Stop> {
    let mut state = state;
    let mut theme = load_theme();
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    theme.apply_to_egui(&ctx);
    // The screen-reader tree, for the names egui gives only there (`labelled_name`).
    ctx.enable_accesskit();
    ctx.global_style_mut(|s| {
        s.interaction.tooltip_delay = 0.0;
        s.interaction.show_tooltips_only_when_still = false;
    });
    let screen = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1600.0, 1000.0));
    let mut frame = |events: Vec<egui::Event>, state: &mut GuiState| -> egui::FullOutput {
        let input = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        ctx.run_pass(input, |ctx| {
            draw(ctx, &mut theme, state);
        })
    };
    let tab = || {
        vec![
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: true, repeat: false, modifiers: egui::Modifiers::NONE },
            egui::Event::Key { key: egui::Key::Tab, physical_key: None, pressed: false, repeat: false, modifiers: egui::Modifiers::NONE },
        ]
    };
    for _ in 0..3 {
        frame(Vec::new(), &mut state);
    }
    let mut stops: Vec<Stop> = Vec::new();
    for _ in 0..max {
        let out = frame(tab(), &mut state);
        let Some(id) = ctx.memory(|m| m.focused()) else { break };
        if stops.first().is_some_and(|s| s.id == id) {
            break; // round again: the walk is complete
        }
        let info = out.platform_output.events.iter().find_map(|e| match e {
            egui::output::OutputEvent::FocusGained(i) => Some(i.clone()),
            _ => None,
        });
        let label = info.as_ref().and_then(|i| i.label.clone()).filter(|l| !l.trim().is_empty()).unwrap_or_else(|| labelled_name(&out, id));
        // One quiet frame for the hint to come up under focus.
        frame(Vec::new(), &mut state);
        let hinted = !crate::gui::widgets::hint::audit::up(&ctx).is_empty();
        stops.push(Stop {
            id,
            role: info.as_ref().map(|i| i.role),
            label,
            hinted,
        });
    }
    stops
}

/// The name the screen-reader tree gives widget `id` through the labels it is labelled by: since
/// egui 0.33 a ComboBox with a label (`ComboBox::new(id, label)`) is named only that way, its own
/// `WidgetInfo` carrying just the chosen value. Empty when it has none.
fn labelled_name(out: &egui::FullOutput, id: egui::Id) -> String {
    let Some(update) = &out.platform_output.accesskit_update else { return String::new() };
    let node = |n: egui::accesskit::NodeId| update.nodes.iter().find(|(k, _)| *k == n).map(|(_, node)| node);
    let Some(widget) = node(id.accesskit_id()) else { return String::new() };
    let names: Vec<&str> = widget.labelled_by().iter().filter_map(|&l| node(l)).filter_map(|l| l.value().or(l.label())).collect();
    names.join(" ")
}

/// The pages the ELI5 pass converted (words by key, a hint on every control).
const CONVERTED: &[GuiPage] = &[
    GuiPage::Calculator,
    GuiPage::Music,
    GuiPage::Notes,
    GuiPage::Tasks,
    GuiPage::Calendar,
    GuiPage::Laws,
    GuiPage::Wallet,
    GuiPage::Donate,
    GuiPage::BugReport,
    GuiPage::Orgs,
    GuiPage::Governance,
    GuiPage::Humanity,
    GuiPage::Market,
];

/// Tab stops that tell assistive technology no name, counted 2026-10-24 (the audit,
/// docs/design/wcag-audit-2026-10-23.md): mostly rows and cells painted by hand
/// (`Sense::click` on an area: the Laws rule rows, the Calendar days) and lists made
/// with `ComboBox::from_id_salt`, which has no label. A RATCHET: more fails; fewer
/// prints the number to lower it to. A page not listed has none.
const UNNAMED_TODAY: &[(GuiPage, usize)] = &[
    (GuiPage::BugReport, 2),
    // Calendar, Crafting, Humanity, Market, Music and Notes left the list on 2026-12-07, and Laws
    // went from 191 to 189: their unnamed stops were the edges of resizable panels, which egui
    // reported with no type and no name until 0.37 named them "Resize panel" (role Splitter).
    // Calendar's day cells are named since 2026-11-28 (BUG-429).
    (GuiPage::Laws, 189),
];

/// Pages whose controls all come from data a test's fresh GuiState does not load
/// (Donate's giving routes, links and charities are read from data/donate/).
const DATA_ONLY: &[GuiPage] = &[GuiPage::Donate];

#[test]
fn a11y_converted_pages_are_reachable_named_and_hinted_by_keyboard() {
    let mut bad = Vec::new();
    for &page in CONVERTED {
        let stops = tab_walk(page, 400);
        let text_boxes = stops.iter().filter(|s| s.role == Some(egui::Role::TextInput)).count();
        let unnamed: Vec<&Stop> = stops.iter().filter(|s| s.role != Some(egui::Role::TextInput) && s.label.trim().is_empty()).collect();
        // A text box keeps the keyboard for typing, so its hint shows under the pointer only
        // (widgets::hint::show_on_focus); it is named by the row beside it.
        let unhinted: Vec<&Stop> = stops
            .iter()
            .filter(|s| s.role != Some(egui::Role::TextInput) && !s.label.trim().is_empty() && !s.hinted)
            .collect();
        println!(
            "{page:?}: {} Tab stops, {} text boxes, {} unnamed, {} without a hint on focus",
            stops.len(),
            text_boxes,
            unnamed.len(),
            unhinted.len()
        );
        if stops.is_empty() && !DATA_ONLY.contains(&page) {
            bad.push(format!("{page:?}: Tab reaches nothing"));
        }
        let budget = UNNAMED_TODAY.iter().find(|(p, _)| *p == page).map_or(0, |(_, n)| *n);
        if unnamed.len() > budget {
            let kinds: Vec<String> = unnamed.iter().map(|s| format!("{:?}", s.role)).collect();
            bad.push(format!("{page:?}: {} stops have no name, {budget} allowed ({})", unnamed.len(), kinds.join(", ")));
        } else if unnamed.len() < budget {
            println!("  RATCHET: {page:?} has {} unnamed stops; lower UNNAMED_TODAY to {}", unnamed.len(), unnamed.len());
        }
        for s in unhinted {
            bad.push(format!("{page:?}: \"{}\" shows no hint on keyboard focus", s.label));
        }
    }
    assert!(bad.is_empty(), "\n{}\n", bad.join("\n"));
}

/// THE TOP MENU'S TAB WALK (navigation rung 2, 2026-11-03; docs/design/navigation.md section 12):
/// on the Chat page, Tab reaches every button of both rows in order (the eight categories, the
/// language button, the Aa switch, then the second row's pages), then the notices bell, and comes round; every stop
/// tells assistive technology its name (its words, also in icons-only mode) and shows its hint on
/// focus. Back and Forward have nowhere to go on a fresh page, so they are not stops (they say why
/// under the pointer).
///
/// Seen red 2026-11-03 with the category buttons drawn without `named` (no widget_info): "the menu's
/// stops are its buttons, named (Both); left: [\"\", \"\", \"\", \"\", \"\", \"\", \"\", \"\", \"Button
/// style\", \"Watch\", ...". Its first run on the finished rows found a nameless stop of the
/// menu's own: "then the notices bell, and round again; left: 15, right: 14", the stops ending
/// [\"Guilds\", \"\", \"Notices\"]: the bell's egui Area, which senses a click (so takes Tab) unless told
/// otherwise; the bell's and help's Areas sense hover only since.
#[test]
fn a11y_the_top_menu_names_and_hints_every_stop() {
    use humanity_core::i18n::{t, t_dyn};
    let menu = crate::gui::navigation::menu();
    let chat = menu.desktop.iter().find(|c| c.id == "chat").expect("Chat");
    let mut want: Vec<String> = menu.desktop.iter().map(|c| t_dyn(&c.button.label).to_string()).collect();
    want.push(crate::gui::pages::menu::language_button::name());
    want.push(crate::gui::pages::menu::size_button::name(crate::gui::font_size::DEFAULT_PERCENT));
    want.push(t("nav.display_mode").to_string());
    want.extend(chat.items.iter().map(|b| t_dyn(&b.label).to_string()));
    for mode in [crate::gui::NavDisplayMode::Both, crate::gui::NavDisplayMode::IconOnly] {
        let mut state = GuiState::default();
        state.shell.active_page = GuiPage::Chat;
        state.shell.nav.display = mode;
        let stops = tab_walk_of(60, state, |ctx, theme, state| {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
        });
        let names: Vec<String> = stops.iter().map(|s| s.label.clone()).collect();
        println!("the top menu ({mode:?}): {} Tab stops: {names:?}", stops.len());
        assert_eq!(names[..want.len()].to_vec(), want, "the menu's stops are its buttons, named ({mode:?})");
        assert_eq!(stops.len(), want.len() + 1, "then the notices bell, and round again: {names:?}");
        assert!(!names[want.len()].trim().is_empty(), "the bell is named");
        let unhinted: Vec<&str> = stops.iter().filter(|s| !s.hinted).map(|s| s.label.as_str()).collect();
        assert!(unhinted.is_empty(), "every stop shows its hint on keyboard focus ({mode:?}): {unhinted:?}");
    }
}

/// THE ONE-ROW BAR'S TAB WALK (docs/design/navigation-redesign.md section 3, Focus, 2026-11-30): on
/// Notes with somewhere to go Back to, Tab reaches Back, the Menu button, the breadcrumb's Home and
/// its parent (Apps; the page on screen is not a button and is no stop), then the bell, and comes
/// round; each stop named, the Menu button with what it opens, and each showing its hint on focus.
/// Forward has nowhere to go, so it is no stop. Then the Menu page itself: every row and radio a
/// named stop with its hint. Seen red 2026-11-30 with the Menu button's name left off: "the bar's
/// stops, in order; left: [\"Back\", \"\", \"Home\", \"Apps\"]"; and, its first run, with the Menu
/// page's scroll area unnamed: "every stop of the Menu page is named: [\"stop 1 after
/// Some(\\\"Back\\\"): None\", \"stop 52 after Some(\\\"Two rows\\\"): None\"]" (named since by
/// `name_scroll_area`).
#[test]
fn a11y_the_one_row_bar_and_the_menu_page_name_and_hint_every_stop() {
    use humanity_core::i18n::t;
    let mut state = GuiState::default();
    state.go(GuiPage::Apps, crate::gui::How::Replace);
    state.go(GuiPage::Notes, crate::gui::How::Beside);
    state.shell.nav.top_bar = Some(crate::gui::pages::menu::prefs::TopBar::Menu);
    let stops = tab_walk_of(30, state, |ctx, theme, state| {
        crate::gui::pages::escape_menu::draw_nav_bar(ctx, theme, state);
    });
    let names: Vec<String> = stops.iter().map(|s| s.label.clone()).collect();
    println!("the one-row bar: {} Tab stops: {names:?}", stops.len());
    let want: Vec<String> = [t("nav.back"), t("nav.menu_name"), t("nav.breadcrumb_home"), t("nav.apps")].iter().map(|s| s.to_string()).collect();
    assert_eq!(names[..want.len().min(names.len())].to_vec(), want, "the bar's stops, in order");
    assert_eq!(stops.len(), want.len() + 1, "then the notices bell, and round again: {names:?}");
    assert!(!names[want.len()].trim().is_empty(), "the bell is named");
    let unhinted: Vec<&str> = stops.iter().filter(|s| !s.hinted).map(|s| s.label.as_str()).collect();
    assert!(unhinted.is_empty(), "every stop of the bar shows its hint on keyboard focus: {unhinted:?}");

    let mut state = GuiState::default();
    state.go(GuiPage::Notes, crate::gui::How::Replace);
    state.go(GuiPage::Menu, crate::gui::How::From);
    let stops = tab_walk_of(200, state, |ctx, theme, state| {
        draw_tool_page(ctx, GuiPage::Menu, theme, state);
    });
    let menu = crate::gui::navigation::menu();
    let pages: usize = menu.desktop.iter().map(|c| 1 + c.items.len()).sum();
    let unnamed_kinds: Vec<String> = stops.iter().enumerate().filter(|(_, s)| s.label.trim().is_empty()).map(|(i, s)| format!("stop {i} after {:?}: {:?}", stops.get(i.wrapping_sub(1)).map(|p| p.label.as_str()), s.role)).collect();
    let unnamed = unnamed_kinds.len();
    let unhinted: Vec<&str> = stops.iter().filter(|s| !s.hinted).map(|s| s.label.as_str()).collect();
    println!("the Menu page: {} Tab stops for {pages} pages", stops.len());
    assert!(stops.len() >= pages, "every page's row is a stop: {} of {pages}", stops.len());
    assert_eq!(unnamed, 0, "every stop of the Menu page is named: {unnamed_kinds:?}");
    assert!(unhinted.is_empty(), "every stop of the Menu page shows its hint on keyboard focus: {unhinted:?}");
}
