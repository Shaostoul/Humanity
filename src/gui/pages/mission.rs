//! Mission: why HumanityOS exists, what it protects, and where the shared work stands, in the
//! server's live numbers (its own page since 2026-12-17; docs/design/navigation.md section 8,
//! "Mission"). Until then this was the Humanity page itself (the Mission Dashboard, built v0.362
//! from docs/design/humanity-page.md), and the live numbers were the Civilization dashboard's
//! (GET /api/civilization, v0.757), which the desktop merged in here in v0.1147 and the website
//! merged on 2026-12-17. The Humanity page is now the row's hub of cards (humanity.rs).
//!
//! The website's twin is web/pages/mission.html with mission-app.js: the same words by key
//! (`mission.*`, and `civilization.*` for the numbers), in the same order
//! (scripts/tests/mission-web.test.js holds the order), from the same answer. The whole essay stays
//! in the Library (Humanity's Mission, `humanitys-mission`): this page links to it and holds no
//! copy; the Humanity Accord opens there too.
//!
//! NOTE: the words are deliberately free of em dashes (operator: they read as machine-written and
//! cost trust on a page meant to introduce the project), and they frame the personal "why" (one
//! family's survival is everyone's). Keep it that way.

use egui::{CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke, Vec2};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, with_hint, Hint};
use crate::gui::{GuiCivStats, GuiPage, GuiState, How};
use humanity_core::i18n::{t, t_marked, tf};

/// The Library page of the whole essay.
pub const ESSAY: &str = "humanitys-mission";
/// The Library page of the Humanity Accord.
pub const ACCORD: &str = "humanity-accord";

/// What a press on the page asks for, acted on after the page is drawn.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Press {
    /// Open a page, as a step from here (Escape comes back).
    Go(GuiPage),
    /// Open the Avatar page at its Quests section, as a step from here (the Quests page folded into
    /// Play on 2026-12-19).
    Quests,
    /// Open a Library page.
    Read(&'static str),
    /// Ask the server for its numbers again.
    Refresh,
}

/// The widest the page's words run: a longer line is hard to read, and this page is mostly prose
/// (People's page keeps the same column; web/pages/mission.html too).
const COLUMN: f32 = 860.0;

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // The live numbers' fetch is pumped from here (it needs the Context; the body gets a Ui).
    poll_stats(ctx, state);
    let reduce = state.prefs.settings.reduce_motion; // a finger's flick keeps the page going (widgets/fling.rs)
    let mut press = None;
    ctx.root_ui(|root| {
        egui::CentralPanel::default()
            .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
            .show(root, |ui| {
                widgets::fling::vertical(ui, "mission_page", reduce, ScrollArea::vertical().auto_shrink([false, false]), |ui| {
                    ui.set_max_width(COLUMN.min(ui.available_width()));
                    body(ui, theme, state, &mut press);
                });
            })
    });
    match press {
        Some(Press::Go(page)) => state.go(page, How::From),
        Some(Press::Quests) => state.go_avatar_at("quests", How::From),
        Some(Press::Read(slug)) => {
            if !super::library::show_doc(state, slug) {
                log::warn!("Mission: the Library has no {slug:?} document; opening the Library as it is");
            }
            state.go(GuiPage::Library, How::From);
        }
        // poll_stats asks again on the next frame.
        Some(Press::Refresh) => state.governance.civ_stats_loaded = false,
        None => {}
    }
}

