//! The ACTIVE relay connection's life on the GUI side: parking it while another server is
//! active, bringing a parked one back, closing it on purpose, and what an erased account
//! does to it.
//!
//! `park_active_connection`, `unpark_connection`, `reset_per_server_transients` and their
//! tests moved here VERBATIM from `gui/mod.rs` (2026-10-04), apart from the tests' import
//! line, which names `crate::gui` now that their parent is this module. `gui/mod.rs` stood
//! exactly at its line budget (tests/file_size_ratchet.rs), and the erase handling below
//! belongs beside the parking it has to agree with.
//!
//! ERASED ACCOUNTS (BUG-135). Erasing your account on a server (Settings > Account, the relay's
//! `account_delete`) removes your name, plot and progress there, and the relay then sends
//! `account_erased` (relay.rs). Until then the app stayed connected, so the next automatic
//! reconnect (every relay deploy restarts it; any network drop) identified again, which
//! registered the name again, and the game joined and claimed a new plot: the account came
//! back without the person choosing to come back. Now the receipt closes that server's
//! connection the way the Chat page's Disconnect does (`disconnect_active`), and remembers the
//! server for this identity (`account_erased_on`, kept in the config so a restart does not
//! dial it either). Nothing dials a remembered server by itself: not the boot auto-connect
//! (lib.rs), not the background links (engine/bg_connections.rs). The Chat page's Connect does,
//! after saying that it signs you up again (`erased_connect_note`), and pressing it forgets the
//! server (`forget_account_erased`).
//!
//! NO SERVER (BUG-160). An empty address is no server: the person chose it by clearing the Chat
//! page's Server field, and the config keeps it through a restart (config.rs). Nothing dials a
//! server by itself then: not the auto-connect (`may_auto_connect`), not the backoff reconnect
//! (`backoff_reconnect_runs`), not the background links to the saved servers
//! (`may_dial_saved_servers`). Only the Chat page's Connect turns an empty field into a server,
//! the official one (`connect_target`).
//!
//! THE TYPING HOLD (BUG-160, and its follow-up). An address typed into that field is a draft
//! that only Connect dials (`hold_dialling_until_connect`, `server_field_draft`). It is its own
//! state, not a Disconnect: it holds the dialling of the typed address and nothing else. The
//! connection the person already had keeps reconnecting after a drop, to its own server
//! (`dial_address`), and a connection parked by a switch takes nothing of it along. It once set
//! the Disconnect flag instead, which went with the connection Connect parked and stayed on the
//! live one, so after its next drop (a relay restart) that server was never dialled again.

use super::{pages, GuiState, ServerConnection};
use humanity_core::i18n;

/// The official community server. A fresh install starts on it (`GuiState::default`), a saved
/// config that never held an address reads as it (config.rs, `default_server_url`), and the
/// Chat page's Connect dials it for an empty field (`connect_target`). Nothing else turns an
/// empty address into it (BUG-160).
pub const OFFICIAL_SERVER: &str = "https://united-humanity.us";

/// The server the Chat page's Connect dials for the address in its field: that address, or the
/// official server when the field is empty, the suggestion the empty field shows. The connect
/// form asks it for the note above the button (`erase_note`) and for the button itself, so the
/// note is always about the server the button dials (review of BUG-160's first fix, finding B2:
/// the note was looked up for the empty field while Connect signed up again on the official
/// server). Nothing that dials by itself asks it: to those an empty address is no server.
pub fn connect_target(field: &str) -> &str {
    if field.trim().is_empty() {
        OFFICIAL_SERVER
    } else {
        field
    }
}

/// The website chat's address on the server at `server_url` (its own `/chat`, as the server's
/// invite link is), or the official server's when none is set or it does not parse: what a
/// person can use in a browser when this device cannot do something (no graphics adapter could
/// draw, engine/no_gpu.rs; calls the phone cannot carry, chat/call_gate.rs; 2026-11-30). Tested in
/// engine/no_gpu.rs.
pub fn website_chat(server_url: &str) -> String {
    pages::chat::channel_link::invite_address(server_url)
        .map(|(address, _)| address)
        .unwrap_or_else(|| format!("{OFFICIAL_SERVER}/chat"))
}

/// What the Chat page's connect box says under a server whose account this identity erased.
/// One sentence, naming the control it sits above (BUG-135). The web login screen says the same
/// with its own button's name (web/chat/app.js `ERASED_ENTER_NOTE`).
pub fn erased_connect_note() -> &'static str {
    i18n::t("chat.erased.connect_note")
}

/// What the app says instead when the server's erase did not finish: part of it failed
/// (`<table>_FAILED` in the relay's receipt, storage/account.rs `delete_account`), so the
/// account may still partly exist there and "signs you up again" would not be true. One
/// sentence with the next step; it is shown in the Chat page's connect box and kept under the
/// game's HUD (engine/account_erase.rs). The web login screen has its own (web/chat/app.js
/// `erase_unfinished_note`), naming its own button.
pub fn erase_unfinished_note() -> &'static str {
    i18n::t("chat.erased.unfinished_note")
}

/// What the app says when a server ADMIN erased this identity's data there (section 10i of
/// docs/design/blocking-and-safe-mode.md: the relay's `account_erased` with `by_admin: true`),
/// word for word from 10i, instead of the self-erase's words, which would tell the person they
/// did something they did not do. The web client says the same.
pub fn erased_by_admin_note() -> &'static str {
    i18n::t("chat.admin_erase.by_admin")
}

/// The Chat page's connect box after an admin's erase: 10i's words, then what the button below
/// does. Connect signs up again here just as it does after a self-erase (`take_sign_up_again` does
/// not ask who erased), and BUG-135's rule is that the person is told so before pressing it.
fn erased_by_admin_connect_note() -> &'static str {
    i18n::t("chat.erased.by_admin_connect_note")
}

/// How an erase on a server ended, as the relay's `account_erased` said (`partial`, and since
/// 10i `by_admin`). Either way the app leaves that server and never dials it by itself; they only
/// differ in what it tells the person.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EraseOutcome {
    /// Everything this server kept about the account went.
    Erased,
    /// Part of the erase failed on the server, so the account may still partly exist there.
    Unfinished,
    /// Everything went, and a server admin erased it, not the person (10i).
    ErasedByAdmin,
}

impl EraseOutcome {
    /// Read from the relay's `account_erased` frame: `"partial": true` when any part of the
    /// erase failed (relay msg_handlers.rs `handle_account_delete`), `"by_admin": true` when an
    /// admin erased it (10i; absent or false from a self-erase). Both sockets' handlers read it
    /// here (engine/account_erase.rs). An unfinished erase says so whoever made it: that it did
    /// not finish, and how to finish it, is what the person needs to act on.
    pub fn from_receipt(frame: &serde_json::Value) -> Self {
        if frame.get("partial").and_then(|v| v.as_bool()) == Some(true) {
            EraseOutcome::Unfinished
        } else if frame.get("by_admin").and_then(|v| v.as_bool()) == Some(true) {
            EraseOutcome::ErasedByAdmin
        } else {
            EraseOutcome::Erased
        }
    }
}

/// What [`GuiState::switch_to_server`] did, so a caller can say or do what follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Switched {
    /// No identity is unlocked, so nothing changed, and the status line says to unlock first.
    Locked,
    /// The server's background link was brought back as it was, already signed in.
    Restored,
    /// A new connection to the server is being made; its rooms come with its sign-in.
    Dialling,
}

/// What the status line says when a switch is asked for with no identity unlocked (the Chat
/// page's server rows have said it since v0.712; the strip says it too).
pub fn unlock_to_switch() -> &'static str {
    i18n::t("chat.status.unlock_to_switch")
}

/// How an erased server is remembered for an identity: its public key and the server's
/// normalized URL (`pages::chat::norm_server_url`), so the address with or without a trailing
/// slash is the same server, and restoring a different identity is not refused a server
/// someone else erased. A space joins them: neither a hex key nor a normalized URL holds one.
pub fn erased_entry(public_key: &str, url: &str) -> String {
    format!("{public_key} {}", pages::chat::norm_server_url(url))
}

#[cfg(feature = "native")]
impl GuiState {
    /// Park the ACTIVE connection (socket and all per-server chat state) into
    /// `connections`, keyed by normalized URL, leaving the legacy fields empty
    /// and ready for another server. The socket stays OPEN: a parked server
    /// keeps receiving in the background (src/engine/bg_connections.rs) and a
    /// later unpark restores it instantly, no reconnect, no lost messages.
    /// Admin-domain state (roles, bans, server settings, refetch latches) is
    /// reset instead of parked -- those pages refetch on demand and must never
    /// show one server's data while another is active.
    pub fn park_active_connection(&mut self) {
        use std::mem::take;
        // Key by the URL the socket was DIALED for, never the server_url
        // input draft (the user may have edited it since connecting).
        let dialed = if self.chat.connected_server_url.trim().is_empty() {
            self.servers.server_url.clone()
        } else {
            self.chat.connected_server_url.clone()
        };
        let url = pages::chat::norm_server_url(&dialed);
        let conn = ServerConnection {
            url: url.clone(),
            display_url: dialed.trim().to_string(),
            ws: self.chat.ws_client.take(),
            status: take(&mut self.chat.ws_status),
            identified: take(&mut self.chat.ws_identified),
            manually_disconnected: take(&mut self.chat.ws_manually_disconnected),
            reconnect_timer: take(&mut self.chat.ws_reconnect_timer),
            reconnect_delay: std::mem::replace(&mut self.chat.ws_reconnect_delay, crate::net::ws_client::RECONNECT_DELAY_INITIAL_SECS),
            reconnect_attempts: take(&mut self.chat.ws_reconnect_attempts),
            rate_limited: take(&mut self.chat.ws_rate_limited),
            msgs_in: take(&mut self.chat.ws_msgs_in),
            history_fetched: take(&mut self.chat.history_fetched),
            mailbox: take(&mut self.chat.dm_fetch),
            // Re-arm the background history backfill for this server's
            // FEDERATED rooms at every park (field test 5): the active life
            // only fetched the room the user had open, so a parked buffer is
            // usually NARROW -- without this, clicking through servers left
            // every carrier with no #global history and the Commons view
            // merged to empty. The merge dedups, so re-fetching is cheap.
            history_queue: self
                .chat.chat_channels
                .iter()
                .filter(|c| c.federated)
                .map(|c| c.id.clone())
                .collect(),
            history_rx: None,
            messages: take(&mut self.chat.chat_messages),
            channels: take(&mut self.chat.chat_channels),
            active_channel: std::mem::replace(&mut self.chat.chat_active_channel, humanity_protocol::chat_access::MAIN_CHANNEL.to_string()),
            users: take(&mut self.chat.chat_users),
            members: take(&mut self.chat.members),
            dms: take(&mut self.chat.chat_dms),
            pins: take(&mut self.chat.chat_pins),
            friends: take(&mut self.chat.chat_friends),
            following_keys: take(&mut self.chat.chat_following_keys),
            followers: take(&mut self.chat.chat_followers),
            sent_timestamps: take(&mut self.chat.chat_sent_timestamps),
        };
        // Only remember a connection that ever existed; an empty-URL park
        // (fresh boot) would otherwise create a ghost entry.
        if !conn.url.is_empty() && (conn.ws.is_some() || !conn.messages.is_empty()) {
            self.chat.connections.retain(|c| c.url != conn.url);
            self.chat.connections.push(conn);
        }
        self.chat.ws_status = i18n::t("chat.left_panel.not_connected").to_string();
        self.servers.server_connected = false;
        // The switch puts a chosen server in the Server field (Connect's, or a saved server's
        // row): an address typed there is no longer being typed. Nothing of it was parked.
        self.servers.server_field_draft = false;
        self.reset_per_server_transients();
    }

