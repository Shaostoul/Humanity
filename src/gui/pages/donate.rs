//! The Donate page (2027-01-01: what giving is for comes first): the goal it serves, the ways to give money
//! side by side (data/donate/methods.json, Patreon first), giving without money right after them
//! (data/donate/page.json, then give_made.rs), the server's own goal and addresses, its Money part
//! (pages/money.rs), endorsed charities, the questions, and the licences last. The web page
//! (web/pages/donate-app.js) reads the same four data files;
//! tests/page_parity_lint.rs checks that both sides call the reads.
//!
//! What people give the maintainer is a tip, in words and in code (operator, 2026-12-23: "Let's go with
//! tips"); "donate" stays the page's name and the charities' word.
//!
//! Supports dynamic addresses for tips from server config (funding.addresses array)
//! with fallback to local config for offline mode.

use egui::{Color32, Frame, RichText, CornerRadius, Vec2};
use crate::gui::GuiState;
use crate::gui::theme::Theme;
use crate::gui::widgets;
use crate::gui::{GuiPage, How};
use humanity_core::i18n::{t, t_dyn, t_marked, tf};
use crate::gui::widgets::{cards, icons, press_tiles, with_hint, Hint};
use std::cell::RefCell;

/// A way to send a tip -- built dynamically from config.
struct TipSource {
    network: String,
    label: String,
    value: String,
    is_url: bool,
    icon_abbrev: String,
    icon_color: Color32,
}

/// Map network name to an icon color.
fn network_color(name: &str) -> Color32 {
    let lower = name.to_lowercase();
    if lower.contains("github") { return Color32::from_rgb(110, 84, 148); } // theme-exempt: GitHub brand color, third-party identity, not a design token
    if lower.contains("solana") { return Color32::from_rgb(153, 69, 255); } // theme-exempt: Solana brand color, third-party identity, not a design token
    if lower.contains("bitcoin") || lower.contains("btc") { return Color32::from_rgb(247, 147, 26); } // theme-exempt: Bitcoin brand color, third-party identity, not a design token
    if lower.contains("ethereum") || lower.contains("eth") { return Color32::from_rgb(98, 126, 234); } // theme-exempt: Ethereum brand color, third-party identity, not a design token
    if lower.contains("monero") || lower.contains("xmr") { return Color32::from_rgb(255, 102, 0); } // theme-exempt: Monero brand color, third-party identity, not a design token
    if lower.contains("litecoin") || lower.contains("ltc") { return Color32::from_rgb(191, 187, 187); } // theme-exempt: Litecoin brand color, third-party identity, not a design token
    if lower.contains("polygon") || lower.contains("matic") { return Color32::from_rgb(130, 71, 229); } // theme-exempt: Polygon brand color, third-party identity, not a design token
    if lower.contains("cardano") || lower.contains("ada") { return Color32::from_rgb(0, 51, 173); } // theme-exempt: Cardano brand color, third-party identity, not a design token
    if lower.contains("dogecoin") || lower.contains("doge") { return Color32::from_rgb(194, 166, 51); } // theme-exempt: Dogecoin brand color, third-party identity, not a design token
    Color32::from_rgb(74, 153, 153) // theme-exempt: neutral fallback in the brand-color lookup for an unrecognized network (default teal)
}

/// Extract abbreviation from network name, e.g. "Solana (SOL)" -> "SOL"
fn network_abbrev(name: &str) -> String {
    if let Some(start) = name.find('(') {
        if let Some(end) = name.find(')') {
            if end > start + 1 {
                return name[start + 1..end].to_string();
            }
        }
    }
    // Fallback: first 3 alpha chars uppercase
    name.chars()
        .filter(|c| c.is_alphabetic())
        .take(3)
        .collect::<String>()
        .to_uppercase()
}

/// Parse a "#rrggbb" hex color, falling back to the network-name color.
fn parse_hex_color(hex: &str, fallback: Color32) -> Color32 {
    let h = hex.trim().trim_start_matches('#');
    // Six hex digits, read whole (cutting other text two bytes at a time could panic, BUG-340).
    if h.len() == 6 && h.bytes().all(|c| c.is_ascii_hexdigit()) {
        let [_, r, g, b] = u32::from_str_radix(h, 16).unwrap_or(0).to_be_bytes();
        return Color32::from_rgb(r, g, b); // theme-exempt: color parsed from data/donate/methods.json, not a hardcoded literal
    }
    fallback
}

/// Compare links loosely: case, a trailing slash and http/https do not make two
/// different links. Mirrors `sameLink` in web/pages/donate-app.js.
fn same_link(a: &str, b: &str) -> bool {
    fn norm(u: &str) -> String {
        let l = u.trim().to_lowercase();
        let l = l.strip_prefix("https://").or_else(|| l.strip_prefix("http://")).unwrap_or(l.as_str());
        l.trim_end_matches('/').to_string()
    }
    let na = norm(a);
    !na.is_empty() && na == norm(b)
}