/// The page, top to bottom. Every key in the order shown: the website's page shows them in this
/// order too (scripts/tests/mission-web.test.js reads this function's keys).
fn body(ui: &mut egui::Ui, theme: &Theme, state: &GuiState, press: &mut Option<Press>) {
    // The hero: an accent rule, the badge, the title, the mission line, its two scopes.
    ui.add_space(theme.spacing_sm);
    let (rule, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 3.0), egui::Sense::hover());
    ui.painter().rect_filled(rule, CornerRadius::same(2), theme.accent());
    ui.add_space(theme.spacing_md);
    ui.horizontal(|ui| {
        let (badge, _) = ui.allocate_exact_size(Vec2::splat(36.0), egui::Sense::hover());
        ui.painter().rect_filled(badge, CornerRadius::same(8), theme.accent());
        widgets::icons::paint_star(ui.painter(), badge.shrink(8.0), theme.text_on_accent());
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("mission.title")).size(theme.font_size_title * 1.3).strong().color(theme.text_primary()));
    });
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("humanity.mission")).size(theme.font_size_heading).strong().color(theme.accent()));
    ui.add_space(theme.spacing_sm);
    // The two scopes the whole project lives at, named plainly so anyone identifies BOTH: what
    // this does for YOU, and what we do together (operator 2026-06-05: the individual AND the
    // civilization must stay easily identifiable, and the experience consistent app to web).
    ui.label(RichText::new(t("mission.for_you")).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("mission.for_all")).size(theme.font_size_body).color(theme.text_secondary()));
    ui.add_space(theme.spacing_sm);
    // The whole essay, in the Library: linked, never copied here.
    ui.horizontal_wrapped(|ui| {
        ui.label(RichText::new(t("mission.essay_line")).size(theme.font_size_body).color(theme.text_muted()));
        let resp = widgets::touch::link(ui, RichText::new(t("mission.essay")).size(theme.font_size_body).color(theme.accent()).underline())
            .on_hover_cursor(egui::CursorIcon::PointingHand)
            .hint("mission.essay_hint");
        if resp.clicked() {
            *press = Some(Press::Read(ESSAY));
        }
    });
    ui.add_space(theme.spacing_lg);

    // Start here: the first step a newcomer can take, before the deeper words below.
    accent_card(ui, theme, t("mission.start_here"), |ui| {
        ui.label(RichText::new(t("mission.start_here_desc")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("mission.get_oriented")).hint("mission.get_oriented_hint").show(ui, theme) {
                *press = Some(Press::Quests);
            }
            if widgets::Button::secondary(t("mission.see_laws")).hint("humanity.see_laws_hint").show(ui, theme) {
                *press = Some(Press::Go(GuiPage::Laws));
            }
            if widgets::Button::secondary(t("mission.fund_work")).hint("humanity.fund_work_hint").show(ui, theme) {
                *press = Some(Press::Go(GuiPage::Donate));
            }
            if widgets::Button::secondary(t("mission.shape_rules")).hint("humanity.shape_rules_hint").show(ui, theme) {
                *press = Some(Press::Go(GuiPage::Governance));
            }
        });
    });
    ui.add_space(theme.spacing_md);

    // Why this exists: the personal "why" that grounds the mission.
    quiet_card(ui, theme, t("mission.why_exists"), |ui| {
        // The reason in one line, in his voice (operator 2026-12-23: "It is good").
        ui.label(RichText::new(t("mission.why_exists_lead")).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("mission.why_exists_1")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        widgets::glossary_words(ui, theme, t_marked("mission.why_exists_2"), theme.font_size_body, theme.text_secondary());
    });
    ui.add_space(theme.spacing_md);

    // The maker's own promise, in his words and signed (operator 2026-12-23: "Add my promise"). It
    // is about humanity and HumanityOS only: nothing about money or any coin ever goes in this card
    // (docs/reference/findings/2026-12-22-publishing-coin-income-and-a-coin-checker.md).
    quiet_card(ui, theme, t("mission.promise"), |ui| {
        ui.label(RichText::new(t("mission.promise_1")).size(theme.font_size_body).color(theme.text_primary()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("mission.promise_2")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("mission.promise_3")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("mission.promise_signed")).size(theme.font_size_small).color(theme.text_muted()));
    });
    ui.add_space(theme.spacing_md);

    // Early days, building in public (operator 2026-06-06: say plainly that it is early, not
    // everything works, and building in the open with real people is how it gets fixed). High on
    // the page so it frames the claims that follow.
    quiet_card(ui, theme, t("mission.early_days"), |ui| {
        ui.label(RichText::new(t("mission.early_days_1")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        ui.label(RichText::new(t("mission.early_days_2")).size(theme.font_size_body).color(theme.text_secondary()));
    });
    ui.add_space(theme.spacing_md);

    quiet_card(ui, theme, t("mission.our_mission"), |ui| {
        ui.label(RichText::new(t("mission.mission_body")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        ui.horizontal_wrapped(|ui| {
            for goal in [
                t("mission.end_corruption"),
                t("mission.end_fraud"),
                t("mission.end_tyranny"),
                t("mission.end_poverty"),
                t("mission.end_pollution"),
            ] {
                goal_chip(ui, theme, goal);
            }
        });
    });
    ui.add_space(theme.spacing_md);

    // Why it is built this way: each system mapped to the poverty-ending job it does (operator
    // 2026-06-05: lean into HOW HumanityOS ends poverty and WHY each system serves that).
    with_hint(ui, "mission.why_built_hint", |ui| widgets::collapsible_section(ui, t("mission.why_built"), false, |ui| {
        ui.label(RichText::new(t("mission.why_built_body")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        scope_block(ui, theme, t("mission.why_quests"), t("mission.why_quests_body"));
        scope_block(ui, theme, t("mission.why_chat"), t("mission.why_chat_body"));
        scope_block(ui, theme, t("mission.why_tasks"), t("mission.why_tasks_body"));
        scope_block(ui, theme, t("mission.why_maps"), t("mission.why_maps_body"));
        scope_block(ui, theme, t("mission.why_market"), t("mission.why_market_body"));
        scope_block(ui, theme, t("mission.why_identity"), t_marked("mission.why_identity_body"));
        scope_block(ui, theme, t("mission.why_remade"), t("mission.why_remade_body"));
        scope_block(ui, theme, t("mission.why_open"), t("mission.why_open_body"));
    }));
    ui.add_space(theme.spacing_md);

    // What it protects: the freedoms a free people needs, and how the design defends each one
    // (operator 2026-06-05, free speech above all). The liberty half of the same promise.
    with_hint(ui, "mission.protects_hint", |ui| widgets::collapsible_section(ui, t("mission.protects"), false, |ui| {
        ui.label(RichText::new(t("mission.protects_body")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        scope_block(ui, theme, t("mission.protects_speech"), t("mission.protects_speech_body"));
        scope_block(ui, theme, t("mission.protects_privacy"), t_marked("mission.protects_privacy_body"));
        scope_block(ui, theme, t("mission.protects_yours"), t_marked("mission.protects_yours_body"));
        scope_block(ui, theme, t("mission.protects_locked_out"), t_marked("mission.protects_locked_out_body"));
        scope_block(ui, theme, t("mission.protects_rules"), t_marked("mission.protects_rules_body"));
        scope_block(ui, theme, t("mission.protects_constitution"), t_marked("mission.protects_constitution_body"));
        ui.add_space(theme.spacing_xs);
        // The Accord opens in the Library (operator 2026-06-06: "a button that takes users
        // directly to the Humanity Accord inside the app").
        if widgets::Button::secondary(t("mission.read_accord")).hint("mission.read_accord_hint").show(ui, theme) {
            *press = Some(Press::Read(ACCORD));
        }
    }));
    ui.add_space(theme.spacing_md);

    // Built for every situation (operator 2026-06-05: "make sure what we have or are planning
    // actually helps them in ALL scenarios"); anything not ready says so in its own words.
    with_hint(ui, "mission.every_situation_hint", |ui| widgets::collapsible_section(ui, t("mission.every_situation"), false, |ui| {
        ui.label(RichText::new(t("mission.every_situation_body")).size(theme.font_size_body).color(theme.text_secondary()));
        ui.add_space(theme.spacing_sm);
        scope_block(ui, theme, t("mission.situation_offline"), t("mission.situation_offline_body"));
        scope_block(ui, theme, t("mission.situation_server_down"), t("mission.situation_server_down_body"));
        scope_block(ui, theme, t("mission.situation_lost_device"), t_marked("mission.situation_lost_device_body"));
        scope_block(ui, theme, t("mission.situation_no_money"), t("mission.situation_no_money_body"));
        scope_block(ui, theme, t("mission.situation_language"), t("mission.situation_language_body"));
        scope_block(ui, theme, t("mission.situation_disaster"), t_marked("mission.situation_disaster_body"));
    }));
    ui.add_space(theme.spacing_md);

    // How we get there: three nested scopes.
    quiet_card(ui, theme, t("mission.get_there"), |ui| {
        scope_block(ui, theme, t("mission.get_there_civ"), t("mission.get_there_civ_body"));
        scope_block(ui, theme, t("mission.get_there_earth"), t("mission.get_there_earth_body"));
        scope_block(ui, theme, t("mission.get_there_community"), t("mission.get_there_community_body"));
    });
    ui.add_space(theme.spacing_md);

    // Where we stand: the server's real numbers, live.
    widgets::card_with_header(ui, theme, t("mission.where_we_stand"), |ui| {
        ui.label(RichText::new(t("mission.where_we_stand_body")).size(theme.font_size_small).color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
        if widgets::Button::secondary(t("common.refresh")).hint("civilization.refresh_hint").show(ui, theme) {
            *press = Some(Press::Refresh);
        }
        ui.add_space(theme.spacing_xs);
        live_numbers(ui, theme, state);
        ui.add_space(theme.spacing_md);
        // The two things the mission is measured by that no counter can report: words on
        // purpose, never dressed up as a number. A Grid top-aligns every cell (wrapped rows
        // stair-stepped as tile heights differed, operator screenshot 2026-07-04).
        egui::Grid::new("mission_scoreboard_grid").num_columns(2).spacing(Vec2::splat(theme.spacing_sm)).show(ui, |ui| {
            stat_card(ui, theme, t("mission.stat_ai"), t("mission.stat_ai_value"), "", 0.0);
            stat_card(ui, theme, t("mission.stat_federated"), t("mission.stat_federated_value"), "", 0.0);
            ui.end_row();
        });
    });
    ui.add_space(theme.spacing_md);

    widgets::card_with_header(ui, theme, t("mission.be_part"), |ui| {
        ui.horizontal_wrapped(|ui| {
            if widgets::Button::primary(t("mission.get_oriented")).hint("mission.get_oriented_hint").show(ui, theme) {
                *press = Some(Press::Quests);
            }
            if widgets::Button::secondary(t("mission.fund_work")).hint("humanity.fund_work_hint").show(ui, theme) {
                *press = Some(Press::Go(GuiPage::Donate));
            }
            if widgets::Button::secondary(t("mission.shape_rules")).hint("humanity.shape_rules_hint").show(ui, theme) {
                *press = Some(Press::Go(GuiPage::Governance));
            }
        });
    });
    ui.add_space(theme.spacing_lg);

    ui.label(RichText::new(t("mission.together")).size(theme.font_size_body).italics().color(theme.text_secondary()));
    ui.add_space(theme.spacing_lg);
}

// ── The live numbers (GET /api/civilization) ───────────────────────────────────────────────────

/// Ask the server for its numbers on a worker thread (a public endpoint; the same worker-thread
/// and channel pattern as the other server-fed pages).
fn spawn_fetch(state: &mut GuiState) {
    let base = state.servers.server_url.trim_end_matches('/').to_string();
    let (tx, rx) = std::sync::mpsc::channel();
    state.governance.civ_stats_rx = Some(rx);
    state.governance.civ_stats_loaded = true;
    std::thread::spawn(move || {
        let fetch = || -> Result<GuiCivStats, String> {
            let body = crate::net::http::get(&format!("{base}/api/civilization"))
                .call()
                .map_err(|e| format!("stats: {e}"))?
                .into_body()
                .read_to_string()
                .map_err(|e| format!("read: {e}"))?;
            let val: serde_json::Value = serde_json::from_str(&body).map_err(|e| format!("parse: {e}"))?;
            Ok(GuiCivStats::from_relay_json(&val))
        };
        let _ = tx.send(fetch());
    });
}

/// Take a finished answer, and ask when nothing has been asked yet (or Refresh was pressed).
fn poll_stats(ctx: &egui::Context, state: &mut GuiState) {
    if let Some(rx) = &state.governance.civ_stats_rx {
        match rx.try_recv() {
            Ok(Ok(stats)) => {
                state.governance.civ_stats = Some(stats);
                state.governance.civ_status.clear();
                state.governance.civ_stats_rx = None;
            }
            Ok(Err(e)) => {
                state.governance.civ_status = e;
                state.governance.civ_stats_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ctx.request_repaint_after(std::time::Duration::from_millis(300));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.governance.civ_stats_rx = None;
            }
        }
    }
    if !state.governance.civ_stats_loaded && state.governance.civ_stats_rx.is_none() {
        spawn_fetch(state);
    }
}

/// The tiles of the server's numbers: (label, value, trend, progress), in the order shown. The
/// website's mission-app.js draws the same tiles from the same answer.
pub(crate) fn tiles(s: &GuiCivStats) -> Vec<(&'static str, String, String, f32)> {
    let task_progress = if s.total_tasks > 0 { s.tasks_completed as f32 / s.total_tasks as f32 } else { 0.0 };
    let new_week = if s.new_this_week > 0 { tf("civilization.new_this_week", &[("n", &s.new_this_week)]) } else { String::new() };
    let msgs_today = if s.messages_today > 0 { tf("civilization.new_today", &[("n", &s.messages_today)]) } else { String::new() };
    vec![
        (t("civilization.members"), s.total_members.to_string(), new_week, 0.0),
        (t("civilization.online_now"), s.online_now.to_string(), String::new(), 0.0),
        (t("civilization.messages"), s.total_messages.to_string(), msgs_today, 0.0),
        (t("civilization.channels"), tf("civilization.channels_value", &[("n", &s.channels), ("voice", &s.voice_channels)]), String::new(), 0.0),
        (t("civilization.projects"), s.projects.to_string(), String::new(), 0.0),
        (t("civilization.market_listings"), s.active_listings.to_string(), String::new(), 0.0),
        (t("civilization.trades_completed"), s.total_trades.to_string(), String::new(), 0.0),
        (t("civilization.tasks_done"), tf("civilization.tasks_done_value", &[("done", &s.tasks_completed), ("total", &s.total_tasks)]), String::new(), task_progress),
    ]
}

/// The activity lines under the tiles: (label, value).
pub(crate) fn activity(s: &GuiCivStats) -> Vec<(&'static str, String)> {
    vec![
        (t("civilization.most_active_channel"), if s.most_active_channel.is_empty() { "-".to_string() } else { format!("#{}", s.most_active_channel) }),
        (t("civilization.peak_online"), s.peak_online.to_string()),
        (t("civilization.tasks_in_progress"), s.tasks_in_progress.to_string()),
        (t("civilization.tasks_open"), s.tasks_open.to_string()),
        (t("civilization.listing_reviews"), s.total_reviews.to_string()),
        (t("civilization.dm_threads"), s.total_dms.to_string()),
    ]
}

/// The numbers themselves: what went wrong, if anything; the tiles; the activity.
fn live_numbers(ui: &mut egui::Ui, theme: &Theme, state: &GuiState) {
    if !state.governance.civ_status.is_empty() {
        ui.label(RichText::new(&state.governance.civ_status).color(theme.text_secondary()).size(theme.font_size_small));
    }
    let Some(s) = &state.governance.civ_stats else {
        ui.vertical_centered(|ui| {
            ui.add_space(theme.spacing_xl);
            let words = if state.governance.civ_stats_rx.is_some() { t("civilization.loading") } else { t("civilization.unreachable") };
            ui.label(RichText::new(words).size(theme.font_size_body).color(theme.text_muted()));
        });
        return;
    };
    egui::Grid::new("mission_numbers_grid").num_columns(3).spacing(Vec2::splat(theme.spacing_sm)).show(ui, |ui| {
        for (i, (label, value, trend, progress)) in tiles(s).iter().enumerate() {
            stat_card(ui, theme, label, value, trend, *progress);
            if (i + 1) % 3 == 0 {
                ui.end_row();
            }
        }
    });
    ui.add_space(theme.spacing_md);
    widgets::card(ui, theme, |ui| {
        ui.label(RichText::new(t("civilization.activity")).size(theme.font_size_heading).color(theme.text_primary()));
        ui.add_space(theme.spacing_xs);
        for (label, value) in activity(s) {
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).size(theme.font_size_body).color(theme.text_secondary()));
                ui.label(RichText::new(value).size(theme.font_size_body).color(theme.text_primary()));
            });
        }
    });
}

/// A stat tile: its label, the number large, a trend, and a progress bar when there is one (the
/// People page's counts use it too).
pub(crate) fn stat_card(ui: &mut egui::Ui, theme: &Theme, label: &str, value: &str, trend: &str, progress: f32) {
    widgets::card(ui, theme, |ui| {
        ui.set_min_width(180.0);
        // The tile owns its layout (v0.684): inside a Grid cell it inherited left-to-right, and the
        // label and value landed side by side at drifting heights.
        ui.vertical(|ui| {
            ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_muted()));
            ui.horizontal(|ui| {
                ui.label(RichText::new(value).size(theme.font_size_title).color(theme.accent()));
                if !trend.is_empty() {
                    let colour = if trend.starts_with('+') { theme.success() } else { theme.text_muted() };
                    ui.label(RichText::new(trend).size(theme.font_size_small).color(colour));
                }
            });
            if progress > 0.0 {
                widgets::progress_bar(ui, theme, progress, None);
            }
        });
    });
}

// ── Cards ──────────────────────────────────────────────────────────────────────────────────────

/// The accent-edged card, for the page's first step (Start here): it stands out, the essays recede.
fn accent_card(ui: &mut egui::Ui, theme: &Theme, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.card_padding)
        .stroke(Stroke::new(1.5_f32, theme.accent()))
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(theme.font_size_heading).color(theme.accent()));
            ui.add_space(theme.spacing_sm);
            add_contents(ui);
        });
}