    /// Restore a parked connection into the legacy active fields. Returns
    /// true when `url` matched a parked entry (caller must then SKIP the
    /// fresh-connect path: the restored socket is already live). On false
    /// the caller connects as before.
    pub fn unpark_connection(&mut self, url: &str) -> bool {
        let key = pages::chat::norm_server_url(url);
        let Some(pos) = self.chat.connections.iter().position(|c| c.url == key) else {
            return false;
        };
        let conn = self.chat.connections.swap_remove(pos);
        self.servers.server_url = conn.display_url.clone();
        self.servers.server_field_draft = false;
        self.chat.connected_server_url = conn.display_url;
        self.chat.ws_client = conn.ws;
        self.chat.ws_status = conn.status;
        self.chat.ws_identified = conn.identified;
        self.chat.ws_manually_disconnected = conn.manually_disconnected;
        self.chat.ws_reconnect_timer = conn.reconnect_timer;
        self.chat.ws_reconnect_delay = conn.reconnect_delay;
        self.chat.ws_reconnect_attempts = conn.reconnect_attempts;
        self.chat.ws_rate_limited = conn.rate_limited;
        self.chat.ws_msgs_in = conn.msgs_in;
        self.chat.history_fetched = conn.history_fetched;
        self.chat.chat_messages = conn.messages;
        self.chat.chat_channels = conn.channels;
        self.chat.chat_active_channel = if conn.active_channel.is_empty() {
            humanity_protocol::chat_access::MAIN_CHANNEL.to_string()
        } else {
            conn.active_channel
        };
        self.chat.chat_users = conn.users;
        self.chat.members = conn.members;
        self.chat.chat_dms = conn.dms;
        self.chat.chat_pins = conn.pins;
        self.chat.chat_friends = conn.friends;
        self.chat.chat_following_keys = conn.following_keys;
        self.chat.chat_followers = conn.followers;
        self.chat.chat_sent_timestamps = conn.sent_timestamps;
        self.servers.server_connected = self.chat.ws_identified;
        self.reset_per_server_transients();
        // The restored socket is already signed in, so no new channel list (where the mailbox
        // fetch goes out) is coming: its own fetch state comes back with it, read or still in
        // flight, and the pass sweep waits for exactly that (10n N7).
        self.chat.dm_fetch = conn.mailbox;
        true
    }

    /// THE switch to the saved server at `url` (named `name` in the status line while it dials):
    /// what clicking a server's row in Chat does, and what its cog and its rooms do before they
    /// open their page or room, and what the server strip's Switch does (pages/server_strip.rs,
    /// Media round 5's 3.11). Until 2026-10-12 the Chat page carried this block three times over
    /// (pages/chat/left_panel.rs), each copy a little different; now there is one.
    ///
    /// In order: no unlocked identity, nothing changes and the status line says to unlock first
    /// (connecting locked would register a keyless name-squatter on the relay); otherwise the
    /// active server is parked with its socket still open (`park_active_connection`), the
    /// target's background link is brought back as it was (`unpark_connection`), in the room it
    /// was left in, or, with no link to bring back, a new
    /// connection is dialled with this identity, landing in #global; and the config is saved,
    /// so the next launch opens on the server chosen.
    ///
    /// The caller decides whether to switch at all (a row never switches to the server it
    /// already is), and the strip asks first when uploads are on their way, since a switch stops
    /// them where they are.
    pub fn switch_to_server(&mut self, url: &str, name: &str) -> Switched {
        if self.identity.identity_keys.is_none() {
            self.chat.ws_status = unlock_to_switch().to_string();
            return Switched::Locked;
        }
        self.park_active_connection();
        let switched = if self.unpark_connection(url) {
            // Back in the room this server was left in (a room row's click then lands in its
            // own). Until 2026-11-02 a switch landed in #local, the server's name being its door;
            // #local is an ordinary row now (docs/design/chat-channels.md section 5).
            Switched::Restored
        } else {
            self.servers.server_url = url.to_string();
            let ws_url = pages::chat::derive_ws_url(url);
            // A key is always there once an identity is unlocked; the random one only keeps a
            // half-set-up state from dialling with an empty key.
            let pubkey = if self.profile.profile_public_key.is_empty() {
                pages::chat::generate_random_hex_key()
            } else {
                self.profile.profile_public_key.clone()
            };
            self.chat.ws_client =
                Some(crate::net::ws_client::WsClient::connect_with_key_card(&ws_url, &pages::own_name::offered(self, url), &pubkey, &self.identity.own_key_card));
            self.chat.connected_server_url = url.to_string();
            // A fresh socket: its sign-in, and the mailbox fetch that follows it, are still to come.
            self.chat.ws_identified = false;
            self.chat.dm_fetch = Default::default();
            self.chat.ws_status = i18n::tf("chat.status.switching", &[("name", &name)]);
            self.chat.ws_manually_disconnected = false;
            self.chat.ws_reconnect_timer = 0.0;
            self.chat.ws_reconnect_delay = 5.0;
            self.chat.ws_reconnect_attempts = 0;
            // The room kept for this server from last time, else #global (pages/menu/prefs.rs).
            self.chat.chat_active_channel = crate::gui::pages::menu::prefs::room_to_open(self, url);
            self.chat.history_fetched = false;
            Switched::Dialling
        };
        pages::own_name::show_current(self);
        self.save_settings();
        switched
    }

    /// Clear state that must never leak across a server switch and cannot be
    /// parked: admin-domain caches (their pages refetch via request latches),
    /// in-flight fetches, and per-conversation UI transients.
    fn reset_per_server_transients(&mut self) {
        self.chat.chat_banned_requested = false;
        self.chat.chat_muted_requested = false;
        self.servers.game_bans_requested = false;
        self.servers.backup_list_requested = false;
        self.chat.reports.forget_server(); // the Reports list is this server's (step D)
        self.identity.admin_erase = Default::default(); // an open erase confirm names this server's member (10i)
        self.chat.chat_roles.clear();
        self.chat.chat_banned_users.clear();
        self.chat.chat_muted_users.clear();
        self.servers.server_settings = None;
        self.servers.server_settings_requested = false;
        self.identity.erase_memory_days = None;
        self.servers.server_settings_draft = None;
        self.servers.server_settings_changed_underneath = false;
        self.chat.chat_typing_users.clear();
        self.chat.history_rx = None;
        self.chat.chat_reply_to = None;
        self.chat.chat_edit_target = None;
        self.chat.chat_link_pending = None; // a link waits for its own server's channel list (chat/channel_link.rs)
        self.chat.chat_search_results.clear();
        // Trades are per server (2026-10-02): a switch re-fetches its own.
        // So is the fleet ledger (2026-10-04, finding 16): the old server's ledger, stores and
        // totals go; gives held for it stay held, tagged with it, and are never sent here.
        self.homes.fleet.forget_server();
        // And the household's session (ship homes 5b): the plot that server gave, what it said of
        // each permit held, the checks asked, the card's last line. Kept: permits on their way to
        // a friend (DM sends, each answered on its own), and the plot the player may still walk
        // out of (`walkable`, `lit`), which engine/household.rs `apply_open` lets go as they step
        // off it, so a switch never walls anyone in.
        let household = std::mem::take(&mut self.homes.household);
        self.homes.household = crate::net::household::Household {
            on_their_way: household.on_their_way,
            walkable: household.walkable,
            lit: household.lit,
            // Check numbers go on counting, so no answer can be taken for a later check's.
            last_req: household.last_req,
            ..Default::default()
        };
        // And the server's last answer about where you live on it (ship homes increment 6,
        // engine/save_slot.rs `take_answer`): it is about the server just left. Characters' server
        // card showed it on the new server while that one's own answer was still to come (its ask
        // goes only once the new socket is signed in), and the probe reported it as the new
        // server's. Lane 2B of increment 6 found it was never cleared; the switch clears it now,
        // and the card asks the new server afresh.
        self.homes.home_answer = None;
        // Sealed-sender DMs: the local history store and fetch high-water
        // are per (identity, server) — drop them so the next server loads
        // its own store from disk and re-fetches its own mailbox.
        if let Some(store) = self.chat.dm_store.take() {
            store.save();
        }
        self.chat.dm_fetch = Default::default();
        // Who can reach me is per server too (step B): its settings live in that store.
        self.chat.reach = Default::default();
    }

    /// Close the ACTIVE server's connection on purpose: nothing reconnects it by itself
    /// (`ws_manually_disconnected` holds the backoff reconnect and the boot auto-connect off)
    /// until the person presses Connect. The Chat page's Disconnect, Server Settings'
    /// Disconnect and an erased account (`account_erased_on_active`) all close it here.
    pub fn disconnect_active(&mut self) {
        if let Some(ref mut client) = self.chat.ws_client {
            client.disconnect();
        }
        self.chat.ws_client = None;
        // The WebRTC manager rode this socket, as on a drop: the call it carried is over, and
        // the next connection starts a manager with nothing left in it from this one (BUG-458).
        self.end_call_without_connection();
        self.calls.webrtc = None;
        self.chat.ws_status = i18n::t("chat.disconnected").to_string();
        self.chat.ws_manually_disconnected = true;
        self.chat.chat_users.clear();
        self.chat.members = Default::default();
        self.chat.upload_token = None; // ended with the socket on the server (BUG-446)
        // The self-dropped-socket path that clears this (engine/frame_ws_poll.rs) never runs once
        // `ws_client` is None, so an unanswered request would otherwise stay marked as made.
        self.servers.server_settings_requested = false;
    }

    /// The ACTIVE server confirmed it erased our account (relay `account_erased`; BUG-135):
    /// close the connection as Disconnect does and remember the server it was DIALED for (never
    /// the server field being edited), so nothing dials it again by itself. `outcome` says
    /// whether the erase finished. The caller saves the config, and takes the game out of the
    /// shared world (engine/account_erase.rs).
    pub fn account_erased_on_active(&mut self, outcome: EraseOutcome) {
        let dialed = if self.chat.connected_server_url.trim().is_empty() {
            self.servers.server_url.clone()
        } else {
            self.chat.connected_server_url.clone()
        };
        self.disconnect_active();
        self.account_erased_on_server(&dialed, outcome, &humanity_systems::persistence::saves_dir());
    }

    /// `account_erased_on_active` and `account_erased_on_parked` past the connection: remember the
    /// erase for this identity on `url`, and set aside this identity's save there (ship homes
    /// increment 6, persistence/live_save.rs `set_aside_erased`: renamed beside itself, never deleted,
    /// so a sign-up there again starts fresh, and its plot, which the relay released with the
    /// account, is not built on again). `saves_dir` is the saves folder (a test gives a throwaway).
    pub fn account_erased_on_server(&mut self, url: &str, outcome: EraseOutcome, saves_dir: &std::path::Path) {
        let server = crate::gui::pages::chat::norm_server_url(url);
        humanity_systems::persistence::live_save::set_aside_erased(saves_dir, &server, &self.profile.profile_public_key);
        // The erase emptied this identity's mailbox there, the marker holding its last number
        // included, so a sign-up again the same day numbers mail from the day's base, below where
        // this device had read to (BUG-259's review): read it from the beginning next time. The
        // store open in memory when it is this server's, else its file.
        let me = self.profile.profile_public_key.clone();
        match self.chat.dm_store.as_mut().filter(|s| s.is_for(&me, &server)) {
            Some(store) => {
                store.reset_read_position();
                store.save();
            }
            None => {
                if let Some(keys) = self.identity.identity_keys.clone().filter(|_| !me.is_empty()) {
                    let mut store = crate::net::dm_store::DmStore::load(&keys, &me, &server);
                    store.reset_read_position();
                    store.save();
                }
            }
        }
        let entry = erased_entry(&self.profile.profile_public_key, url);
        self.identity.account_erased_on.insert(entry, outcome);
    }

    /// The same for a PARKED server: the person switched servers between sending the erase and
    /// its receipt, so it arrived on a background link (engine/bg_connections.rs). That link is
    /// closed and never redialed by itself.
    pub fn account_erased_on_parked(&mut self, ci: usize, outcome: EraseOutcome) {
        let Some(conn) = self.chat.connections.get_mut(ci) else { return };
        if let Some(ref mut ws) = conn.ws {
            ws.disconnect();
        }
        conn.ws = None;
        conn.identified = false;
        conn.manually_disconnected = true;
        conn.status = i18n::t("chat.disconnected").to_string();
        let url = conn.url.clone();
        self.account_erased_on_server(&url, outcome, &humanity_systems::persistence::saves_dir());
    }

    /// The server the game is talking to, as the connection list keys it (normalized, the URL the
    /// socket was dialed for, never the server field being edited): the key the co-presence state
    /// is kept under (which server we joined, arrived on, or were refused by), and the server a
    /// save slot is for. A GuiState question, so here since the crate split's rung 0, part B
    /// (2026-10-31); it was engine/home_plot.rs's.
    pub fn active_server_key(&self) -> String {
        let dialed = if self.chat.connected_server_url.trim().is_empty() { &self.servers.server_url } else { &self.chat.connected_server_url };
        crate::gui::pages::chat::norm_server_url(dialed)
    }

