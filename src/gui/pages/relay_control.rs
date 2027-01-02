//! Relay Control Center (v0.846) - one main-menu entry to manage every relay
//! the operator owns from one PC. A left rail lists the operator's relays; the
//! detail pane has three tabs:
//!
//! - **Health** - the rich signed `POST /api/admin/stats` snapshot (version,
//!   uptime, users, messages, DB + upload size, disk usage, watchdog state,
//!   backup age). This is the data an operator used to SSH for; native never
//!   fetched it before this page.
//! - **Control** - watchdog state at a glance, plus restart/logs actions. Where
//!   no in-app endpoint exists yet, the button shows the honest CLI fallback
//!   instead of pretending (the GUI-first rule: surface the gap, never hide it).
//! - **Config** - a jump into the existing Server Settings editors (roles,
//!   channels, policy, announcements, federation) for the selected relay.
//!
//! This elevates the Server Settings ops panels into a top-level, multi-relay
//! surface. See docs/design/in-app-ops.md "Relay Control Center".

use egui::{Align, Color32, Frame, Layout, RichText, CornerRadius, Stroke, Vec2};
use humanity_core::i18n::{t, tf};

use crate::gui::theme::Theme;
use crate::gui::widgets::{self, Hint};
use crate::gui::{GuiPage, GuiState, RelayAdminStats};

use super::host_node;

/// One relay in the left rail.
struct RelayRow {
    name: String,
    url: String,
    /// Whether the app currently holds an open WS connection to this relay.
    connected: bool,
}

/// Normalize a relay URL for de-duplication + display. Delegates to the
/// canonical normalizer so rail identity matches message provenance.
fn norm_url(u: &str) -> String {
    super::chat::norm_server_url(u)
}

/// Build the relay rail from the saved servers + the currently-connected relay.
/// The connected relay is guaranteed present even if it isn't in `chat_servers`
/// yet (fresh session, before the server list is populated).
/// Rail-selection sentinel for the local "Host a node on this PC" entry.
/// Not a URL on purpose: it can never collide with a real relay row.
const LOCAL_NODE_SEL: &str = "local:this-pc";

fn collect_relays(state: &GuiState) -> Vec<RelayRow> {
    let ws_connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
    let connected_url = norm_url(&state.servers.server_url);

    let mut rows: Vec<RelayRow> = Vec::new();
    for s in &state.chat.chat_servers {
        let url = norm_url(&s.url);
        if url.is_empty() { continue; }
        let is_conn = s.connected || (url == connected_url && ws_connected);
        rows.push(RelayRow { name: s.name.clone(), url, connected: is_conn });
    }
    // Ensure the connected relay is represented.
    if !connected_url.is_empty() && !rows.iter().any(|r| r.url == connected_url) {
        rows.insert(0, RelayRow {
            name: crate::gui::pages::chat::server_display_name(&connected_url),
            url: connected_url.clone(),
            connected: ws_connected,
        });
    }
    // The locally hosted node is NOT mixed into this list anymore: it has
    // its own permanent THIS PC rail entry (operator report 2026-08-14:
    // embedding it under whichever remote relay was selected read as if
    // hosting were a setting of that server).
    // De-dupe by URL, keeping the first (connected-preferred) entry.
    let mut seen = std::collections::HashSet::new();
    rows.retain(|r| seen.insert(r.url.clone()));
    rows
}

/// "3d 4h 12m" / "5m 12s" style humanized duration.
fn fmt_duration(secs: u64) -> String {
    let d = secs / 86_400;
    let h = (secs % 86_400) / 3_600;
    let m = (secs % 3_600) / 60;
    if d > 0 { tf("server_settings.page.uptime_days", &[("d", &d), ("h", &h), ("m", &m)]) }
    else if h > 0 { tf("server_settings.page.uptime_hours", &[("h", &h), ("m", &m)]) }
    else { tf("server_settings.page.uptime_minutes", &[("m", &m), ("s", &(secs % 60))]) }
}

/// Human byte sizes: 1.4 GB / 812 MB / 47 KB.
fn fmt_bytes(n: u64) -> String {
    const KB: f64 = 1024.0;
    const MB: f64 = KB * 1024.0;
    const GB: f64 = MB * 1024.0;
    let f = n as f64;
    if f >= GB { format!("{:.1} GB", f / GB) }
    else if f >= MB { format!("{:.0} MB", f / MB) }
    else if f >= KB { format!("{:.0} KB", f / KB) }
    else { format!("{n} B") }
}

