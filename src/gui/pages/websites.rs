//! Websites: the websites database as site cards, and the readable web view. (Named Browser until
//! 2026-12-11, and Web and Bookmarks on the website: one name for both, the operator's "Agreed.",
//! docs/design/navigation.md section 16.1.)
//!
//! Two modes, decided by the `readable_web` opt-in (Settings > Privacy, off
//! by default):
//!
//! - OFF: every card opens its URL in the OS default browser. The app never
//!   fetches a web page. A hint on the page says where the switch is.
//! - ON: a card (or a typed address) opens INSIDE HumanityOS in the readable
//!   web view (`widgets/web_view.rs`): the page is fetched over HTTPS on a
//!   background thread, parsed with html5ever, and drawn as text, links,
//!   images, lists, tables and code. No browser engine, no JavaScript. Links
//!   navigate inside the view; "Open in browser" is the escape hatch for
//!   pages that need scripts.
//!
//! The cards come from `data/web/sites.json` (schema `schemas/web_sites.toml`),
//! one record per site with its embedding-legality and affiliate fields. The
//! web mirror (`web/pages/websites.html`) reads the same file. A card's hover text
//! shows the site's embed status so the review backlog is visible where the
//! sites are. Design: docs/design/readable-web.md. Every word is by key (`websites_page`), shared
//! with the web mirror (2026-12-22, web-native-parity.md, rung 4).

use egui::{Frame, RichText, ScrollArea, Stroke};
use humanity_core::i18n::{t, tf};

use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::hint::{self, Hint};
use crate::gui::widgets;
use crate::gui::{GuiState, SettingsCategory, WebSite, WebSiteCategory};

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_primary()).inner_margin(0.0))
        .show(root, |ui| {
            if state.prefs.settings.readable_web && state.tools.web_view.is_open() {
                draw_reader(ui, theme, state);
            } else {
                draw_sites(ctx, ui, theme, state);
            }
        }));
}

/// The in-app web view, full page. The toolbar's "Sites" button returns to
/// the card list; history survives so Back still works after reopening.
fn draw_reader(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    // The affiliate transparency line (from the database) for the site the
    // current page belongs to, if it carries a tag. None today.
    let disclosure: Option<String> = state
        .tools.web_view
        .current_url()
        .and_then(|u| state.tools.web_sites.disclosure_for(u))
        .map(str::to_string);
    let inner = theme.spacing_md;
    // The embed placement gate, the same one every wall screen runs: a
    // navigation to a site whose terms forbid being shown inside other
    // software is refused before it is fetched (web_view.rs).
    state.tools.web_view.apply_embed_gate(&state.tools.web_sites);
    Frame::NONE.inner_margin(egui::Margin::same(inner as i8)).show(ui, |ui| {
        let resp = state.tools.web_view.show(ui, theme, &mut state.chat.image_cache, disclosure.as_deref());
        if resp.wants_close {
            state.tools.web_view.close();
        }
    });
}

/// The card list: header, opt-in hint or address row, category filter, cards.
fn draw_sites(ctx: &egui::Context, ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding).show(ui, |ui| {
        ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
            draw_header(ui, theme, state);
            ui.add_space(theme.spacing_sm);
            draw_filter_bar(ui, theme, state);
            draw_categories(ctx, ui, theme, state);
            ui.add_space(theme.spacing_md);
        });
    });
}

/// The page's name, what it is in a line, and the typed address, or the way to the switch that lets
/// a page be read here.
fn draw_header(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    let on = state.prefs.settings.readable_web;
    ui.label(RichText::new(t("nav.websites")).size(theme.font_size_title).color(theme.text_primary()));
    let intro = if on { t("websites_page.intro_here") } else { t("websites_page.intro_browser") };
    ui.label(RichText::new(intro).size(theme.font_size_small).color(theme.text_secondary()));
    ui.add_space(theme.spacing_xs);
    if on {
        // A typed address, for pages that are not on a card.
        ui.horizontal(|ui| {
            let field_w = (ui.available_width() - 80.0).clamp(160.0, 640.0);
            let field = ui
                .add_sized(
                    egui::vec2(field_w, theme.input_height),
                    egui::TextEdit::singleline(&mut state.tools.web_view.url_input)
                        .hint_text(t("websites_page.open_address"))
                        .font(egui::FontId::monospace(theme.font_size_small)),
                )
                .hint("websites_page.open_address_hint");
            let entered = field.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
            let go = widgets::Button::primary(t("websites_page.go")).hint("websites_page.go_hint").show(ui, theme);
            if go || entered {
                let u = state.tools.web_view.url_input.clone();
                if !u.trim().is_empty() {
                    state.tools.web_view.navigate(&u);
                }
            }
        });
    } else if widgets::Button::secondary(t("websites_page.read_here")).size(widgets::ButtonSize::Small).hint("websites_page.read_here_hint").show(ui, theme) {
        // GUI-first: the switch is one click away, not a doc reference.
        state.go_to(crate::gui::history::Place::settings(SettingsCategory::Privacy), crate::gui::How::From);
    }
}

fn draw_filter_bar(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    ui.horizontal_wrapped(|ui| {
        if widgets::Button::secondary(t("websites_page.all")).active(state.tools.websites_filter == "all").hint("websites_page.all_hint").show(ui, theme) {
            state.tools.websites_filter = "all".to_string();
        }
        let cats: Vec<(String, String)> =
            state.tools.web_sites.categories.iter().map(|c| (c.id.clone(), c.name.clone())).collect();
        for (id, name) in cats {
            let is_active = state.tools.websites_filter == id;
            if widgets::Button::secondary(&name).active(is_active).hint("websites_page.topic_hint").show(ui, theme) {
                state.tools.websites_filter = id;
            }
        }
    });
}