/// The three rules for listing an entry, the same as `fresh` in
/// web/pages/donate-app.js: it has a link or address, its network is not listed
/// already, and neither is its link. Records the network when it admits one.
fn admit(
    listed: &[TipSource],
    seen: &mut std::collections::HashSet<String>,
    network: &str,
    value: &str,
) -> bool {
    if network.is_empty() || value.trim().is_empty() || seen.contains(&network.to_lowercase()) {
        return false;
    }
    if listed.iter().any(|s| same_link(&s.value, value)) {
        return false;
    }
    seen.insert(network.to_lowercase());
    true
}

/// Every place a tip can go: the ways in data/donate/methods.json first, then the
/// CONNECTED server's own funding list (fetched from /api/server-info on connect,
/// v0.659), or failing that the locally-configured Settings list (a
/// self-hosting operator's own). Every entry passes `admit`. How many of them
/// are the page's own ways comes back too: those are drawn side by side, the
/// server's under its goal.
fn build_tip_sources(state: &GuiState) -> (Vec<TipSource>, usize) {
    let mut sources = Vec::new();
    let mut seen = std::collections::HashSet::new();

    for m in &state.governance.donate_methods {
        if !admit(&sources, &mut seen, &m.network, &m.value) { continue; }
        let color = parse_hex_color(&m.color, network_color(&m.network));
        let abbrev = if m.abbrev.is_empty() { network_abbrev(&m.network) } else { m.abbrev.clone() };
        sources.push(TipSource {
            network: m.network.clone(),
            label: m.label.clone(),
            value: m.value.clone(),
            is_url: m.kind == "url",
            icon_abbrev: abbrev,
            icon_color: color,
        });
    }

    let ways = sources.len();

    let dynamic = if !state.governance.donate_addresses_server.is_empty() {
        &state.governance.donate_addresses_server
    } else {
        &state.governance.donate_addresses
    };
    for addr in dynamic {
        if !admit(&sources, &mut seen, &addr.network, &addr.value) { continue; }
        sources.push(TipSource {
            network: addr.network.clone(),
            label: addr.label.clone(),
            value: addr.value.clone(),
            is_url: addr.addr_type == "url",
            icon_abbrev: network_abbrev(&addr.network),
            icon_color: network_color(&addr.network),
        });
    }

    (sources, ways)
}

// FAQ entries are loaded at startup from data/donate/faq.json into
// state.donate_faq (see crate::gui::load_donate_faq).

/// Local state for copied-address feedback and FAQ open state.
struct DonatePageState {
    copied_message: String,
    copied_timer: f32,
    faq_open: Vec<bool>,
}

impl Default for DonatePageState {
    fn default() -> Self {
        Self {
            copied_message: String::new(),
            copied_timer: 0.0,
            // Resized to match state.donate_faq.len() at draw time.
            faq_open: Vec::new(),
        }
    }
}

thread_local! {
    static LOCAL: RefCell<DonatePageState> = RefCell::new(DonatePageState::default());
}

fn with_local<R>(f: impl FnOnce(&mut DonatePageState) -> R) -> R {
    LOCAL.with(|s| f(&mut s.borrow_mut()))
}

/// Colored circle with a short abbreviation: the icon every card on this page uses.
fn paint_icon(ui: &mut egui::Ui, abbrev: &str, color: Color32) {
    let (icon_rect, _) = ui.allocate_exact_size(Vec2::new(44.0, 44.0), egui::Sense::hover());
    ui.painter().rect_filled(icon_rect, CornerRadius::same(22), color);
    ui.painter().text(
        icon_rect.center(),
        egui::Align2::CENTER_CENTER,
        abbrev,
        egui::FontId::proportional(12.0),
        Color32::WHITE,
    );
}

/// What a life needs, as pictures with a word under each: one row, in the middle.
fn draw_needs(ui: &mut egui::Ui, theme: &Theme, needs: &[crate::gui::DonateNeed]) {
    if needs.is_empty() {
        return;
    }
    let icon = theme.font_size_title;
    let wide = (ui.available_width() / needs.len() as f32).min(theme.font_size_body * 9.0);
    let words: Vec<_> = needs
        .iter()
        .map(|n| ui.painter().layout(t_dyn(&n.name).to_string(), egui::FontId::proportional(theme.font_size_body), theme.text_primary(), wide - theme.spacing_sm))
        .collect();
    let tall = icon + theme.spacing_xs + words.iter().map(|w| w.size().y).fold(0.0, f32::max);
    let (row, _) = ui.allocate_exact_size(Vec2::new(wide * needs.len() as f32, tall), egui::Sense::hover());
    for (i, (need, word)) in needs.iter().zip(words).enumerate() {
        let middle = row.left() + wide * (i as f32 + 0.5);
        if let Some(picture) = icons::named(&need.icon) {
            picture.paint(ui.painter(), egui::Rect::from_center_size(egui::pos2(middle, row.top() + icon / 2.0), Vec2::splat(icon)), theme.accent());
        }
        ui.painter().galley(egui::pos2(middle - word.size().x / 2.0, row.top() + icon + theme.spacing_xs), word, theme.text_primary());
    }
}