/// Fetch the statistics of the server chosen on this page.
fn spawn_admin_stats_fetch(state: &mut GuiState, base: &str) {
    state.servers.relay_admin_stats_rx = Some(fetch_admin_stats(state, base));
    state.servers.relay_admin_stats_status = t("relay_control.loading").to_string();
}

/// Kick off a background fetch of the SIGNED /api/admin/stats for `base`; the answer, or the words that say
/// why there is none, arrives on the receiver (this page, and Server settings' first one).
/// The Dilithium3 signature is computed on the worker thread (CPU-bound), so
/// the UI never blocks. Requires the operator's seed + public key (admin role
/// on the target relay); otherwise the relay returns 401/403 and we surface it.
pub(crate) fn fetch_admin_stats(state: &GuiState, base: &str) -> std::sync::mpsc::Receiver<Result<RelayAdminStats, String>> {
    let base = norm_url(base);
    let key = state.profile.profile_public_key.clone();
    let keys = state.identity.identity_keys.clone();
    let (tx, rx) = std::sync::mpsc::channel();

    std::thread::spawn(move || {
        let fetch = || -> Result<RelayAdminStats, String> {
            let keys = keys.ok_or_else(|| t("relay_control.err_no_identity").to_string())?;
            if key.is_empty() {
                return Err(t("relay_control.err_no_identity").to_string());
            }
            let ts = crate::net::identity::next_request_timestamp();
            // Signed as a request for this server (hum/request/v2, its address, admin_stats, the time).
            let sig = keys.sign_request(&base, "admin_stats", ts);

            // POST, not GET: the Dilithium key (3904 hex) + signature (~6600 hex)
            // are ~10 KB, which as query params made the URL exceed nginx's default
            // header buffer and came back as HTTP 414 URI Too Long. The body has no
            // such limit. (v0.851)
            let body = serde_json::json!({
                "key": key,
                "timestamp": ts,
                "sig": sig,
            })
            .to_string();
            let resp = crate::net::http::post(&format!("{base}/api/admin/stats"))
                .header("Content-Type", "application/json")
                .send(&body);
            let body = match resp {
                Ok(r) => r.into_body().read_to_string().map_err(|e| tf("relay_control.err_read", &[("error", &e)]))?,
                Err(ureq::Error::StatusCode(403)) =>
                    return Err(t("relay_control.err_not_admin").to_string()),
                Err(ureq::Error::StatusCode(401)) =>
                    return Err(t("relay_control.err_signature").to_string()),
                Err(ureq::Error::StatusCode(code)) =>
                    return Err(tf("relay_control.err_http", &[("code", &code)])),
                Err(e) => return Err(tf("relay_control.err_unreachable", &[("error", &e)])),
            };
            let v: serde_json::Value = serde_json::from_str(&body)
                .map_err(|e| tf("relay_control.err_parse", &[("error", &e)]))?;
            let sys = &v["system"];
            Ok(RelayAdminStats {
                user_count: v["user_count"].as_u64().unwrap_or(0),
                online_count: v["online_count"].as_u64().unwrap_or(0),
                total_messages: v["total_messages"].as_u64().unwrap_or(0),
                message_count_24h: v["message_count_24h"].as_u64().unwrap_or(0),
                db_size_bytes: v["db_size_bytes"].as_u64().unwrap_or(0),
                upload_size_bytes: v["upload_size_bytes"].as_u64().unwrap_or(0),
                uptime_seconds: v["uptime_seconds"].as_u64().unwrap_or(0),
                version: sys["version"].as_str().unwrap_or(t("server_settings.page.health_unknown")).to_string(),
                watchdog_state: sys["watchdog_state"].as_str().unwrap_or("unknown").to_string(),
                disk_used_pct: sys["disk"]["used_pct"].as_u64().map(|x| x as u32),
                disk_total_bytes: sys["disk"]["total_bytes"].as_u64(),
                disk_avail_bytes: sys["disk"]["avail_bytes"].as_u64(),
                memory_used_pct: super::server_settings::all_servers::memory_percent(&sys["memory"]),
                backup_age_secs: sys["backup"]["newest_age_secs"].as_u64(),
                backup_count: sys["backup"]["count"].as_u64(),
                queue: (|| Some([v["queue"]["behind"].as_u64()?, v["queue"]["size"].as_u64()?, v["queue"]["skips"].as_u64()?]))(),
                world_unread: v["world_unread"]["what"].as_str().map(|what| (what.to_string(), v["world_unread"]["count"].as_u64().unwrap_or(0))),
                copies_away: v["continuous_backup"]["state"].as_str().unwrap_or_default().to_string(),
            })
        };
        let _ = tx.send(fetch());
    });
    rx
}

