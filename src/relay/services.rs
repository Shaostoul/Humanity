//! Server→Services privilege bridge (v0.262.16).
//!
//! Lets an **admin** start/stop a tiny ALLOWLISTED set of OS daemons
//! that back HumanityOS features (so "click to disable that feature" in
//! Server Settings works without SSHing the VPS), without ever giving
//! the relay arbitrary command execution.
//!
//! ── SECURITY MODEL (read before touching this file) ──────────────────
//!
//! The relay runs as the **non-root** user `humanity`. A repo-versioned
//! sudoers drop-in (`scripts/sudoers.d/humanity-relay-services`,
//! installed by the deploy pipeline) grants that user NOPASSWD for
//! EXACTLY two invocations and nothing else:
//!     /usr/bin/systemctl start  transmission-daemon.service
//!     /usr/bin/systemctl stop   transmission-daemon.service
//! (coturn, the voice daemon this was built for, left both lists on 2026-12-19, BUG-555: it is
//! banned since the 2026-08-07 incident and calls go through the relay's own call forwarder, so
//! the relay could start a program the server must never run again. The test
//! `the_sudoers_drop_in_grants_exactly_the_allowlist` keeps the two lists one.)
//!
//! Defence in depth — every layer independently prevents escalation:
//!
//! 1. **Authorization** — the WS handler MUST verify the caller is
//!    `admin`/`owner` BEFORE calling [`control`] (same gate as
//!    `server_settings_update`). [`control`] additionally takes the
//!    caller role and re-checks it (belt and suspenders).
//! 2. **Allowlist** — the ONLY place a client string maps to a unit is
//!    [`resolve`], which does an EXACT-EQUALITY lookup against a
//!    compile-time table. The unit + action handed to `sudo` are ALWAYS
//!    `&'static` constants from that table — NEVER a client-derived
//!    string. Unknown service / bad action ⇒ hard error (fails closed).
//! 3. **No shell** — `std::process::Command` with an argument vector;
//!    `sudo`/`systemctl` are exec'd directly. No `sh -c`, no string
//!    interpolation, so injection is structurally impossible.
//! 4. **`sudo -n`** — non-interactive: if the sudoers rule is absent or
//!    wrong, it fails IMMEDIATELY instead of hanging a relay thread on a
//!    password prompt (fails closed, relay unaffected).
//! 5. **Kernel/sudoers** — even if 1–4 all somehow failed, the box's
//!    sudoers grants only those 2 exact commands; nothing else is
//!    possible for the relay user.
//!
//! Status queries (`is-active`/`is-enabled`) are unprivileged (any user
//! may read systemd state) so they DON'T use sudo.
//!
//! Adding a service = add one row to [`ALLOWLIST`] AND the matching two
//! lines to the sudoers drop-in. Both are in-repo and reviewed together.

use serde::{Deserialize, Serialize};
use std::process::Command;

/// (logical id sent by clients, systemd unit, human label).
///
/// THE trust boundary. `logical id` is matched by EXACT equality only.
/// The `unit` is the only string ever passed to `systemctl` and is a
/// compile-time constant. To extend: add a row here AND two lines to
/// `scripts/sudoers.d/humanity-relay-services`, then security-review.
pub const ALLOWLIST: &[(&str, &str, &str)] = &[
    // The release seeder (docs/admin/torrent-infrastructure.md): not installed on the servers since
    // the August 2026 rebuild, kept because the operator keeps torrent seeding (2026-12-17); the
    // panel says "not installed on this server" until it is (BUG-555, GitHub issue 6).
    ("p2p", "transmission-daemon.service", "Release seeding (transmission)"),
];

/// The only privileged actions. Anything else is rejected before any
/// process is spawned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServiceAction {
    Start,
    Stop,
}

impl ServiceAction {
    /// Parse a client-supplied action. ONLY `"start"` / `"stop"`.
    /// Returns the systemctl subcommand as a `&'static str` so the
    /// value handed to `sudo` is a constant, never the input string.
    fn parse(s: &str) -> Option<(ServiceAction, &'static str)> {
        match s {
            "start" => Some((ServiceAction::Start, "start")),
            "stop" => Some((ServiceAction::Stop, "stop")),
            _ => None,
        }
    }
}