/// How many ways to give stand beside each other: four, or two by two where four do not fit, never three
/// and one left over (the web's `.donate-ways`).
fn ways_across(width: f32, least: f32, gap: f32) -> usize {
    match cards::columns_for(width, least, gap, 4) {
        3 => 2,
        n => n,
    }
}

/// The ways to give money, each the same size: the service's circle, its name, how often, and Give.
fn draw_ways(ui: &mut egui::Ui, theme: &Theme, ways: &[TipSource]) {
    let gap = theme.spacing_sm;
    let across = ways_across(ui.available_width(), theme.font_size_body * 10.5, gap);
    // The names fit one line: "GitHub Sponsors" is wider than half a phone at a heading's size.
    let name = if across == 4 { theme.font_size_heading } else { theme.font_size_body };
    cards::Grid::new("donate_ways").min_width(1.0).max_columns(across).gap(gap).show(ui, theme, ways.len(), |ui, i| {
        let way = &ways[i];
        ui.vertical_centered(|ui| {
            paint_icon(ui, &way.icon_abbrev, way.icon_color);
            ui.label(RichText::new(&way.network).size(name).color(theme.text_primary()));
            ui.label(RichText::new(&way.label).size(theme.font_size_small).color(theme.text_secondary()));
            ui.add_space(theme.spacing_xs);
            if widgets::Button::primary(t("donate.give")).full_width().hint("donate.link_open_hint").show(ui, theme) {
                ui.ctx().open_url(egui::OpenUrl::new_tab(&way.value));
            }
        });
    });
}

/// Where a way to help without money goes in this app (`app` in data/donate/page.json).
#[derive(Debug, PartialEq)]
enum Place<'a> {
    Link(&'a str),
    /// A Library document, by its slug.
    Doc(&'a str),
    /// The steps of Give something you made, under the tiles.
    GiveMade,
    Page(GuiPage),
}

/// Reads `app`; None for a place there is not.
fn place(app: &str) -> Option<Place<'_>> {
    if app.starts_with("https://") {
        return Some(Place::Link(app));
    }
    if let Some(slug) = app.strip_prefix("library/") {
        return Some(Place::Doc(slug));
    }
    if app == "give_made" {
        return Some(Place::GiveMade);
    }
    crate::gui::dispatch::page_from_id(app).map(Place::Page)
}