/// Drain a finished admin-stats fetch into state (per-frame, non-blocking).
fn drain_admin_stats(ui: &mut egui::Ui, state: &mut GuiState) {
    if let Some(rx) = &state.servers.relay_admin_stats_rx {
        match rx.try_recv() {
            Ok(Ok(stats)) => {
                state.servers.relay_admin_stats = Some(stats);
                state.servers.relay_admin_stats_status.clear();
                state.servers.relay_admin_stats_rx = None;
            }
            Ok(Err(e)) => {
                state.servers.relay_admin_stats = None;
                state.servers.relay_admin_stats_status = e;
                state.servers.relay_admin_stats_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(300));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                state.servers.relay_admin_stats_status = t("relay_control.err_thread").to_string();
                state.servers.relay_admin_stats_rx = None;
            }
        }
    }
}

/// Small colored status dot, painted inline.
fn status_dot(ui: &mut egui::Ui, color: Color32) {
    let (rect, _) = ui.allocate_exact_size(Vec2::splat(10.0), egui::Sense::hover());
    ui.painter().circle_filled(rect.center(), 5.0, color);
}

pub fn draw(ctx: &egui::Context, theme: &Theme, state: &mut GuiState) {
    // Default the focused relay to the connected server on first open.
    if state.servers.relay_cc_selected.is_none() {
        let u = norm_url(&state.servers.server_url);
        if !u.is_empty() {
            state.servers.relay_cc_selected = Some(u);
        }
    }

    let relays = collect_relays(state);
    // If the selected relay vanished (server list changed), fall back to the
    // first. The THIS PC sentinel is always a valid selection: it is not a
    // relay row, so it must not be "corrected" away here.
    if let Some(sel) = state.servers.relay_cc_selected.clone() {
        if sel != LOCAL_NODE_SEL && !relays.iter().any(|r| r.url == sel) {
            state.servers.relay_cc_selected = relays.first().map(|r| r.url.clone());
        }
    } else {
        state.servers.relay_cc_selected = relays.first().map(|r| r.url.clone());
    }

    // ── Left rail: the operator's relays ──
    ctx.root_ui(|root| egui::Panel::left("relay_cc_rail")
        .resizable(false)
        .min_size(190.0)
        .max_size(230.0)
        .frame(Frame::NONE.fill(theme.bg_sidebar()).inner_margin(12.0))
        .show(root, |ui| {
            // "Servers" is the user-facing word everywhere (the chat rail
            // header, the add dialog); "relay" stays internal jargon.
            ui.label(RichText::new(t("relay_control.rail_title"))
                .size(theme.font_size_small)
                .color(theme.text_muted())
                .strong());
            ui.add_space(theme.spacing_sm);

            if relays.is_empty() {
                ui.label(RichText::new(t("relay_control.none_yet"))
                    .size(theme.font_size_small)
                    .color(theme.text_muted()));
            }

            let selected = state.servers.relay_cc_selected.clone();
            for r in &relays {
                let is_sel = selected.as_deref() == Some(r.url.as_str());
                let bg = if is_sel { theme.bg_tertiary() } else { Color32::TRANSPARENT };
                let resp = Frame::NONE
                    .fill(bg)
                    .corner_radius(CornerRadius::same(theme.border_radius as u8))
                    .inner_margin(theme.spacing_sm)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            status_dot(ui, if r.connected { theme.success() } else { theme.text_muted() });
                            ui.vertical(|ui| {
                                crate::gui::widgets::emoji::label(ui, RichText::new(&r.name)
                                    .size(theme.font_size_body)
                                    .color(theme.text_primary()));
                                ui.label(RichText::new(r.url.trim_start_matches("https://").trim_start_matches("http://"))
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()));
                            });
                        });
                    }).response;
                // Make the whole row clickable to select.
                let resp = resp.interact(egui::Sense::click());
                if resp.clicked() {
                    state.servers.relay_cc_selected = Some(r.url.clone());
                    // A new selection invalidates the cached stats.
                    state.servers.relay_admin_stats = None;
                    state.servers.relay_admin_stats_status.clear();
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
                ui.add_space(4.0);
            }

            ui.add_space(theme.spacing_md);
            if widgets::Button::secondary(t("relay_control.add"))
                .full_width()
                .hint("relay_control.add_hint")
                .show(ui, theme)
            {
                // The add-server modal lives on the Chat page; open it there.
                // Fresh form every time: the drafts kept the PREVIOUS entry's
                        // URL, so adding a second server opened pre-filled with the
                        // first one (report 2026-08-14).
                        state.chat.add_server_url_draft.clear();
                        state.chat.add_server_name_draft.clear();
                        state.chat.show_add_server_modal = true;
                state.go(GuiPage::Chat, crate::gui::How::From);
            }

            // ── THIS PC: a permanent home for the local node ──
            // It used to render at the BOTTOM of whichever remote relay was
            // selected, which read as if hosting a node were a setting OF
            // that server (operator report, 2026-08-14). It is its own
            // machine, so it gets its own rail entry, always present, with
            // the dot reflecting whether the node is serving right now.
            ui.add_space(theme.spacing_lg);
            ui.label(RichText::new(t("relay_control.this_pc"))
                .size(theme.font_size_small)
                .color(theme.text_muted())
                .strong());
            ui.add_space(4.0);
            {
                let running = host_node::node_running();
                let is_sel = selected.as_deref() == Some(LOCAL_NODE_SEL);
                let bg = if is_sel { theme.bg_tertiary() } else { Color32::TRANSPARENT };
                let resp = Frame::NONE
                    .fill(bg)
                    .corner_radius(CornerRadius::same(theme.border_radius as u8))
                    .inner_margin(theme.spacing_sm)
                    .show(ui, |ui| {
                        ui.horizontal(|ui| {
                            status_dot(ui, if running { theme.success() } else { theme.text_muted() });
                            ui.vertical(|ui| {
                                ui.label(RichText::new(t("relay_control.host"))
                                    .size(theme.font_size_body)
                                    .color(theme.text_primary()));
                                ui.label(RichText::new(if running { t("relay_control.serving") } else { t("relay_control.not_running") })
                                    .size(theme.font_size_small)
                                    .color(theme.text_muted()));
                            });
                        });
                    })
                    .response
                    .interact(egui::Sense::click());
                if resp.clicked() {
                    state.servers.relay_cc_selected = Some(LOCAL_NODE_SEL.to_string());
                    state.servers.relay_admin_stats = None;
                    state.servers.relay_admin_stats_status.clear();
                }
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                }
            }
        }));

    // ── Detail: header + tabs for the selected relay ──
    ctx.root_ui(|root| egui::CentralPanel::default()
        .frame(Frame::NONE.fill(theme.bg_panel()).inner_margin(theme.card_padding))
        .show(root, |ui| {
            let sel_url = state.servers.relay_cc_selected.clone().unwrap_or_default();
            if sel_url.is_empty() {
                // Nobody selected means nobody has a relay yet. That used to be a
                // dead end. It is the exact moment "host one yourself" is the most
                // useful thing on the page, so lead with it.
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new(t("relay_control.none_selected"))
                        .size(theme.font_size_title)
                        .color(theme.text_primary())
                        .strong());
                    ui.label(RichText::new(t("relay_control.none_selected_intro"))
                        .size(theme.font_size_body)
                        .color(theme.text_muted()));
                    ui.add_space(theme.spacing_xl);
                    ui.label(RichText::new(t("relay_control.host"))
                        .size(theme.font_size_heading)
                        .color(theme.text_primary())
                        .strong());
                    ui.add_space(theme.spacing_xs);
                    host_node::draw_section(ui, theme, state);
                });
                return;
            }
            // THIS PC selected: the whole panel belongs to the local node.
            // Its own machine, its own page; no SSH console, no VPS controls.
            if sel_url == LOCAL_NODE_SEL {
                egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                    ui.label(RichText::new(t("relay_control.host"))
                        .size(theme.font_size_title)
                        .color(theme.text_primary())
                        .strong());
                    ui.label(RichText::new(t("relay_control.host_intro"))
                        .size(theme.font_size_body)
                        .color(theme.text_muted()));
                    ui.add_space(theme.spacing_md);
                    host_node::draw_section(ui, theme, state);
                });
                return;
            }
            let sel = relays.iter().find(|r| r.url == sel_url);
            let sel_name = sel.map(|r| r.name.clone())
                .unwrap_or_else(|| crate::gui::pages::chat::server_display_name(&sel_url));
            let sel_connected = sel.map(|r| r.connected).unwrap_or(false);

            // Header
            ui.horizontal(|ui| {
                status_dot(ui, if sel_connected { theme.success() } else { theme.text_muted() });
                ui.label(RichText::new(&sel_name)
                    .size(theme.font_size_title)
                    .color(theme.text_primary())
                    .strong());
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(RichText::new(if sel_connected { t("chat.page.connected") } else { t("chat.page.offline") })
                        .size(theme.font_size_small)
                        .color(if sel_connected { theme.success() } else { theme.text_muted() }));
                });
            });
            ui.label(RichText::new(&sel_url)
                .size(theme.font_size_small)
                .color(theme.text_muted()));
            ui.add_space(theme.spacing_md);

            // One continuous scroll (Health / Control / Config stacked) instead of
            // tabs (operator 2026-07-13: "just have infinite scroll like the
            // settings menu"). Each section keeps its own heading.
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                drain_admin_stats(ui, state);

                let heading = |ui: &mut egui::Ui, words: &str| {
                    ui.label(RichText::new(words).size(theme.font_size_heading).color(theme.text_primary()).strong());
                    ui.add_space(theme.spacing_xs);
                };
                let divider = |ui: &mut egui::Ui| {
                    ui.add_space(theme.spacing_xl);
                    ui.separator();
                    ui.add_space(theme.spacing_md);
                };

                heading(ui, t("relay_control.heading_health"));
                draw_health_tab(ui, theme, state, &sel_url, sel_connected);
                divider(ui);
                heading(ui, t("relay_control.heading_control"));
                draw_control_tab(ui, theme, state, &sel_url);
                divider(ui);
                heading(ui, t("relay_control.heading_console"));
                draw_console_section(ui, theme, state);
                divider(ui);
                heading(ui, t("relay_control.heading_config"));
                draw_config_tab(ui, theme, state);
                // The local node no longer trails every remote relay's page:
                // it lives behind the permanent THIS PC rail entry.
            });
        }));
}