    /// True when this identity erased its account on the server at `url`, finished or not:
    /// the app does not dial it by itself, and the Chat page says what to do there.
    pub fn account_erased_here(&self, url: &str) -> bool {
        self.identity.account_erased_on.contains_key(&erased_entry(&self.profile.profile_public_key, url))
    }

    /// The sentence the Chat page's connect box shows above Connect for the server at `url`:
    /// that Connect signs up again, or, when the erase did not finish there, to erase again.
    /// None for a server this identity never erased on.
    pub fn erase_note(&self, url: &str) -> Option<&'static str> {
        match self.identity.account_erased_on.get(&erased_entry(&self.profile.profile_public_key, url))? {
            EraseOutcome::Erased => Some(erased_connect_note()),
            EraseOutcome::Unfinished => Some(erase_unfinished_note()),
            EraseOutcome::ErasedByAdmin => Some(erased_by_admin_connect_note()),
        }
    }

    /// Whether a server is set: the address is not empty (BUG-160). An empty one, which the
    /// person chooses by clearing the Chat page's Server field, is no server, and nothing dials
    /// one by itself; an address of only spaces is none either.
    pub fn has_server(&self) -> bool {
        !self.servers.server_url.trim().is_empty()
    }

    /// Whether the Server field holds an address the person typed that is not the connected
    /// server's: a draft, which only Connect dials (`hold_dialling_until_connect`). An edit typed
    /// back to the connected address holds nothing.
    pub fn typed_address_held(&self) -> bool {
        self.servers.server_field_draft
            && pages::chat::norm_server_url(&self.servers.server_url) != pages::chat::norm_server_url(&self.chat.connected_server_url)
    }

    /// The address the app dials by itself (lib.rs: the auto-connect and the backoff reconnect;
    /// engine/frame_ws_poll.rs: the self-hosted fast path), and keeps the DM store under
    /// (engine/dm.rs): the Server field's, or, while the field holds an address being typed
    /// (`typed_address_held`), the server the active connection was dialled for, so that
    /// connection reconnects after a drop as it always did and the typed one waits for Connect
    /// (BUG-160's follow-up). None when there is nothing to dial: an empty field (no server,
    /// BUG-160), or an address being typed with nothing connected this session.
    pub fn dial_address(&self) -> Option<&str> {
        let address = if self.typed_address_held() {
            self.chat.connected_server_url.as_str()
        } else if self.has_server() {
            self.servers.server_url.as_str()
        } else {
            return None;
        };
        (!address.trim().is_empty()).then_some(address)
    }

    /// The server the person is on, normalised: the one the active connection was dialled for
    /// (`connected_server_url`), which is the one it signs in to, and never an address being
    /// typed into a Server field (the Chat page's connect form and the title screen edit
    /// `server_url` letter by letter). With no connection this session, what the app would dial
    /// by itself (`dial_address`), which is never a draft either. Empty when there is none. The
    /// Media page follows this (round 4 of docs/design/files-showcase.md, D4-3: one letter typed
    /// while uploads waited for sign-in took the page to "another server", abandoning them all).
    pub fn active_server(&self) -> String {
        let address = if self.chat.connected_server_url.trim().is_empty() { self.dial_address().unwrap_or("") } else { self.chat.connected_server_url.as_str() };
        pages::chat::norm_server_url(address)
    }

    /// Whether the app may dial the active server by itself this frame: at boot, after an
    /// unlock (which clears `ws_manually_disconnected`), or after a server switch (lib.rs, the
    /// auto-connect, which dials `dial_address`). Never with nothing to dial (no server set,
    /// BUG-160, or only an address being typed), never with no identity unlocked (a locked seed
    /// would register a keyless name-squatter), never after a Disconnect, and never on a server
    /// this identity erased its account on (BUG-135): that would sign up again without the
    /// person asking.
    pub fn may_auto_connect(&self) -> bool {
        let Some(address) = self.dial_address() else { return false };
        self.chat.ws_client.is_none()
            && !self.profile.user_name.is_empty()
            && self.shell.onboarding_complete
            && !self.chat.ws_manually_disconnected
            && !self.account_erased_here(address)
            && self.chat.ws_reconnect_timer <= 0.0
            && self.chat.ws_reconnect_attempts == 0
            && self.identity.identity_keys.is_some()
    }

    /// Whether the backoff reconnect's countdown runs this frame (lib.rs, which redials
    /// `dial_address`): the socket dropped by itself (not a Disconnect), its countdown is armed
    /// (`active_socket_dropped`), and there is a server to dial. With no server it does nothing,
    /// as `may_auto_connect` does (review of BUG-160's first fix, finding B3: with the field
    /// cleared during a countdown it dialled "/ws" and kept failing). An address being typed
    /// does not stop it: the dropped connection is redialled to its own server.
    pub fn backoff_reconnect_runs(&self) -> bool {
        self.chat.ws_client.is_none()
            && !self.chat.ws_manually_disconnected
            && self.chat.ws_reconnect_timer > 0.0
            && self.dial_address().is_some()
    }

    /// Dial the server the person chose, once [`Self::may_auto_connect`] says the app may: at boot,
    /// after an unlock, after a server switch. With the identity locked, the Chat page says why it
    /// waits. Moved out of the game's frame (engine/frame_net.rs) for base service rung 1 piece 1d
    /// (2026-12-15), so the base service dials the same way; called once per frame or wake.
    pub fn auto_connect(&mut self) {
        // ── Auto-connect to server if configured AND seed unlocked ──
        // Full-PQ guard (was the limited-mode squat bug): we must
        // NOT auto-connect with an encrypted, locked key. A locked
        // identity can't derive Kyber, so a "connect" in that
        // state registers a keyless name-squatter on the relay
        // (Shaostoul → key-with-no-kyber), and every subsequent
        // generate / restart bounces to a new DesktopUser_NNNN.
        // Refuse to connect until the identity is unlocked (identity_keys):
        // Settings, Account, Unlock Key, a restore from the
        // recovery phrase, or a new identity.
        let unlocked = self.identity.identity_keys.is_some();
        let locked_words = i18n::t("chat.status_identity_locked");
        if !unlocked
            && self.chat.ws_client.is_none()
            && !self.identity.encrypted_private_key.is_empty()
            && self.chat.ws_status != locked_words
        {
            // Surface the actionable reason once.
            self.chat.ws_status = locked_words.to_string();
        }
        // The decision, tested, lives in gui/connections.rs `may_auto_connect`: an
        // unlocked identity, onboarding done, no Disconnect, no pending backoff, and
        // never a server this identity erased its account on (BUG-135). It dials
        // `dial_address`, never an address still being typed (BUG-160).
        if self.may_auto_connect() {
            let address = self.dial_address().unwrap_or_default().to_string();
            let ws_url = crate::gui::pages::chat::derive_ws_url(&address);
            let name = pages::own_name::offered(self, &address);
            let pubkey = if self.profile.profile_public_key.is_empty() {
                crate::gui::pages::chat::generate_random_hex_key()
            } else {
                self.profile.profile_public_key.clone()
            };

            // Full-PQ: send our key card (our Kyber768 key signed by
            // our identity, engine/key_cards.rs) so peers can seal
            // DMs to us and check the key is ours. It is signed on
            // recovery/unlock; if the seed is in memory but no card
            // was signed yet, sign it now, else connect without one
            // (degraded: can receive once unlocked).
            if self.identity.own_key_card.is_empty() {
                crate::engine::key_cards::sign_own_card(self);
            }
            let key_card = self.identity.own_key_card.clone();

            self.chat.ws_client = Some(
                crate::net::ws_client::WsClient::connect_with_key_card(&ws_url, &name, &pubkey, &key_card),
            );
            self.chat.connected_server_url = address;
            // Fresh socket: identify handshake not yet complete (v0.794).
            self.chat.ws_identified = false;
            self.chat.dm_fetch = Default::default();
            self.chat.ws_status = i18n::t("chat.left_panel.connecting").to_string();
        }
    }

    /// The backoff reconnect's countdown, `dt` seconds of it (a frame's, or the time since the base
    /// service last woke), and the redial to the dropped connection's own server once it runs out
    /// ([`Self::backoff_reconnect_runs`]). Moved out of the game's frame with [`Self::auto_connect`].
    pub fn backoff_tick(&mut self, dt: f32) {
        // ── WebSocket auto-reconnect with exponential backoff ──
        // The decision, tested, is gui/connections.rs `backoff_reconnect_runs` (BUG-160).
        if self.backoff_reconnect_runs() {
            self.chat.ws_reconnect_timer -= dt;
            let secs_left = self.chat.ws_reconnect_timer.ceil() as u32;
            self.chat.ws_status = i18n::tf("chat.status.retrying_in", &[("seconds", &secs_left.max(1))]);

            if self.chat.ws_reconnect_timer <= 0.0 {
                // Attempt reconnect, to the dropped connection's own server
                // (`dial_address`), never to an address still being typed.
                let address = self.dial_address().unwrap_or_default().to_string();
                let ws_url = crate::gui::pages::chat::derive_ws_url(&address);
                let name = pages::own_name::offered(self, &address);
                let pubkey = if self.profile.profile_public_key.is_empty() {
                    crate::gui::pages::chat::generate_random_hex_key()
                } else {
                    self.profile.profile_public_key.clone()
                };
                log::info!("Attempting WebSocket reconnect (attempt {})", self.chat.ws_reconnect_attempts + 1);
                // Full-PQ: backoff reconnect must also carry the
                // key card, else DMs break after any drop.
                self.chat.ws_client = Some(
                    crate::net::ws_client::WsClient::connect_with_key_card(&ws_url, &name, &pubkey, &self.identity.own_key_card),
                );
                self.chat.connected_server_url = address;
                // Fresh socket: identify handshake not yet complete (v0.794).
                self.chat.ws_identified = false;
                self.chat.dm_fetch = Default::default();
                self.chat.ws_reconnect_attempts += 1;
                // Clear the rate-limit guard now that we are actually retrying: if this
                // attempt is throttled again, the system handler re-arms it. (v0.544)
                self.chat.ws_rate_limited = false;
                // Exponential backoff: 5s -> 10s -> 20s -> 40s -> 60s (max)
                self.chat.ws_reconnect_delay = (self.chat.ws_reconnect_delay * 2.0).min(60.0);
                self.chat.ws_status = i18n::t("chat.status.retrying").to_string();
            }
        }
    }

    /// Once the server has signed the socket in: the backoff starts over, and the server joins the
    /// saved list. Moved out of the game's frame with [`Self::auto_connect`].
    pub fn reset_backoff_on_sign_in(&mut self) {
        // ── Reset backoff on successful sign-in ──
        // Only once the server has signed the socket in (`ws_identified`), never on a socket that
        // merely opened (2026-11-29, the sixth review: a server failing every sign-in, a database
        // fault, was redialled every 5 s). Skipped while rate-limited too (v0.544): the socket OPENS
        // before the identify that gets throttled.
        if !self.chat.ws_rate_limited
            && self.chat.ws_identified
            && self.chat.ws_client.as_ref().map_or(false, |c| c.is_connected())
        {
            if self.chat.ws_reconnect_attempts > 0 {
                log::info!("WebSocket reconnected after {} attempts", self.chat.ws_reconnect_attempts);
            }
            self.chat.ws_reconnect_delay = crate::net::ws_client::RECONNECT_DELAY_INITIAL_SECS;
            self.chat.ws_reconnect_attempts = 0;
            self.chat.ws_reconnect_timer = 0.0;
            // The server we are CONNECTED to is by definition a
            // server worth keeping: make sure it is in the saved
            // list. The operator's original home server never
            // appeared there (only explicitly-added ones did), so
            // switching away meant hunting for a way back
            // (report 2026-08-14).
            let url = self.servers.server_url.trim_end_matches('/').to_string();
            if !url.is_empty()
                && !self.chat.chat_servers.iter().any(|s| s.url == url)
            {
                self.chat.chat_servers.push(crate::gui::ChatServer {
                    id: format!("srv_{}", url),
                    name: crate::gui::pages::chat::server_display_name(&url),
                    url,
                    connected: true,
                    channels: Vec::new(),
                    voice_channels: Vec::new(),
                });
                self.prefs.settings_dirty = true;
            }
        }
    }

    /// The jobs that ride the connections, run once a frame by the game (engine/frame_net.rs) and on
    /// every wake by the base service (src/base/links.rs), so both programs keep the same list
    /// (base service rung 1 piece 1d). In order: the server's settings, asked once per signed-in
    /// socket; this person's own profile (BUG-196); the passes the sweep held back and the
    /// organisations' changes, at the server's pace; with `folders`, the synced folders (the game's
    /// alone until they get a duty of their own); my own Calendar events to my other devices; messages
    /// written offline; device-to-device files; the key cards wanted; and who is here (engine/member_rows.rs).
    pub fn keep_connections(&mut self, now: std::time::Instant, folders: bool) {
        self.ask_server_settings_once();
        crate::gui::pages::own_profile::pump(self);
        crate::engine::dm::pace_owed_passes(self, now);
        crate::engine::org_mail::pump(self, now);
        if folders {
            crate::engine::synced_folders::pump(self, now);
        }
        crate::engine::calendar_notes::pump(self);
        crate::gui::pages::chat::outbox::pump(self, now, false);
        crate::engine::file_transfer::pump(self);
        crate::engine::key_cards::pump(self);
        crate::engine::member_rows::pump(self, now);
    }

    /// The soonest time the connections have work that only time brings, for a program that sleeps
    /// between events (the base service, piece 1d; the game looks every frame): the active server's
    /// reconnect countdown and each background link's, mail to myself due on any of them (BUG-259's
    /// delay), the server's pace refilling while something waits for it, the room line's gap
    /// (chat/outbox.rs `next_due`), and a notice that waits for a name (engine/member_rows.rs). A server's frame, a finished history read and a solved sign-in
    /// puzzle wake the program themselves (net/ws_client.rs `wake`). None when nothing waits.
    pub fn next_connection_due(&mut self, now: std::time::Instant) -> Option<std::time::Instant> {
        let after = |secs: f32| now + std::time::Duration::from_secs_f32(secs.clamp(0.0, 3600.0));
        let mut soonest: Option<std::time::Instant> = None;
        let mut take = |at: Option<std::time::Instant>| {
            if let Some(at) = at {
                soonest = Some(soonest.map_or(at, |s| s.min(at)));
            }
        };
        // A countdown counts only while it runs (`backoff_reconnect_runs`, `link_frame`), so one that
        // ran out without a dial (no server to dial, the links' gates shut) never wakes it in a loop.
        match self.chat.ws_client.as_ref() {
            Some(ws) => take(ws.next_due()),
            None if self.backoff_reconnect_runs() => take(Some(after(self.chat.ws_reconnect_timer))),
            None => {}
        }
        for conn in &self.chat.connections {
            match conn.ws.as_ref() {
                Some(ws) => take(ws.next_due()),
                None if !conn.manually_disconnected && conn.reconnect_timer > 0.0 => take(Some(after(conn.reconnect_timer))),
                None => {}
            }
        }
        // The pace's next put, only while something is held back for it or a direct message waits
        // in the outbox (the organisations' queue packs at the same pace).
        let waiting = self.chat.pass_pacer.held
            || self.chat.dm_store.as_ref().is_some_and(|s| !s.outbox().is_empty())
            || self.chat.orgs_page.outbox_len() > 0;
        if waiting {
            take(self.chat.pass_pacer.next_put_at(now));
        }
        take(crate::gui::pages::chat::outbox::next_due(self));
        take(crate::engine::member_rows::next_due(self));
        soonest
    }

    /// Whether the background pump may dial the saved servers by itself this frame
    /// (engine/bg_connections.rs). Not until a server is chosen this session: one was dialled
    /// (`connected_server_url`), or an address is set, not being typed, and not disconnected.
    /// So after a restart with no server the saved servers wait for Connect, and the first
    /// letter typed into the empty field starts none of them. The official server is among them
    /// once it has been connected (lib.rs keeps every server it connects to in the list), so a
    /// person who cleared the address was otherwise back on the live server at the next launch,
    /// only as a background link (BUG-160).
    pub fn may_dial_saved_servers(&self) -> bool {
        !self.chat.connected_server_url.trim().is_empty() || (self.dial_address().is_some() && !self.chat.ws_manually_disconnected)
    }

    /// The person edited a Server field (the Chat page's connect form, or the onboarding's
    /// server step): what it holds is a draft that Connect dials (BUG-160), so nothing dials it
    /// by itself, letter by letter, as it is typed. Only the typed address is held: the
    /// connection the person already had is not disconnected, reconnects after a drop to its
    /// own server (`dial_address`), and takes nothing of the hold along when a switch parks it
    /// (BUG-160's follow-up: this used to set the Disconnect flag, which did both). Connect and
    /// a saved server's row lift it, and so does the connection coming up
    /// (`active_socket_up`), when the form it was typed in is no longer shown.
    pub fn hold_dialling_until_connect(&mut self) {
        self.servers.server_field_draft = true;
    }

    /// The active socket is up, so the Chat page's connect form is not shown (engine/
    /// frame_ws_poll.rs calls this every frame it is, before any of the frame's messages is
    /// handled). An address typed into that form and never connected is dropped, and the field
    /// holds the connected server's address again: the rest of the app reads the field as the
    /// active server (the messages it files, its DM store, the saved servers), which must not
    /// name a draft while this server's messages arrive.
    pub fn active_socket_up(&mut self) {
        if self.servers.server_field_draft {
            self.servers.server_field_draft = false;
            if !self.chat.connected_server_url.trim().is_empty() {
                self.servers.server_url = self.chat.connected_server_url.clone();
            }
        }
    }

    /// What a call's sound travelled on is gone (the chat socket closed and took the WebRTC
    /// manager with it, or the manager's thread ended): the 1:1 call in hand is over, and the
    /// person is told, as the website tells them ("Call ended (disconnected).",
    /// chat-voice-calls.js). Nobody is marked connected by voice any more; a voice room is
    /// joined again and its people dialled again by the next manager. A ring either way is left
    /// alone: it can still be answered once the connection is back, and an outgoing one ends after
    /// its own 30 s.
    ///
    /// Until 2026-12-03 nothing ended the call (BUG-458): the app stayed "in call, connected" with
    /// nothing behind it and the microphone open, and for as long as it did every ring was turned
    /// away as busy and Call did nothing.
    pub fn end_call_without_connection(&mut self) {
        self.calls.voice_connected_peers.clear();
        if let Some((_, name)) = self.calls.call_active.take() {
            self.calls.call_muted = false;
            self.shell.pending_notices.push(humanity_core::i18n::tf("calls.ended_disconnected", &[("name", &name)]));
        }
    }

    /// The active socket dropped by itself (engine/frame_ws_poll.rs; the teardown moved here
    /// from there, 2026-10-05, so a test runs the one the app runs). The client goes, and with
    /// it the WebRTC manager, whose signalling rides it (it starts again lazily on reconnect),
    /// unless it carries a call, which goes on (engine/call_again.rs);
    /// the on-demand admin lists and the server's settings are asked for again after a
    /// reconnect (the relay sends them only on request); and the backoff reconnect's countdown
    /// is armed, unless the person closed the connection (`ws_manually_disconnected`: a
    /// Disconnect, or an erase). An address being typed holds nothing here.
    pub fn active_socket_dropped(&mut self) {
        self.chat.ws_client = None;
        if !crate::engine::call_again::outlives_the_chat_connection(self) {
            self.end_call_without_connection();
            self.calls.webrtc = None;
        }
        // The relay ended this socket's upload token with it, and the people it listed are not
        // known online until the next socket's peer_list (a file transfer dialled them on the new
        // socket's first frame, before sign-in: BUG-446).
        self.chat.upload_token = None;
        self.chat.chat_users.clear();
        self.chat.members = Default::default();
        self.chat.chat_banned_requested = false;
        self.chat.chat_muted_requested = false;
        // Same for the Game Admin game-ban list (v0.474), and the Backups panel (v0.938).
        self.servers.game_bans_requested = false;
        self.servers.backup_list_requested = false;
        // The Reports list (step D) is asked for again on the next socket.
        self.chat.reports.requested = false;
        // And the server's settings, if the answer to the last request never arrived.
        self.servers.server_settings_requested = false;
        if !self.chat.ws_manually_disconnected {
            log::info!(
                "WebSocket disconnected, will reconnect in {}s (attempt {})",
                self.chat.ws_reconnect_delay as u32,
                self.chat.ws_reconnect_attempts + 1
            );
            self.chat.ws_reconnect_timer = self.chat.ws_reconnect_delay;
            self.chat.ws_status = i18n::tf("chat.status.retrying_in", &[("seconds", &(self.chat.ws_reconnect_delay as u32))]);
        } else {
            self.chat.ws_status = i18n::t("chat.disconnected").to_string();
        }
    }

    /// The person pressed Connect for `url`: they chose to sign up there again.
    pub fn forget_account_erased(&mut self, url: &str) {
        let entry = erased_entry(&self.profile.profile_public_key, url);
        self.identity.account_erased_on.remove(&entry);
    }

    /// The Chat page's Connect, pressed for `url`: whether this connection's identify says
    /// `sign_up_again` (true when this identity's account there was erased, so the note above
    /// the button said Connect signs up again), and the person's choice is then made: the
    /// erase is forgotten here, so it is said once, by this one connection. The relay keeps
    /// its own memory of the erase for a limited time and signs nothing up again without the
    /// field (relay handlers/sign_ups.rs); an automatic reconnect never carries it, and a later
    /// press finds nothing to forget. Returns false on a server never erased here.
    pub fn take_sign_up_again(&mut self, url: &str) -> bool {
        let chosen = self.account_erased_here(url);
        self.forget_account_erased(url);
        chosen
    }

    /// The relay's `server_settings_state` (sent after `server_settings_request`, and to
    /// everyone after an admin's change): cached for the Server settings page and the message limits.
    /// The erase window is read from the RAW frame, never from the parsed settings, whose
    /// missing fields are filled with defaults: an older relay that has no such setting would
    /// otherwise be shown promising "30 days" it does not keep (review finding 6).
    pub fn on_server_settings_state(&mut self, frame: &serde_json::Value) {
        let Some(s) = frame.get("settings") else { return };
        self.identity.erase_memory_days = s.get("erased_accounts_ttl_days").and_then(|v| v.as_i64()).filter(|d| *d > 0);
        match serde_json::from_value::<crate::relay::storage::ServerSettings>(s.clone()) {
            Ok(mut settings) => {
                // The line under the Media switch is the relay's own words, which the parse
                // skips (it is never read from a client): taken from the frame instead.
                if let Some(note) = s.get("media_members_note").and_then(|v| v.as_str()).filter(|n| !n.trim().is_empty()) {
                    settings.media_members_note = note.to_string();
                }
                log::info!(
                    "Server settings updated (max_chars: u={} v={} m={} a={})",
                    settings.max_chars_unverified, settings.max_chars_verified,
                    settings.max_chars_mod, settings.max_chars_admin
                );
                let before = self.servers.server_settings.take();
                self.servers.server_settings_changed_underneath = changed_under_edits(
                    self.servers.server_settings_draft.as_ref(),
                    before.as_ref(),
                    &settings,
                    self.servers.server_settings_changed_underneath,
                );
                self.servers.server_settings_draft = draft_after_settings_arrive(self.servers.server_settings_draft.take(), before.as_ref(), &settings);
                self.servers.server_settings = Some(settings);
            }
            Err(e) => log::warn!("Failed to parse server_settings_state: {e}"),
        }
    }

    /// Ask the active server for its settings once on every socket that has signed in, whether
    /// or not they are known (engine/frame_ws_poll.rs calls it every frame). Asking at connect,
    /// before the identify handshake finished, never worked: the relay drops every message other
    /// than the identify until it has bound the socket (review finding 14). Asking only while
    /// they were unknown (final review of 085441749, findings 1 and 2) left the page waiting for
    /// the whole session when one answer was lost or did not parse, and after a reconnect never
    /// saw a change another admin saved meanwhile, which a Save of the stale copy then reverted.
    /// The answer goes only to the asker (relay.rs), so asking per sign-in is cheap.
    pub fn ask_server_settings_once(&mut self) {
        if !self.server_settings_wanted() {
            return;
        }
        if let Some(ref client) = self.chat.ws_client {
            client.send(&serde_json::json!({ "type": "server_settings_request" }).to_string());
            self.servers.server_settings_requested = true;
        }
    }

    /// The relay accepted this socket's sign-in (its first `peer_list`, engine/frame_ws_poll.rs).
    /// Returns true the first time on a socket: every new socket starts unidentified. A newly
    /// signed-in socket has not asked for the server's settings yet, whatever an earlier socket
    /// did, so `ask_server_settings_once` asks on it: every new socket (Connect, the reconnect
    /// timer, the name-collision reconnect) signs in through here. A parked link brought back
    /// is already signed in; `reset_per_server_transients` clears the mark for it.
    pub fn socket_signed_in(&mut self) -> bool {
        let first_on_socket = !self.chat.ws_identified;
        self.chat.ws_identified = true;
        if first_on_socket {
            self.servers.server_settings_requested = false;
            // The person's own copy from before this socket may be stale (another device saved
            // while it was down): this socket's copy follows its sign-in, and a save waits for it
            // (pages/own_profile.rs).
            let server = crate::gui::pages::own_profile::current_server(self);
            self.profile.own_profile.copies.remove(&server);
        }
        first_on_socket
    }

    /// Whether `ask_server_settings_once` sends the request this frame.
    pub(crate) fn server_settings_wanted(&self) -> bool {
        should_ask_server_settings(self.chat.ws_identified, self.servers.server_settings_requested)
    }

    /// The Server Settings page's Save and Revert drop the working copy, and with it the note
    /// that the server's settings changed under its edits: the next copy is made from them.
    pub fn discard_server_settings_draft(&mut self) {
        self.servers.server_settings_draft = None;
        self.servers.server_settings_changed_underneath = false;
    }
}