/// Live daemon state for the Services UI.
#[derive(Debug, Clone, Copy)]
pub struct DaemonStatus {
    /// systemd knows the unit (it is installed on this server). A unit it does not know is
    /// neither running nor startable, and the panel says so instead of offering Start.
    pub installed: bool,
    pub active: bool,
    pub enabled: bool,
}

/// One row for the Server Settings → Services panel (sent over WS).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServiceInfo {
    /// Allowlist logical id ("voice" / "p2p").
    pub id: String,
    /// Human label for the panel.
    pub label: String,
    /// App-side SOFT gate — when false the relay stops OFFERING the
    /// feature (instant, no restart). Sourced from server_settings;
    /// the operator flips it through the normal server_settings path.
    pub soft_enabled: bool,
    /// Backing daemon installed on this server (systemd knows its unit). When false the panel
    /// says "not installed on this server" and offers no Start or Stop (BUG-555).
    pub daemon_installed: bool,
    /// Backing daemon currently running.
    pub daemon_active: bool,
    /// Backing daemon set to start at boot.
    pub daemon_enabled: bool,
}

/// Build the Services snapshot from the allowlist + the soft toggles in
/// `server_settings` + a live (unprivileged) daemon-status probe. The
/// soft-toggle ↔ service mapping lives HERE (one place) so the WS layer
/// and UI never re-derive it.
pub fn snapshot(settings: &crate::relay::storage::ServerSettings) -> Vec<ServiceInfo> {
    ALLOWLIST
        .iter()
        .map(|(id, _unit, label)| {
            let soft_enabled = match *id {
                "p2p" => settings.p2p_distribution_enabled,
                _ => false,
            };
            let st = status(id);
            ServiceInfo {
                id: (*id).to_string(),
                label: (*label).to_string(),
                soft_enabled,
                daemon_installed: st.map(|s| s.installed).unwrap_or(false),
                daemon_active: st.map(|s| s.active).unwrap_or(false),
                daemon_enabled: st.map(|s| s.enabled).unwrap_or(false),
            }
        })
        .collect()
}

/// Resolve a client `service` id to its allowlisted entry by EXACT
/// equality. `None` = not allowlisted ⇒ caller must fail closed.
/// Returns `&'static` data — the unit can never be a client string.
pub fn resolve(service: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    ALLOWLIST.iter().find(|(id, _, _)| *id == service)
}

fn is_admin(role: &str) -> bool {
    crate::relay::handlers::msg_handlers::is_admin_role(role)
}

/// Start/stop an allowlisted daemon. `caller_role` is the resolved role
/// of the requesting account (the WS handler must have authenticated
/// it). Returns `Ok(human message)` or `Err(reason)` — NEVER panics,
/// NEVER runs anything not in the allowlist, ALWAYS fails closed.
pub fn control(caller_role: &str, service: &str, action: &str) -> Result<String, String> {
    // 1. Authorization (defence in depth — handler also gates).
    if !is_admin(caller_role) {
        return Err("not authorized (admin only)".into());
    }
    // 2. Allowlist — exact match; unit is a compile-time constant.
    let (_, unit, label) = match resolve(service) {
        Some(e) => *e,
        None => return Err(format!("unknown service '{service}' (not allowlisted)")),
    };
    // 3. Action — only start/stop; the subcommand is a constant.
    let (_, sub) = match ServiceAction::parse(action) {
        Some(a) => a,
        None => return Err(format!("invalid action '{action}' (start|stop only)")),
    };
    // 4. A program this server does not have is refused in words, before sudo (systemctl's own
    //    "Unit ... not found" would read as a fault in the bridge).
    if !status(service).map(|s| s.installed).unwrap_or(false) {
        return Err(format!("{label}: not installed on this server"));
    }
    // 5. Exec WITHOUT a shell. sudo -n: never block on a password —
    //    fail fast if the sudoers rule is missing. Both `sub` and
    //    `unit` are &'static constants resolved above.
    let out = Command::new("sudo")
        .arg("-n")
        .arg("/usr/bin/systemctl")
        .arg(sub)
        .arg(unit)
        .output();
    match out {
        Ok(o) if o.status.success() => {
            tracing::info!(target: "svc_bridge", "{} {} (by {})", sub, unit, caller_role);
            Ok(format!("{label}: {sub} OK"))
        }
        Ok(o) => {
            let code = o.status.code().unwrap_or(-1);
            let err: String = String::from_utf8_lossy(&o.stderr)
                .lines()
                .next()
                .unwrap_or("")
                .chars()
                .take(160)
                .collect();
            tracing::warn!(target: "svc_bridge", "{} {} FAILED rc={} {}", sub, unit, code, err);
            Err(format!("{label}: {sub} failed (rc={code}) {err}"))
        }
        Err(e) => {
            tracing::warn!(target: "svc_bridge", "spawn sudo failed: {e}");
            Err(format!("{label}: cannot run systemctl ({e})"))
        }
    }
}

