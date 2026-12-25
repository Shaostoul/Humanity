// Child of widgets/single_column.rs (#[path]): the column stands in the middle, measured from what is
// drawn, on every page docs/PAGES.md lists as single-column. Each test was seen red once; what it saw is
// at the test.

use super::*;
use crate::gui::pages::menu::prefs::TopBar;
use crate::gui::{GuiPage, GuiState};
use egui::{vec2, Vec2};

/// The window the operator was looking at, a common one and his whole screen, each 1,410 points tall.
const WIDTHS: [f32; 3] = [1280.0, 1920.0, 2560.0];

fn app() -> (egui::Context, Theme) {
    let ctx = crate::gui::headless::context();
    crate::gui::install_fonts(&ctx);
    let theme = crate::gui::theme::load_theme();
    theme.apply_to_egui(&ctx);
    ctx.all_styles_mut(|s| {
        s.animation_time = 0.0;
        // egui's fade over the end of a list that goes on is as wide as the page, not its column.
        s.spacing.scroll.fade.strength = 0.0;
    });
    (ctx, theme)
}

/// A page's own room, left to right (what the corner menus leave it), and the extent of what the page
/// draws in it.
struct Seen {
    room: egui::Rangef,
    drawn: egui::Rangef,
}

/// Where a shape is solid: a soft box's fade past its edges (mission.rs quiet_card) holds nothing to read.
fn solid(shape: &egui::Shape) -> Rect {
    match shape {
        egui::Shape::Vec(all) => all.iter().map(solid).fold(Rect::NOTHING, Rect::union),
        egui::Shape::Rect(r) if r.blur_width > 0.0 => Rect::NOTHING,
        _ => shape.visual_bounding_rect(),
    }
}

fn extent(out: &egui::FullOutput, room: egui::Rangef) -> egui::Rangef {
    let mut drawn = egui::Rangef::NOTHING;
    for s in &out.shapes {
        // The page draws in clips as wide as its room, or narrower (a list in it); the corners and the bars
        // in the window's or their own, the tab row in a low one.
        let c = s.clip_rect;
        if c.height() < 300.0 || c.left() < room.min - 1.0 || c.right() > room.max + 1.0 {
            continue;
        }
        let r = solid(&s.shape).intersect(c);
        // Not the page's own ground, which fills the room, nor its scroll bar at the right edge.
        let ground = r.width() > room.span() - 2.0 && r.height() > 300.0;
        if r.is_positive() && !ground && r.left() < room.max - 40.0 {
            drawn = egui::Rangef::new(drawn.min.min(r.left()), drawn.max.max(r.right()));
        }
    }
    drawn
}

/// `page` between the four corners as the app draws it, `size` points big, nothing loaded in it.
fn page(page: GuiPage, size: Vec2) -> Seen {
    page_with(page, size, |_| {})
}

/// The same with what `fill` puts in the app's state first.
fn page_with(page: GuiPage, size: Vec2, fill: impl FnOnce(&mut GuiState)) -> Seen {
    let (ctx, mut theme) = app();
    let mut state = GuiState::default();
    state.servers.server_url = "http://127.0.0.1:9".into(); // a closed port on this computer: no network
    state.governance.civ_stats_loaded = true;
    state.shell.nav.top_bar = Some(TopBar::Corners);
    state.shell.active_page = page;
    fill(&mut state);
    let mut room = egui::Rangef::NOTHING;
    let mut out = egui::FullOutput::default();
    for _ in 0..3 {
        let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, size)), ..Default::default() };
        out = ctx.run_pass(input, |ctx| {
            crate::gui::pages::escape_menu::draw_nav_bar(ctx, &mut theme, &mut state);
            room = ctx.root_ui(|root| root.available_rect_before_wrap().x_range());
            crate::gui::dispatch::draw_tool_page(ctx, page, &mut theme, &mut state);
        });
    }
    Seen { drawn: extent(&out, room), room }
}

/// The app's pages in docs/PAGES.md's table of single-column pages: the `GuiPage` names in its App column.
fn listed() -> Vec<GuiPage> {
    let doc = std::fs::read_to_string(concat!(env!("HUMANITY_REPO_ROOT"), "/docs/PAGES.md")).expect("docs/PAGES.md");
    let from = doc.find("### The pages that are one column").expect("the table's heading");
    let part = &doc[from..];
    let part = &part[..part[4..].find("\n### ").map_or(part.len(), |i| i + 4)];
    let names: Vec<&str> = part.lines().filter(|l| l.starts_with("| ")).filter_map(|l| l.split('|').nth(2)).map(|c| c.trim().trim_matches('`')).collect();
    crate::gui::dispatch::ALL_PAGES.iter().copied().filter(|p| names.contains(&format!("{p:?}").as_str())).collect()
}