/// Giving without money: a tile for each thing anyone can do. True when a press opened the steps of Give
/// something you made, so the page brings them into view.
fn draw_without_money(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) -> bool {
    let free = &state.governance.donate_page.without_money;
    let tiles: Vec<press_tiles::Tile> = free
        .iter()
        .map(|w| press_tiles::Tile {
            icon: w.icon.clone(),
            ink: theme.accent(),
            big: None,
            name: t_dyn(&w.name).to_string(),
            more: t_dyn(&w.line).to_string(),
            full: None,
            tip: t_dyn(if w.app_hint.is_empty() { &w.hint } else { &w.app_hint }).to_string(),
        })
        .collect();
    let Some(i) = press_tiles::grid(ui, theme, "donate_without_money", theme.font_size_body * 17.0, &tiles) else { return false };
    let app = free[i].app.clone();
    match place(&app) {
        Some(Place::Link(url)) => ui.ctx().open_url(egui::OpenUrl::new_tab(url)),
        Some(Place::Doc(slug)) => crate::gui::bottom_strip::open_library_doc(&ui.ctx().clone(), state, slug, "hi_page.translate_hint"),
        Some(Place::Page(page)) => state.go(page, How::From),
        Some(Place::GiveMade) => {
            super::give_made::start(state);
            return true;
        }
        None => log::warn!("data/donate/page.json sends a press to {app:?}, which is no place in this app"),
    }
    false
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    let (sources, ways) = build_tip_sources(state);
    let (ways, addresses) = sources.split_at(ways);
    // The Money part (2026-12-22, pages/money.rs, docs/design/money-page.md): the connected server's
    // books. A server that publishes none, or an answer still on its way, leaves it off the page.
    crate::gui::server_books::poll(state, ctx);
    let has_money = state.governance.books.published().is_some_and(|p| !p.books.books.is_empty());

    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            widgets::single_column::scroll(ui, theme, "donate_page", state.prefs.settings.reduce_motion, |ui| {
                // Hero section
                ui.add_space(theme.spacing_lg);
                ui.vertical_centered(|ui| {
                    // Heading = the nav label ("Donate"; naming rule). Under it what giving is
                    // for, before who builds it and long before any licence (2027-01-01).
                    ui.label(
                        RichText::new(t("donate.title"))
                            .size(theme.title_size + 8.0)
                            .color(theme.text_primary()),
                    );
                    ui.label(
                        RichText::new(t("donate.subtitle"))
                            .size(theme.font_size_heading)
                            .color(theme.text_secondary()),
                    );
                    ui.add_space(theme.spacing_sm);
                    ui.label(RichText::new(t("donate.what")).size(theme.font_size_body).color(theme.text_secondary()));
                    ui.add_space(theme.spacing_md);
                    draw_needs(ui, theme, &state.governance.donate_page.needs);
                    ui.add_space(theme.spacing_md);
                    ui.label(RichText::new(t("donate.who")).size(theme.font_size_body).color(theme.text_secondary()));
                    if has_money {
                        ui.add_space(theme.spacing_sm);
                        if widgets::Button::secondary(t("books.jump")).hint("books.jump_hint").show(ui, theme) {
                            state.governance.books.view.go_to = true;
                        }
                    }
                });
                ui.add_space(theme.spacing_lg);

                // The ways to give money, side by side and one size. That each is a tip to the
                // maintainer, not tax-deductible, is said once, under them all (the page said it
                // five times until 2027-01-01).
                let heading = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_heading).color(theme.text_primary()));
                // Read from across a room: the body size, one tone under the page's own words.
                let note = |ui: &mut egui::Ui, words: &str| ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_secondary()));
                if !ways.is_empty() {
                    heading(ui, t("donate.ways_to_give"));
                    note(ui, t("donate.why_several"));
                    ui.add_space(theme.spacing_sm);
                    draw_ways(ui, theme, ways);
                    ui.add_space(theme.spacing_sm);
                    ui.label(RichText::new(t("donate.tip_line")).size(theme.font_size_body).color(theme.text_primary()));
                    ui.add_space(theme.spacing_lg);
                }

                // Giving without money, right after it and just as large: what anyone can do, then
                // "Give something you made" (2026-12-12, pages/give_made.rs,
                // docs/design/contributions.md; it was on the Bugs page, in the Dev chapter, until
                // the operator asked for it to be rebuilt for people new to computers).
                heading(ui, t("donate.without_money"));
                note(ui, t("donate.without_money_line"));
                ui.add_space(theme.spacing_sm);
                let opened = draw_without_money(ui, theme, state);
                let top = ui.cursor().min;
                widgets::card(ui, theme, |ui| crate::gui::pages::give_made::draw_section(ui, theme, state));
                if opened {
                    ui.scroll_to_rect(egui::Rect::from_min_max(top, ui.min_rect().max), Some(egui::Align::Min));
                }
                ui.add_space(theme.spacing_lg);

                // Funding goal -- the CONNECTED server's real goal from
                // /api/server-info `funding.goal_usd`/`goal_label` (v0.659). Only
                // renders when a real goal exists; the old card showed a hardcoded
                // fake "$350 / $1000 -- 35% funded" progress bar regardless of
                // reality (same honesty bug class as Studio's fake bitrate). No
                // progress fraction is drawn because nothing tracks "raised so
                // far" yet -- a bar would just be a fabricated number again. The
                // web page drew one until 2026-10-04 and now matches this.
                if let Some((goal_usd, goal_label)) = &state.governance.donate_funding_goal {
                    widgets::card(ui, theme, |ui| {
                        ui.label(
                            RichText::new(t("donate.funding_goal_title"))
                                .size(theme.font_size_heading)
                                .color(theme.text_primary()),
                        );
                        ui.add_space(theme.spacing_sm);
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(tf("donate.goal_usd", &[("amount", &format!("{:.0}", goal_usd))]))
                                    .size(theme.title_size)
                                    .color(theme.accent()),
                            );
                            if !goal_label.is_empty() {
                                ui.label(
                                    RichText::new(goal_label.as_str())
                                        .size(theme.font_size_body)
                                        .color(theme.text_secondary()),
                                );
                            }
                        });
                    });
                    ui.add_space(theme.spacing_lg);
                }

                // The server's own addresses, each a card with the address to copy or the link to open.
                for source in addresses {
                    widgets::card(ui, theme, |ui| {
                        ui.horizontal(|ui| {
                            paint_icon(ui, &source.icon_abbrev, source.icon_color);
                            ui.add_space(theme.spacing_sm);

                            ui.vertical(|ui| {
                                ui.label(
                                    RichText::new(&source.network)
                                        .size(theme.font_size_heading)
                                        .color(theme.text_primary()),
                                );
                                ui.label(
                                    RichText::new(&source.label)
                                        .size(theme.font_size_small)
                                        .color(theme.text_secondary()),
                                );
                                ui.add_space(theme.spacing_xs);

                                // Every listed source has a value (`admit` skips
                                // empty ones, as the web page does). It wraps: on one line a
                                // long address was wider than a phone, and pushed everything
                                // under it past the edge too.
                                ui.horizontal_wrapped(|ui| {
                                    if source.is_url {
                                        ui.label(
                                            RichText::new(&source.value)
                                                .size(theme.font_size_body)
                                                .color(Theme::c32(&theme.info))
                                                .monospace(),
                                        );
                                        if widgets::Button::primary(t("donate.give")).hint("donate.link_open_hint").show(ui, theme) {
                                            ui.ctx().open_url(egui::OpenUrl::new_tab(&source.value));
                                        }
                                    } else {
                                        ui.label(
                                            RichText::new(&source.value)
                                                .size(theme.font_size_body)
                                                .color(theme.text_primary())
                                                .monospace(),
                                        );
                                        if with_hint(ui, "donate.copy_address_hint", |ui| widgets::secondary_button(ui, theme, t("donate.copy_address"))) {
                                            ui.ctx().copy_text(source.value.clone());
                                            with_local(|ds| {
                                                ds.copied_message = tf("donate.copied_address", &[("network", &source.network)]);
                                                ds.copied_timer = 3.0;
                                            });
                                        }
                                    }
                                });
                            });
                        });
                    });
                    ui.add_space(theme.spacing_sm);
                }

                // Copied feedback
                with_local(|ds| {
                    if ds.copied_timer > 0.0 {
                        ui.label(
                            RichText::new(&ds.copied_message)
                                .color(theme.success())
                                .size(theme.font_size_body),
                        );
                        ds.copied_timer -= ctx.input(|i| i.predicted_dt);
                        ctx.request_repaint();
                    }
                });

                ui.add_space(theme.spacing_lg);

                // The Money part, after every way to give and the goal, so a book that is not the
                // server's own never stands between them.
                if has_money {
                    let books = &mut state.governance.books;
                    let mut view = std::mem::take(&mut books.view);
                    if let Some(p) = books.published() {
                        super::money::draw(ui, theme, p, crate::gui::server_books::today(), &mut view);
                    }
                    books.view = view;
                    ui.add_space(theme.spacing_lg);
                } else if state.governance.books.shown == crate::gui::server_books::Shown::Refused {
                    widgets::card(ui, theme, |ui| widgets::body_hint(ui, theme, t("books.page_refused")));
                    ui.add_space(theme.spacing_lg);
                }

                // Charities the maintainer personally endorses (independent
                // nonprofits from data/donate/charities.json). NOT HumanityOS
                // funding: a gift goes to that organization directly. The
                // list is empty for now, so the section is hidden.
                if !state.governance.donate_charities.is_empty() {
                    ui.label(
                        RichText::new(t("donate.charities"))
                            .size(theme.font_size_heading)
                            .color(theme.text_primary()),
                    );
                    ui.label(
                        RichText::new(t("donate.charities_note"))
                            .size(theme.font_size_body)
                            .color(theme.text_secondary()),
                    );
                    ui.add_space(theme.spacing_sm);
                    for c in &state.governance.donate_charities {
                        widgets::card(ui, theme, |ui| {
                            ui.label(
                                RichText::new(&c.name)
                                    .size(theme.font_size_heading)
                                    .color(theme.text_primary()),
                            );
                            if !c.mission.is_empty() {
                                ui.add_space(theme.spacing_xs);
                                ui.label(
                                    RichText::new(&c.mission)
                                        .size(theme.font_size_body)
                                        .color(theme.text_secondary()),
                                );
                            }
                            if !c.note.is_empty() {
                                ui.add_space(theme.spacing_xs);
                                ui.label(
                                    RichText::new(&c.note)
                                        .size(theme.font_size_small)
                                        .color(theme.text_muted()),
                                );
                            }
                            if !c.url.is_empty() {
                                ui.add_space(theme.spacing_sm);
                                if widgets::Button::primary(t("donate.donate_button")).hint("donate.charity_donate_hint").show(ui, theme) {
                                    ui.ctx().open_url(egui::OpenUrl::new_tab(&c.url));
                                }
                            }
                        });
                        ui.add_space(theme.spacing_sm);
                    }
                    ui.add_space(theme.spacing_lg);
                }

                // FAQ section (data/donate/faq.json). Like the web page, no
                // heading over an empty FAQ, and every answer starts closed.
                if !state.governance.donate_faq.is_empty() {
                    ui.label(
                        RichText::new(t("donate.faq"))
                            .size(theme.font_size_heading)
                            .color(theme.text_primary()),
                    );
                    ui.add_space(theme.spacing_sm);
                }

                for (i, entry) in state.governance.donate_faq.iter().enumerate() {
                    let len = state.governance.donate_faq.len();
                    let is_open = with_local(|ds| {
                        if i >= ds.faq_open.len() {
                            ds.faq_open.resize(len, false);
                        }
                        ds.faq_open[i]
                    });

                    widgets::card(ui, theme, |ui| {
                        let arrow = if is_open { "v" } else { ">" };
                        let question_resp = ui.horizontal(|ui| {
                            // The question is a control, not prose: a selectable label takes the
                            // press for a text selection and the row never saw the click, so no
                            // question could be opened (operator, 2026-12-17; the same trap
                            // widgets::section_disclosure records from 2026-09-16).
                            ui.style_mut().interaction.selectable_labels = false;
                            ui.label(
                                RichText::new(arrow)
                                    .size(theme.font_size_body)
                                    .color(theme.accent()),
                            );
                            ui.label(
                                RichText::new(&entry.question)
                                    .size(theme.font_size_body)
                                    .color(theme.text_primary()),
                            );
                        }).response;

                        let question_resp = question_resp.interact(egui::Sense::click()).hint("donate.faq_question_hint");
                        if question_resp.hovered() {
                            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                        }
                        if question_resp.clicked() {
                            with_local(|ds| {
                                if i < ds.faq_open.len() {
                                    ds.faq_open[i] = !ds.faq_open[i];
                                }
                            });
                        }

                        if is_open {
                            ui.add_space(theme.spacing_xs);
                            ui.label(
                                RichText::new(&entry.answer)
                                    .size(theme.font_size_body)
                                    .color(theme.text_secondary()),
                            );
                        }
                    });
                    ui.add_space(theme.section_gap);
                }

                // The licences, last and short.
                widgets::glossary_words(ui, theme, t_marked("donate.free_open_source"), theme.font_size_small, theme.text_secondary());
                ui.add_space(theme.spacing_xl);
            });
        }));
}