/// Whether the Server Settings page says the server's settings changed under the admin's
/// unsaved edits, once a `server_settings_state` has arrived (`on_server_settings_state`).
/// True when the copy holds edits (it differs from `before`, the settings it was made from,
/// so `draft_after_settings_arrive` keeps it) and the settings that arrived are not those
/// (another admin saved, or they changed while this app was offline); still true while those
/// edits are kept, once said (`already`). Save sends the whole copy, so without the note it
/// would quietly put the old values back over the other change. False for a copy with no
/// edits, which follows the new settings, and for none. Not said for a change only to the
/// shared world's clock speed (`world_time_scale`, set from its own Apply in Shared world
/// clock and never sent by this page's Save, so nothing of it could be put back) with the
/// save stamp that change carries (`same_for_the_page`). Pure.
pub(crate) fn changed_under_edits(
    draft: Option<&crate::relay::storage::ServerSettings>,
    before: Option<&crate::relay::storage::ServerSettings>,
    now: &crate::relay::storage::ServerSettings,
    already: bool,
) -> bool {
    match (draft, before) {
        (Some(d), Some(b)) if d != b => already || !same_for_the_page(b, now),
        _ => false,
    }
}

/// Whether two sets of server settings hold the same values for everything the Server
/// Settings page's Save sends: all of them except the world clock's speed and the fleet's
/// supply, which have their own controls and Apply (pages/world_clock_admin.rs,
/// pages/fleet_ledger.rs), and the save stamp (`updated_at`,
/// `updated_by`), which every save changes, the clock's Apply included. Pure.
fn same_for_the_page(a: &crate::relay::storage::ServerSettings, b: &crate::relay::storage::ServerSettings) -> bool {
    let mut a = a.clone();
    a.world_time_scale = b.world_time_scale;
    // The fleet's supply has its own control and Apply too (pages/fleet_ledger.rs).
    a.fleet_supply_mode = b.fleet_supply_mode.clone();
    a.updated_at = b.updated_at;
    a.updated_by = b.updated_by.clone();
    a == *b
}