/// EVERY SINGLE-COLUMN PAGE STANDS IN THE MIDDLE (2026-12-23, the operator of Mission: "Can we center the
/// block here?"): at 1280, 1920 and 2560 wide, nothing a page draws is outside its column, the column
/// starts where the middle says, and Mission, whose accent line runs the column's whole width, has the
/// same gap left and right of it.
///
/// Seen red 2026-12-23 with the column at the room's left edge, every page at every width named:
/// "Humanity at 1280: drawn 54 to 914, its column 210 to 1070".
#[test]
fn every_single_column_page_stands_in_the_middle() {
    let theme = crate::gui::theme::load_theme();
    let pages = listed();
    assert!(pages.len() >= 15, "docs/PAGES.md lists the app's single-column pages: {pages:?}");
    let mut wrong = Vec::new();
    for w in WIDTHS {
        for &p in &pages {
            let Seen { room, drawn } = page(p, vec2(w, 1410.0));
            let left = room.center() - theme.column_width * 0.5;
            let right = room.center() + theme.column_width * 0.5;
            // A card's edge is drawn half its width outside its rectangle: 2 points of slack.
            if (drawn.min - left).abs() > 2.0 || drawn.max > right + 2.0 {
                wrong.push(format!("{p:?} at {w}: drawn {:.0} to {:.0}, its column {left:.0} to {right:.0}", drawn.min, drawn.max));
            }
            if p == GuiPage::Mission && ((drawn.min - room.min) - (room.max - drawn.max)).abs() > 2.0 {
                wrong.push(format!("Mission at {w}: {:.0} left of it, {:.0} right of it", drawn.min - room.min, room.max - drawn.max));
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// A FULL PAGE KEEPS INSIDE ITS COLUMN TOO: an empty page has no table in it, so the two whose tables ran
/// past the column (2026-12-23, seen in the pictures of the change: the Wallet's list of transactions by 87
/// points, Server settings' channels by 170) are drawn with a transaction, and with a channel as its owner.
///
/// Seen red 2026-12-23 with the list's old least width back and the channels' Name box 200 points wider:
/// "Wallet is drawn 947 wide, its column is 860" and "ServerSettings is drawn 1033 wide, its column is 860".
#[test]
fn a_page_with_a_table_in_it_keeps_inside_its_column() {
    use crate::gui::{ChatChannel, ChatUser, WalletTransaction};
    let theme = crate::gui::theme::load_theme();
    let mut wrong = Vec::new();
    let mut look = |p: GuiPage, fill: &dyn Fn(&mut GuiState)| {
        let Seen { drawn, .. } = page_with(p, vec2(1280.0, 9000.0), |s| fill(s)); // tall: what is below the window's edge is not drawn
        if !(drawn.span() > 0.0 && drawn.span() <= theme.column_width + 2.0) {
            wrong.push(format!("{p:?} is drawn {:.0} wide, its column is {:.0}", drawn.span(), theme.column_width));
        }
    };
    look(GuiPage::Wallet, &|s| {
        s.market.wallet_address = "7xKQ9fAb".into();
        s.market.wallet_transactions = vec![WalletTransaction { signature: "5gH7kQ2mNp8rTz".into(), direction: "Sent".into(), amount: 12.4, counterparty: "Ada".into(), timestamp: "2026-06-20 14:33".into() }];
    });
    look(GuiPage::ServerSettings, &|s| {
        s.profile.profile_public_key = "ab".into();
        s.chat.chat_users.push(ChatUser { name: "Me".into(), public_key: "ab".into(), role: "owner".into(), status: "online".into() });
        for id in ["announcements", "global", "garden"] {
            s.chat.chat_channels.push(ChatChannel { id: id.into(), name: id.into(), ..Default::default() });
        }
    });
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// ON A NARROW WINDOW THE COLUMN TAKES THE ROOM THERE IS, with the page's own margin on each side.
///
/// Seen red 2026-12-23 with the column 860 points wide whatever the room: "margins 0 and 0, not 6".
#[test]
fn on_a_narrow_window_the_column_fills_the_page() {
    let theme = crate::gui::theme::load_theme();
    let Seen { room, drawn } = page(GuiPage::Mission, vec2(700.0, 900.0));
    let (left, right) = (drawn.min - room.min, room.max - drawn.max);
    assert!((left - theme.card_padding).abs() <= 1.0 && (right - theme.card_padding).abs() <= 1.0, "margins {left} and {right}, not {}", theme.card_padding);
}

/// NO JUMP WHEN THE SCROLL BAR APPEARS: a page longer than its window has its column where a short one
/// has it.
///
/// Seen red 2026-12-23 with a scroll bar that takes room of its own: "short and long", 414 to 1274 on the
/// short page and 404 to 1264 on the long one; and with the column at the left edge: "860 points in the
/// middle of 1280", (6.0, 866.0) for (210.0, 1070.0).
#[test]
fn a_long_page_and_a_short_one_have_their_column_in_one_place() {
    let place = |lines: usize| {
        let (ctx, theme) = app();
        let mut at = Rect::NOTHING;
        for _ in 0..3 {
            let input = egui::RawInput { screen_rect: Some(Rect::from_min_size(egui::Pos2::ZERO, vec2(1280.0, 600.0))), ..Default::default() };
            let _ = ctx.run_pass(input, |ctx| {
                ctx.root_ui(|root| {
                    egui::CentralPanel::default().frame(crate::gui::widgets::page_frame(&theme)).show(root, |ui| {
                        scroll(ui, &theme, "a_page", true, |ui| {
                            at = ui.max_rect();
                            for i in 0..lines {
                                ui.label(format!("line {i}"));
                            }
                        });
                    });
                });
            });
        }
        at.x_range()
    };
    let short = place(2);
    assert_eq!(short, place(400), "short and long");
    assert_eq!((short.min, short.max), (210.0, 1070.0), "860 points in the middle of 1280");
}