/// Unprivileged status of an allowlisted daemon. `None` if the service
/// id isn't allowlisted. Never panics; treats any query failure as
/// "not active / not enabled" (fail closed for display).
pub fn status(service: &str) -> Option<DaemonStatus> {
    let (_, unit, _) = *resolve(service)?;
    // `is-active` / `is-enabled` need no privilege. Direct exec, no shell.
    let q = |verb: &str| -> bool {
        Command::new("/usr/bin/systemctl")
            .arg(verb)
            .arg(unit)
            .output()
            .map(|o| {
                // is-active prints "active"; is-enabled prints "enabled".
                let s = String::from_utf8_lossy(&o.stdout);
                let s = s.trim();
                s == "active" || s == "enabled"
            })
            .unwrap_or(false)
    };
    // `show -p LoadState --value` answers "loaded" for a unit systemd has, "not-found" for one it
    // does not (exit 0 either way); a masked unit cannot be started either.
    let load_state = Command::new("/usr/bin/systemctl")
        .args(["show", "-p", "LoadState", "--value", unit])
        .output()
        .map(|o| String::from_utf8_lossy(&o.stdout).into_owned())
        .unwrap_or_default();
    Some(DaemonStatus {
        installed: unit_is_installed(&load_state),
        active: q("is-active"),
        enabled: q("is-enabled"),
    })
}

/// Whether systemd's LoadState for a unit means it is there to start: "loaded" only. "not-found"
/// is a program the server does not have, "masked" one it must not start, and anything else
/// (no systemd, a failed query) is read as not installed, failing closed for display.
pub fn unit_is_installed(load_state: &str) -> bool {
    load_state.trim() == "loaded"
}

#[cfg(test)]
mod tests {
    use super::*;

    /// THE SEEDING SWITCH IS SERVED WHERE THE MANIFEST SCRIPT READS IT (GitHub issue 6, rung 1,
    /// 2026-12-19): scripts/vps/regen-releases-manifest seeds a server's releases only while
    /// /api/server-info says `"release_seeding": true`, since nothing may open the running relay's
    /// database. Off by default; the Services panel's switch turns it on and off again.
    /// scripts/tests/release-seeding.test.js holds the script's side of the same name.
    /// Seen red 2026-12-19 with the field fixed at `false`: "the switch turned on is served".
    #[tokio::test]
    async fn server_info_says_whether_this_server_seeds_releases() {
        use crate::relay::relay::RelayState;
        use crate::relay::storage::Storage;
        let state = std::sync::Arc::new(RelayState::new(Storage::open_temp("release_seeding_info")));
        let served = |info: &crate::relay::api::ServerInfoResponse| serde_json::to_value(info).unwrap()["release_seeding"].clone();
        let info = crate::relay::api::get_server_info(axum::extract::State(state.clone())).await.0;
        assert_eq!(served(&info), serde_json::json!(false), "off on a new server");
        let mut s = state.db.get_server_settings().unwrap();
        s.p2p_distribution_enabled = true;
        assert!(state.db.set_server_settings(&s, "admin_key").unwrap());
        let info = crate::relay::api::get_server_info(axum::extract::State(state.clone())).await.0;
        assert_eq!(served(&info), serde_json::json!(true), "the switch turned on is served");
        s.p2p_distribution_enabled = false;
        assert!(state.db.set_server_settings(&s, "admin_key").unwrap());
        let info = crate::relay::api::get_server_info(axum::extract::State(state.clone())).await.0;
        assert_eq!(served(&info), serde_json::json!(false), "and off again");
    }

    #[test]
    fn allowlist_resolves_only_exact_known_ids() {
        assert_eq!(resolve("p2p").unwrap().1, "transmission-daemon.service");
        // coturn is banned since 2026-08-07 (BUG-555): the relay can no longer start it.
        assert!(resolve("voice").is_none(), "the coturn row is gone");
    }