fn draw_health_tab(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, sel_url: &str, connected: bool) {
    // Auto-fetch once when this relay is connected and we have nothing yet.
    if connected
        && state.servers.relay_admin_stats.is_none()
        && state.servers.relay_admin_stats_rx.is_none()
        && state.servers.relay_admin_stats_status.is_empty()
    {
        spawn_admin_stats_fetch(state, sel_url);
    }

    widgets::body_hint(ui, theme, t("relay_control.health_intro"));
    ui.add_space(theme.spacing_sm);

    if let Some(s) = state.servers.relay_admin_stats.clone() {
        egui::Grid::new("relay_health_grid")
            .num_columns(2)
            .spacing([theme.spacing_xl, theme.spacing_xs])
            .show(ui, |ui| {
                let row = |ui: &mut egui::Ui, label: &str, value: String, color: Color32| {
                    ui.label(RichText::new(label).size(theme.font_size_small).color(theme.text_secondary()));
                    ui.label(RichText::new(value).size(theme.font_size_body).color(color));
                    ui.end_row();
                };
                row(ui, t("server_settings.page.health_build"), s.version.clone(), theme.text_primary());
                row(ui, t("diagnostics.uptime"), fmt_duration(s.uptime_seconds), theme.text_primary());
                row(ui, t("relay_control.row_users"), tf("relay_control.users_value", &[("total", &s.user_count), ("online", &s.online_count)]), theme.text_primary());
                row(ui, t("relay_control.row_messages"), tf("relay_control.messages_value", &[("total", &s.total_messages), ("day", &s.message_count_24h)]), theme.text_primary());
                row(ui, t("relay_control.row_database"), fmt_bytes(s.db_size_bytes), theme.text_primary());
                row(ui, t("relay_control.row_uploads"), fmt_bytes(s.upload_size_bytes), theme.text_primary());
                if let Some(pct) = s.disk_used_pct {
                    let dc = if pct >= 90 { theme.danger() } else if pct >= 75 { theme.warning() } else { theme.text_primary() };
                    let detail = match (s.disk_avail_bytes, s.disk_total_bytes) {
                        (Some(free), Some(total)) => tf("relay_control.disk_value", &[("pct", &pct), ("free", &fmt_bytes(free)), ("total", &fmt_bytes(total))]),
                        _ => tf("relay_control.disk_used", &[("pct", &pct)]),
                    };
                    row(ui, t("relay_control.row_disk"), detail, dc);
                }
                if let Some([behind, size, skips]) = s.queue {
                    let color = if skips > 0 { theme.warning() } else { theme.text_primary() };
                    row(ui, t("server_admin_page.row_queue"), tf("server_admin_page.queue_value", &[("behind", &behind), ("size", &size), ("skips", &skips)]), color);
                }
                if let Some((what, count)) = &s.world_unread {
                    let words = match what.as_str() {
                        "left_out" => tf("server_admin_page.world_unread_some", &[("count", count)]),
                        "older_copy" => t("server_admin_page.world_unread_older").to_string(),
                        _ => t("server_admin_page.world_unread_anew").to_string(),
                    };
                    row(ui, t("server_admin_page.row_world_unread"), words, theme.warning());
                }
                let (wtxt, wcolor) = watchdog_display(theme, &s.watchdog_state);
                row(ui, t("relay_control.row_watchdog"), wtxt, wcolor);
                if let Some(age) = s.backup_age_secs {
                    let cnt = s.backup_count.unwrap_or(0);
                    row(ui, t("relay_control.row_backup"), tf("relay_control.backup_value", &[("age", &fmt_duration(age)), ("n", &cnt)]), theme.text_primary());
                }
            });
        ui.add_space(theme.spacing_sm);
    }

    if !state.servers.relay_admin_stats_status.is_empty() {
        ui.label(RichText::new(&state.servers.relay_admin_stats_status)
            .size(theme.font_size_small)
            .color(theme.text_muted()));
        ui.add_space(theme.spacing_sm);
    }

    if widgets::Button::secondary(t("common.refresh"))
        .hint("relay_control.refresh_hint")
        .show(ui, theme)
    {
        spawn_admin_stats_fetch(state, sel_url);
    }
}