/// The borderless card, for the long words, which read as prose rather than calls to action.
fn quiet_card(ui: &mut egui::Ui, theme: &Theme, title: &str, add_contents: impl FnOnce(&mut egui::Ui)) {
    Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(theme.border_radius as u8))
        .inner_margin(theme.card_padding)
        .show(ui, |ui| {
            ui.label(RichText::new(title).size(theme.font_size_heading).color(theme.text_primary()));
            ui.add_space(theme.spacing_sm);
            add_contents(ui);
        });
}

/// A chip naming one of the five things the mission ends ("End Poverty").
fn goal_chip(ui: &mut egui::Ui, theme: &Theme, goal: &str) {
    Frame::NONE
        .fill(theme.bg_card())
        .corner_radius(CornerRadius::same(6))
        .inner_margin(Margin::symmetric(10, 4))
        .stroke(Stroke::new(1.0_f32, theme.border()))
        .show(ui, |ui| {
            ui.label(RichText::new(goal).size(theme.font_size_small).color(theme.text_primary()));
        });
    ui.add_space(6.0);
}

/// A titled block of words inside a card or fold; its words may mark glossary terms ([[term]]).
fn scope_block(ui: &mut egui::Ui, theme: &Theme, title: &str, body: &str) {
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(title).size(theme.font_size_body).strong().color(theme.accent()));
    widgets::glossary_words(ui, theme, body, theme.font_size_small, theme.text_secondary());
    ui.add_space(theme.spacing_xs);
}

#[cfg(test)]
#[path = "mission_tests.rs"]
mod tests;
