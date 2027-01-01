//! Servers: settings, admin, relay control, host node and backups: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.servers.<field>`. The area's fields, as the design's sort names them: Servers: settings, admin, relay control, host node, backups.

#[allow(unused_imports)]
use crate::gui::*;

/// In-flight edit state for one row of the Server Settings → Channels
/// spreadsheet (v0.188.0). Held only while the row differs from its channel
/// (2026-12-19): an untouched row shows the channel as the server last sent
/// it, and the table's one Save sends each row that has a draft as
/// `channel_update`.
#[derive(Debug, Clone, Default)]
pub struct ChannelDraft {
    pub name: String,
    pub description: String,
    pub read_level: humanity_protocol::chat_access::ReadLevel,
    pub post_level: humanity_protocol::chat_access::PostLevel,
    pub federated: bool,
    pub voice_enabled: bool,
    /// The channel's own longest line (GitHub #85); 0: each poster's role limit.
    pub max_chars: u32,
    /// The text pinned at its top; empty: none.
    pub pinned_text: String,
    /// Minutes it keeps its messages; 0: forever; None: as the server.
    pub keep_minutes: Option<i64>,
    /// The heading it stands under; empty: none.
    pub heading: String,
}

pub struct ServersArea {
    /// Server URL input field.
    pub server_url: String,
    /// The Server field holds an address the person typed and has not connected: a draft that
    /// only Connect dials (BUG-160). Its own state, not `ws_manually_disconnected` (a Disconnect):
    /// it never goes with a parked connection and never holds a connection's reconnect after a
    /// drop (BUG-160's follow-up). See gui/connections.rs, `dial_address`.
    pub server_field_draft: bool,
    /// Whether currently connected to a server.
    pub server_connected: bool,
    /// Onboarding step 1's "Connect" button (v0.643) used to just set
    /// `server_connected = true` unconditionally with no real check -- the
    /// full WS identify handshake genuinely can't happen yet at this step
    /// (the auto-connect gate in src/lib.rs requires `onboarding_complete`,
    /// and identity/pubkey isn't created until step 2), so this is instead a
    /// lightweight `/health` reachability probe, spawned on a background
    /// thread (mirrors src/updater.rs's `check_now` mpsc pattern) so the UI
    /// thread never blocks on the network. `None` = idle, `Some(rx)` =
    /// checking (poll it once per frame in `draw_step_server`).
    #[allow(clippy::type_complexity)]
    pub server_check_rx: Option<std::sync::mpsc::Receiver<Result<(), String>>>,
    /// Human-readable error from the last failed reachability check (empty
    /// if the last check succeeded or none has run yet).
    pub server_check_error: String,
    /// Active tab index on the Server Settings page (v0.188.0).
    /// 0 = Overview (USER/MOD/ADMIN tiered sections).
    /// 1 = Channels (spreadsheet editor).
    /// 2 = Members (list with role + actions).
    /// 3 = Reports (placeholder for v0.189 mod review surface).
    pub server_settings_tab: u8,
    /// Per-channel-row draft state for the Channels spreadsheet — keyed
    /// by channel id, value is the in-flight edit (name, desc, flags).
    /// A row has one only while it differs from its channel (2026-12-19), and
    /// the table's one Save sends every row that has one.
    pub server_settings_channel_drafts: std::collections::HashMap<String, ChannelDraft>,
    /// What the Channels table's last Save did, a line per row it touched: saved, or not saved
    /// and why (2026-12-19). Drawn under the titles' Save.
    pub server_settings_channel_lines: Vec<StatusLine>,
    /// Pending "new channel" row at the bottom of the Channels grid.
    pub server_settings_new_channel: ChannelDraft,
    /// Cached server-wide settings received from the relay (v0.200.0).
    /// Populated on `server_settings_state` WS message. None means we
    /// haven't received the state yet (during initial connect, before
    /// any modify happens). UI uses defaults until populated.
    pub server_settings: Option<crate::relay::storage::ServerSettings>,
    /// True once this socket asked the server for its settings (gui/connections.rs
    /// `ask_server_settings_once`, after the sign-in completes), so it asks once, not every
    /// frame. Cleared when a socket signs in (`socket_signed_in`), so every new socket asks even
    /// when the settings are known, and when the socket drops, is disconnected or the server
    /// changes.
    pub server_settings_requested: bool,
    /// Server→Services snapshot from the relay's `service_state` reply
    /// (admin-only; sent after `service_control` start/stop/refresh).
    /// Each entry: soft gate + live daemon active/enabled. Empty until
    /// the admin opens the Services panel (which sends a refresh).
    /// v0.262.16.
    pub service_state: Vec<crate::relay::services::ServiceInfo>,
    /// Backup files from the `backup_list` WS message (admin-targeted).
    /// Drives the Server Settings -> Backups panel. v0.938.
    pub backup_list: Vec<crate::relay::storage::backups::BackupEntry>,
    /// True once a `backup_list_request` was sent this session.
    pub backup_list_requested: bool,
    /// Players banned from the 3D game world only. Populated by the
    /// `game_banned_list` reply (admins only). Empty until requested.
    pub game_bans: Vec<crate::relay::storage::GameBan>,
    /// True once a `game_banned_list_request` was sent this session so the
    /// page doesn't re-request every repaint. Reset on disconnect.
    pub game_bans_requested: bool,
    /// The target public key typed into the Game Admin ban form.
    pub game_admin_target_key: String,
    /// The reason typed into the Game Admin ban form.
    pub game_admin_ban_reason: String,
    /// The plot id or public key typed into "Homes on the ship" (ship homes 1b, `game_release_plot`).
    pub game_admin_plot_key: String,
    /// Last status / error line shown on the Game Admin page.
    pub game_admin_status: String,
    /// The speed an admin has picked in "Shared world clock" and not yet
    /// applied (pages/world_clock_admin.rs); None follows the server's.
    pub game_admin_clock_draft: Option<f32>,
    /// The shared world's date as the server last said it ("2026-12-24"; `game_time_sync`), and the
    /// one an admin is writing in Server Settings > Shared world clock.
    pub shared_world_date: Option<String>,
    pub game_admin_date_draft: String,
    /// reuse: site: fetched server metadata (GET /api/server-info) by server id, for the launcher's
    /// server pane (v0.478); asked again when 10 s old with the switch off (`server_info_kept`).
    pub server_info_cache: std::collections::HashMap<String, ServerInfo>,
    /// In-flight server-info fetch: (server id, result channel). One at a time.
    pub server_info_loader: Option<(String, std::sync::mpsc::Receiver<Result<ServerInfo, String>>)>,
    /// In-progress draft of server settings being edited in the admin
    /// UI. None = not editing. Cloned from `server_settings` when admin
    /// opens the editor. Save button sends a ServerSettingsUpdate WS
    /// message and clears the draft.
    pub server_settings_draft: Option<crate::relay::storage::ServerSettings>,
    /// True while `server_settings_draft` holds unsaved edits and the server's settings changed
    /// under them (another admin saved, or they were changed while this app was offline): the
    /// Server Settings page says so, because Save sends the whole copy and would put the old
    /// values back (gui/connections.rs `changed_under_edits`). Cleared with the copy.
    pub server_settings_changed_underneath: bool,
    /// Username target for kick/mute/ban/verify/promote actions.
    pub server_settings_target_user: String,
    /// Draft input for "Redeem friend code" (Server Settings → User). (v0.722)
    pub redeem_code_draft: String,
    /// Draft input for "Revoke a device" key prefix (Server Settings → User). (v0.722)
    pub revoke_key_draft: String,
    /// The line under Server Settings about the last thing done or refused, and how it is drawn.
    pub server_settings_status: StatusLine,
    /// Live server health snapshot (Server Settings → System health, v0.720).
    /// Read-only: /health + /api/stats of the connected server, fetched on a
    /// worker thread. In-app ops slice 1 native parity (docs/design/in-app-ops.md).
    pub system_health: Option<SystemHealth>,
    /// System-health fetch status line ("Loading…", error text, or empty).
    pub system_health_status: String,
    /// In-flight system-health fetch (worker thread → per-frame drain).
    pub system_health_rx: Option<std::sync::mpsc::Receiver<Result<SystemHealth, String>>>,
    /// Active detail tab in the Relay Control Center: 0 Health / 1 Control / 2 Config.
    pub relay_cc_tab: usize,
    /// The relay URL currently focused in the Relay Control Center left rail
    /// (defaults to the connected server on first open).
    pub relay_cc_selected: Option<String>,
    /// Rich admin health snapshot from the signed /api/admin/stats (Relay
    /// Control Center → Health). Only populated when the operator is admin.
    pub relay_admin_stats: Option<RelayAdminStats>,
    /// Admin-stats fetch status line ("Loading…", error text, or empty).
    pub relay_admin_stats_status: String,
    /// In-flight admin-stats fetch (worker thread → per-frame drain).
    pub relay_admin_stats_rx: Option<std::sync::mpsc::Receiver<Result<RelayAdminStats, String>>>,
    /// The command being typed into the console input.
    pub vps_console_input: String,
    /// Accumulated console transcript (commands + their output), newest at the bottom.
    pub vps_console_output: String,
    /// In-flight command result (worker thread → per-frame drain): (label, output, ok).
    pub vps_console_rx: Option<std::sync::mpsc::Receiver<(String, String, bool)>>,
    /// True while a command is running, so the UI can show a spinner + block re-runs.
    pub vps_console_running: bool,
    /// Server Settings > ADMIN's panels on the server's action registry (2026-10-22): Alert
    /// channels, Federation, Every admin action and the admin log (state_types/admin_console.rs).
    pub admin_console: AdminConsoleState,
    /// Host-a-node autostart (operator field test 2: "I can't seem to
    /// reconnect to my self-relay when I restart the app" -- the node was
    /// simply not running). Set when the node is started, cleared on Stop;
    /// the saved form reproduces the exact node at next launch (host_node.rs `HostNodeSettings`).
    pub host_node: crate::gui::pages::host_node::HostNodeSettings,
    /// Whether the danger-zone confirm-delete prompt is showing.
    pub server_settings_confirm_action: Option<String>,
}