#[cfg(test)]
mod tests {
    use super::{build_tip_sources, place, Place};
    use crate::gui::screen_surface::find_text_in_shapes;
    use crate::gui::{DonateFaqEntry, DonateMethod, GuiState};
    use humanity_core::i18n::{has, t};

    fn method(network: &str, value: &str) -> DonateMethod {
        DonateMethod {
            network: network.into(), label: String::new(), value: value.into(),
            kind: "url".into(), abbrev: String::new(), color: String::new(),
        }
    }

    /// The page as it ships, with a server's goal and a question.
    fn shipped() -> GuiState {
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let mut state = GuiState::default();
        state.governance.donate_methods = crate::gui::load_donate_methods(&data);
        state.governance.donate_page = crate::gui::load_donate_page(&data);
        state.governance.donate_faq = crate::gui::load_donate_faq(&data);
        state.governance.donate_funding_goal = Some((250.0, "a month for servers".into()));
        state
    }

    /// Each thing is said once, and in this order: what giving is for, the ways to give money, the one line
    /// that it is a tip and not tax-deductible, giving without money, the goal, the questions, the licences.
    #[test]
    fn what_giving_is_for_comes_first_and_the_licences_last() {
        let out = draw_page(&mut shipped(), 1000.0);
        let at = |words: &str| find_text_in_shapes(&out.shapes, words).unwrap_or_else(|| panic!("nothing says {words}"));
        let order = [
            t("donate.subtitle"), t("donate.what"), "Growing food", t("donate.who"), t("donate.ways_to_give"), t("donate.why_several"), "Patreon",
            t("donate.tip_line"), t("donate.without_money"), "Report a problem", t("give_made.heading"), t("donate.funding_goal_title"),
            t("donate.faq"), "What is the HOS coin on Pump.fun?", "AGPL",
        ];
        for two in order.windows(2) {
            assert!(at(two[0]).rect.top() < at(two[1]).rect.top(), "`{}` stands above `{}`", two[0], two[1]);
        }
        assert!(t("donate.tip_line").contains("tip") && t("donate.tip_line").contains("not tax-deductible"));
        assert_eq!(at("not tax-deductible").matches, 1, "said once, under every way to give");
        assert_eq!(at("AGPL").matches, 1, "the licences are named once");
    }