fn draw_categories(ctx: &egui::Context, ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    if state.tools.web_sites.sites.is_empty() {
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("websites_page.none_loaded")).size(theme.font_size_small).color(theme.text_muted()));
        return;
    }

    let filter = state.tools.websites_filter.clone();
    let readable = state.prefs.settings.readable_web;
    // Collect the click during the immutable draw, act on it after.
    let mut clicked: Option<String> = None;
    for cat in &state.tools.web_sites.categories {
        if filter != "all" && cat.id != filter {
            continue;
        }
        let sites: Vec<&WebSite> = state.tools.web_sites.sites.iter().filter(|s| s.category == cat.id).collect();
        if sites.is_empty() {
            continue;
        }
        draw_category(ctx, ui, theme, cat, &sites, readable, &mut clicked);
    }
    if let Some(url) = clicked {
        if readable {
            state.tools.web_view.navigate(&url);
        } else {
            ctx.open_url(egui::OpenUrl::new_tab(&url));
        }
    }
}

fn draw_category(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    theme: &Theme,
    cat: &WebSiteCategory,
    sites: &[&WebSite],
    readable: bool,
    clicked: &mut Option<String>,
) {
    // Category color names map to theme tokens; "info" has its own token.
    let header_color = match cat.color.as_str() {
        "info" => theme.info(),
        "success" => theme.success(),
        "warning" => theme.warning(),
        "danger" => theme.danger(),
        _ => theme.accent(),
    };

    widgets::subsection_header(ui, theme, header_color, &cat.name, "");

    // Card grid: let egui flow horizontally and wrap naturally.
    ui.horizontal_wrapped(|ui| {
        for site in sites {
            draw_site_card(ctx, ui, theme, header_color, site, readable, clicked);
        }
    });
}

fn draw_site_card(
    ctx: &egui::Context,
    ui: &mut egui::Ui,
    theme: &Theme,
    accent: egui::Color32,
    site: &WebSite,
    readable: bool,
    clicked: &mut Option<String>,
) {
    let card_w = 240.0;
    let card_h = 130.0;

    let (rect, resp) = ui.allocate_exact_size(egui::vec2(card_w, card_h), egui::Sense::click());
    if !ui.is_rect_visible(rect) {
        return;
    }

    let painter = ui.painter_at(rect);
    // Hover effect: the accent at low alpha over the card background.
    let bg = if resp.hovered() {
        let a = theme.accent();
        crate::gui::theme::translucent(a, 30)
    } else {
        theme.bg_card()
    };
    let stroke_color = if resp.hovered() { accent } else { theme.border() };

    painter.rect_filled(rect, egui::CornerRadius::same(theme.border_radius as u8), bg);
    painter.rect_stroke(
        rect,
        egui::CornerRadius::same(theme.border_radius as u8),
        Stroke::new(1.5_f32, stroke_color),
        egui::StrokeKind::Inside,
    );

    // Icon (top-left)
    let icon_pos = rect.left_top() + egui::vec2(theme.card_padding, theme.card_padding);
    painter.text(
        icon_pos,
        egui::Align2::LEFT_TOP,
        &site.icon,
        egui::FontId::proportional(22.0),
        theme.text_primary(),
    );

    // Name (right of icon)
    let title_pos = icon_pos + egui::vec2(34.0, 2.0);
    painter.text(
        title_pos,
        egui::Align2::LEFT_TOP,
        &site.name,
        egui::FontId::proportional(theme.font_size_body),
        theme.text_primary(),
    );

    // Description (below)
    let desc_pos = rect.left_top() + egui::vec2(theme.card_padding, theme.card_padding + 36.0);
    let desc_max = card_w - theme.card_padding * 2.0;
    let galley = ctx.fonts_mut(|f| {
        f.layout(
            site.description.clone(),
            egui::FontId::proportional(theme.font_size_small),
            theme.text_secondary(),
            desc_max,
        )
    });
    painter.galley(desc_pos, galley, theme.text_secondary());

    // Host at the bottom
    let host = crate::gui::host_of(&site.url).unwrap_or_default();
    let url_pos = rect.left_bottom() + egui::vec2(theme.card_padding, -theme.card_padding);
    painter.text(
        url_pos,
        egui::Align2::LEFT_BOTTOM,
        &host,
        egui::FontId::monospace(theme.font_size_small),
        theme.text_muted(),
    );

    if resp.clicked() {
        *clicked = Some(site.url.clone());
    }
    // A painted card: its name for a screen reader and the keyboard.
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Link, true, &site.name));
    // The hover text carries the embed-review state so the backlog is visible
    // where the sites are, not only in the data file.
    let opens = if readable { t("websites_page.opens_here") } else { t("websites_page.opens_browser") };
    let review = match site.embed.status.as_str() {
        "allowed" => tf("websites_page.review_allowed", &[("basis", &site.embed.basis)]),
        "forbidden" => tf("websites_page.review_forbidden", &[("basis", &site.embed.basis)]),
        "unknown" => t("websites_page.review_unknown").to_string(),
        _ => t("websites_page.review_waiting").to_string(),
    };
    hint::show_words(resp, &format!("{}\n{opens}\n{review}", site.url));
}
