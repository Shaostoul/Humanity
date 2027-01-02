//! The desktop app's half of the server's action registry (2026-10-22; src/relay/admin/,
//! docs/design/in-app-ops.md): fetch the list (`GET /api/admin/actions`), run an action
//! (`POST /api/admin/actions/run`, signed with this identity's Dilithium3 key over
//! `relay::admin::run_purpose`, the very function the relay checks with), and take the answers in
//! each frame. Every request runs on a worker thread, so the page never waits on the network; the
//! answers come back over `AdminConsoleState::tx`.

use crate::net::http::RequestExt;
use std::time::Duration;

use serde_json::{json, Value};

use crate::gui::{AdminReply, GuiState};
use humanity_core::i18n::{t, tf, tn};


/// The connected server's web address, or None while the app is not connected to one.
pub(crate) fn server_base(state: &GuiState) -> Option<String> {
    let connected = state.chat.ws_client.as_ref().map_or(false, |c| c.is_connected());
    (connected && !state.servers.server_url.is_empty()).then(|| state.servers.server_url.trim_end_matches('/').to_string())
}

/// The views belong to one server: talking to another drops them.
fn track_server(state: &mut GuiState, base: &str) {
    if state.servers.admin_console.server != base {
        state.servers.admin_console.forget_views();
        state.servers.admin_console.server = base.to_string();
    }
}

/// Fetch the server's registry (`GET /api/admin/actions`).
pub(crate) fn fetch_registry(state: &mut GuiState) {
    let Some(base) = server_base(state) else {
        state.servers.admin_console.registry_status = t("server_settings.admin_api.connect_first").into();
        return;
    };
    track_server(state, &base);
    let tx = state.servers.admin_console.tx.clone();
    state.servers.admin_console.in_flight += 1;
    state.servers.admin_console.registry_status = t("common.loading").into();
    std::thread::spawn(move || {
        let result = (|| -> Result<crate::relay::admin::Registry, String> {
            let body = match crate::net::http::get(&format!("{base}/api/admin/actions")).call() {
                Ok(r) => r.into_body().read_to_string().map_err(|e| tf("server_settings.admin_api.list_unreadable", &[("error", &e)]))?,
                Err(ureq::Error::StatusCode(404)) => return Err(t("server_settings.admin_api.older_list").into()),
                Err(ureq::Error::StatusCode(code)) => return Err(tf("server_settings.admin_api.answered", &[("code", &code)])),
                Err(e) => return Err(tf("server_settings.admin_api.unreachable", &[("error", &e)])),
            };
            serde_json::from_str(&body).map_err(|e| tf("server_settings.admin_api.list_parse", &[("error", &e)]))
        })();
        let _ = tx.send(AdminReply::Registry { server: base, result });
    });
}

/// Run `action` with `inputs` on the connected server, signed; `confirm` is a destructive
/// action's confirm word.
pub(crate) fn run_action(state: &mut GuiState, action: &str, inputs: Value, confirm: Option<String>) {
    let Some(base) = server_base(state) else {
        note(state, action, false, t("server_settings.admin_api.connect_first").into());
        return;
    };
    track_server(state, &base);
    #[cfg(test)]
    if let Some(asked) = &mut state.servers.admin_console.asked {
        asked.push((action.to_string(), inputs, confirm));
        return;
    }
    let key = state.profile.profile_public_key.clone();
    let keys = state.identity.identity_keys.clone();
    let tx = state.servers.admin_console.tx.clone();
    state.servers.admin_console.in_flight += 1;
    let action = action.to_string();
    std::thread::spawn(move || {
        let result = (|| -> Result<Value, String> {
            let keys = keys.ok_or_else(|| t("server_settings.admin_api.no_identity").to_string())?;
            if key.is_empty() {
                return Err(t("server_settings.admin_api.no_identity").into());
            }
            let inputs_text = inputs.to_string();
            let ts = crate::net::identity::next_request_timestamp();
            // The Dilithium3 signature is CPU work: it is made here, on the worker, not the UI.
            let sig = keys.sign_request(&base, &crate::relay::admin::run_purpose(&action, &inputs_text), ts);
            let body = json!({ "key": key, "timestamp": ts, "sig": sig, "action": action, "inputs": inputs_text, "confirm": confirm }).to_string();
            match crate::net::http::refusal(crate::net::http::post(&format!("{base}/api/admin/actions/run")).keep_refusals().header("Content-Type", "application/json").send(&body)) {
                Ok(r) => serde_json::from_str(&crate::net::http::text(r).map_err(|e| tf("server_settings.admin_api.answer_unreadable", &[("error", &e)]))?)
                    .map_err(|e| tf("server_settings.admin_api.answer_unreadable", &[("error", &e)])),
                Err(crate::net::http::Failed::Refused(code, r)) => {
                    let v: Value = serde_json::from_str(&crate::net::http::text(r).unwrap_or_default()).unwrap_or(Value::Null);
                    Err(v["error"].as_str().map(str::to_string).unwrap_or_else(|| {
                        if code == 404 { t("server_settings.admin_api.older_actions").to_string() } else { tf("server_settings.admin_api.answered", &[("code", &code)]) }
                    }))
                }
                Err(e) => Err(tf("server_settings.admin_api.unreachable", &[("error", &e)])),
            }
        })();
        let _ = tx.send(AdminReply::Ran { server: base, action, result });
    });
}