    /// The four ways stand side by side, one size, Patreon first; on a phone two by two, never three and one.
    #[test]
    fn the_ways_to_give_are_side_by_side_and_one_size() {
        let mut state = shipped();
        let names: Vec<String> = state.governance.donate_methods.iter().map(|m| m.network.clone()).collect();
        assert_eq!(names, ["Patreon", "GitHub Sponsors", "PayPal", "Cash App"]);
        for m in &state.governance.donate_methods {
            assert!(m.kind == "url" && m.value.starts_with("https://") && !m.label.is_empty(), "{}: {}", m.network, m.value);
        }
        for (width, across) in [(1000.0, 4), (412.0, 2)] {
            let out = draw_page(&mut state, width);
            let middles: Vec<egui::Pos2> = names.iter().map(|n| find_text_in_shapes(&out.shapes, n).unwrap_or_else(|| panic!("no {n} at {width}")).rect.center()).collect();
            for (i, at) in middles.iter().enumerate() {
                let (first, top) = (middles[i % across], middles[i - i % across]);
                assert!((at.y - top.y).abs() < 1.0, "{} at {width}: not in line with its row: {middles:?}", names[i]);
                assert!((at.x - first.x).abs() < 1.0, "{} at {width}: not under the one above it: {middles:?}", names[i]);
            }
            let step = middles[1].x - middles[0].x;
            assert!(middles[..across].windows(2).all(|m| (m[1].x - m[0].x - step).abs() < 1.5), "one width each at {width}: {middles:?}");
        }
        assert_eq!([150.0, 330.0, 480.0, 800.0].map(|w| super::ways_across(w, 147.0, 8.0)), [1, 2, 2, 4], "never three and one left over");
    }