/// The Server Settings page's working copy this frame (`server_settings_draft`): the copy it
/// holds, or a fresh one made from the server's settings. None while those have not arrived,
/// so the page shows no form and nothing can be saved (review of BUG-135 option 2, second
/// round, finding 3: the copy was made from DEFAULTS the first frame the admin section drew,
/// before the answer to `ask_server_settings_once` came, and Save, or the #local checkbox,
/// which sends the whole copy, wrote every default back; the relay's expiry pass then applied
/// a lowered DM-mailbox or retention window at once). Pure.
pub(crate) fn page_draft(
    draft: Option<&crate::relay::storage::ServerSettings>,
    cached: Option<&crate::relay::storage::ServerSettings>,
) -> Option<crate::relay::storage::ServerSettings> {
    let cached = cached?;
    Some(draft.cloned().unwrap_or_else(|| cached.clone()))
}

/// The page's working copy when a `server_settings_state` arrives (`on_server_settings_state`):
/// replaced by the new settings while it holds no unsaved edits (it still equals `before`, the
/// settings it was made from), so a Save's own echo or another admin's change shows at once
/// instead of the old values reading as unsaved changes; kept when it holds edits; replaced
/// when there were no settings under it. None stays None: the page makes it when it draws.
/// Pure.
pub(crate) fn draft_after_settings_arrive(
    draft: Option<crate::relay::storage::ServerSettings>,
    before: Option<&crate::relay::storage::ServerSettings>,
    now: &crate::relay::storage::ServerSettings,
) -> Option<crate::relay::storage::ServerSettings> {
    match draft {
        None => None,
        Some(d) if before.map_or(true, |b| *b == d) => Some(now.clone()),
        Some(d) => Some(d),
    }
}

/// `ask_server_settings_once`'s decision: only on a signed-in connection, and once per signed-in
/// socket (`asked` is cleared when a socket signs in, drops, is disconnected or the server
/// changes), whether or not the settings are already known. Pure.
pub(crate) fn should_ask_server_settings(identified: bool, asked: bool) -> bool {
    identified && !asked
}

#[cfg(all(test, feature = "native"))]
mod park_unpark_tests {
    use crate::gui::{ChatChannel, ChatDm, ChatMessage, GuiState};

    fn connected_state(url: &str) -> GuiState {
        let mut state = GuiState::default();
        state.servers.server_url = url.to_string();
        state.chat.connected_server_url = url.to_string();
        state.chat.chat_messages.push(ChatMessage {
            sender_name: "Ada".into(),
            content: format!("hello from {url}"),
            channel: "ops".into(),
            timestamp_ms: 42,
            ..Default::default()
        });
        state.chat.chat_channels.push(ChatChannel {
            id: "ops".into(),
            name: "Ops".into(),
            ..Default::default()
        });
        state.chat.chat_active_channel = "ops".to_string();
        state.chat.ws_identified = true;
        state.chat.history_fetched = true;
        state.chat.chat_dms.push(ChatDm {
            user_name: "Bela".into(),
            user_key: "bela_key".into(),
            last_message: "see you there".into(),
            timestamp: "12:00".into(),
            unread: true,
        });
        state
            .chat.chat_pins
            .entry("ops".to_string())
            .or_default();
        state
    }

    #[test]
    fn park_then_unpark_restores_messages_room_and_identity() {
        let mut state = connected_state("https://a.example/");
        state.park_active_connection();
        assert_eq!(state.chat.connections.len(), 1, "one parked entry");
        assert!(state.chat.chat_messages.is_empty(), "legacy buffer handed off");
        assert_eq!(state.chat.chat_active_channel, "global", "fresh default room");
        assert!(!state.chat.ws_identified);

        // Visit another server, then come back.
        state.servers.server_url = "https://b.example".to_string();
        state.chat.connected_server_url = "https://b.example".to_string();
        assert!(state.unpark_connection("https://a.example"), "trailing-slash difference must still match");
        assert_eq!(state.chat.connections.len(), 0);
        assert_eq!(state.chat.chat_messages.len(), 1);
        assert_eq!(state.chat.chat_messages[0].content, "hello from https://a.example/");
        assert_eq!(state.chat.chat_active_channel, "ops", "returns to the room you left");
        assert_eq!(state.chat.connected_server_url, "https://a.example/");
        assert!(state.chat.ws_identified, "identified state survives the round trip");
        assert!(state.chat.history_fetched, "no needless history refetch on return");
        // DMs, groups, and pins ride the round trip too (DM/groups
        // verification pass, 2026-08-14): losing a DM list on switch
        // would read as vanished conversations.
        assert_eq!(state.chat.chat_dms.len(), 1);
        assert_eq!(state.chat.chat_dms[0].user_key, "bela_key");
        assert!(state.chat.chat_dms[0].unread, "unread DM mark survives");
        assert!(state.chat.chat_pins.contains_key("ops"));
    }

    /// 10n N7 ACROSS A SERVER SWITCH: the pass sweep waits until this connection's mailbox was
    /// read, and an unparked socket is already signed in, so no new channel list (where the fetch
    /// goes out) comes. Its own fetch state comes back with it: read stays read, and a fetch still
    /// in flight is still waited for (its last page, arriving on the active pump, runs the sweep).
    /// While parked, another server's state is never taken for it. A fetch in flight keeps its
    /// ref (10o O1), so its own page, arriving after the unpark, is still taken as its own.
    /// Seen red 2026-10-10 with `unpark_connection` not restoring it: "read stays read" failed
    /// (left false), which left the sweep waiting on that server until a reconnect.
    #[test]
    fn the_mailbox_fetch_state_rides_a_park_and_unpark() {
        use crate::net::mailbox_fetch::{MailboxFetch, Page};
        let mut state = connected_state("https://a.example/");
        state.chat.dm_fetch = MailboxFetch::already_read();
        state.park_active_connection();
        assert!(!state.chat.dm_fetch.sent && !state.chat.dm_fetch.done, "the next server starts unread");
        state.chat.connections[0].ws = Some(crate::net::ws_client::WsClient::recording().0);
        assert!(state.unpark_connection("https://a.example"));
        assert_eq!(state.chat.dm_fetch, MailboxFetch::already_read(), "read stays read");
        assert!(crate::engine::dm::mailbox_read(&state));

        let fetch = state.chat.dm_fetch.begin(7).unwrap(); // a fetch still in flight
        state.park_active_connection();
        state.chat.connections[0].ws = Some(crate::net::ws_client::WsClient::recording().0);
        assert!(state.unpark_connection("https://a.example"));
        assert!(state.chat.dm_fetch.sent && !state.chat.dm_fetch.done, "a fetch in flight is still waited for");
        let page = serde_json::json!({ "type": "dm_batch", "messages": [], "done": true, "ref": fetch["ref"] });
        assert_eq!(state.chat.dm_fetch.page(&page), Page::Own { last_id: 0, next: None, read: true }, "and its own page is still its own");
    }

    #[test]
    fn park_keys_by_dialed_url_not_the_edited_input_draft() {
        let mut state = connected_state("https://a.example");
        // User typed a new address into the input without connecting yet.
        state.servers.server_url = "https://c.example".to_string();
        state.park_active_connection();
        assert!(state.unpark_connection("https://a.example"), "parked under what was dialed");
        assert_eq!(state.chat.chat_messages.len(), 1);
    }

    #[test]
    fn empty_park_leaves_no_ghost_and_transients_reset_on_switch() {
        let mut state = GuiState::default();
        state.park_active_connection();
        assert!(state.chat.connections.is_empty(), "nothing to park, nothing stored");

        let mut state = connected_state("https://a.example");
        state.chat.chat_banned_requested = true;
        state.servers.server_settings_draft = None;
        state.park_active_connection();
        assert!(!state.chat.chat_banned_requested, "admin refetch latch reset for the next server");
        assert!(!state.unpark_connection("https://never-visited.example"));
    }