/// Map a watchdog state string to a label + color.
fn watchdog_display(theme: &Theme, s: &str) -> (String, Color32) {
    match s {
        "up" => (t("relay_control.watchdog_up").to_string(), theme.success()),
        "suspect" => (t("relay_control.watchdog_suspect").to_string(), theme.warning()),
        "healing" => (t("relay_control.watchdog_healing").to_string(), theme.warning()),
        "down-critical" => (t("relay_control.watchdog_down").to_string(), theme.danger()),
        _ => (t("relay_control.watchdog_unknown").to_string(), theme.text_muted()),
    }
}

fn draw_control_tab(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState, _sel_url: &str) {
    widgets::body_hint(ui, theme, t("relay_control.control_intro"));
    ui.add_space(theme.spacing_sm);

    // Watchdog state chip (from the last Health fetch).
    if let Some(s) = state.servers.relay_admin_stats.clone() {
        let (wtxt, wcolor) = watchdog_display(theme, &s.watchdog_state);
        ui.horizontal(|ui| {
            ui.label(RichText::new(tf("common.label_colon", &[("label", &t("relay_control.row_watchdog"))])).size(theme.font_size_body).color(theme.text_secondary()));
            status_dot(ui, wcolor);
            ui.label(RichText::new(wtxt).size(theme.font_size_body).color(wcolor));
        });
        if let Some(age) = s.backup_age_secs {
            ui.label(RichText::new(tf("relay_control.newest_backup", &[("age", &fmt_duration(age))]))
                .size(theme.font_size_small).color(theme.text_muted()));
        }
    } else {
        ui.label(RichText::new(t("relay_control.watchdog_unread"))
            .size(theme.font_size_small).color(theme.text_muted()));
    }
    ui.add_space(theme.spacing_md);

    // Restart + Logs: these now RUN over SSH (v0.858) via the Console below, so the
    // operator never has to leave the app for a second terminal. The buttons queue
    // the command into the Console section, where the output appears.
    ui.horizontal(|ui| {
        if widgets::Button::secondary(t("relay_control.restart"))
            .hint("relay_control.restart_hint")
            .disabled(state.servers.vps_console_running)
            .show(ui, theme)
        {
            run_vps_command(state, t("relay_control.restart"), "sudo systemctl restart humanity-relay");
        }
        if widgets::Button::secondary(t("relay_control.logs"))
            .hint("relay_control.logs_hint")
            .disabled(state.servers.vps_console_running)
            .show(ui, theme)
        {
            run_vps_command(state, t("relay_control.logs"), "journalctl -u humanity-relay -n 100 --no-pager");
        }
    });
    ui.add_space(theme.spacing_md);

    // The helper programs beside the relay (BUG-555): the release seeder is the only one since
    // coturn (TURN, voice) was banned on 2026-08-07; Server settings, Services, starts and stops it
    // and says when a server does not have it.
    ui.label(RichText::new(t("relay_control.helpers_title"))
        .size(theme.font_size_small).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    ui.label(RichText::new(t("relay_control.helpers_body"))
        .size(theme.font_size_small).color(theme.text_muted()));
    ui.add_space(theme.spacing_xs);
    if widgets::Button::secondary(t("relay_control.open_server_settings")).hint("relay_control.open_server_settings_hint").show(ui, theme) {
        state.go_to(super::server_settings::contents::place("health"), crate::gui::How::From);
    }
}

/// The in-app server console (v0.858). Runs commands on the VPS over SSH straight
/// from the app, so administering the server is not "go open another program" — the
/// all-in-one principle (docs/design/in-app-ops.md). It shells to the system `ssh`
/// with the `humanity-vps` host alias, which uses the operator's existing key + config;
/// on a machine without that key the command simply fails with an SSH error, so the
/// box is naturally operator-gated by key possession.
fn draw_console_section(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    drain_vps_console(state);

    widgets::body_hint(ui, theme, t("relay_control.console_intro"));
    ui.add_space(theme.spacing_sm);

    // One-click common operations. Each is a plain, readable command so there is no
    // hidden behavior, and the operator can see exactly what runs.
    ui.label(RichText::new(t("relay_control.common_tasks")).size(theme.font_size_small).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    let quick: [(&str, &str); 5] = [
        (t("relay_control.quick_status"), "systemctl status humanity-relay --no-pager -n 5"),
        (t("relay_control.quick_disk"), "df -h /"),
        (t("relay_control.quick_memory"), "free -h"),
        (t("relay_control.quick_nginx"), "nginx -t"),
        (t("diagnostics.uptime"), "uptime"),
    ];
    ui.horizontal_wrapped(|ui| {
        for (label, cmd) in quick {
            if widgets::Button::ghost(label)
                .tooltip(cmd)
                .disabled(state.servers.vps_console_running)
                .show(ui, theme)
            {
                run_vps_command(state, label, cmd);
            }
        }
    });
    ui.add_space(theme.spacing_md);

    // Free command entry. Enter or Run submits.
    ui.label(RichText::new(t("relay_control.run_command")).size(theme.font_size_small).color(theme.text_secondary()).strong());
    ui.add_space(theme.spacing_xs);
    ui.horizontal(|ui| {
        let resp = ui.add(
            egui::TextEdit::singleline(&mut state.servers.vps_console_input)
                .desired_width(ui.available_width() - 90.0)
                .hint_text(t("relay_control.command_placeholder")),
        )
        .hint("relay_control.command_hint");
        let submit = (resp.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter)))
            || widgets::Button::primary(t("server_settings.all_actions.run")).hint("relay_control.run_hint").disabled(state.servers.vps_console_running).show(ui, theme);
        if submit && !state.servers.vps_console_running {
            let cmd = state.servers.vps_console_input.trim().to_string();
            if !cmd.is_empty() {
                state.servers.vps_console_input.clear();
                run_vps_command(state, &cmd.clone(), &cmd);
            }
        }
    });
    ui.add_space(theme.spacing_sm);

    if state.servers.vps_console_running {
        ui.horizontal(|ui| {
            ui.spinner();
            ui.label(RichText::new(t("relay_control.running")).size(theme.font_size_small).color(theme.text_muted()));
        });
        ui.ctx().request_repaint();
        ui.add_space(theme.spacing_xs);
    }

    // Output transcript. Monospace, scrollable, newest at the bottom.
    if !state.servers.vps_console_output.is_empty() {
        ui.horizontal(|ui| {
            ui.label(RichText::new(t("relay_control.output")).size(theme.font_size_small).color(theme.text_secondary()).strong());
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if widgets::Button::ghost(t("notifications.list_clear")).hint("relay_control.clear_hint").show(ui, theme) {
                    state.servers.vps_console_output.clear();
                }
                if widgets::Button::ghost(t("common.copy")).hint("relay_control.copy_hint").show(ui, theme) {
                    ui.ctx().copy_text(state.servers.vps_console_output.clone());
                }
            });
        });
        ui.add_space(theme.spacing_xs);
        Frame::NONE
            .fill(theme.bg_secondary())
            .corner_radius(CornerRadius::same(theme.border_radius as u8))
            .inner_margin(theme.spacing_sm)
            .show(ui, |ui| {
                egui::ScrollArea::vertical()
                    .max_height(320.0)
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(&state.servers.vps_console_output)
                                    .monospace()
                                    .size(theme.font_size_small)
                                    .color(theme.text_secondary()),
                            )
                            .wrap(),
                        );
                    });
            });
    }
}