impl Default for ServersArea {
    fn default() -> Self {
        Self {
            server_url: OFFICIAL_SERVER.to_string(),
            server_field_draft: false,
            server_connected: false,
            server_check_rx: None,
            server_check_error: String::new(),
            server_settings_tab: 0,
            server_settings_channel_drafts: std::collections::HashMap::new(),
            server_settings_channel_lines: Vec::new(),
            server_settings_new_channel: ChannelDraft::default(),
            server_settings: None,
            server_settings_requested: false,
            service_state: Vec::new(),
            backup_list: Vec::new(),
            backup_list_requested: false,
            game_bans: Vec::new(),
            game_bans_requested: false,
            game_admin_target_key: String::new(),
            game_admin_ban_reason: String::new(),
            game_admin_plot_key: String::new(),
            game_admin_status: String::new(),
            game_admin_clock_draft: None,
            shared_world_date: None,
            game_admin_date_draft: String::new(),
            server_info_cache: std::collections::HashMap::new(),
            server_info_loader: None,
            server_settings_draft: None,
            server_settings_changed_underneath: false,
            server_settings_target_user: String::new(),
            redeem_code_draft: String::new(),
            revoke_key_draft: String::new(),
            server_settings_status: StatusLine::default(),
            system_health: None,
            system_health_status: String::new(),
            system_health_rx: None,
            relay_cc_tab: 0,
            relay_cc_selected: None,
            relay_admin_stats: None,
            relay_admin_stats_status: String::new(),
            relay_admin_stats_rx: None,
            vps_console_input: String::new(),
            vps_console_output: String::new(),
            vps_console_rx: None,
            vps_console_running: false,
            admin_console: AdminConsoleState::default(),
            host_node: Default::default(),
            server_settings_confirm_action: None,
        }
    }
}

/// One line under the Server Settings page about the last thing done or refused: its words and
/// the banner they are drawn in. Whoever writes the line says which it is; the banner never reads
/// it back out of the words. Until 2026-12-15 it turned red only for a line starting "Error" or
/// "Failed", which no line did (in English or any other language), so a refusal was drawn green
/// with a tick (BUG-527).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusLine {
    /// The words, already in the reader's language.
    pub text: String,
    /// How the banner draws them.
    pub kind: crate::gui::widgets::AlertKind,
}

impl StatusLine {
    /// Something asked for was done or sent (drawn as a success).
    pub fn done(text: impl Into<String>) -> Self {
        Self { text: text.into(), kind: crate::gui::widgets::AlertKind::Success }
    }

    /// Something was refused or could not be done (drawn as an error).
    pub fn problem(text: impl Into<String>) -> Self {
        Self { text: text.into(), kind: crate::gui::widgets::AlertKind::Error }
    }

    /// No line: the banner is not drawn.
    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Take the line away.
    pub fn clear(&mut self) {
        *self = Self::default();
    }
}

impl Default for StatusLine {
    fn default() -> Self {
        Self::done(String::new())
    }
}