/// Put an action's sentence where its panel shows it.
fn note(state: &mut GuiState, action: &str, ok: bool, message: String) {
    // A list answers with what the panel then draws, so its sentence would only repeat it (the
    // website does the same, web/pages/server-settings-console.js `run`).
    let message = if ok && (action.ends_with(".list") || ["flood.status", "line.status", "traffic.status", "homes.status"].contains(&action)) { String::new() } else { message };
    let c = &mut state.servers.admin_console;
    if action.starts_with("alerts.") {
        c.alerts_status = (ok, message.clone());
    } else if action.starts_with("federation.") {
        c.federation_status = (ok, message.clone());
    } else if action.starts_with("flood.") {
        c.flood_status = (ok, message.clone());
    } else if action.starts_with("line.") {
        c.line_status = (ok, message.clone());
    } else if action.starts_with("traffic.") {
        c.traffic_status = (ok, message.clone());
    } else if action.starts_with("servers.") {
        c.servers_status = (ok, message.clone());
    } else if action.starts_with("homes.") {
        c.homes_status = (ok, message.clone());
    } else if action == "log.recent" {
        c.log_status = message.clone();
    }
    c.results.insert(action.to_string(), (ok, message));
}

/// Take in every answer that has arrived. Called each frame a console panel is drawn.
pub(crate) fn drain(state: &mut GuiState, ctx: &egui::Context) {
    loop {
        let reply = match state.servers.admin_console.rx.try_recv() {
            Ok(r) => r,
            Err(_) => break,
        };
        let c = &mut state.servers.admin_console;
        c.in_flight = c.in_flight.saturating_sub(1);
        match reply {
            AdminReply::Registry { server, result } => {
                if server != c.server {
                    continue;
                }
                match result {
                    Ok(r) => {
                        c.registry = Some(r);
                        c.registry_status.clear();
                    }
                    Err(e) => c.registry_status = e,
                }
            }
            AdminReply::Ran { server, action, result } => {
                if server != c.server {
                    continue;
                }
                let (ok, message) = match &result {
                    // The server's own sentence when it sends one, else this app's.
                    Ok(v) => (true, v["message"].as_str().unwrap_or(t("server_settings.admin_api.done")).to_string()),
                    Err(e) => (false, e.clone()),
                };
                if let Ok(v) = &result {
                    let data = &v["data"];
                    c.answers.insert(action.clone(), data.clone());
                    if action.starts_with("alerts.") && data.get("channels").is_some() {
                        c.alerts = Some(data.clone());
                        if action != "alerts.list" {
                            c.alert_edit = None;
                        }
                    }
                    if action.starts_with("federation.") && data.get("peers").is_some() {
                        c.federation = Some(data.clone());
                    }
                    // Every flood action answers with the whole status (admin/flood.rs).
                    if action.starts_with("flood.") && data.get("settings").is_some() {
                        c.flood = Some(data.clone());
                    }
                    if action.starts_with("line.") && data.get("rules").is_some() {
                        c.line = Some(data.clone());
                    }
                    if action.starts_with("traffic.") && data.get("rules").is_some() {
                        c.traffic = Some(data.clone());
                    }
                    if action == "system.servers" {
                        c.servers = Some(super::all_servers::in_our_words(data));
                    }
                    if action.starts_with("homes.") && data.get("rules").is_some() {
                        c.homes = Some(data.clone());
                        // The box shows the server's list again.
                        c.homes_drafts.remove(super::homes::ASIDE);
                    }
                    if action == "log.recent" {
                        c.log = Some(data["entries"].as_array().cloned().unwrap_or_default());
                    }
                }
                // A change refreshes the admin log if it is open.
                let changed = ok && !action.ends_with(".list") && action != "log.recent" && !action.ends_with(".status");
                note(state, &action, ok, message);
                if changed && state.servers.admin_console.log.is_some() {
                    run_action(state, "log.recent", json!({}), None);
                }
            }
        }
    }
    if state.servers.admin_console.in_flight > 0 {
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}

/// "3 minutes ago" for a time in milliseconds since 1970.
pub(crate) fn time_ago(ms: i64) -> String {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as i64).unwrap_or(0);
    let s = ((now - ms) / 1000).max(0);
    match s {
        0..=59 => t("server_settings.admin_api.just_now").into(),
        60..=3_599 => tf("server_settings.admin_api.minutes_ago", &[("n", &(s / 60))]),
        3_600..=86_399 => tf("server_settings.admin_api.hours_ago", &[("n", &(s / 3_600))]),
        _ => tn("server_settings.admin_api.days_ago", s / 86_400, &[]),
    }
}

/// "3 h" for a span in seconds.
pub(crate) fn span_words(secs: u64) -> String {
    match secs {
        0..=59 => tf("server_settings.admin_api.seconds", &[("n", &secs)]),
        60..=3_599 => tf("server_settings.admin_api.minutes", &[("n", &(secs / 60))]),
        3_600..=86_399 => tf("server_settings.admin_api.hours", &[("n", &(secs / 3_600))]),
        _ => tn("server_settings.admin_api.days", i64::try_from(secs / 86_400).unwrap_or(i64::MAX), &[]),
    }
}