    /// Every way to help without money has its words and its picture, and goes to a place there is; the
    /// tile for pictures opens the steps of Give something you made.
    #[test]
    fn every_way_to_help_without_money_goes_somewhere() {
        let mut state = shipped();
        let data = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("data");
        let library = std::fs::read_to_string(data.join("library/index.json")).expect("the Library's list");
        let page = state.governance.donate_page.clone();
        assert!(page.needs.len() == 4 && page.without_money.len() >= 6);
        for n in &page.needs {
            assert!(has(&n.name) && super::icons::named(&n.icon).is_some(), "{n:?}");
        }
        for w in &page.without_money {
            assert!([&w.name, &w.line, &w.hint].into_iter().all(|k| has(k)) && (w.app_hint.is_empty() || has(&w.app_hint)), "its words: {w:?}");
            assert!(super::icons::named(&w.icon).is_some(), "its picture: {w:?}");
            match place(&w.app) {
                Some(Place::Doc(slug)) => assert!(library.contains(&format!("{slug}.md")), "the Library has {slug}"),
                other => assert!(other.is_some(), "{} goes nowhere in this app", w.app),
            }
        }
        assert_eq!(place("no-such-page"), None);

        let steps = t("give_made.step_what");
        assert!(!page_shows(&mut state, steps), "the steps start folded");
        press(&mut state, t("donate.pictures"));
        assert!(page_shows(&mut state, steps), "Make pictures opens the steps");
    }

    /// A link that is already listed is not listed again, whoever lists it. Seen red 2026-10-04 before the
    /// de-dupe: the Patreon link appeared twice ("assertion `left == right` failed, left: 2, right: 1").
    #[test]
    fn a_link_is_not_listed_twice() {
        let mut state = GuiState::default();
        state.governance.donate_methods = vec![
            method("Patreon", "https://www.patreon.com/Shaostoul"),
            method("Patreon again", "http://www.patreon.com/Shaostoul/"),
        ];
        let address = |network: &str, value: &str| crate::gui::DonateAddress { network: network.into(), addr_type: "url".into(), value: value.into(), label: String::new() };
        state.governance.donate_addresses_server = vec![address("patreon", "https://example.org/other"), address("PayPal", "https://paypal.me/Shaostoul")];
        let (listed, ways) = build_tip_sources(&state);
        assert_eq!(listed.iter().map(|s| s.network.as_str()).collect::<Vec<_>>(), ["Patreon", "PayPal"]);
        assert_eq!(ways, 1, "the server's own comes after the page's ways");
    }