    /// A SERVER SWITCH FORGETS THE HOUSEHOLD'S SESSION (ship homes 5b, lane 2A). On server A this
    /// game holds plot r0-30-0, the relay said Ada's permit for r0-32-0 works, a check is out, r0-32-0 is open and
    /// lit with the player inside it, a permit to Bo is on its way, and the card says so. Switching
    /// away forgets A's session: its plot, what it said of each permit, the checks asked, the card's
    /// line, and asks afresh on the next welcome. Kept: the permit on its way (a DM send, answered on
    /// its own), the plot the player stands in, still walkable and lit until they step off it (so a
    /// switch never walls anyone in), and the count of checks (no answer is taken for a later one's).
    /// Coming back to A forgets the same again.
    ///
    /// Seen red 2026-10-12 with the household's lines left out of `reset_per_server_transients`:
    /// "this server's plot is forgotten" failed, left `Some("p2")`, right `None`.
    #[test]
    fn a_server_switch_forgets_the_households_session() {
        use crate::net::household::{Household, Judged, PermitKey, PermitPut, Verdict};
        let p1 = || ["r0-32-0".to_string()].into_iter().collect::<std::collections::BTreeSet<String>>();
        let session = || {
            let key = PermitKey { from: "ada".into(), plot: "r0-32-0".into(), serial: "01".repeat(16) };
            Household {
                my_plot: Some("r0-30-0".into()),
                welcomed: true,
                verdicts: [(key.clone(), Judged { verdict: Verdict::Works, at: 3.0 })].into_iter().collect(),
                usable: p1(),
                building: p1(),
                living: p1(),
                things_asked: p1(),
                things_next_at: Some(60.0),
                walkable: p1(),
                not_open: true,
                lit: Some("r0-32-0".into()),
                open_homes: p1(),
                friends_homes: [("ada".to_string(), "r0-34-0".to_string())].into_iter().collect(),
                friends_passes: [("01".repeat(16), "ada".to_string())].into_iter().collect(),
                friends_shown: 1,
                friends_next_at: 60.0,
                let_in_until: [("r0-36-0".to_string(), u64::MAX)].into_iter().collect(),
                shown_out: ["r0-38-0".to_string()].into_iter().collect(),
                near: Some("r0-32-0".into()),
                near_looked_s: 5,
                asked: [(7, (key, 2.0))].into_iter().collect(),
                last_req: 7,
                next_check_at: 300.0,
                on_their_way: vec![PermitPut {
                    reference: "r1".into(),
                    peer: "bo".into(),
                    plot: "r0-30-0".into(),
                    serial: "02".repeat(16),
                    expiry: 1,
                    days: 30,
                    self_copy: serde_json::Value::Null,
                    at: std::time::Instant::now(),
                }],
                line: "Sending Bo a permit for your plot r0-30-0...".into(),
            }
        };
        let forgotten = |h: &Household| {
            assert_eq!(h.my_plot, None, "this server's plot is forgotten");
            assert!(!h.welcomed, "the next server's welcome is waited for");
            assert!(h.verdicts.is_empty() && h.usable.is_empty() && h.building.is_empty() && h.living.is_empty() && h.asked.is_empty(), "and what it said of each permit");
            assert!(h.things_asked.is_empty() && h.things_next_at.is_none(), "and what was to come home from there");
            assert!(h.open_homes.is_empty() && h.friends_homes.is_empty() && h.friends_passes.is_empty() && h.let_in_until.is_empty() && h.shown_out.is_empty() && h.near.is_none(), "and which doors stood open there");
            assert_eq!((h.friends_shown, h.friends_next_at), (0, 0.0), "whose friends are asked about afresh");
            assert_eq!(h.next_check_at, 0.0, "the next welcome asks afresh");
            assert!(h.line.is_empty(), "the card's line was about that server");
            assert_eq!(h.on_their_way.len(), 1, "a permit on its way to a friend is kept");
            assert_eq!((h.walkable.clone(), h.lit.clone()), (p1(), Some("r0-32-0".to_string())), "the plot I stand in stays open until I step off it");
            assert_eq!(h.last_req, 7, "check numbers go on counting");
        };
        let mut state = connected_state("https://a.example/");
        state.homes.household = session();
        state.park_active_connection();
        forgotten(&state.homes.household);

        state.servers.server_url = "https://b.example".to_string();
        state.chat.connected_server_url = "https://b.example".to_string();
        state.homes.household = session();
        assert!(state.unpark_connection("https://a.example"));
        forgotten(&state.homes.household);
    }
}

/// BUG-135: what the app does when a server confirms it erased our account. No socket is
/// opened here (the receipt's handling never needs one: it closes whatever is there).
#[cfg(all(test, feature = "native"))]
mod erased_account_tests {
    use super::{erased_entry, EraseOutcome, erased_connect_note, erase_unfinished_note};
    use crate::gui::{GuiState, ServerConnection};

    const KEY: &str = "ab12cd34";

    fn on(url: &str) -> GuiState {
        let mut state = GuiState::default();
        state.profile.profile_public_key = KEY.to_string();
        state.servers.server_url = url.to_string();
        state.chat.connected_server_url = url.to_string();
        state
    }

    /// The receipt closes the server like Disconnect and remembers it, so neither the
    /// backoff reconnect nor the boot auto-connect dials it (both wait on these two answers),
    /// while every other server is dialed as before.
    ///
    /// Seen red 2026-10-04 on 1c41de3b9 with the receipt doing nothing (the app before
    /// BUG-135's fix): "the server was left open to the automatic reconnect".
    #[test]
    fn an_erase_receipt_closes_the_server_and_nothing_dials_it_by_itself() {
        let mut state = on("https://a.example/");
        state.chat.ws_status = "Connected".to_string();
        state.account_erased_on_active(EraseOutcome::Erased);
        assert!(state.chat.ws_manually_disconnected, "the server was left open to the automatic reconnect");
        assert!(state.chat.ws_client.is_none());
        assert_eq!(state.chat.ws_status, "Disconnected");
        assert!(state.account_erased_here("https://a.example"), "the erased server is not remembered");
        assert!(state.account_erased_here(" https://a.example "), "the same server written another way");
        assert!(!state.account_erased_here("https://b.example"), "another server stays dialable");
        // Pressing Connect there is the person choosing to sign up again.
        state.forget_account_erased("https://a.example");
        assert!(!state.account_erased_here("https://a.example/"));
    }

    /// The server remembered is the one the socket was DIALED for, not the server field being
    /// edited, and only for the identity that erased it. Seen red 2026-10-04 on 1c41de3b9 with
    /// the receipt doing nothing: "assertion failed: state.account_erased_here(\"https://a.example\")".
    #[test]
    fn the_erased_server_is_the_dialed_one_and_only_for_that_identity() {
        let mut state = on("https://a.example");
        state.servers.server_url = "https://typing-another.example".to_string();
        state.account_erased_on_active(EraseOutcome::Erased);
        assert!(state.account_erased_here("https://a.example"));
        assert!(!state.account_erased_here("https://typing-another.example"));
        // Restoring a different identity does not inherit the refusal.
        state.profile.profile_public_key = "ffee9988".to_string();
        assert!(!state.account_erased_here("https://a.example"));
        assert_eq!(erased_entry(KEY, "https://a.example/"), format!("{KEY} {}", crate::gui::pages::chat::norm_server_url("https://a.example")));
    }

    /// A receipt on a parked link (switched away before it came) closes that link and holds
    /// it closed: the background redial skips a link marked manually disconnected.
    ///
    /// Seen red 2026-10-04 on 1c41de3b9 with the receipt on a parked link doing nothing:
    /// "assertion failed: conn.manually_disconnected && conn.ws.is_none() && !conn.identified".
    #[test]
    fn an_erase_receipt_on_a_parked_server_holds_that_link_closed() {
        let mut state = on("https://b.example");
        state.chat.connections.push(ServerConnection {
            url: crate::gui::pages::chat::norm_server_url("https://a.example"),
            display_url: "https://a.example".to_string(),
            identified: true,
            status: "Connected".to_string(),
            ..Default::default()
        });
        state.account_erased_on_parked(0, EraseOutcome::Erased);
        let conn = &state.chat.connections[0];
        assert!(conn.manually_disconnected && conn.ws.is_none() && !conn.identified);
        assert!(state.account_erased_here("https://a.example"));
        assert!(!state.account_erased_here("https://b.example"), "the active server is untouched");
        assert!(!state.chat.ws_manually_disconnected);
    }

