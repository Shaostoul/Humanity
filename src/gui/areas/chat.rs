//! Chat, messages, groups and organisations: one area of `GuiState`, the base service's (docs/design/base-service.md, prep B).
//!
//! Carved VERBATIM out of `GuiState` (src/gui/mod.rs) on 2026-12-15: the fields, their doc comments
//! and their default values are exactly as they were there; code reaches them as
//! `state.chat.<field>`. The area's fields, as the design's sort names them: Chat, messages, groups and organisations.

#[allow(unused_imports)]
use crate::gui::*;

pub struct ChatArea {
    /// In-world interactive chat panel open (v0.772): Enter opens it, which
    /// frees the cursor + disables look/move so you can read + type in the
    /// same relay chat as the Chat page/website without leaving the 3D world.
    pub chat_input_active: bool,
    /// Set true when chat_input_active just opened so the panel requests
    /// keyboard focus for its input exactly once (re-focusing every frame
    /// would steal focus from the channel buttons). (v0.772)
    pub chat_input_focus_pending: bool,
    pub orgs_page: crate::gui::pages::orgs::OrgsPage, // the Organisations page: its logs, forms and the text to copy
    pub chat_input: String,
    /// v0.282.0: peers currently typing in the active channel. Keyed by
    /// sender pubkey to avoid duplicate "X is typing…" rows when a peer
    /// emits multiple rate-limited typing events. Value = (display_name,
    /// when_received) — the renderer prunes entries older than 3 seconds
    /// to match the web client's auto-clear behavior.
    pub chat_typing_users: std::collections::HashMap<String, (String, std::time::Instant)>,
    /// v0.282.0: last time WE sent a typing indicator. Sites that want
    /// to emit typing should consult this for the 3-second rate limit
    /// rather than sending on every keystroke (matches the relay's
    /// `TYPING_RATE_LIMIT_SECS` so we never get silently dropped).
    pub chat_typing_last_sent: Option<std::time::Instant>,
    /// When the user clicks "Reply" on a message, this holds the parent context.
    /// Cleared on send or cancel. Drives the "Replying to ... [X]" banner above the input.
    pub chat_reply_to: Option<ReplyContext>,
    pub chat_messages: Vec<ChatMessage>,
    /// Whether the message search modal is open.
    pub chat_search_open: bool,
    /// Live search input text.
    pub chat_search_query: String,
    /// Most recent search results (cleared when the modal closes).
    pub chat_search_results: Vec<ChatSearchResult>,
    /// The search on this device and a chosen result (chat/local_search.rs, C12).
    pub(crate) chat_local_search: crate::gui::pages::chat::local_search::LocalSearch,
    /// Pins per channel (id → list of pinned messages).
    /// Populated by `pins_sync` and `pin_added` server messages.
    pub chat_pins: std::collections::HashMap<String, Vec<ChatPin>>,
    /// Whether the pins modal is open.
    pub chat_pins_open: bool,
    /// `(timestamp_ms, draft_content)` for the message currently being edited.
    /// None = no edit in progress.
    pub chat_edit_target: Option<(u64, String)>,
    /// Timestamps of messages sent from THIS client (for dedup on echo).
    pub chat_sent_timestamps: Vec<u64>,
    /// The longest chat line each server says I may post there, by normalized server URL (its
    /// `my_limits` on sign-in and after a role change, or a refusal that named it, 2026-10-24).
    /// The message box shows the characters past it in red on dark red (chat/line_limit.rs).
    pub chat_line_limits: std::collections::HashMap<String, usize>,
    /// Each of my servers' federation links, from its own /api/federation/servers: a Commons room
    /// merges only servers that are linked (pages/chat/commons.rs, 2026-10-24).
    pub federation_links: crate::gui::pages::chat::FederationLinks,
    pub chat_channels: Vec<ChatChannel>,
    pub chat_active_channel: String,
    /// A link's channel waiting for its server's channel list (chat/channel_link.rs, 2026-11-03).
    pub chat_link_pending: Option<String>,
    /// The people whose whole key this app has, on the server it is on (engine/member_rows.rs): itself, the
    /// owner, and whoever is in front of the person. The list of everybody is `members`.
    pub chat_users: Vec<ChatUser>,
    pub members: crate::engine::member_rows::Members,
    /// Notices that wait for their sender's name (engine/member_rows.rs `when_named`).
    pub unnamed_notices: Vec<crate::engine::member_rows::Unnamed>,
    pub chat_dms: Vec<ChatDm>,
    pub chat_servers: Vec<ChatServer>,
    pub chat_friends: Vec<ChatUser>,
    /// Keys of everyone I follow — RAW from the relay's follow_list, so it
    /// includes offline people that `chat_friends` (filtered against the
    /// online `chat_users`) misses. Drives the follow-direction badges. (v0.721)
    pub chat_following_keys: std::collections::HashSet<String>,
    /// Keys of everyone who follows ME (follow_list.followers + live
    /// follow_update). The relay always sent this; native dropped it until
    /// v0.721 — which is why the "Follows you" badges disappeared.
    pub chat_followers: std::collections::HashSet<String>,
    pub ws_client: Option<crate::net::ws_client::WsClient>,
    pub ws_status: String,
    /// Parked (background) relay connections, sockets still live. The ACTIVE
    /// connection is never in this list -- it lives in the legacy ws_* /
    /// chat_* fields; see ServerConnection for the model.
    pub connections: Vec<ServerConnection>,
    /// Whether the user manually disconnected (suppresses auto-reconnect).
    pub ws_manually_disconnected: bool,
    /// Countdown to next reconnect attempt (seconds).
    pub ws_reconnect_timer: f32,
    /// Current reconnect delay with exponential backoff (seconds).
    pub ws_reconnect_delay: f32,
    /// Number of consecutive failed reconnect attempts.
    pub ws_reconnect_attempts: u32,
    /// True after the relay sent "Too many connection attempts" (v0.544). Holds the 65s back-off in
    /// place (the connection OPENS before the throttled identify, so the on-connect backoff reset
    /// would otherwise clobber it and loop). Cleared when the next retry actually fires.
    pub ws_rate_limited: bool,
    /// The URL the CURRENT ws_client was actually dialed for. server_url
    /// doubles as the editable input draft, so it can drift mid-session
    /// (user typing a new address while still connected); parking and
    /// provenance must key by what we truly connected to, never the draft.
    /// Set at every connect site; empty when never connected.
    pub connected_server_url: String,
    /// The most this person may upload in one file on the connected server, in a room
    /// (`upload_limit_mb`) and in a private conversation (`private_limit_mb`), from their own entry
    /// of its peer list, with the server and identity they were told to: they count only there
    /// (chat/attach_send.rs `Limits::of`; `chat::ATTACH_MAX_BYTES` until the server says).
    pub upload_limits: crate::gui::pages::chat::UploadLimits,
    /// This connection's upload token, with the server it is for (its own entry of that server's
    /// peer list, `upload_token`): every upload carries it (`?token=`). The bare `?key=` the
    /// desktop used to send proved nothing about who was sending and is gone (2026-10-11).
    pub upload_token: Option<(String, String)>,
    /// Chat history fetch result: (channel, body-or-error). Fetched on a
    /// background thread with short timeouts because the old inline ureq
    /// call had NO timeout and ran on the render thread: with the relay
    /// unreachable it stalled every frame loop ~21 s per reconnect cycle
    /// (the 2026-08-13 "app froze in chat" report).
    pub history_rx: Option<std::sync::mpsc::Receiver<(String, Result<String, String>)>>,
    /// The open room's newest read failed (gui/pages/chat/room_history.rs `RoomFailed`): said at the
    /// top of its list, until it is read or another room is opened.
    pub(crate) room_failed: Option<crate::gui::pages::chat::room_history::RoomFailed>,
    /// Reading the open room back, page by page, to its first post (BUG-552,
    /// gui/pages/chat/room_history.rs `ReadBack`): None until the room's newest read says what lies
    /// before it, and again once another room is opened.
    pub(crate) read_back: Option<crate::gui::pages::chat::room_history::ReadBack>,
    /// The chat box on the other pages: open or not, and its size (AppConfig `chat_box`,
    /// gui/chat_box.rs).
    pub chat_box: crate::gui::chat_box::ChatBox,
    /// Hold-Tab "reveal" peek (v0.429): triples the label distances and shows labels
    /// through walls across all owned/explored rooms. True only while Tab is held.
    pub reveal_held: bool,
    /// The public "I'm live" time of each of them by key, from the member list (engine/member_rows.rs):
    /// the member list's and the profile card's live badge.
    pub chat_live: std::collections::HashMap<String, u64>,
    /// The game world's own notices (the systems' `player_notices`, the catch-up's "while you were
    /// away") raised while the person is not in a world, before they enter one this session or
    /// while the character picker is open: held here and shown when they enter (BUG-253,
    /// gui/world_entry.rs), never as toasts over the picker or the pages before it.
    pub held_world_notices: Vec<crate::gui::world_entry::Held>,
    /// Count of WebSocket messages received this session (network overlay).
    pub ws_msgs_in: u64,
    /// The relay's identify handshake (nonce challenge -> Dilithium proof -> bind) has COMPLETED
    /// on the current socket (v0.794). Set when the first post-bind message (peer_list) arrives;
    /// cleared at every connect call site. Pre-bind, the relay's identify loop silently DISCARDS
    /// any other message type -- a game_join sent the instant is_connected() went true was
    /// dropped, so the client showed "Shared world" while the server never registered the player
    /// (found by the v0.793 autopilot two-instance test; a fast-loading real client could hit
    /// the same race).
    pub ws_identified: bool,
    /// Whether initial channel history has been fetched after connecting.
    pub history_fetched: bool,
    /// Per-section unlock state for `lockable_gate` (private sections like the
    /// Wallet). In memory only — never persisted, so a restart re-locks all.
    pub section_locks: std::collections::HashMap<String, crate::gui::widgets::LockState>,
    /// In-flight clipboard-image upload (v0.307.0): `(target_channel, rx)` where
    /// rx yields the uploaded image URL or an error. The network POST runs on a
    /// worker thread so a big paste doesn't freeze the UI; the drain sends the
    /// chat message with the returned URL on the main thread (needs ws_client +
    /// the signing key).
    #[cfg(feature = "native")]
    pub clipboard_upload: Option<(String, std::sync::mpsc::Receiver<Result<String, String>>)>,
    /// Messages written while not connected, and the DMs on their way (pages/chat/outbox.rs).
    pub chat_outbox: crate::gui::pages::chat::ChatOutbox,
    /// Open file-attach picker modal (v0.708, in-app file browser).
    /// Some = the chat attach picker is open.
    pub chat_attach_picker: Option<crate::gui::widgets::file_browser::FilePickerState>,
    /// Whether the user profile modal is open.
    pub chat_user_modal_open: bool,
    /// Display name of the user shown in the modal.
    pub chat_user_modal_name: String,
    /// Public key of the user shown in the modal.
    pub chat_user_modal_key: String,
    /// "+ Add Server" modal (v0.187.0). Lets the user paste a relay URL
    /// (e.g. https://other-server.example) and connect to it. Maintains
    /// the previous server list rather than swapping — multi-server
    /// support is the eventual goal.
    pub show_add_server_modal: bool,
    pub add_server_url_draft: String,
    pub add_server_name_draft: String,
    pub show_create_group_modal: bool,
    pub new_group_name: String,
    /// Create-group choice: share full message history with members who join
    /// later (signed into group_v1). false = private (default, forward secrecy).
    pub new_group_share_history: bool,
    /// Set after a successful create — the shareable invite ticket to copy.
    /// The modal flips into "share this ticket" mode while `Some`.
    pub create_group_ticket: Option<String>,
    /// Inline status/error for the create modal.
    pub create_group_status: String,
    pub show_join_group_modal: bool,
    pub join_group_invite_code: String,
    /// Inline status/error for the join modal.
    pub join_group_status: String,
    /// Set to the joined group's name after a successful join — the modal flips
    /// into a "✅ Joined …" confirmation view while `Some` so the user has
    /// visible feedback that it worked (instead of the modal silently closing).
    pub join_group_result: Option<String>,
    /// P2P (signed-object) groups the user is a member of — read-only cache of
    /// the relay's `/api/v2/groups` projection. Rendered in the left panel
    /// alongside legacy `chat_groups` during the migration. Refreshed after
    /// create/join and on explicit refresh.
    pub p2p_groups: Vec<crate::net::api_v2::P2pGroupInfo>,
    /// When the P2P-groups projection was last fetched — used to do a one-time
    /// fetch on first render so the list is populated without a manual action.
    pub p2p_groups_last_fetch: Option<std::time::Instant>,
    /// Transient status line for the P2P-group invite action (e.g.
    /// "Invite copied"). Shown briefly in the group header / popup.
    pub p2p_group_invite_status: String,
    /// The group id currently open (matches the active `p2pgroup:<id>` channel).
    /// Empty when no P2P group is open.
    pub p2p_group_active_id: String,
    /// Current epoch number for the open group (used when sending).
    pub p2p_group_chat_epoch: u64,
    /// Decapsulated 32-byte AES key for the current epoch. None = we don't have
    /// a copy yet (no epoch issued, or it isn't sealed to us).
    pub p2p_group_chat_epoch_key: Option<Vec<u8>>,
    /// Every epoch key read for the open group (epoch → key): what a light refresh opens the log
    /// with (p2p_group_load.rs `poll_open_group`). Cleared when another group opens.
    pub p2p_group_epoch_keys: std::collections::HashMap<u64, Vec<u8>>,
    /// When the open group was last loaded in full (roster, every key, the creator's re-key), as
    /// opposed to refreshed.
    pub p2p_group_last_full: Option<std::time::Instant>,
    /// The open group's last read gave no messages (the server refused or did not answer): said in
    /// an empty view, which would otherwise read as "no messages".
    pub p2p_group_read_failed: bool,
    /// When we last KICKED OFF a background refresh of the open group — drives
    /// the periodic reload cadence.
    pub p2p_group_last_fetch: Option<std::time::Instant>,
    /// Roster index for the open group: author fingerprint → full pubkey hex
    /// (lets group messages reuse the standard identicon + name resolution).
    pub p2p_group_fp_to_key: std::collections::HashMap<String, String>,
    /// Roster index for the open group: author fingerprint → display name.
    pub p2p_group_fp_to_name: std::collections::HashMap<String, String>,
    /// In-flight background load for the open group: `(group_id, receiver)`.
    /// Drained each frame; applied if it still matches the active group.
    #[cfg(feature = "native")]
    pub p2p_group_loader:
        Option<(String, std::sync::mpsc::Receiver<crate::net::api_v2::GroupLoad>)>,
    /// In-flight background refresh of the whole P2P-group list (keeps the left
    /// rail + member counts fresh when membership changes on another client,
    /// and detects when the open group was disbanded/left elsewhere).
    #[cfg(feature = "native")]
    pub p2p_groups_list_loader:
        Option<std::sync::mpsc::Receiver<Vec<crate::net::api_v2::P2pGroupInfo>>>,
    /// True while a freshly-opened group is still loading (shows "Loading…"
    /// instead of the no-key/no-message hint for that brief window).
    pub p2p_group_loading: bool,
    /// inc-2: object_ids of group messages already handled over the WebRTC mesh
    /// (sent or received P2P), so a push + the 2s relay poll don't double-render
    /// the same message. Mirrors the web's `_p2pGroupSeenObjIds`. Cleared on
    /// group switch (in `spawn_group_load(fresh=true)`).
    #[cfg(feature = "native")]
    pub p2p_group_seen_obj_ids: std::collections::HashSet<String>,
    pub dm_settings_popup_open: bool,
    /// Notification preferences (v0.641, was unwired client-side despite the relay + web
    /// client already fully supporting it -- see `update_notification_prefs`/
    /// `get_notification_prefs`/`notification_prefs_data` in `src/relay/relay.rs`, mirrored by
    /// `web/pages/settings-app.js`). Defaults match the server's own column defaults
    /// (`notification_prefs` table) so a not-yet-fetched popup shows sensible values instead
    /// of a false "off." `notif_prefs_loaded` is false until the first real
    /// `notification_prefs_data` round-trips.
    pub notif_dm_enabled: bool,
    pub notif_mentions_enabled: bool,
    pub notif_tasks_enabled: bool,
    pub notif_dnd_start: Option<String>,
    pub notif_dnd_end: Option<String>,
    /// The quiet-hours exceptions (rung 2, synced like the rest): a friend's DM, and a mention or
    /// reply, still notify during quiet hours. Off by default, as the server's columns.
    pub notif_quiet_friends: bool,
    pub notif_quiet_mentions: bool,
    pub notif_prefs_loaded: bool,
    /// Local encrypted DM history for the ACTIVE server (sealed-sender
    /// cutover, 2026-08-23). The relay's mailbox is a delivery window
    /// that expires and carries no sender; this store is the archive.
    /// One per (identity, server) — reset on server switch.
    pub dm_store: Option<crate::net::dm_store::DmStore>,
    /// This connection's own mailbox fetch (10n N7, 10o O1): sent once per connection with a fresh
    /// ref and read only on its own last page. Until then the pass sweep waits, so a device that
    /// was offline learns its own notes before it sends anything, and a live `dm_new` does not
    /// move the read position; after it, a live `dm_new` moves it only to the very next number
    /// (BUG-466; net/mailbox_fetch.rs). A new socket starts from `Default`.
    pub dm_fetch: crate::net::mailbox_fetch::MailboxFetch,
    /// "Who can reach me" (step B, 2026-10-09): a change asked of the server and not yet
    /// answered, and who refused our messages. The settings themselves live in `dm_store`.
    pub reach: crate::net::reach::ReachUi,
    /// The people this identity has blocked (step C, 2026-10-09): one encrypted file per
    /// identity, NOT per server, loaded by `engine::block::ensure_block_list`. Kept across a
    /// server switch: a key is the same person on every server.
    pub block_list: Option<crate::net::block_list::BlockList>,
    /// Reports (step D, 2026-10-09): the Report dialog, the reasons, and the admins' list.
    pub reports: crate::net::report::ReportUi,
    /// The pace of the friendship-pass sweep's `dm_put`s, under the server's limit (net/put_pacer.rs).
    pub pass_pacer: crate::net::put_pacer::PutPacer,
    /// Pass sends waiting for the server's `dm_put_ok` / `dm_put_refused` (10l, net/put_answers.rs).
    pub pending_puts: crate::net::put_answers::PendingPuts,
    /// Warnings under received messages (step F, 2026-10-10): the patterns, and the ones dismissed.
    pub warnings: crate::net::warnings::WarningsUi,
    /// The protected setup (step G, 2026-10-10): its saved state (config.json only) and the PIN
    /// prompt, the steps of turning it on, and a one-shot permission (engine/protected.rs).
    pub protected: crate::net::protected::ProtectedUi,
    /// All role definitions, from the relay's `role_list` WS broadcast
    /// (sent on connect + after any role change). Drives the user-modal
    /// role dropdown + badge colors. Empty until the first broadcast.
    /// v0.241 (roles Phase R2).
    pub chat_roles: Vec<crate::relay::storage::RoleDef>,
    /// Per-role working copies for the Server Settings → Roles editor,
    /// keyed by role id. Seeded from `chat_roles` on first edit of a
    /// row; lets the operator tweak label/color/caps before pressing
    /// Save (which sends role_upsert). v0.242 (Phase R3).
    pub roles_drafts: std::collections::HashMap<String, crate::relay::storage::RoleDef>,
    /// The "add a custom role" form draft. id starts empty (operator
    /// types one). v0.242 (Phase R3).
    pub new_role_draft: crate::relay::storage::RoleDef,
    /// Currently-banned users for the Server Settings → Banned users
    /// admin panel. Populated by the `banned_list` WS message (only
    /// admins receive it). Empty until the panel requests it. v0.245.
    pub chat_banned_users: Vec<crate::relay::storage::BannedUser>,
    /// True once a `banned_list_request` has been sent this session so
    /// the panel doesn't re-request every repaint. Reset on disconnect.
    pub chat_banned_requested: bool,
    /// Currently-muted users for the Server Settings → Muted users mod
    /// panel. Populated by the `muted_list` WS message (mods/admins
    /// only). v0.246.
    pub chat_muted_users: Vec<crate::relay::storage::MutedUser>,
    /// True once a `muted_list_request` has been sent this session.
    /// Reset on disconnect (mirrors chat_banned_requested).
    pub chat_muted_requested: bool,
    pub show_channel_edit_modal: bool,
    pub edit_channel_id: String,
    pub edit_channel_name: String,
    pub edit_channel_description: String,
    /// Whether the delete confirmation is showing in the edit modal.
    pub edit_channel_confirm_delete: bool,
    /// reuse: an `ImageCache` (it obeys the switch inside): fetches, decodes and keeps images in
    /// chat messages so they render inline instead of as raw /uploads/... text.
    pub image_cache: crate::gui::widgets::image_cache::ImageCache,
    /// URL of the image currently shown full-screen in the viewer modal.
    /// `None` means the modal is closed.
    pub image_viewer_url: Option<String>,
    /// A 3D model posted in chat, open in its own window (View in 3D on the file's card,
    /// chat/public_files.rs). `None` means the window is closed.
    pub chat_model_view: Option<crate::gui::model_view::Viewer>,
    /// The videos posted in chat, each played inside its message (2026-11-06; from 2026-10-18 one
    /// at a time in a window, which is now Full window): chat/inline_video.rs.
    pub(crate) chat_video: crate::gui::pages::chat::inline_video::ChatVideos,
    pub chat_connection_collapsed: bool,
    pub chat_dm_collapsed: bool,
    pub chat_groups_collapsed: bool,
    pub chat_servers_collapsed: bool,
    /// COMMONS section (bridged federated rooms) collapse state.
    pub chat_commons_collapsed: bool,
    /// Whether each server's channel list is folded, as the person chose it (normalized URL ->
    /// folded). A server they never folded or opened is folded unless it is the current one
    /// (chat/left_panel.rs `server_folded`, docs/design/chat-channels.md section 5): at dozens of
    /// servers (the operator is on 36 Discord servers) the list stays one line a server.
    /// Persisted.
    pub chat_server_folds: std::collections::HashMap<String, bool>,
    /// The pinned texts folded to one line on this device (chat/pinned_text.rs): "<normalized
    /// server URL>#<room>" -> the fingerprint of the words that were folded, so a room's new text is
    /// shown open once more. Persisted.
    pub pinned_folded: std::collections::HashMap<String, String>,
    /// URL of the server row currently being dragged for reordering, if any.
    /// Session-only; the resulting ORDER is what persists (saved_servers).
    pub server_drag: Option<String>,
    /// The "what is the Commons?" explainer modal (question mark on the
    /// COMMONS section header).
    pub show_commons_info: bool,
    pub chat_connected_server_collapsed: bool,
    pub chat_friends_collapsed: bool,
    pub chat_members_collapsed: bool,
    /// Set by the winit layer (src/lib.rs window_event) when Ctrl+V is
    /// pressed on the Chat page. The chat page reads + clears this each
    /// frame and, if an image is on the clipboard, uploads it. Needed
    /// because egui-winit swallows Ctrl+V (translates to Event::Paste
    /// text-only, returns before emitting the V key event) so egui's
    /// input layer never sees Ctrl+V for an image clipboard. v0.234.
    pub pending_clipboard_paste: bool,
    /// Highlighted row in the @mention autocomplete popup. Up/Down arrows
    /// move it; Enter / click / hover select. Reset to 0 whenever the
    /// match set changes. v0.235.
    pub chat_mention_index: usize,
    /// Which message's reaction-popup is currently open (timestamp_ms key).
    /// Popups open only on Þ hover; the popup_hovered gate (sticky-on-popup)
    /// is only honored once a popup is actually open for that message.
    /// This prevents the reaction popup from opening when the user just
    /// hovers the message text right of the pill (operator feedback
    /// 2026-05-12 - "if I mouse over the text of a reply the reaction
    /// pill comes up even though I never clicked on the Þ"). v0.229.
    pub chat_open_popup_ts: Option<u64>,
    /// How many DM conversations to show (3, 5, 10, or 0 = all)
    pub chat_dm_display_limit: usize,
    pub chat_left_panel_locked: bool,
    pub chat_right_panel_locked: bool,
    pub chat_left_panel_width: f32,
    pub chat_right_panel_width: f32,
}