/// Spawn `ssh humanity-vps <command>` on a worker thread and stream the result back.
/// Never blocks the UI. `BatchMode=yes` means it fails fast instead of hanging on a
/// password prompt; `ConnectTimeout` bounds a dead host.
fn run_vps_command(state: &mut GuiState, label: &str, command: &str) {
    // Echo the command into the transcript immediately so the operator sees what ran.
    state.servers.vps_console_output.push_str(&format!("$ {command}\n"));
    state.servers.vps_console_running = true;

    let (tx, rx) = std::sync::mpsc::channel();
    state.servers.vps_console_rx = Some(rx);

    let label = label.to_string();
    let command = command.to_string();
    std::thread::spawn(move || {
        let result = std::process::Command::new("ssh")
            .arg("-o")
            .arg("BatchMode=yes")
            .arg("-o")
            .arg("ConnectTimeout=10")
            .arg("humanity-vps")
            .arg(&command)
            .output();
        let (out, ok) = match result {
            Ok(o) => {
                let mut s = String::from_utf8_lossy(&o.stdout).into_owned();
                let err = String::from_utf8_lossy(&o.stderr);
                if !err.trim().is_empty() {
                    s.push_str(&err);
                }
                if s.trim().is_empty() {
                    s = format!("{}\n", t("relay_control.no_output"));
                }
                (s, o.status.success())
            }
            Err(e) => (
                format!("{}\n", tf("relay_control.ssh_failed", &[("error", &e)])),
                false,
            ),
        };
        let _ = tx.send((label, out, ok));
    });
}