    /// THE SUDOERS DROP-IN GRANTS EXACTLY THE ALLOWLIST (BUG-555, 2026-12-19): the relay may run
    /// `systemctl start` and `stop` of each allowlisted unit and nothing else, and every unit the
    /// panel offers can actually be started. The two lists were kept in step by hand ("add a row
    /// here AND two lines to the sudoers drop-in"); coturn stayed in both for four months after it
    /// was banned. Seen RED 2026-12-19 with coturn's two lines put back in the drop-in alone:
    /// "the drop-in grants more than the allowlist: /usr/bin/systemctl start coturn.service".
    #[test]
    fn the_sudoers_drop_in_grants_exactly_the_allowlist() {
        let path = std::path::Path::new(env!("HUMANITY_REPO_ROOT")).join("scripts/sudoers.d/humanity-relay-services");
        let text = std::fs::read_to_string(&path).unwrap();
        let alias = text
            .lines()
            .map(str::trim)
            .find_map(|l| l.strip_prefix("Cmnd_Alias HUMANITY_SVC ="))
            .expect("the drop-in names its commands in one Cmnd_Alias HUMANITY_SVC line");
        let mut granted: Vec<String> = alias.split(',').map(|c| c.split_whitespace().collect::<Vec<_>>().join(" ")).collect();
        let mut wanted: Vec<String> = ALLOWLIST
            .iter()
            .flat_map(|(_, unit, _)| ["start", "stop"].map(|a| format!("/usr/bin/systemctl {a} {unit}")))
            .collect();
        granted.sort();
        wanted.sort();
        for g in &granted {
            assert!(wanted.contains(g), "the drop-in grants more than the allowlist: {g}");
        }
        for w in &wanted {
            assert!(granted.contains(w), "the allowlist offers what the drop-in does not grant: {w}");
        }
        // And the alias is the only thing granted, to the relay's user only.
        let grants: Vec<&str> = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#') && !l.starts_with("Cmnd_Alias")).collect();
        assert_eq!(grants, ["humanity ALL=(root) NOPASSWD: HUMANITY_SVC"], "one grant, to the relay's user");
    }

    /// A unit systemd does not have reads as not installed, so the panel offers no Start
    /// (BUG-555): on the servers since the August rebuild, transmission's LoadState is "not-found".
    #[test]
    fn only_a_loaded_unit_counts_as_installed() {
        assert!(unit_is_installed("loaded\n"));
        for no in ["not-found\n", "masked\n", "", "error", "bad-setting"] {
            assert!(!unit_is_installed(no), "{no:?} is not installed");
        }
    }

    #[test]
    fn allowlist_rejects_everything_else() {
        // Empty, unknown, the unit name itself, injection-y, traversal,
        // case variants — all must be None (fail closed).
        for bad in [
            "",
            "voice",
            " voice",
            "voice ",
            "VOICE",
            "coturn",
            "coturn.service",
            "transmission",
            "sshd",
            "voice;reboot",
            "voice && rm -rf /",
            "../../etc/passwd",
            "voice\n",
            "*",
        ] {
            assert!(resolve(bad).is_none(), "MUST reject {bad:?}");
        }
    }

    #[test]
    fn only_start_stop_actions_parse() {
        assert!(matches!(ServiceAction::parse("start"), Some((ServiceAction::Start, "start"))));
        assert!(matches!(ServiceAction::parse("stop"), Some((ServiceAction::Stop, "stop"))));
        for bad in [
            "restart", "reload", "enable", "disable", "status", "mask",
            "start;reboot", "start ", "Start", "", "kill", "daemon-reexec",
        ] {
            assert!(ServiceAction::parse(bad).is_none(), "MUST reject action {bad:?}");
        }
    }

    #[test]
    fn control_fails_closed_for_non_admin_and_unknown() {
        // Non-admin is rejected BEFORE any allowlist/exec.
        assert!(control("verified", "p2p", "start").is_err());
        assert!(control("", "p2p", "start").is_err());
        // Admin but unknown service / bad action → still error, no exec
        // of anything (resolve/parse reject before Command).
        assert!(control("admin", "sshd", "start").is_err());
        assert!(control("admin", "p2p", "restart").is_err());
        assert!(control("admin", "voice", "start").is_err(), "coturn can no longer be started");
        assert!(control("owner", "../x", "stop").is_err());
    }
}