impl Default for ChatArea {
    fn default() -> Self {
        Self {
            chat_input_active: false,
            chat_input_focus_pending: false,
            orgs_page: Default::default(),
            chat_input: String::new(),
            chat_typing_users: std::collections::HashMap::new(),
            chat_typing_last_sent: None,
            chat_reply_to: None,
            chat_messages: Vec::new(),
            chat_search_open: false,
            chat_search_query: String::new(),
            chat_search_results: Vec::new(),
            chat_local_search: Default::default(),
            chat_pins: std::collections::HashMap::new(),
            chat_pins_open: false,
            chat_edit_target: None,
            chat_sent_timestamps: Vec::new(),
            chat_line_limits: std::collections::HashMap::new(),
            federation_links: Default::default(),
            chat_channels: Vec::new(),
            chat_active_channel: humanity_protocol::chat_access::MAIN_CHANNEL.to_string(),
            chat_link_pending: None,
            chat_users: Vec::new(),
            members: Default::default(),
            unnamed_notices: Vec::new(),
            chat_dms: Vec::new(),
            chat_servers: Vec::new(),
            chat_friends: Vec::new(),
            chat_following_keys: std::collections::HashSet::new(),
            chat_followers: std::collections::HashSet::new(),
            ws_client: None,
            connections: Vec::new(),
            ws_status: humanity_core::i18n::t("chat.left_panel.not_connected").to_string(),
            ws_manually_disconnected: false,
            ws_reconnect_timer: 0.0,
            ws_reconnect_delay: crate::net::ws_client::RECONNECT_DELAY_INITIAL_SECS,
            ws_reconnect_attempts: 0,
            ws_rate_limited: false,
            connected_server_url: String::new(),
            upload_limits: Default::default(),
            upload_token: None,
            history_rx: None,
            room_failed: None,
            read_back: None,
            chat_box: Default::default(),
            reveal_held: false,
            chat_live: std::collections::HashMap::new(),
            held_world_notices: Vec::new(),
            ws_msgs_in: 0,
            ws_identified: false,
            history_fetched: false,
            section_locks: std::collections::HashMap::new(),
            #[cfg(feature = "native")]
            clipboard_upload: None,
            chat_outbox: Default::default(),
            chat_attach_picker: None,
            chat_user_modal_open: false,
            chat_user_modal_name: String::new(),
            chat_user_modal_key: String::new(),
            show_add_server_modal: false,
            add_server_url_draft: String::new(),
            add_server_name_draft: String::new(),
            show_create_group_modal: false,
            dm_settings_popup_open: false,
            notif_dm_enabled: true,
            notif_mentions_enabled: true,
            notif_tasks_enabled: true,
            notif_dnd_start: None,
            notif_dnd_end: None,
            notif_quiet_friends: false,
            notif_quiet_mentions: false,
            notif_prefs_loaded: false,
            dm_store: None,
            dm_fetch: Default::default(),
            reach: Default::default(),
            block_list: None,
            reports: Default::default(),
            pass_pacer: Default::default(),
            pending_puts: Default::default(),
            warnings: Default::default(),
            protected: Default::default(),
            chat_roles: Vec::new(),
            roles_drafts: std::collections::HashMap::new(),
            new_role_draft: {
                // Blank template for a new custom role: empty id (operator
                // types one), sensible non-privileged defaults.
                let mut r = crate::relay::storage::RoleDef::default();
                r.id = String::new();
                r.label = String::new();
                r.color = "#7E57C2".to_string();
                r.trust_level = 1;
                r.built_in = false;
                r.can_stream = true; // every role may until an admin says otherwise, as the seeded ones
                r.can_upload = true;
                r.can_voice = true;
                r.can_image_share = true; // a typical custom role (e.g. "family") shares media
                r.can_file_share = true;
                r.base_tier = "verified".to_string();
                r.sort_order = 50;
                r
            },
            chat_banned_users: Vec::new(),
            chat_banned_requested: false,
            chat_muted_users: Vec::new(),
            chat_muted_requested: false,
            new_group_name: String::new(),
            new_group_share_history: false,
            create_group_ticket: None,
            create_group_status: String::new(),
            show_join_group_modal: false,
            join_group_invite_code: String::new(),
            join_group_status: String::new(),
            join_group_result: None,
            p2p_groups: Vec::new(),
            p2p_groups_last_fetch: None,
            p2p_group_invite_status: String::new(),
            p2p_group_active_id: String::new(),
            p2p_group_chat_epoch: 0,
            p2p_group_chat_epoch_key: None,
            p2p_group_epoch_keys: Default::default(),
            p2p_group_last_full: None,
            p2p_group_read_failed: false,
            p2p_group_last_fetch: None,
            p2p_group_fp_to_key: std::collections::HashMap::new(),
            p2p_group_fp_to_name: std::collections::HashMap::new(),
            #[cfg(feature = "native")]
            p2p_group_loader: None,
            #[cfg(feature = "native")]
            p2p_groups_list_loader: None,
            p2p_group_loading: false,
            #[cfg(feature = "native")]
            p2p_group_seen_obj_ids: std::collections::HashSet::new(),
            show_channel_edit_modal: false,
            edit_channel_id: String::new(),
            edit_channel_name: String::new(),
            edit_channel_description: String::new(),
            edit_channel_confirm_delete: false,
            image_cache: crate::gui::widgets::image_cache::ImageCache::new(),
            image_viewer_url: None,
            chat_model_view: None,
            chat_video: Default::default(),
            chat_connection_collapsed: true,
            chat_dm_collapsed: false,
            chat_groups_collapsed: false,
            chat_servers_collapsed: false,
            chat_commons_collapsed: false,
            chat_server_folds: std::collections::HashMap::new(),
            pinned_folded: std::collections::HashMap::new(),
            server_drag: None,
            show_commons_info: false,
            chat_connected_server_collapsed: false,
            chat_friends_collapsed: false,
            chat_members_collapsed: false,
            chat_open_popup_ts: None,
            pending_clipboard_paste: false,
            chat_mention_index: 0,
            chat_dm_display_limit: 5,
            chat_left_panel_locked: false,
            chat_right_panel_locked: false,
            chat_left_panel_width: 220.0,
            chat_right_panel_width: 220.0,
        }
    }
}