/// Drain a finished command into the transcript.
fn drain_vps_console(state: &mut GuiState) {
    if let Some(rx) = &state.servers.vps_console_rx {
        if let Ok((_label, out, ok)) = rx.try_recv() {
            state.servers.vps_console_output.push_str(&out);
            if !out.ends_with('\n') {
                state.servers.vps_console_output.push('\n');
            }
            if !ok {
                state.servers.vps_console_output.push_str(t("relay_control.exited_nonzero"));
                state.servers.vps_console_output.push('\n');
            }
            state.servers.vps_console_output.push('\n');
            state.servers.vps_console_rx = None;
            state.servers.vps_console_running = false;
        }
    }
}

fn draw_config_tab(ui: &mut egui::Ui, theme: &Theme, state: &mut GuiState) {
    widgets::body_hint(ui, theme, t("relay_control.config_intro"));
    ui.add_space(theme.spacing_sm);

    // Each with the topic of Server settings it opens.
    let items = [
        (t("relay_control.config_roles"), t("relay_control.config_roles_desc"), "roles"),
        (t("server_settings.page.channels_title"), t("relay_control.config_channels_desc"), "channels"),
        (t("server_settings.topics.security.name"), t("server_settings.topics.security.about"), "security"),
        (t("relay_control.config_announcements"), t("relay_control.config_announcements_desc"), "channels"),
        (t("server_settings.topics.linked.name"), t("relay_control.config_federation_desc"), "linked"),
    ];
    for (title, desc, topic) in items {
        Frame::NONE
            .fill(theme.bg_card())
            .stroke(Stroke::new(1.0_f32, theme.border()))
            .corner_radius(CornerRadius::same(theme.border_radius as u8))
            .inner_margin(theme.spacing_md)
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.vertical(|ui| {
                        ui.label(RichText::new(title).size(theme.font_size_body).color(theme.text_primary()));
                        ui.label(RichText::new(desc).size(theme.font_size_small).color(theme.text_muted()));
                    });
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if widgets::Button::secondary(t("server_settings.all_actions.open")).hint("relay_control.config_open_hint").show(ui, theme) {
                            state.go_to(super::server_settings::contents::place(topic), crate::gui::How::From);
                        }
                    });
                });
            });
        ui.add_space(theme.spacing_sm);
    }
}