    /// Draw the whole page headlessly (no GPU), `width` wide. The screen is tall so nothing the page draws
    /// is scrolled out of view.
    fn draw_page(state: &mut GuiState, width: f32) -> egui::FullOutput {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut out = None;
        for _ in 0..2 {
            let input = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(width, 4000.0))),
                ..Default::default()
            };
            out = Some(ctx.run_pass(input, |ctx| super::draw(ctx, &theme, state)));
        }
        out.expect("two frames ran")
    }

    /// Whether the page says `text`.
    fn page_shows(state: &mut GuiState, text: &str) -> bool {
        find_text_in_shapes(&draw_page(state, 1000.0).shapes, text).is_some()
    }

    /// Press `words` the way a person does, and give back what the page draws after it.
    fn press(state: &mut GuiState, words: &str) -> egui::FullOutput {
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let mut frame = |events: Vec<egui::Event>| {
            let screen_rect = Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 4000.0)));
            ctx.run_pass(egui::RawInput { screen_rect, events, ..Default::default() }, |ctx| super::draw(ctx, &theme, state))
        };
        frame(Vec::new());
        let pos = find_text_in_shapes(&frame(Vec::new()).shapes, words).unwrap_or_else(|| panic!("nothing says {words}")).rect.center();
        let button = |pressed| egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed, modifiers: egui::Modifiers::default() };
        frame(vec![egui::Event::PointerMoved(pos)]);
        frame(vec![button(true)]);
        frame(vec![button(false)]);
        frame(Vec::new())
    }

    /// Native draws what the web page draws (web/pages/donate-app.js): a way
    /// with no link is not a card, and neither heading is drawn over nothing. The
    /// filled state is checked too, so a page that drew nothing
    /// at all could not pass. Seen red 2026-10-04 before either check was in
    /// draw(): "the FAQ heading is drawn with no FAQ entries"; then, with only
    /// the FAQ check in: "a route with no link is drawn as a card".
    #[test]
    fn empty_faq_and_a_way_with_no_link_are_not_drawn() {
        let mut state = GuiState::default();
        state.governance.donate_methods = vec![method("Nowhere Fund", "  ")];
        assert!(!page_shows(&mut state, "Frequently Asked Questions"), "the FAQ heading is drawn with no FAQ entries");
        assert!(!page_shows(&mut state, "Nowhere Fund"), "a way with no link is drawn as a card");
        assert!(!page_shows(&mut state, "Ways to give"), "the Ways to give heading is drawn over no cards");

        state.governance.donate_methods.push(method("Somewhere Fund", "https://example.org/give"));
        state.governance.donate_faq = vec![DonateFaqEntry { question: "Where does it go?".into(), answer: "There.".into() }];
        assert!(page_shows(&mut state, "Somewhere Fund"), "a way with a link is drawn");
        assert!(page_shows(&mut state, "Ways to give"), "the Ways to give heading is drawn over a card");
        assert!(page_shows(&mut state, "Frequently Asked Questions"), "the FAQ heading is drawn over an entry");
        assert!(!page_shows(&mut state, "Nowhere Fund"), "the way with no link is still not drawn");
    }

    /// A question opens when its words are clicked, the way a person opens it, and closes on a
    /// second click. The operator could not open any of the FAQ's questions (2026-12-17): egui's
    /// labels are selectable by default, a selectable label takes the press for a text selection,
    /// and the question's row behind its words never saw the click (the trap
    /// widgets::section_disclosure records from 2026-09-16).
    #[test]
    fn clicking_a_question_opens_and_closes_its_answer() {
        let mut state = GuiState::default();
        state.governance.donate_faq = vec![DonateFaqEntry { question: "Where does it go?".into(), answer: "There, every cent.".into() }];
        super::with_local(|ds| ds.faq_open.clear());
        let ctx = crate::gui::headless::context();
        crate::gui::fonts::install_font_fallbacks(&ctx);
        let theme = crate::gui::theme::load_theme();
        theme.apply_to_egui(&ctx);
        let frame = |state: &mut GuiState, later: f64, events: Vec<egui::Event>| {
            let time = Some(ctx.input(|i| i.time) + later);
            let screen_rect = Some(egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(1000.0, 4000.0)));
            ctx.run_pass(egui::RawInput { screen_rect, time, events, ..Default::default() }, |ctx| super::draw(ctx, &theme, state))
        };
        let click_question = |state: &mut GuiState| {
            frame(state, 0.0, Vec::new());
            let out = frame(state, 0.0, Vec::new());
            let pos = find_text_in_shapes(&out.shapes, "Where does it go?").expect("the question is drawn").rect.center();
            let m = egui::Modifiers::default();
            // A second after the last click, as a person clicks: closer than that is a double-click.
            frame(state, 1.0, vec![egui::Event::PointerMoved(pos)]);
            frame(state, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: true, modifiers: m }]);
            frame(state, 0.0, vec![egui::Event::PointerButton { pos, button: egui::PointerButton::Primary, pressed: false, modifiers: m }]);
            find_text_in_shapes(&frame(state, 0.0, Vec::new()).shapes, "There, every cent.").is_some()
        };
        assert!(!page_shows(&mut state, "There, every cent."), "every answer starts closed");
        assert!(click_question(&mut state), "clicking the question's words opens its answer");
        assert!(!click_question(&mut state), "a second click closes it");
    }

    /// Nothing configured means nothing listed: no "Not configured" cards, and
    /// never an address made from the VIEWER'S OWN key, which the old fallback
    /// did (a 32-byte key became a Solana address offered as the place to send
    /// money). Seen red 2026-10-04: "listed: [(\"Solana (SOL)\",
    /// \"29d2S7vB453rNYFdR5Ycwt7y9haRT5fwVwL9zTmBhfV2\"), (\"Bitcoin (BTC)\", \"\")]
    /// left: 2, right: 0", the viewer's own address and an empty card.
    #[test]
    fn nothing_configured_lists_nothing_and_never_the_viewers_own_wallet() {
        let mut state = GuiState::default();
        state.profile.profile_public_key = "11".repeat(32);
        let (listed, _) = build_tip_sources(&state);
        assert_eq!(listed.len(), 0, "listed: {:?}", listed.iter().map(|s| (&s.network, &s.value)).collect::<Vec<_>>());
    }
}