    /// AN ERASE RESETS THE MAILBOX READ POSITION THERE (BUG-259's review, 2026-11-06). The erase
    /// deletes every row of the person's mailbox on that server, the marker holding its last number
    /// included, so a sign-up there again the same day numbers its first envelopes from the day's
    /// base, below where this device had read to: kept, the device would never fetch them. So the
    /// receipt resets the read position of that server's store, the one open in memory and one on
    /// disk alike; another server's is kept. (Fetching again from 0 is harmless: a message already
    /// kept is dropped by its signature.)
    ///
    /// Seen red 2026-11-06 with the reset taken out of `account_erased_on_server`: "the device
    /// reads that mailbox from its beginning (the store in memory)" (left: 21772632070).
    #[test]
    fn account_erased_resets_the_mailbox_read_position() {
        use crate::net::dm_store::DmStore;
        let saves = humanity_core::test_temp::dir("erase_resets_read_position");
        let seed = vec![77u8; 32];
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(0);
        let (a, b, c) = (format!("https://erase-a-{nanos}.example"), format!("https://erase-b-{nanos}.example"), format!("https://erase-c-{nanos}.example"));
        let norm = |u: &str| crate::gui::pages::chat::norm_server_url(u);
        let placed = |u: &str, at: i64| {
            let mut s = DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), KEY, &norm(u));
            s.set_high_water(at);
            s.save();
            s
        };
        let mut state = on(&a);
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&seed);
        state.chat.dm_store = Some(placed(&a, 21_772_632_070));
        placed(&b, 21_772_632_071);
        placed(&c, 21_772_632_072);

        state.account_erased_on_server(&a, EraseOutcome::Erased, &saves);
        assert_eq!(state.chat.dm_store.as_ref().map(|s| s.high_water()), Some(0), "the device reads that mailbox from its beginning (the store in memory)");
        assert_eq!(DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), KEY, &norm(&a)).high_water(), 0, "and its file");
        state.account_erased_on_server(&b, EraseOutcome::Erased, &saves);
        assert_eq!(DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), KEY, &norm(&b)).high_water(), 0, "a parked server's store, from its file");
        assert_eq!(DmStore::load(&crate::net::keys::IdentityKeys::from_seed(&seed).unwrap(), KEY, &norm(&c)).high_water(), 21_772_632_072, "another server's place is kept");
    }

    /// AN ERASED ACCOUNT SETS ITS SERVER SAVE ASIDE (ship homes increment 6, plan 3.6). The relay
    /// releases this identity's plot on that server with the account, so the save this computer
    /// keeps there (its home, its things and where it stood aboard) is renamed beside itself,
    /// `<name>.erased-<day>.json`, never deleted: a sign-up there again starts fresh, and the next
    /// world load never builds the home on a plot that may be someone else's by then. The same for
    /// an erase whose receipt came on a parked link. Another server's save, another identity's, and
    /// your own home stay where they are. (Before increment 6 the plot was remembered in the
    /// config, and the erase forgot it: increment 2 review, finding 3.)
    ///
    /// Seen red 2026-10-12 with `account_erased_on_server` leaving the save where it was (the
    /// `set_aside_erased` line removed): "an erase on the active server left its save in place".
    #[test]
    fn an_erased_account_sets_its_server_save_aside() {
        let saves = humanity_core::test_temp::dir("erased_account_save_aside");
        let save_of = |key: &str, url: &str| {
            let slot = humanity_systems::persistence::live_save::slot_for("", key, &crate::gui::pages::chat::norm_server_url(url), false);
            let path = humanity_systems::persistence::slot_path(&saves, &slot);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, b"{}").unwrap();
            path
        };
        let erased = save_of(KEY, "https://a.example");
        let other_server = save_of(KEY, "https://b.example");
        let other_identity = save_of("ffee9988", "https://a.example");
        let own_home = humanity_systems::persistence::slot_path(&saves, &humanity_systems::persistence::SaveSlot::Offline);
        std::fs::write(&own_home, b"{}").unwrap();

        let mut state = on("https://a.example");
        state.disconnect_active();
        state.account_erased_on_server("https://a.example", EraseOutcome::Erased, &saves);
        assert!(!erased.exists(), "an erase on the active server left its save in place");
        let day = humanity_systems::persistence::utc_day(humanity_systems::persistence::now_ms());
        let aside = erased.with_file_name(format!("{}.erased-{day}.json", erased.file_stem().unwrap().to_string_lossy()));
        assert_eq!(std::fs::read(&aside).ok().as_deref(), Some(&b"{}"[..]), "the save is kept beside itself, never deleted: {}", aside.display());
        assert!(other_server.exists(), "another server's save stays");
        assert!(other_identity.exists(), "another identity's save stays");
        assert!(own_home.exists(), "your own home stays");
        assert!(state.account_erased_here("https://a.example"));
        // A second erase the same day (a sign-up again, then another erase) keeps both.
        save_of(KEY, "https://a.example");
        state.account_erased_on_server("https://a.example", EraseOutcome::Erased, &saves);
        assert!(!erased.exists() && aside.exists());
        assert!(erased.with_file_name(format!("{}.erased-{day}-2.json", erased.file_stem().unwrap().to_string_lossy())).exists(), "the second is kept beside the first");
        // On a parked link: the same, for that server.
        state.account_erased_on_server("https://b.example", EraseOutcome::Erased, &saves);
        assert!(!other_server.exists(), "an erase on a parked server left its save in place");
    }

    /// The Chat page's sentence: one sentence, naming the button it sits above, saying what
    /// pressing it does.
    ///
    /// Seen red 2026-10-04 on 1c41de3b9 against a note in the old words: "assertion `left ==
    /// right` failed: Your account on this server was erased. Reconnect to come back.".
    #[test]
    fn the_connect_box_says_connecting_signs_up_again_in_one_sentence() {
        assert_eq!(erased_connect_note().matches(". ").count(), 0, "{}", erased_connect_note());
        assert!(erased_connect_note().ends_with('.'));
        assert!(erased_connect_note().contains("Connect") && erased_connect_note().contains("signs you up again"));
        // The unfinished erase's sentence: one sentence, a next step, and no promise of a
        // fresh account (the old one may still partly exist).
        assert_eq!(erase_unfinished_note().matches(". ").count(), 0, "{}", erase_unfinished_note());
        assert!(erase_unfinished_note().ends_with('.'));
        assert!(erase_unfinished_note().contains("did not finish") && erase_unfinished_note().contains("erase it again"));
        assert!(!erase_unfinished_note().contains("signs you up again"));
    }

    /// Review of BUG-135: an erase that partly failed on the relay (`<table>_FAILED` in its
    /// receipt) still closes the server, but the app must not say that Connect signs you up
    /// again as a new account, which is untrue while the old one partly exists; it says the
    /// erase did not finish and to erase again. The decision comes from the receipt frame.
    ///
    /// Seen red 2026-10-04 on 825aa0af4 with the frame's `partial` ignored: "assertion `left ==
    /// right` failed: an unfinished erase promised a fresh sign-up / left: Some(\"Your account on
    /// this server was erased, so pressing Connect signs you up again as a new account on this
    /// server.\")".
    #[test]
    fn an_unfinished_erase_says_to_erase_again_instead_of_signing_up() {
        let partial = serde_json::json!({ "type": "account_erased", "to": KEY, "partial": true });
        let whole = serde_json::json!({ "type": "account_erased", "to": KEY, "partial": false });
        let mut state = on("https://a.example");
        state.account_erased_on_active(EraseOutcome::from_receipt(&partial));
        assert_eq!(state.erase_note("https://a.example"), Some(erase_unfinished_note()), "an unfinished erase promised a fresh sign-up");
        assert!(state.chat.ws_manually_disconnected && state.account_erased_here("https://a.example"), "still left, still undialed");
        let mut state = on("https://a.example");
        state.account_erased_on_active(EraseOutcome::from_receipt(&whole));
        assert_eq!(state.erase_note("https://a.example"), Some(erased_connect_note()));
        assert_eq!(state.erase_note("https://b.example"), None, "no note where nothing was erased");
    }

    /// 10i: an `account_erased` with `by_admin: true` makes the app say a server admin erased the
    /// data, in 10i's words, instead of the self-erase's (which would tell the person they did it),
    /// still saying what Connect does; with `by_admin` false or absent it says the old words. The
    /// app leaves the server and keeps it undialed either way, and the outcome survives a restart.
    ///
    /// Seen red 2026-10-10 twice: with `from_receipt` ignoring `by_admin`, "an admin's erase said
    /// the self-erase's words" (with the self-erase's connect note); and with `by_admin` read
    /// before `partial`, "an unfinished admin erase lost its words".
    #[test]
    fn an_admins_erase_says_an_admin_did_it() {
        use super::erased_by_admin_note;
        let by_admin = serde_json::json!({ "type": "account_erased", "to": KEY, "partial": false, "earlier": false, "by_admin": true });
        let mut state = on("https://a.example");
        state.account_erased_on_active(EraseOutcome::from_receipt(&by_admin));
        let note = state.erase_note("https://a.example").expect("a note above Connect");
        assert!(note.starts_with(erased_by_admin_note()), "an admin's erase said the self-erase's words: {note}");
        assert!(note.contains("Connect") && note.contains("signs you up again"), "it no longer says what Connect does: {note}");
        assert!(!note.contains(erased_connect_note()));
        assert!(state.chat.ws_manually_disconnected && state.account_erased_here("https://a.example"), "still left, still undialed");
        let saved = serde_json::to_string(&EraseOutcome::from_receipt(&by_admin)).unwrap();
        assert_eq!(serde_json::from_str::<EraseOutcome>(&saved).unwrap(), EraseOutcome::ErasedByAdmin, "lost on a restart");

        for self_erase in [
            serde_json::json!({ "type": "account_erased", "to": KEY, "partial": false, "earlier": false, "by_admin": false }),
            serde_json::json!({ "type": "account_erased", "to": KEY, "partial": false, "earlier": false }),
        ] {
            let mut state = on("https://a.example");
            state.account_erased_on_active(EraseOutcome::from_receipt(&self_erase));
            assert_eq!(state.erase_note("https://a.example"), Some(erased_connect_note()), "a self-erase lost its words");
        }
        assert_eq!(erased_by_admin_note(), "A server admin erased your data from this server. Local data on your own devices is untouched.");
        // An unfinished erase says so whoever made it, as on the web (`erasedKindOf`).
        let unfinished = serde_json::json!({ "type": "account_erased", "to": KEY, "partial": true, "by_admin": true });
        assert_eq!(EraseOutcome::from_receipt(&unfinished), EraseOutcome::Unfinished, "an unfinished admin erase lost its words");
    }

    /// BUG-135, the operator's option 2 (2026-10-04): the relay remembers an erase for a while
    /// and signs nothing up again unless the identify says `sign_up_again`. Only the Chat page's
    /// Connect, pressed under the erase note, says it, and only for that one connection: the
    /// choice is taken once, so a reconnect after it (or a second press) does not repeat it,
    /// and a server never erased here never gets it.
    ///
    /// Seen red 2026-10-04 with `take_sign_up_again` returning the erase without forgetting it:
    /// "the choice is made: the note is gone".
    #[test]
    fn the_connect_after_an_erase_says_sign_up_again_once() {
        let mut state = on("https://a.example");
        state.account_erased_on_active(EraseOutcome::Erased);
        assert!(!state.take_sign_up_again("https://b.example"), "a server never erased here got sign_up_again");
        assert!(state.take_sign_up_again("https://a.example/"), "the Connect under the erase note did not say sign_up_again");
        assert!(!state.account_erased_here("https://a.example"), "the choice is made: the note is gone");
        assert!(!state.take_sign_up_again("https://a.example"), "a second press after coming back said sign_up_again again");
        // An unfinished erase: its note also sits above Connect, and pressing it signs in to
        // finish the erase, which the relay allows only with the field.
        let mut state = on("https://a.example");
        state.account_erased_on_active(EraseOutcome::Unfinished);
        assert!(state.take_sign_up_again("https://a.example"));
    }

    /// The wiring of the above, read from the source the way `both_sockets_hand_the_erase_receipt_here`
    /// reads it (a click cannot be driven in a unit test): the Chat page's Connect takes the
    /// choice and picks the signing-up-again connect from it, and nothing else in the app
    /// dials with it. An automatic reconnect never reaches either line.
    ///
    /// Seen red 2026-10-04 with the Connect button's choice line replaced by `if false {`: "the
    /// Connect button does not take the sign-up-again choice".
    #[test]
    fn only_the_chat_pages_connect_signs_up_again() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}"));
        let panel = read("src/gui/pages/chat/left_panel.rs");
        assert!(panel.contains("let connect = if state.take_sign_up_again(&url) {"), "the Connect button does not take the sign-up-again choice");
        assert!(panel.contains("WsClient::connect_signing_up_again"), "the Connect button never signs up again");
        let mut callers = Vec::new();
        for dir in ["src/gui", "src/engine", "src/net", "src/lib.rs"] {
            let path = root.join(dir);
            let files: Vec<std::path::PathBuf> = if path.is_file() {
                vec![path]
            } else {
                let mut v = Vec::new();
                let mut stack = vec![path];
                while let Some(d) = stack.pop() {
                    for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                        let p = e.path();
                        if p.is_dir() { stack.push(p) } else if p.extension().is_some_and(|x| x == "rs") { v.push(p) }
                    }
                }
                v
            };
            for f in files {
                let src = std::fs::read_to_string(&f).unwrap_or_default();
                if src.contains("connect_signing_up_again") && !f.ends_with("ws_client.rs") && !f.ends_with("connections.rs") {
                    callers.push(f.display().to_string());
                }
            }
        }
        assert_eq!(callers.len(), 1, "only the Chat page's Connect may sign up again: {callers:?}");
    }

    /// The boot, unlock and server-switch auto-connect (lib.rs) never dials a server this
    /// identity erased its account on, finished or not, and still dials every other one.
    ///
    /// Seen red 2026-10-04 on 825aa0af4 with the erased check left out of the decision:
    /// "the auto-connect would sign up again on the erased server".
    #[test]
    fn the_auto_connect_never_dials_an_erased_server() {
        let mut state = on("https://a.example");
        state.profile.user_name = "Ada".to_string();
        state.shell.onboarding_complete = true;
        state.identity.identity_keys = crate::net::keys::IdentityKeys::from_seed(&[7u8; 32]);
        state.chat.ws_manually_disconnected = false;
        state.chat.ws_reconnect_timer = 0.0;
        state.chat.ws_reconnect_attempts = 0;
        assert!(state.may_auto_connect(), "the setup itself must allow a connect");
        state.identity.account_erased_on.insert(erased_entry(KEY, "https://a.example/"), EraseOutcome::Unfinished);
        assert!(!state.may_auto_connect(), "the auto-connect would sign up again on the erased server");
        state.servers.server_url = "https://b.example".to_string();
        assert!(state.may_auto_connect(), "another server is still dialed");
        // A locked identity never dials, erased or not.
        state.identity.identity_keys = None;
        assert!(!state.may_auto_connect());
    }
}

/// Review of BUG-135 option 2, second round, finding 3: the Server Settings page's working copy
/// is made only from the server's real settings, and follows them when they arrive.
#[cfg(all(test, feature = "native"))]
mod settings_draft_tests {
    use super::{draft_after_settings_arrive, page_draft};
    use crate::gui::GuiState;
    use crate::relay::storage::ServerSettings;

    fn real() -> ServerSettings {
        let mut s = ServerSettings::default();
        s.dm_mailbox_ttl_days = 365;
        s.message_keep_minutes = 90;
        s
    }

    /// Before the server's answer there is no working copy, so the page shows no form and
    /// nothing can be saved: Save (or the #local checkbox, which sends the whole copy) wrote
    /// every default back, and the relay's expiry pass then applied a lowered mailbox or
    /// retention window at once. Once the settings arrive the copy is made from them.
    ///
    /// Seen red 2026-10-04 with the page's old seeding (from the settings, or from defaults
    /// before they came): "assertion `left == right` failed: the page made its working copy from
    /// defaults before the server's settings arrived / left: Some(ServerSettings { ...,
    /// dm_mailbox_ttl_days: 30, message_retention_days: 0, ... }) / right: None".
    #[test]
    fn the_page_never_edits_defaults_as_if_they_were_the_servers_settings() {
        assert_eq!(page_draft(None, None), None, "the page made its working copy from defaults before the server's settings arrived");
        assert_eq!(page_draft(Some(&ServerSettings::default()), None), None, "a working copy with no settings under it was shown");
        assert_eq!(page_draft(None, Some(&real())), Some(real()), "the working copy was not made from the server's settings");
        let mut edited = real();
        edited.server_name = "Mine".into();
        assert_eq!(page_draft(Some(&edited), Some(&real())), Some(edited), "unsaved edits were dropped");
    }

    /// When the settings arrive: a working copy with no unsaved edits (it equals the settings
    /// it was made from) follows them, one with edits is kept, one with nothing real under it
    /// is replaced, and none stays none (the page makes it when it draws).
    ///
    /// Seen red 2026-10-04 with nothing touching the copy when settings arrive (as on
    /// 8695b08d4): "assertion `left == right` failed: a working copy with no unsaved edits kept
    /// the old settings / left: Some(ServerSettings { ..., dm_mailbox_ttl_days: 30, ... }) /
    /// right: Some(ServerSettings { ..., dm_mailbox_ttl_days: 365, ... })".
    #[test]
    fn the_working_copy_follows_the_servers_settings_unless_it_holds_edits() {
        let older = ServerSettings::default();
        assert_eq!(draft_after_settings_arrive(Some(older.clone()), Some(&older), &real()), Some(real()), "a working copy with no unsaved edits kept the old settings");
        let mut edited = older.clone();
        edited.server_name = "Mine".into();
        assert_eq!(draft_after_settings_arrive(Some(edited.clone()), Some(&older), &real()), Some(edited), "unsaved edits were overwritten");
        assert_eq!(draft_after_settings_arrive(Some(older.clone()), None, &real()), Some(real()), "a working copy with nothing real under it was kept");
        assert_eq!(draft_after_settings_arrive(None, Some(&older), &real()), None);

        // Through the state, as the frame does it: a copy made before a Save, the relay's
        // broadcast of the saved settings, and the page then shows them, not the old ones.
        let mut state = GuiState::default();
        state.servers.server_settings = Some(older.clone());
        state.servers.server_settings_draft = Some(older.clone());
        state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": real() }));
        assert_eq!(state.servers.server_settings_draft, Some(real()), "after the settings arrived the page still showed the old ones as unsaved changes");
    }

