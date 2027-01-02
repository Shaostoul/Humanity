//! Servers: settings, admin, relay control, host node and backups: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.servers.<field>`. The area's fields, as the design's sort names them: Servers: settings, admin, relay control, host node, backups.

#[allow(unused_imports)]
use crate::gui::*;

/// A channel's boxes in Server Settings > Channels (pages/server_settings/channels.rs), as they are typed. Held
/// only while they differ from the channel: an untouched one shows what the server last sent.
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
    /// The first run's server as it was when its server step was opened, which that step's Back returns to
    /// (gui/pages/title.rs `leave_server_step`). Empty: the official one.
    pub server_before_step: String,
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
    /// The Server Settings page: its topic, its search, its two panes (pages/server_settings/contents.rs).
    pub server_settings_page: crate::gui::pages::server_settings::contents::Page,
    /// Its first page: what the server said of how it does (pages/server_settings/overview.rs).
    pub server_settings_overview: crate::gui::pages::server_settings::overview::Page,
    /// Its Security topic: when the server was last asked (pages/server_settings/security.rs).
    pub server_settings_security: crate::gui::pages::server_settings::security::Page,
    /// Its Channels: the one shown, and what is being done to them (pages/server_settings/channels.rs).
    pub server_settings_channels: crate::gui::pages::server_settings::channels::Page,
    /// What is typed in a channel's boxes and not saved, by the channel's id.
    pub server_settings_channel_drafts: std::collections::HashMap<String, ChannelDraft>,
    /// The name and the line typed for a new channel.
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
    /// Players banned from the 3D game world only, never from the chat (free speech is a right, playing on a shared
    /// world a privilege: docs/design/characters-and-servers.md). Populated by the
    /// `game_banned_list` reply (admins only). Empty until requested.
    pub game_bans: Vec<crate::relay::storage::GameBan>,
    /// True once a `game_banned_list_request` was sent this session so the
    /// page doesn't re-request every repaint. Reset on disconnect.
    pub game_bans_requested: bool,
    /// The plot id or public key typed into "Homes on the ship" (ship homes 1b, `game_release_plot`).
    pub game_admin_plot_key: String,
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
    /// The server's settings with what is edited here and not saved, in whichever topic; None: nothing
    /// has been. Each topic saves its own fields (pages/server_settings/settings_draft.rs).
    pub server_settings_draft: Option<crate::relay::storage::ServerSettings>,
    /// The settings edited here whose value on the server changed meanwhile (another admin saved, or this app
    /// was offline), by their names: their topic says so before a Save writes over it.
    pub server_settings_changed: std::collections::BTreeSet<String>,
    /// The settings the last Save of a topic was of, and all of them as they were before it, so one press puts
    /// them back (settings_draft.rs `step_back`).
    pub server_settings_before: Option<(Vec<&'static str>, crate::relay::storage::ServerSettings)>,
    /// Server Settings > Members: who is picked (pages/server_settings/members.rs).
    pub server_settings_members: crate::gui::pages::server_settings::members::Page,
    /// Server Settings > Roles: which role is open (pages/server_settings/roles.rs).
    pub server_settings_roles: crate::gui::pages::server_settings::roles::Page,
    /// The channel picked under Clean up, by its id; empty: the one open in Chat (pages/server_settings/cleanup.rs).
    pub server_settings_channel_picked: String,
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
    /// Server Settings' topics on the server's action registry (2026-10-22): Warnings, Linked
    /// servers, Safety, Every action and its log (state_types/admin_console.rs).
    pub admin_console: AdminConsoleState,
    /// Host-a-node autostart (operator field test 2: "I can't seem to
    /// reconnect to my self-relay when I restart the app" -- the node was
    /// simply not running). Set when the node is started, cleared on Stop;
    /// the saved form reproduces the exact node at next launch (host_node.rs `HostNodeSettings`).
    pub host_node: crate::gui::pages::host_node::HostNodeSettings,
    /// The press in Server Settings that asks "Are you sure?" now, by its id (widgets/ask_first.rs).
    pub server_settings_confirm_action: Option<String>,
}

impl Default for ServersArea {
    fn default() -> Self {
        Self {
            server_url: OFFICIAL_SERVER.to_string(),
            server_field_draft: false,
            server_before_step: String::new(),
            server_connected: false,
            server_check_rx: None,
            server_check_error: String::new(),
            server_settings_page: Default::default(),
            server_settings_overview: Default::default(),
            server_settings_security: Default::default(),
            server_settings_channels: Default::default(),
            server_settings_channel_drafts: std::collections::HashMap::new(),
            server_settings_new_channel: ChannelDraft::default(),
            server_settings: None,
            server_settings_requested: false,
            service_state: Vec::new(),
            backup_list: Vec::new(),
            backup_list_requested: false,
            game_bans: Vec::new(),
            game_bans_requested: false,
            game_admin_plot_key: String::new(),
            game_admin_clock_draft: None,
            shared_world_date: None,
            game_admin_date_draft: String::new(),
            server_info_cache: std::collections::HashMap::new(),
            server_info_loader: None,
            server_settings_draft: None,
            server_settings_changed: Default::default(),
            server_settings_before: None,
            server_settings_members: Default::default(),
            server_settings_roles: Default::default(),
            server_settings_channel_picked: String::new(),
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