    /// Final review of 085441749, findings 1 and 2: the settings were asked for only while
    /// unknown and not yet asked, and the "asked" mark was cleared only when the socket dropped
    /// by itself or the server changed. Disconnect and Connect cleared nothing, so an answer that
    /// was lost (a slow link) or did not parse left the page waiting for the whole session; and
    /// after any reconnect the settings were "known", so a change another admin saved while this
    /// app was offline was never seen, and Save, which sends the whole copy, put the old values
    /// back. Now every newly signed-in socket asks, known or not, and Disconnect clears the mark.
    ///
    /// Seen red 2026-10-04 with the old rules: "a newly signed-in socket did not ask for the
    /// settings because an earlier socket had them".
    #[test]
    fn every_new_sign_in_asks_for_the_settings_known_or_not() {
        // Known from an earlier socket, asked there; a new socket signs in.
        let mut state = GuiState::default();
        state.servers.server_settings = Some(real());
        state.servers.server_settings_requested = true;
        state.chat.ws_identified = false;
        assert!(state.socket_signed_in(), "the first sign-in on a socket was not reported as first");
        assert!(state.server_settings_wanted(), "a newly signed-in socket did not ask for the settings because an earlier socket had them");
        // Once asked on this socket, not again every frame; a later peer_list is not a new sign-in.
        state.servers.server_settings_requested = true;
        assert!(!state.socket_signed_in());
        assert!(!state.server_settings_wanted(), "asked twice on one socket");
    }

    /// BUG-446: the relay ends each socket's upload token with the socket (relay features.rs), so
    /// a drop, or Disconnect, clears it and the next socket's own comes with its peer_list; a drop
    /// also clears the last socket's people, so a file transfer does not dial a person "online" on
    /// the new socket's first frame, before it is signed in.
    ///
    /// Seen red 2026-12-01 before the clearing: "a drop kept the dead socket's upload token".
    #[test]
    fn a_drop_clears_the_upload_token_and_the_people() {
        let person = || crate::gui::ChatUser { name: "Bela".into(), public_key: "bb".repeat(32), role: String::new(), status: "online".into() };
        let mut state = GuiState::default();
        state.chat.upload_token = Some(("wss://a.example/ws".into(), "tok".into()));
        state.chat.chat_users.push(person());
        state.active_socket_dropped();
        assert!(state.chat.upload_token.is_none(), "a drop kept the dead socket's upload token");
        assert!(state.chat.chat_users.is_empty(), "a drop kept the last socket's people");
        state.chat.upload_token = Some(("wss://a.example/ws".into(), "tok".into()));
        state.disconnect_active();
        assert!(state.chat.upload_token.is_none(), "Disconnect kept the socket's upload token");
    }

    /// The same review, finding 1: Disconnect (`disconnect_active`) sets `ws_client` to None, so
    /// the self-dropped-socket path that cleared the "asked" mark never ran. Cleared here too.
    ///
    /// Seen red 2026-10-04: "Disconnect left the request marked as made, so the page could wait
    /// for the whole session".
    #[test]
    fn disconnect_clears_the_settings_request_mark() {
        // Asked, the answer lost, then Disconnect: Connect's socket asks again.
        let mut state = GuiState::default();
        state.chat.ws_identified = true;
        state.servers.server_settings_requested = true;
        state.disconnect_active();
        assert!(!state.servers.server_settings_requested, "Disconnect left the request marked as made, so the page could wait for the whole session");
    }

    /// Final review of 085441749, finding 2, second half: when the server's settings arrive and
    /// the page's copy holds unsaved edits, the copy is kept (the edits are the admin's), and the
    /// page says the settings changed under it, because Save sends the whole copy and would put
    /// the old values back over the other change. Not said when the settings that arrive are the
    /// ones the copy was made from (a reconnect's answer), and gone with the copy.
    ///
    /// Seen red 2026-10-04 with nothing saying so: "the page did not say the server's settings
    /// changed under unsaved edits".
    #[test]
    fn the_page_says_when_the_servers_settings_change_under_unsaved_edits() {
        use super::changed_under_edits as said;
        let older = ServerSettings::default();
        let mut edited = older.clone();
        edited.server_name = "Mine".into();
        assert!(said(Some(&edited), Some(&older), &real(), false), "the page did not say the server's settings changed under unsaved edits");
        assert!(!said(Some(&edited), Some(&older), &older, false), "said for settings that did not change (a reconnect's answer)");
        assert!(said(Some(&edited), Some(&older), &older, true), "the note went away while the edits it is about are still there");
        assert!(!said(Some(&older), Some(&older), &real(), false), "said for a copy with no edits, which follows the settings");
        assert!(!said(None, Some(&older), &real(), true), "said with no copy");
        assert!(!said(Some(&edited), None, &real(), false), "said with no settings under the copy");

        // Through the state: the edits kept, the note shown, and dropped with the copy.
        let mut state = GuiState::default();
        state.servers.server_settings = Some(older.clone());
        state.servers.server_settings_draft = Some(edited.clone());
        state.on_server_settings_state(&serde_json::json!({ "type": "server_settings_state", "settings": real() }));
        assert_eq!(state.servers.server_settings_draft, Some(edited), "unsaved edits were overwritten");
        assert!(state.servers.server_settings_changed_underneath, "the page did not say the server's settings changed under unsaved edits");
        state.discard_server_settings_draft();
        assert!(!state.servers.server_settings_changed_underneath, "the note outlived the copy it was about");
    }

    /// The shared world's clock has its own Apply (Shared world clock), which sends only the
    /// speed; the relay saves it with a new stamp and sends the settings to everyone. An admin
    /// with unsaved edits on the Server Settings page is not told the settings changed under
    /// them: the page's Save never sends the speed, so nothing of that change could be put
    /// back. Any other change under the edits still is (merge of the world clock and BUG-137,
    /// 2026-10-04: the two met here).
    ///
    /// Seen red 2026-10-04 with `changed_under_edits` comparing the whole settings: "the
    /// page said a clock change was a change under its edits".
    #[test]
    fn a_clock_change_is_not_a_change_under_the_pages_edits() {
        use super::changed_under_edits as said;
        let older = real();
        let mut edited = older.clone();
        edited.server_name = "Mine".into();
        let mut clock = older.clone();
        clock.world_time_scale = 24.0;
        clock.updated_at = older.updated_at + 1;
        clock.updated_by = "another_admin".into();
        assert!(!said(Some(&edited), Some(&older), &clock, false), "the page said a clock change was a change under its edits");
        let mut other = clock.clone();
        other.message_keep_minutes = 7;
        assert!(said(Some(&edited), Some(&older), &other, false), "a real change under the edits came with a clock change and went unsaid");
    }
}

/// BUG-160: with no server set (an empty address), nothing dials a server by itself. The
/// restart cases are in config.rs (`server_address_tests`); the connect form's in
/// pages/chat/left_panel.rs (its note) and engine/crossing_tests/chat_connect_form.rs (typing).
#[cfg(all(test, feature = "native"))]
mod no_server_tests {
    use crate::gui::GuiState;

    /// The review of BUG-160's first fix, finding B3: the backoff reconnect (lib.rs) dialled the
    /// address in the field when its countdown ran out, so with the field cleared during the
    /// countdown it dialled "/ws" and kept failing. With no server it does nothing, as the
    /// auto-connect (`may_auto_connect`) does.
    ///
    /// Seen red 2026-10-05 with the countdown's condition as on efe55abad: "the backoff
    /// reconnect ran with no server set".
    #[test]
    fn the_backoff_reconnect_never_dials_an_empty_address() {
        let mut state = GuiState::default();
        state.servers.server_url = "https://a.example".to_string();
        state.chat.ws_reconnect_timer = 5.0; // a dropped socket's countdown (engine/frame_ws_poll.rs)
        assert!(state.backoff_reconnect_runs(), "the setup itself must run the countdown");
        state.servers.server_url.clear();
        assert!(!state.backoff_reconnect_runs(), "the backoff reconnect ran with no server set");
        state.servers.server_url = "  ".to_string();
        assert!(!state.backoff_reconnect_runs(), "the backoff reconnect ran with a blank address");
        // A Disconnect holds it off, as before.
        state.servers.server_url = "https://a.example".to_string();
        state.chat.ws_manually_disconnected = true;
        assert!(!state.backoff_reconnect_runs(), "the backoff reconnect ran after a Disconnect");
    }

    /// The decisions are the ones the dialling paths take, read from the source the way
    /// `only_the_chat_pages_connect_signs_up_again` reads it (the frame loop cannot run in a
    /// unit test): the backoff reconnect asks `backoff_reconnect_runs`, the background pump
    /// asks `may_dial_saved_servers` before it dials the saved servers, the auto-connect and the
    /// backoff reconnect dial `dial_address` (never the Server field as typed), and the message
    /// pump hands the socket's coming up and dropping to `active_socket_up` and
    /// `active_socket_dropped` (BUG-160's follow-up), whose tests are in pages/chat.rs.
    ///
    /// Seen red 2026-10-05 on efe55abad, which asked neither: "the backoff reconnect does not
    /// ask backoff_reconnect_runs" (left: 0, right: 1). The follow-up's part, seen red with
    /// lib.rs's two dialling paths as on 347c8f77b: "the auto-connect and the backoff reconnect
    /// do not dial dial_address" (left: 0, right: 2).
    ///
    /// The dialling paths are functions on the page state since base service rung 1 piece 1d
    /// (2026-12-15: `auto_connect`, `backoff_tick` here), which the game's frame and the base
    /// service (src/base/links.rs) both call: read here, and their calls read where each runs. Seen
    /// red 2026-12-15 with links.rs's `backoff_tick` call taken out: "the base service does not run
    /// backoff_tick(dt);".
    #[test]
    fn the_dialling_paths_ask_these_decisions() {
        let root = std::path::Path::new(env!("HUMANITY_REPO_ROOT"));
        let read = |rel: &str| std::fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("read {rel}: {e}")).replace("\r\n", "\n"); // a checkout may hold CRLF
        let conn = read("src/gui/connections.rs");
        let conn = &conn[..conn.find("mod park_unpark_tests").expect("the code before the tests")];
        assert_eq!(conn.matches("if self.backoff_reconnect_runs() {").count(), 1, "the backoff reconnect does not ask backoff_reconnect_runs");
        let dials = "let address = self.dial_address().unwrap_or_default().to_string();";
        assert_eq!(conn.matches(dials).count(), 2, "the auto-connect and the backoff reconnect do not dial dial_address");
        assert!(!conn.contains("derive_ws_url(&self.servers.server_url)"), "a dialling path dials the Server field as typed");
        // The frame's network pump (since 2026-10-31; lib.rs is read too, so a dialling path put back
        // there still answers to this test) and the base service's links run the dialling paths and
        // hand the socket's coming up and dropping to the page state.
        let lib = humanity_terrain::planet_chunks::frame_loop_source();
        let links = read("src/base/links.rs");
        for (who, src, prefix) in [("the game's frame", lib.as_str(), "state.gui_state."), ("the base service", links.as_str(), "gs.")] {
            for call in ["auto_connect();", "backoff_tick(dt);", "reset_backoff_on_sign_in();", "active_socket_up();", "active_socket_dropped();"] {
                assert!(src.contains(&format!("{prefix}{call}")), "{who} does not run {call}");
            }
            assert!(!src.contains(&format!("derive_ws_url(&{prefix}server_url)")), "{who} dials the Server field as typed");
        }
        let bg = read("src/engine/bg_connections.rs");
        let dial = &bg[bg.find("fn dial_missing_saved_servers").expect("the pump's dial")..];
        let body = &dial[..dial.find("\n}\n").expect("the end of the pump's dial")];
        assert!(body.contains("if !gs.may_dial_saved_servers() {"), "the background pump dials the saved servers without asking may_dial_saved_servers");
    }
}
