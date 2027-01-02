//! The server capability manifest: which features this relay actually offers.
//!
//! One binary serves every role (chat, the shared game world, the Market, backup
//! storage for other people's vaults, ...). A server OWNER does not necessarily
//! want to serve all of them: "some people only need the chat", "not all need the
//! market features enabled", "not all want to allow people to use their relay as
//! a backup" (operator, 2026-08-12).
//!
//! The switches live in `data/server-config.json` under a `features` block. A
//! feature it does not name is ON, except those [`Feature::on_unless_said`] keeps off
//! until the owner says yes.
//!
//! **This module is the decision layer, not the hiding layer.** A disabled feature
//! must REFUSE at the API, not merely disappear from a client's menu — a hidden tab
//! whose endpoint still answers is a lie, and for `vault_backup` it would be an
//! open invitation to store strangers' blobs on a disk the owner said no to. Two
//! enforcement points consume the maps below, and they are the only two doors in:
//!
//!   * HTTP  — [`route_feature`] + the `feature_gate` middleware in
//!             `src/relay/mod.rs`, one layer over the WHOLE router.
//!   * WS    — [`ws_message_feature`] + the single guard at the top of the raw
//!             message dispatch in `src/relay/relay.rs`.
//!
//! Both are ONE place on purpose. A per-handler `if enabled` check is how one
//! endpoint gets missed.
//!
//! ## Why an enum and not pure data
//!
//! `docs/design/infinite-of-x.md` says list-shaped domain objects belong in data
//! files. Feature *values* are data (the JSON block). Feature *names* are not: a
//! name only means something because code enforces it, so you cannot add a real
//! feature by editing JSON. Making it an enum means the route table and the guards
//! are checked by the compiler instead of by string luck.

use serde_json::Value;

/// Everything a server owner can switch off. Add a variant only together with its
/// enforcement point (a route-table row and/or a WS message-type row below) —
/// a name with no enforcement is exactly the lie this module exists to prevent.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Feature {
    /// Public channels and direct messages: the message plane.
    Chat,
    /// The shared, server-authoritative game world (avatars, NPC simulation).
    Game,
    /// The Market: offerings/listings, reviews, seller ratings, order book.
    Market,
    /// Relay-as-backup: storing other people's encrypted vault blobs.
    VaultBackup,
    /// File uploads, the shared-file library, and the asset library — everything
    /// that consumes the owner's disk on a stranger's behalf.
    Uploads,
    /// The task board and projects.
    Tasks,
    /// Voice channels (the TURN credential issuer and voice signalling).
    Voice,
    /// Live video fanout.
    LiveVideo,
    /// Talking to peer servers: outbound federation connections and the peer
    /// directory.
    Federation,
    /// Web push notifications.
    Push,
    /// Asking Solana about a wallet for the website's Wallet page (api_v2_solana.rs), and about any coin
    /// for the Wallet's coin checker in both apps (coin_check.rs).
    Wallet,
    /// Passing on to Solana the payments people sign on their own devices.
    WalletPayments,
}

impl Feature {
    /// How many features exist — the width of [`Features`].
    pub const COUNT: usize = 12;

    /// Every feature, in the order they appear in `server-config.json` and in
    /// `/api/server-info`.
    pub const ALL: [Feature; Feature::COUNT] = [
        Feature::Chat,
        Feature::Game,
        Feature::Market,
        Feature::VaultBackup,
        Feature::Uploads,
        Feature::Tasks,
        Feature::Voice,
        Feature::LiveVideo,
        Feature::Federation,
        Feature::Push,
        Feature::Wallet,
        Feature::WalletPayments,
    ];

    /// Whether a server offers this when its settings do not name it. Payments wait for the owner's
    /// yes: whether passing them on needs a licence depends on the law where that owner lives
    /// (docs/reference/findings/2026-12-22-passing-on-payments.md).
    pub fn on_unless_said(self) -> bool {
        self != Feature::WalletPayments
    }

    /// The JSON key in the `features` block (and in `/api/server-info`).
    pub fn key(self) -> &'static str {
        match self {
            Feature::Chat => "chat",
            Feature::Game => "game",
            Feature::Market => "market",
            Feature::VaultBackup => "vault_backup",
            Feature::Uploads => "uploads",
            Feature::Tasks => "tasks",
            Feature::Voice => "voice",
            Feature::LiveVideo => "live_video",
            Feature::Federation => "federation",
            Feature::Push => "push",
            Feature::Wallet => "wallet",
            Feature::WalletPayments => "wallet_payments",
        }
    }

    /// Plain-language description, shown to whoever hit a disabled endpoint.
    /// This is the only explanation a stranger gets, so write it for a human.
    pub fn summary(self) -> &'static str {
        match self {
            Feature::Chat => "public channels and direct messages",
            Feature::Game => "the shared game world",
            Feature::Market => "the market: offerings, reviews and the order book",
            Feature::VaultBackup => "storing your encrypted backup on this server",
            Feature::Uploads => "file uploads and the shared-file library",
            Feature::Tasks => "the task board and projects",
            Feature::Voice => "voice channels",
            Feature::LiveVideo => "live video",
            Feature::Federation => "connecting to peer servers",
            Feature::Push => "web push notifications",
            Feature::Wallet => "asking Solana about a wallet or a coin",
            Feature::WalletPayments => "passing payments on to Solana",
        }
    }

    /// Position in [`Feature::ALL`] — the index into [`Features::on`].
    fn index(self) -> usize {
        // Small and exhaustive; a match keeps it compiler-checked rather than
        // relying on a runtime search that could silently return the wrong slot.
        match self {
            Feature::Chat => 0,
            Feature::Game => 1,
            Feature::Market => 2,
            Feature::VaultBackup => 3,
            Feature::Uploads => 4,
            Feature::Tasks => 5,
            Feature::Voice => 6,
            Feature::LiveVideo => 7,
            Feature::Federation => 8,
            Feature::Push => 9,
            Feature::Wallet => 10,
            Feature::WalletPayments => 11,
        }
    }
}

/// The resolved manifest for this running server. Built once at startup from
/// `data/server-config.json` and then read-only.
#[derive(Clone, Debug)]
pub struct Features {
    on: [bool; Feature::COUNT],
}

impl Default for Features {
    /// What a server with no `features` block offers.
    fn default() -> Self {
        Features { on: Feature::ALL.map(Feature::on_unless_said) }
    }
}

impl Features {
    /// Read the `features` block out of a parsed `server-config.json`.
    ///
    /// Missing block, missing key, or a non-boolean value all mean the default. A typo
    /// (`"marklet": false`) therefore leaves the Market ENABLED rather than
    /// silently disabling something else — the safe direction for a
    /// misconfiguration is "behaves like it always did".
    pub fn from_config(config: &Value) -> Self {
        let mut f = Features::default();
        let block = match config.get("features") {
            Some(Value::Object(map)) => map,
            _ => return f,
        };
        for feature in Feature::ALL {
            if let Some(Value::Bool(v)) = block.get(feature.key()) {
                f.on[feature.index()] = *v;
            }
        }
        f
    }

    pub fn enabled(&self, feature: Feature) -> bool {
        self.on[feature.index()]
    }

    /// Test/tooling helper: flip one switch on an already-built manifest.
    pub fn set(&mut self, feature: Feature, on: bool) {
        self.on[feature.index()] = on;
    }

    /// The features this owner has switched OFF, for the startup log.
    pub fn disabled(&self) -> Vec<Feature> {
        Feature::ALL.into_iter().filter(|f| !self.enabled(*f)).collect()
    }

    /// The manifest as it is advertised on `/api/server-info`, so a client can
    /// hide UI it cannot use and a federation peer knows what this node offers.
    pub fn as_json(&self) -> Value {
        let mut map = serde_json::Map::new();
        for feature in Feature::ALL {
            map.insert(feature.key().to_string(), Value::Bool(self.enabled(feature)));
        }
        Value::Object(map)
    }
}

/// Path prefixes owned by a feature. A row matches a request path exactly, or as
/// a path-segment prefix (`/api/tasks` matches `/api/tasks/7/comments` but never
/// `/api/tasksomething`). Longest match wins, so a more specific row can carve an
/// exception out of a broader one later without reordering the table.
///
/// Routes NOT listed here are always served: `/health`, `/api/stats`,
/// `/api/peers`, `/api/members*`, `/api/server-info`, `/api/profile/*`, `/api/key-card/*`
/// (a person's signed key card, 2026-10-22: every private feature needs it), identity,
/// moderation and the static web client. Those are the floor every node provides
/// — an owner who could switch off `/api/server-info` would just be invisible,
/// not lighter.
const ROUTE_FEATURES: &[(&str, Feature)] = &[
    // ── Chat: the message plane. Reading history is as much "hosting a chat
    //    server" as accepting a post, so both directions are gated.
    ("/api/send", Feature::Chat),
    ("/api/messages", Feature::Chat),
    // The channels anyone may read, for the website's read-only view (chat_access.rs).
    ("/api/channels", Feature::Chat),
    ("/api/search", Feature::Chat),
    ("/api/reactions", Feature::Chat),
    ("/api/pins", Feature::Chat),
    // The website's front door (2026-11-02, front_door.rs): its update cards and the Devlog's list
    // are #announcements read another way, and a release's signed pair only marks those cards.
    ("/api/front-door", Feature::Chat),
    ("/api/releases", Feature::Chat),
    ("/api/release-signature", Feature::Chat),
    // ── Market: real things, between people.
    ("/api/listings", Feature::Market),
    ("/api/sellers", Feature::Market),
    // ── Relay-as-backup. THE storage-abuse switch: with this off, a stranger
    //    cannot park a blob on this owner's disk at all, not even by talking
    //    straight to the API with a client that never drew the UI.
    ("/api/vault", Feature::VaultBackup),
    // ── Uploads: anything that spends the owner's disk. `/uploads` is the static
    //    ServeDir, so turning uploads off also stops SERVING what was uploaded
    //    before — the intent is "this server is not a file host", not "no new
    //    files please".
    ("/api/upload", Feature::Uploads),
    ("/api/uploads", Feature::Uploads),
    // The Media page (2026-10-11, media.rs): published uploads, so the same switch.
    ("/api/files", Feature::Uploads),
    // One Media item's own page (Media round 5, 2026-10-12, media_page.rs): `/files/<id>`. The
    // static `/files` page is nginx's and never reaches the relay.
    ("/files", Feature::Uploads),
    ("/api/assets", Feature::Uploads),
    ("/uploads", Feature::Uploads),
    // ── Tasks + projects.
    ("/api/tasks", Feature::Tasks),
    ("/api/projects", Feature::Tasks),
    // ── The game world: which homes of the ship are free (home_plots.rs `get_ship_homes`).
    ("/api/ship", Feature::Game),
    // ── Voice.
    ("/api/turn-credentials", Feature::Voice),
    // ── Live video (both the status endpoint and the binary WS fanout).
    ("/api/live", Feature::LiveVideo),
    ("/ws/live", Feature::LiveVideo),
    // ── Federation.
    ("/api/federation", Feature::Federation),
    // ── The game: the line for the shared world (world_line.rs).
    ("/api/world-line", Feature::Game),
    // ── Web push.
    ("/api/push", Feature::Push),
    ("/api/vapid-public-key", Feature::Push),
    // ── The Wallet: asking Solana, and (off until the owner says yes) paying.
    ("/api/v2/solana/read", Feature::Wallet),
    ("/api/v2/solana/pay", Feature::WalletPayments),
];

/// True when `path` is `prefix` itself or something below it, on a path-segment
/// boundary. Avoids the classic `starts_with` bleed where `/api/live` would also
/// claim `/api/livestock`.
fn path_matches(path: &str, prefix: &str) -> bool {
    if path == prefix {
        return true;
    }
    path.starts_with(prefix) && path.as_bytes().get(prefix.len()) == Some(&b'/')
}

/// Which feature owns this HTTP path, if any. `None` means "always served".
pub fn route_feature(path: &str) -> Option<Feature> {
    let mut best: Option<(usize, Feature)> = None;
    for (prefix, feature) in ROUTE_FEATURES {
        if path_matches(path, prefix) {
            let len = prefix.len();
            if best.map(|(best_len, _)| len > best_len).unwrap_or(true) {
                best = Some((len, *feature));
            }
        }
    }
    best.map(|(_, feature)| feature)
}

/// Which feature owns this inbound WebSocket message type, if any.
///
/// The relay's `/ws` socket is shared by every feature, so the socket itself is
/// never refused — an admin must still be able to identify, moderate and read the
/// server settings on a node with everything else switched off. The refusal lands
/// on the individual message type instead.
pub fn ws_message_feature(msg_type: &str) -> Option<Feature> {
    // Game world.
    if msg_type.starts_with("game_") {
        return Some(Feature::Game);
    }
    if msg_type.starts_with("task_") {
        return Some(Feature::Tasks);
    }
    // The OTHER way a stranger parks data on this owner's disk: `sync_save`
    // accepts up to 512 KB of arbitrary user data per key over the socket. An
    // owner who switched off relay-backup and only got `/api/vault/sync` gated
    // would still be hosting everybody's blobs through this door.
    //
    // NOT to be confused with `backup_run` / `backup_list_request`, which are the
    // ADMIN's own database backups — those stay available (they are the owner
    // acting on their own box, not a stranger spending their disk).
    if msg_type == "sync_save" || msg_type == "sync_load" {
        return Some(Feature::VaultBackup);
    }
    // Voice signalling. `webrtc_signal` carries the peer connection offers for
    // voice calls and has no other user. `call_credentials` (2026-10-09,
    // call_credentials.rs) hands out the call forwarder, which carries voice rooms
    // and calls through this server's bandwidth: an owner who switched voice off has
    // no rooms or calls for it to carry, and does not run its UDP port at all
    // (mod.rs `run_relay`). It is not a person's own protection like the always-on
    // rows below: turning voice off removes the calls themselves, not a safeguard.
    if msg_type.starts_with("voice_") || msg_type == "webrtc_signal" || msg_type == "call_credentials" {
        return Some(Feature::Voice);
    }
    // The message plane. Listed explicitly rather than by prefix so a future
    // message type has to be classified deliberately.
    // The MARKET's order book over the socket. Missing this family meant
    // `market: false` refused the REST routes while listings were still written
    // through /ws - proven by a reviewer probe on 2026-08-12 that created a
    // listing on a server with the Market switched off.
    if msg_type.starts_with("listing_") {
        return Some(Feature::Market);
    }
    // Projects are the Project Board, same feature as tasks (/api/projects* was
    // already gated under Tasks - the WS side simply had no row).
    if msg_type.starts_with("project_") {
        return Some(Feature::Tasks);
    }
    // Live video / screen-share signalling. `live_video: false` refused
    // /api/live and /ws/live/* while this entire plane stayed open.
    if msg_type.starts_with("stream_") {
        return Some(Feature::LiveVideo);
    }
    // Group messaging is part of the message plane and PERSISTS to the owner's
    // disk (handle_group_msg -> store_group_message), so `chat: false` was
    // still accepting and storing group traffic.
    if msg_type.starts_with("group_") {
        return Some(Feature::Chat);
    }
    // Listing REVIEWS are part of the Market's order book (a review is attached
    // to a listing). The completeness gate found this one; the human review had
    // already found listing_* and still missed it, which is the argument for
    // having the gate at all.
    if msg_type.starts_with("review_") {
        return Some(Feature::Market);
    }
    // The server-to-server plane. `federation: false` skipped outbound dialling
    // and refused /api/federation/*, but every INBOUND federation frame was
    // still processed - so an owner who declined to federate still accepted
    // peers' chat, profile gossip and signed objects onto their disk.
    if msg_type.starts_with("federation_")
        || msg_type == "federated_chat"
        || msg_type == "profile_gossip"
        || msg_type == "signed_object_gossip"
        // A key card passed on by another server (2026-10-23, handlers/key_cards.rs): gossip
        // between servers, so an owner who declined to federate does not take it in.
        || msg_type == "key_card_gossip"
    {
        return Some(Feature::Federation);
    }
    // The notification switches belong to the chat (2026-10-31): they decide which DMs and
    // mentions notify on every one of the person's devices, the desktop's own notices included,
    // not only this server's Web Push. Under Push, a server with Push off never answered them, and
    // the apps, which notify nothing until they know the switches, never notified there at all.
    // Whether this server SENDS a Web Push is still the Push feature's (/api/push*).
    if msg_type.ends_with("notification_prefs") || msg_type == "notification_prefs_data" {
        return Some(Feature::Chat);
    }
    // The member directory rides the message plane: friend codes, threads,
    // member lists, profiles and link previews are all chat surfaces, and
    // several persist to the owner's disk. (follow/unfollow types died
    // 2026-08-24 with the follows table — the social graph is client-side.)
    if msg_type.starts_with("friend_code_")
        || msg_type.starts_with("thread_")
        || msg_type.starts_with("member_")
        || msg_type.starts_with("profile_")
        || msg_type == "link_previews"
        || msg_type == "search_results"
    {
        return Some(Feature::Chat);
    }
    match msg_type {
        "chat" | "edit" | "delete" | "delete_by_id" | "reaction" | "typing" | "search"
        | "pin_request" | "dm_put" | "dm_fetch" | "dm_purge"
        // Server→client DM frames (classified so the shared enum's rename
        // strings don't fail open; a client echoing one at the relay is
        // simply gated like any chat message).
        | "dm_new" | "dm_batch" | "dm_purged" | "dm_put_ok" | "dm_put_refused"
        // Server→client chat-line frames (2026-10-24): a refused line named to its sender, and
        // the sender's own line limit (handlers/chat_gate.rs, handlers/broadcast.rs).
        | "chat_refused" | "my_limits" => {
            Some(Feature::Chat)
        }
        _ => None,
    }
}

/// The notice a person gets when a message of theirs is refused because the owner switched
/// `feature` off. A device-to-device file's credentials (`call_credentials` with `file`) are
/// refused with voice, because the call relay that carries calls carries those files too, and
/// "voice disabled" alone puzzles someone sending a file (2026-10-12).
pub fn gate_notice(feature: Feature, msg_type: &str, raw: &serde_json::Value) -> String {
    if msg_type == "call_credentials" && raw.get("file").is_some() {
        return crate::relay::call_credentials::FILES_NEED_VOICE.to_string();
    }
    format!("This server has '{}' disabled ({}). The server owner chose not to host it.", feature.key(), feature.summary())
}

/// Inbound WS message types that are deliberately NEVER gated, with the reason.
///
/// THIS IS THE OTHER HALF OF THE GATE. `ws_message_feature` returning `None`
/// means "always on", so an unclassified type FAILS OPEN - which is exactly how
/// market, tasks, chat and live_video shipped half-enforced and were caught by a
/// reviewer probe rather than by a test (2026-08-12). Every inbound type must
/// now be either classified above or named here, and the completeness test
/// fails the build if a new one appears in neither.
///
/// What belongs here:
///   - the handshake, which must work before anything can be refused;
///   - the OWNER administering their own box (switching off a feature does not
///     switch off your own controls);
///   - server -> client notifications, which are outbound and cannot be
///     meaningfully refused at ingest.
pub const WS_ALWAYS_ON: &[&str] = &[
    // Handshake and transport floor.
    "identify", "identify_challenge", "identify_response", "system", "private",
    "name_taken", "name_held", "retry_later", "peer_list",
    "set_status", "online", "unreachable",
    // The relay's word to a socket that fell behind and skipped frames (BUG-466, relay.rs
    // post.rs): transport, whatever the owner offers. One a client sends is ignored.
    "resync",
    // Who is here (handlers/member_list.rs), asked for a part at a time: the list was sent whole at sign-in
    // whatever the owner offers, and a page with none of the features still needs to know who somebody is.
    "members_list", "members_page", "members_watch", "members", "members_named", "member_key",
    // The owner administering their own server.
    "backup_run", "backup_list", "backup_list_request",
    "server_settings_request", "server_settings_state", "server_settings_update",
    "role_list", "role_upsert", "role_delete", "set_user_role",
    "banned_list", "banned_list_request", "muted_list", "muted_list_request",
    "unban", "unmute", "admin", "mod", "muted", "verified", "donor",
    "service_control", "service_state",
    // A user managing their OWN devices and keys. Account security must keep
    // working no matter which features the owner offers - locking someone out
    // of revoking a lost device would be a worse failure than any feature.
    "device_list", "device_list_request", "device_label", "device_revoke",
    "mod_action",
    // A user controlling their OWN privacy (presence hiding, 2026-08-23).
    // Like account security, privacy controls must never be switch-off-able
    // by a feature toggle - hiding yourself has to work on every server.
    "privacy_update",
    // The name a person goes by, and changing it (2026-12-21, handlers/names.rs): their own to choose.
    "name_change", "my_name",
    // Taking back a friendship pass you gave (2026-10-09, handlers/friend_passes.rs), and the
    // server's answer that it is done. Withdrawing consent must work whatever the owner offers,
    // for the same reason as privacy and account security above.
    "cert_revoke", "cert_revoked",
    // The organisation door's rows (2026-12-09, handlers/door.rs): reading your own, turning a
    // door back on, and the answers. Turning consent off and on again is the same protection.
    "cert_list", "cert_rows", "cert_restore", "cert_restored", "cert_refused",
    // Choosing who can reach you, and the server's answers (2026-10-09, handlers/reach.rs): the
    // settings and the refusal a sender is given. Changing who can reach you must work whatever
    // the owner offers, for the same reason: it is a person's own protection.
    "reach_set", "reach_settings", "reach_refused",
    // The person's own sealed block list, for all their devices (2026-12-24, handlers/block_lists.rs).
    "block_list", "block_list_put",
    // Reporting someone, and the admins and moderators reviewing reports (2026-10-09,
    // handlers/reports.rs). Reporting is a person's own protection, like the two above, and harm
    // can come through any part of a server (a game, a voice room), so it must not go
    // away with chat; reviewing reports is the owner administering their own server.
    "report_v2", "report_received", "reports_list", "reports", "report_decide",
    // Hide and keep (2026-11-20, handlers/held.rs): the owner keeping what was reported for the
    // hotline is administering their own server, like reviewing reports.
    "held_list", "held_items", "held_act",
    // The server's owner (2026-11-20, handlers/owner.rs): the claim with the code from the server
    // machine, the owner's handover and successor, and the server's answers. Claiming your own
    // server and handing it on are the owner administering their own server.
    "owner_claim", "owner_change_begin", "owner_change_finish", "owner_change_cancel",
    "owner_state", "owner_reply", "owner_change_ready",
    // An owner change's second phase (the owner review's finding 5, handlers/owner_accept.rs): the
    // relay asks each recipient to check their own place in each copy's new lock, and their acceptance or decline. A
    // change waits on these and rolls back without them, so no choice of features may take them away.
    "owner_change_check", "owner_change_accept", "owner_change_decline",
    // A user's data sovereignty (2026-08-23): exporting and erasing your
    // own data must work regardless of which features the owner offers.
    // (account_export/account_export_data moved to POST /api/account/export on
    // 2026-09-06; that route is deliberately absent from ROUTE_FEATURES, so it
    // cannot be switched off either.) `account_erased` is the server's word to
    // the erasing client that it is done (BUG-135).
    "account_delete", "account_erased",
    // An admin erasing another person's data (2026-10-10, handlers/account_erase.rs), and the
    // receipt the admin is sent. A server can be expected to delete a child's information when
    // it learns of them (blocking-and-safe-mode.md 10i), so no feature switch may take it away.
    "admin_erase", "admin_erase_done",
    // Asking for people's key cards, and the server's answer (2026-10-23, handlers/key_cards.rs).
    // Every private thing a person sends (a message, a recovery share, a group key, a file pass)
    // is sealed only to a key that checks out against its card, so checking a key is a person's
    // own protection, like the ones above, and must work whatever the owner offers. A card is
    // public and signed: handing one out discloses nothing a person has not published.
    "key_card_request", "key_cards",
    // Outbound notifications (server -> client echoes of state changes).
    "message_deleted", "messages_expired", "room_more", "pin_added", "pin_removed", "pins_sync", "reactions_sync",
    "channel_list", "channel_update", "profile_data", "announcements",
];

#[cfg(test)]
mod tests {
    use super::*;
    use humanity_ship::home_cells::plain_address;

    mod visitors;

    #[test]
    fn a_feature_the_settings_do_not_name_is_on_but_for_payments() {
        // No config file at all.
        let none = Features::from_config(&serde_json::json!({}));
        for f in Feature::ALL {
            assert_eq!(none.enabled(f), f != Feature::WalletPayments, "{} with no features block", f.key());
        }
        // A config that predates this block entirely (the shape shipped before).
        let legacy = serde_json::json!({
            "server_name": "United Humanity",
            "max_connections": 500,
            "funding": { "enabled": true }
        });
        let legacy = Features::from_config(&legacy);
        for f in Feature::ALL {
            assert_eq!(legacy.enabled(f), f != Feature::WalletPayments, "{} for a pre-manifest config", f.key());
        }
        // A partial block: unmentioned features stay ON.
        let partial = Features::from_config(&serde_json::json!({
            "features": { "game": false }
        }));
        assert!(!partial.enabled(Feature::Game));
        assert!(partial.enabled(Feature::Chat));
        assert!(partial.enabled(Feature::Market));
        assert!(partial.enabled(Feature::VaultBackup));
    }

    #[test]
    fn a_typo_or_junk_value_leaves_the_feature_on() {
        let f = Features::from_config(&serde_json::json!({
            "features": { "marklet": false, "vault_backup": "no", "chat": 0 }
        }));
        assert!(f.enabled(Feature::Market), "an unknown key must not disable anything");
        assert!(f.enabled(Feature::VaultBackup), "a non-boolean must not disable");
        assert!(f.enabled(Feature::Chat), "a non-boolean must not disable");
    }

    #[test]
    fn the_shipped_server_config_parses_and_covers_every_feature() {
        // Guards the manifest file itself: every switch this code enforces has a
        // row in data/server-config.json, so an owner reading the file sees the
        // complete set rather than having to know the enum.
        let raw = std::fs::read_to_string(concat!(
            env!("HUMANITY_REPO_ROOT"),
            "/data/server-config.json"
        ))
        .expect("data/server-config.json must exist");
        let cfg: Value = serde_json::from_str(&raw).expect("server-config.json must be valid JSON");
        let block = cfg
            .get("features")
            .and_then(|v| v.as_object())
            .expect("server-config.json must carry a features block");
        for f in Feature::ALL {
            assert!(
                block.contains_key(f.key()),
                "data/server-config.json is missing the '{}' switch",
                f.key()
            );
        }
        let parsed = Features::from_config(&cfg);
        for f in Feature::ALL {
            assert_eq!(parsed.enabled(f), f.on_unless_said(), "the shipped config ships each feature's default: {}", f.key());
        }
    }

    #[test]
    fn routes_map_to_the_feature_that_owns_them() {
        assert_eq!(route_feature("/api/vault/sync"), Some(Feature::VaultBackup));
        assert_eq!(route_feature("/api/listings"), Some(Feature::Market));
        assert_eq!(route_feature("/api/listings/42/reviews"), Some(Feature::Market));
        assert_eq!(route_feature("/api/sellers/abc/rating"), Some(Feature::Market));
        assert_eq!(route_feature("/api/messages"), Some(Feature::Chat));
        // The front door (2026-11-02). Seen red 2026-11-02 with its three rows taken out of
        // ROUTE_FEATURES: "left: None / right: Some(Chat)".
        assert_eq!(route_feature("/api/front-door"), Some(Feature::Chat));
        assert_eq!(route_feature("/api/releases"), Some(Feature::Chat));
        assert_eq!(route_feature("/api/release-signature"), Some(Feature::Chat));
        assert_eq!(route_feature("/api/tasks/7/comments"), Some(Feature::Tasks));
        assert_eq!(route_feature("/api/projects"), Some(Feature::Tasks));
        assert_eq!(route_feature("/api/ship/homes"), Some(Feature::Game));
        assert_eq!(route_feature("/api/upload"), Some(Feature::Uploads));
        assert_eq!(route_feature("/api/uploads/delete"), Some(Feature::Uploads));
        // The Media page (2026-10-11). Seen red 2026-10-11 with its row taken out of
        // ROUTE_FEATURES: "assertion `left == right` failed / left: None / right: Some(Uploads)".
        assert_eq!(route_feature("/api/files"), Some(Feature::Uploads));
        assert_eq!(route_feature("/api/files/suggestions/decide"), Some(Feature::Uploads));
        // An item's own page (Media round 5). Seen red 2026-10-12 with its row taken out:
        // "assertion `left == right` failed / left: None / right: Some(Uploads)".
        assert_eq!(route_feature("/files/12"), Some(Feature::Uploads));
        assert_eq!(route_feature("/filesystem"), None, "a path-segment match, never a bare prefix");
        assert_eq!(route_feature("/api/assets/xyz"), Some(Feature::Uploads));
        assert_eq!(route_feature("/uploads/pic.png"), Some(Feature::Uploads));
        assert_eq!(route_feature("/api/turn-credentials"), Some(Feature::Voice));
        assert_eq!(route_feature("/ws/live/pub"), Some(Feature::LiveVideo));
        assert_eq!(route_feature("/api/live"), Some(Feature::LiveVideo));
        assert_eq!(route_feature("/api/federation/servers"), Some(Feature::Federation));
        assert_eq!(route_feature("/api/push/subscribe"), Some(Feature::Push));
        assert_eq!(route_feature("/api/vapid-public-key"), Some(Feature::Push));
        assert_eq!(route_feature("/api/v2/solana/read"), Some(Feature::Wallet));
        assert_eq!(route_feature("/api/v2/solana/pay"), Some(Feature::WalletPayments));
    }

    #[test]
    fn the_always_on_floor_is_never_gated() {
        for path in [
            "/health",
            "/ws",
            "/api/stats",
            "/api/peers",
            "/api/members",
            "/api/members/count",
            "/api/names/Ada",
            "/api/server-info",
            "/api/profile/deadbeef",
            "/api/key-card/deadbeef",
            "/api/civilization",
            "/api/admin/stats",
            "/",
            "/index.html",
        ] {
            assert_eq!(route_feature(path), None, "{path} must always be served");
        }
    }

    #[test]
    fn prefixes_do_not_bleed_into_neighbouring_paths() {
        // The bug this guards: `/api/live` claiming `/api/listings`, or
        // `/api/upload` claiming `/api/uploadsomething`.
        assert_eq!(route_feature("/api/listings"), Some(Feature::Market));
        assert_eq!(route_feature("/api/livestock"), None);
        assert_eq!(route_feature("/api/uploader"), None);
        assert_eq!(route_feature("/api/searching"), None);
        assert_eq!(route_feature("/uploadsomething"), None);
    }

    #[test]
    fn ws_message_types_map_to_the_feature_that_owns_them() {
        assert_eq!(ws_message_feature("game_join"), Some(Feature::Game));
        assert_eq!(ws_message_feature("game_position_update"), Some(Feature::Game));
        assert_eq!(ws_message_feature("task_create"), Some(Feature::Tasks));
        assert_eq!(ws_message_feature("voice_call"), Some(Feature::Voice));
        assert_eq!(ws_message_feature("webrtc_signal"), Some(Feature::Voice));
        assert_eq!(ws_message_feature("call_credentials"), Some(Feature::Voice), "the call forwarder is voice");
        assert_eq!(ws_message_feature("chat"), Some(Feature::Chat));
        assert_eq!(ws_message_feature("dm_put"), Some(Feature::Chat));
        assert_eq!(ws_message_feature("dm_fetch"), Some(Feature::Chat));
        assert_eq!(ws_message_feature("dm_purge"), Some(Feature::Chat));
        // The notification switches decide which DMs and mentions notify on EVERY device (the
        // desktop's own notices since 2026-10-30), not only Web Push: a server with Push off still
        // answers them, or the desktop app never notifies there at all (the seams pass).
        assert_eq!(ws_message_feature("get_notification_prefs"), Some(Feature::Chat));
        assert_eq!(ws_message_feature("update_notification_prefs"), Some(Feature::Chat));
        assert_eq!(ws_message_feature("notification_prefs_data"), Some(Feature::Chat));
        // The second door onto the owner's disk, closed by the same switch.
        assert_eq!(ws_message_feature("sync_save"), Some(Feature::VaultBackup));
        assert_eq!(ws_message_feature("sync_load"), Some(Feature::VaultBackup));
        // ...but the admin's own DB backups are not a stranger's storage claim.
        assert_eq!(ws_message_feature("backup_run"), None);
        assert_eq!(ws_message_feature("backup_list_request"), None);
        // Identity + moderation must survive on a server with everything off,
        // or an owner could lock themselves out of their own box.
        assert_eq!(ws_message_feature("identify"), None);
        assert_eq!(ws_message_feature("identify_response"), None);
        assert_eq!(ws_message_feature("set_user_role"), None);
        assert_eq!(ws_message_feature("server_settings_request"), None);
        assert_eq!(ws_message_feature("unban"), None);
    }

    #[test]
    fn advertised_json_lists_every_feature_with_its_state() {
        let mut f = Features::default();
        f.set(Feature::VaultBackup, false);
        f.set(Feature::Game, false);
        let json = f.as_json();
        let obj = json.as_object().unwrap();
        assert_eq!(obj.len(), Feature::ALL.len());
        assert_eq!(obj["vault_backup"], serde_json::json!(false));
        assert_eq!(obj["game"], serde_json::json!(false));
        assert_eq!(obj["chat"], serde_json::json!(true));
        let disabled: Vec<&str> = f.disabled().into_iter().map(|f| f.key()).collect();
        assert_eq!(disabled, vec!["game", "vault_backup", "wallet_payments"]);
    }

    /// END TO END over a real socket: build the REAL router the relay serves,
    /// switch off `vault_backup`, and prove the endpoint itself refuses.
    ///
    /// This is deliberately not a unit test of `route_feature` — that function
    /// can be perfect while nobody ever calls it. Deleting the `feature_gate`
    /// layer in `src/relay/mod.rs` leaves every unit test above green and turns
    /// THIS one red, which is the only reason it is worth its runtime.
    #[tokio::test]
    async fn a_disabled_feature_refuses_at_the_api_and_an_enabled_one_still_serves() {
        use crate::relay::relay::RelayState;
        use std::sync::Arc;

        let db = crate::relay::storage::Storage::open_temp("featgate");
        // The default channels as a server makes them (#global open to Anyone), so step 3's unsigned
        // read is answered: a channel this server does not have reads at Members (chat_access.rs) and
        // refuses with 401.
        crate::relay::default_channels::make_missing(&db, true);

        let mut state = RelayState::new(db);
        // The owner said: chat yes, backups no.
        state.features = Features::default();
        state.features.set(Feature::VaultBackup, false);
        let state = Arc::new(state);

        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });

        let client = humanity_protocol::http_client::client();
        let base = format!("http://127.0.0.1:{port}");

        // 1. The disabled feature REFUSES, with a body that says why (the read, a signed POST since
        //    BUG-518).
        let res = client
            .post(format!("{base}/api/vault/sync"))
            .json(&serde_json::json!({ "key": "deadbeef", "timestamp": 0, "sig": "" }))
            .send()
            .await
            .expect("request reaches the relay");
        assert_eq!(
            res.status().as_u16(),
            403,
            "a disabled feature must refuse at the API, not merely be hidden by a client"
        );
        let body: Value = res.json().await.expect("refusal carries a JSON body");
        assert_eq!(body["error"], "feature_disabled");
        assert_eq!(body["feature"], "vault_backup");
        assert!(
            body["message"].as_str().unwrap_or("").contains("backup"),
            "the refusal must explain itself: {body}"
        );

        // 2. A WRITE to the disabled feature is refused too — this is the one
        //    that actually protects the owner's disk. It must never reach the
        //    handler's own auth path (which would answer 400/401 instead).
        let res = client
            .put(format!("{base}/api/vault/sync"))
            .json(&serde_json::json!({ "public_key": "deadbeef", "blob": "x" }))
            .send()
            .await
            .expect("request reaches the relay");
        assert_eq!(res.status().as_u16(), 403, "a disabled feature must refuse writes");

        // 3. An ENABLED feature is untouched: /api/messages answers normally.
        let res = client
            .get(format!("{base}/api/messages?channel=global&limit=1"))
            .send()
            .await
            .expect("request reaches the relay");
        assert_eq!(
            res.status().as_u16(),
            200,
            "an enabled feature must keep working while another is off"
        );

        // 4. And the always-on floor still answers.
        let res = client.get(format!("{base}/health")).send().await.unwrap();
        assert_eq!(res.status().as_u16(), 200, "/health is never gated");

        // 5. The manifest is advertised so clients can hide what they cannot use.
        let info: Value = client
            .get(format!("{base}/api/server-info"))
            .send()
            .await
            .unwrap()
            .json()
            .await
            .expect("server-info is JSON");
        assert_eq!(info["features"]["vault_backup"], serde_json::json!(false));
        assert_eq!(info["features"]["chat"], serde_json::json!(true));
        // The pre-existing fields must survive — clients already read these.
        assert!(info.get("name").is_some(), "server-info kept its existing fields");
        assert!(info.get("version").is_some());
    }

    /// Spin the REAL relay (real router, real `/ws` handler) on an ephemeral
    /// port with a given manifest. Returns the state (so a test can inspect the
    /// database afterwards) and the port. The database is a temp file its storage
    /// deletes when the relay's last task lets go of it (BUG-159).
    async fn spawn_relay(
        tag: &str,
        features: Features,
    ) -> (std::sync::Arc<crate::relay::relay::RelayState>, u16) {
        use crate::relay::relay::RelayState;
        use std::sync::Arc;

        let db = crate::relay::storage::Storage::open_temp(&format!("featws_{tag}"));
        let mut state = RelayState::new(db);
        state.features = features;
        let state = Arc::new(state);

        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        crate::relay::crowd::start(state.clone());
        tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });
        (state, port)
    }

    /// Connect to `/ws`, complete the two-phase Dilithium identify handshake,
    /// then send one raw message and return the first reply that mentions
    /// `needle`. The relay floods a freshly-bound socket with peer/channel/
    /// history frames, so we read past those rather than assuming a position.
    async fn identify_then_send(
        port: u16,
        seed: [u8; 32],
        name: &str,
        payload: serde_json::Value,
        needles: &[&str],
    ) -> Option<String> {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message as WsMsg;

        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        let pubkey = hex::encode(dil.public_key());

        let (mut sock, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws"))
            .await
            .expect("client connects to /ws");

        sock.send(WsMsg::Text(
            serde_json::json!({ "type": "identify", "public_key": pubkey, "display_name": name })
                .to_string()
                .into(),
        ))
        .await
        .unwrap();

        // Phase 2: sign the server's nonce challenge.
        let challenge = sock.next().await.unwrap().unwrap().into_text().unwrap();
        let challenge: Value = serde_json::from_str(&challenge).unwrap();
        assert_eq!(challenge["type"], "identify_challenge", "expected a challenge: {challenge}");
        let nonce = challenge["nonce"].as_str().unwrap();
        sock.send(WsMsg::Text(
            crate::relay::audience::test_identify_response(&dil, &format!("127.0.0.1:{port}"), &nonce, &pubkey)
                .to_string()
                .into(),
        ))
        .await
        .unwrap();

        sock.send(WsMsg::Text(payload.to_string().into())).await.unwrap();

        // Read past the post-bind flood looking for the reply we care about.
        // Bounded by a timeout so a missing reply fails the test instead of
        // hanging it.
        let deadline = tokio::time::Duration::from_secs(10);
        tokio::time::timeout(deadline, async {
            while let Some(Ok(msg)) = sock.next().await {
                if let Ok(text) = msg.into_text() {
                    if needles.iter().any(|n| text.contains(n)) {
                        return Some(text.to_string());
                    }
                }
            }
            None
        })
        .await
        .unwrap_or(None)
    }

    /// Connect to `/ws` and complete the Dilithium identify handshake; returns
    /// the open socket and the identity's key. Waits until the relay lists the
    /// key as signed in, so the caller starts from a bound socket.
    async fn bind_socket(
        state: &std::sync::Arc<crate::relay::relay::RelayState>,
        port: u16,
        seed: [u8; 32],
        name: Option<&str>,
        expect_live: usize,
    ) -> (
        tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>,
        String,
    ) {
        bind_socket_from(state, port, seed, name, expect_live, None).await
    }

    /// `bind_socket` from a connection of its own: `forwarded_for` is the address
    /// the socket says it comes from, in the X-Forwarded-For header nginx writes in
    /// front of a live relay (src/relay/mod.rs `ws_handler`). A test that signs up
    /// more than five NEW identities needs it: the relay lets one address sign up
    /// five new accounts an hour without a puzzle (handlers/sign_ups.rs), and a
    /// socket with no header shares the one "unknown" address with every other.
    /// Twelve households joining are twelve connections.
    async fn bind_socket_from(
        state: &std::sync::Arc<crate::relay::relay::RelayState>,
        port: u16,
        seed: [u8; 32],
        name: Option<&str>,
        expect_live: usize,
        forwarded_for: Option<&str>,
    ) -> (TestSocket, String) {
        bind_socket_saying(state, port, seed, name, expect_live, forwarded_for, Value::Null).await
    }

    /// `bind_socket_from` with the fields of `says` added to its identify.
    async fn bind_socket_saying(
        state: &std::sync::Arc<crate::relay::relay::RelayState>,
        port: u16,
        seed: [u8; 32],
        name: Option<&str>,
        expect_live: usize,
        forwarded_for: Option<&str>,
        says: Value,
    ) -> (TestSocket, String) {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::client::IntoClientRequest;
        use tokio_tungstenite::tungstenite::Message as WsMsg;

        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed);
        let pubkey = hex::encode(dil.public_key());
        let mut request = format!("ws://127.0.0.1:{port}/ws").into_client_request().expect("a websocket request");
        // The address this app signs for: the loopback one, or, for a client standing in behind a
        // proxy (its address forwarded), the test relay's public name, as a proxied client opens
        // the server's public name (a loopback name from a public address is refused, audience.rs).
        let mut opened = format!("127.0.0.1:{port}");
        if let Some(ip) = forwarded_for {
            request.headers_mut().insert("x-forwarded-for", ip.parse().expect("an address header"));
            opened = crate::relay::audience::TEST_AUDIENCE.to_string();
            request.headers_mut().insert("host", opened.parse().expect("a host header"));
        }
        let (mut sock, _) = tokio_tungstenite::connect_async(request)
            .await
            .expect("client connects to /ws");
        let mut identify = serde_json::json!({ "type": "identify", "public_key": pubkey, "display_name": name });
        for (k, v) in says.as_object().into_iter().flatten() {
            identify[k] = v.clone();
        }
        sock.send(WsMsg::Text(identify.to_string().into())).await.unwrap();
        let challenge: Value = serde_json::from_str(&sock.next().await.unwrap().unwrap().into_text().unwrap()).unwrap();
        let nonce = challenge["nonce"].as_str().expect("an identify challenge").to_string();
        sock.send(WsMsg::Text(crate::relay::audience::test_identify_response(&dil, &opened, &nonce, &pubkey).to_string().into()))
            .await
            .unwrap();
        let ok = wait_until(|| async { live_count(state, &pubkey).await == expect_live }).await;
        assert!(ok, "the socket never signed in ({expect_live} live expected)");
        (sock, pubkey)
    }

    async fn live_count(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str) -> usize {
        state.live_conns.read().await.sockets.get(key).map_or(0, |s| s.len())
    }

    /// Poll for up to 5 s (the relay tears a socket down on its own task).
    async fn wait_until<F, Fut>(mut f: F) -> bool
    where
        F: FnMut() -> Fut,
        Fut: std::future::Future<Output = bool>,
    {
        for _ in 0..100 {
            if f().await {
                return true;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        false
    }

    /// ONE PERSON, TWO SOCKETS (2026-10-02). Chat and the Tasks board, or the
    /// desktop app and a web tab, sign in with the same identity. Closing the
    /// NEWER one (which owns the registration) must leave the person signed in,
    /// with the registration handed to the socket still open; only closing the
    /// last socket takes them off. Red check, run: without the live set the
    /// newer socket's close removed the registration while the older one stayed
    /// open.
    #[tokio::test]
    async fn closing_one_of_two_sockets_keeps_the_person_signed_in() {
        let (state, port) = spawn_relay("two_sockets", Features::default()).await;
        let seed = [42u8; 32];
        let (mut first, key) = bind_socket(&state, port, seed, Some("TwoTabs"), 1).await;
        let (mut second, _) = bind_socket(&state, port, seed, Some("TwoTabs"), 2).await;

        second.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "the closed socket left the live set");
        {
            let peers = state.peers.read().await;
            let live = state.live_conns.read().await;
            let p = peers.get(&key).expect("still signed in while one socket is open");
            assert!(live.sockets[&key].contains(&p.conn_id), "the registration belongs to the socket still open");
        }

        first.close(None).await.ok();
        assert!(
            wait_until(|| async { !state.peers.read().await.contains_key(&key) }).await,
            "closing the last socket signs the person out"
        );
        assert_eq!(live_count(&state, &key).await, 0);
    }

    /// C (2026-10-11). EACH SOCKET'S UPLOAD TOKEN ENDS WITH THAT SOCKET: one person signs in twice
    /// (the chat and a standalone page such as Media); the registration shows the newest socket's
    /// token. Closing the OLDER socket ends its own token while the newer one stays good; closing
    /// the newer then ends that one; no token of theirs is left.
    ///
    /// Seen red 2026-10-11 with the teardown's `forget_upload_token` call taken out (as merged:
    /// only the registration's token went, and only with the last socket): "the closed socket's
    /// token stops working".
    #[tokio::test]
    async fn each_sockets_upload_token_ends_with_that_socket() {
        let (state, port) = spawn_relay("upload_tokens_end", Features::default()).await;
        let seed = [53u8; 32];
        let tokens_of = |key: String| {
            let state = state.clone();
            async move {
                let tokens = state.upload_tokens.read().await;
                let mut mine: Vec<String> = tokens.iter().filter(|(_, k)| **k == key).map(|(t, _)| t.clone()).collect();
                mine.sort();
                mine
            }
        };
        let (mut older, key) = bind_socket(&state, port, seed, Some("TwoPages"), 1).await;
        let older_token = state.peers.read().await[&key].upload_token.clone().expect("a token");
        let (mut newer, _) = bind_socket(&state, port, seed, Some("TwoPages"), 2).await;
        let newer_token = state.peers.read().await[&key].upload_token.clone().expect("a token");
        assert_ne!(older_token, newer_token, "each socket has its own");
        assert_eq!(tokens_of(key.clone()).await.len(), 2, "both are good while both are open");

        older.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await);
        let gone = wait_until(|| async { !state.upload_tokens.read().await.contains_key(&older_token) }).await;
        assert!(gone, "the closed socket's token stops working");
        assert!(state.upload_tokens.read().await.contains_key(&newer_token), "the open socket's token stays good");
        assert_eq!(state.peers.read().await[&key].upload_token.as_deref(), Some(newer_token.as_str()), "the registration shows the newest");

        newer.close(None).await.ok();
        assert!(wait_until(|| async { !state.peers.read().await.contains_key(&key) }).await);
        assert!(tokens_of(key.clone()).await.is_empty(), "no token of theirs is left");
    }

    /// A SERVER NOBODY OWNS YET TELLS THE APPS, AND WRITES NOTHING IN THE CHAT (BUG-771, 2026-12-25).
    /// Signing in brings `owner_state`, which is what makes the apps offer Claim ownership, and no line of
    /// words: everybody who signed in read how to claim the server, in the channel they had open, at each
    /// connect. /api/server-info says the same, for the website's Server settings page.
    ///
    /// Seen red 2026-12-25 with the line still sent: "nothing about it in the chat: [This server has no
    /// owner yet. If it is YOUR server, read the claim code ...]".
    #[tokio::test]
    async fn a_server_nobody_owns_yet_tells_the_apps_and_writes_nothing_in_the_chat() {
        use futures::StreamExt;
        let (state, port) = spawn_relay("unclaimed", Features::default()).await;
        let mut open = Vec::new(); // each stays signed in, so the next is one more
        for (live, has_owner) in [(1, false), (2, true)] {
            *state.claim_code.write().await = (!has_owner).then(|| "claim-test".to_string());
            let (mut sock, _) = bind_socket(&state, port, [54u8; 32], Some("Unclaimed"), live).await;
            let (mut told, mut lines) = (None, Vec::new());
            // The channel list comes after everything a sign-in is told about the server.
            loop {
                let next = tokio::time::timeout(std::time::Duration::from_secs(20), sock.next()).await;
                let msg = next.expect("the channel list comes").expect("the socket stays open").unwrap();
                let Ok(frame) = serde_json::from_str::<Value>(msg.to_text().unwrap_or("")) else { continue };
                match frame["type"].as_str() {
                    Some("owner_state") => told = frame["has_owner"].as_bool(),
                    Some("system" | "private") => lines.push(frame["message"].to_string()),
                    Some("channel_list") => break,
                    _ => {}
                }
            }
            assert_eq!(told, Some(has_owner), "the app is told whether there is an owner");
            assert!(!lines.iter().any(|l| l.contains("owner")), "nothing about it in the chat: {lines:?}");
            let info = humanity_protocol::http_client::client().get(format!("http://127.0.0.1:{port}/api/server-info")).send().await.unwrap();
            assert_eq!(info.json::<Value>().await.unwrap()["has_owner"], has_owner, "and so is a page that asks");
            open.push(sock);
        }
    }

    type TestSocket =
        tokio_tungstenite::WebSocketStream<tokio_tungstenite::MaybeTlsStream<tokio::net::TcpStream>>;

    /// A QUICK RECONNECT STAYS ON THE LIST (BUG-765, 2026-12-25). A page is loaded again: its old socket
    /// closes, and the new one signs in while the old one's teardown is under way. The new one stays on
    /// the list of who is here.
    ///
    /// The test holds that moment open: `peers` until the old socket has left the live set, then every
    /// connection the database is read through, where the teardown reads the person's role, while it
    /// puts the new socket on the list as a sign-in does.
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn a_person_who_is_back_before_the_old_sockets_teardown_ends_stays_on_the_list() {
        use futures::StreamExt;
        const NEWER: u64 = 9_000_000;
        let (state, port) = spawn_relay("quick_reconnect", Features::default()).await;
        let (mut old, key) = bind_socket(&state, port, [58u8; 32], Some("Reloads"), 1).await;
        // Its sign-in is over once nothing more is said to it.
        while tokio::time::timeout(std::time::Duration::from_millis(300), old.next()).await.is_ok_and(|m| m.is_some()) {}

        let list = state.peers.write().await;
        drop(old);
        assert!(wait_until(|| async { !state.live_conns.read().await.sockets.contains_key(&key) }).await, "test setup: the old socket left");
        let reads: Vec<_> = (0..state.db.read_pool.max_size()).map(|_| state.db.read_pool.get().expect("a connection to read through")).collect();
        drop(list);
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        let back = crate::relay::relay::Peer { public_key_hex: key.clone(), display_name: Some("Reloads".into()), upload_token: None, conn_id: NEWER };
        state.peers.write().await.insert(key.clone(), back);
        drop(reads);
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        let on_the_list = state.peers.read().await.get(&key).map(|p| p.conn_id);
        assert_eq!(on_the_list, Some(NEWER), "back, and taken off the list by the old socket's teardown");
    }

    /// The id of the identity's one live socket (call it while only one is open).
    async fn only_conn(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str) -> u64 {
        let live = state.live_conns.read().await;
        let set = &live.sockets[key];
        assert_eq!(set.len(), 1, "expected exactly one live socket");
        *set.iter().next().unwrap()
    }

    async fn send_json(sock: &mut TestSocket, v: Value) {
        use futures::SinkExt;
        sock.send(tokio_tungstenite::tungstenite::Message::Text(v.to_string().into())).await.unwrap();
    }

    /// Send `game_join` the way the desktop client does (`src/lib.rs`) and wait
    /// until the player is in the world with the seat on `conn`.
    async fn join_game(state: &std::sync::Arc<crate::relay::relay::RelayState>, sock: &mut TestSocket, key: &str, conn: u64) {
        send_json(sock, serde_json::json!({ "type": "game_join", "player_name": "Seated", "character_mode": "local" })).await;
        let seated = wait_until(|| async {
            state.game_world.read().await.find_player_entity(key).is_some()
                && state.live_conns.read().await.game_seat.get(key) == Some(&conn)
        })
        .await;
        assert!(seated, "the join never put the player in the world on that socket");
    }

    /// The game departure has started: link-dead under the reconnect grace,
    /// or already despawned when this machine's server config turns it off.
    async fn game_departed(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str) -> bool {
        state.link_dead.read().await.contains_key(key)
            || state.game_world.read().await.find_player_entity(key).is_none()
    }

    /// QUITTING THE GAME WITH A WEB TAB OPEN (2026-10-02). Socket A is the
    /// desktop game (it joined the shared world), socket B a web tab for the
    /// same person. Closing A must start the game departure even though B
    /// stays open; before the seat existed the departure waited for the LAST
    /// socket, so the avatar stood in the world for as long as the tab lived.
    /// Seen red 2026-10-02 by deleting the `depart_owned_seats` call from the
    /// teardown in relay.rs: "closing the game socket starts the game
    /// departure" failed after the 5 s wait.
    #[tokio::test]
    async fn closing_the_game_socket_departs_the_game_while_a_tab_stays_open() {
        let (state, port) = spawn_relay("game_seat_close", Features::default()).await;
        let seed = [43u8; 32];
        let (mut game, key) = bind_socket(&state, port, seed, Some("GameAndTab"), 1).await;
        let game_conn = only_conn(&state, &key).await;
        let (mut tab, _) = bind_socket(&state, port, seed, Some("GameAndTab"), 2).await;
        join_game(&state, &mut game, &key, game_conn).await;

        game.close(None).await.ok();
        assert!(
            wait_until(|| async { game_departed(&state, &key).await }).await,
            "closing the game socket starts the game departure"
        );
        assert_eq!(live_count(&state, &key).await, 1, "the tab is still signed in");
        assert!(state.peers.read().await.contains_key(&key), "and so is the person");
        assert!(
            state.live_conns.read().await.game_seat.get(&key).is_none(),
            "the seat went with its socket"
        );

        tab.close(None).await.ok();
    }

    /// The other half: closing a tab that never joined the game leaves the
    /// game socket's place in the world alone. Seen red 2026-10-02 by making
    /// `depart_owned_seats` depart the game for ANY closing socket (the
    /// `ours` test forced true): the player went link-dead while the game
    /// socket was still open.
    #[tokio::test]
    async fn closing_a_tab_that_never_joined_leaves_the_game_seat_alone() {
        let (state, port) = spawn_relay("game_seat_keep", Features::default()).await;
        let seed = [44u8; 32];
        let (mut game, key) = bind_socket(&state, port, seed, Some("GameKeeps"), 1).await;
        let game_conn = only_conn(&state, &key).await;
        let (mut tab, _) = bind_socket(&state, port, seed, Some("GameKeeps"), 2).await;
        join_game(&state, &mut game, &key, game_conn).await;

        tab.close(None).await.ok();
        // The teardown runs the seat departures before it leaves the live set,
        // so once the count drops, whatever it was going to do is done.
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "the tab left");
        assert!(
            state.game_world.read().await.find_player_entity(&key).is_some(),
            "the player is still in the world"
        );
        assert!(!state.link_dead.read().await.contains_key(&key), "and not link-dead");
        assert_eq!(state.live_conns.read().await.game_seat.get(&key), Some(&game_conn), "the seat stays with the game");

        game.close(None).await.ok();
    }

    /// LEAVING ON PURPOSE IS NOT A DROPPED LINE (2026-10-02). The reconnect
    /// grace holds a player's figure in the world for 90 s after their socket
    /// DROPS, so someone whose internet blinked comes back to their own place.
    /// A player who sends `game_leave` chose to go: everyone should see them
    /// leave now. Until this date `handle_game_leave` ran the dropped-socket
    /// path, so a deliberate leave stood frozen in the world for the full
    /// grace (found by the scripted second player, scripts/second-player.js).
    ///
    /// The grace is pinned to 90 s here, because `RelayState::new` reads it
    /// from this machine's data/server-config.json, which may turn it off.
    ///
    /// Seen red 2026-10-02:
    ///  - `handle_game_leave` put back to calling `handle_game_disconnect` (the
    ///    old code): FAILED at "a deliberate game_leave takes the player out of
    ///    the world at once, not after the reconnect grace".
    ///  - `handle_game_disconnect` made to despawn at once whatever the grace
    ///    (the wrong fix): FAILED at "a dropped socket keeps its place in the
    ///    world for the grace".
    #[tokio::test]
    async fn a_deliberate_leave_despawns_at_once_while_a_dropped_socket_keeps_its_place() {
        use crate::relay::relay::RelayState;
        use std::sync::Arc;

        // spawn_relay, with the grace set before the state is shared.
        let db = crate::relay::storage::Storage::open_temp("featws_leave_vs_drop");
        let mut st = RelayState::new(db);
        st.features = Features::default();
        st.reconnect_grace = std::time::Duration::from_secs(90);
        let state = Arc::new(st);
        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });

        // 1. The leaver joins the world, then steps out on purpose. Its
        //    socket stays open (chat goes on), only the world membership ends.
        let (mut leaver, leaver_key) = bind_socket(&state, port, [45u8; 32], Some("Leaver"), 1).await;
        let leaver_conn = only_conn(&state, &leaver_key).await;
        join_game(&state, &mut leaver, &leaver_key, leaver_conn).await;
        send_json(&mut leaver, serde_json::json!({ "type": "game_leave" })).await;
        assert!(
            wait_until(|| async { state.game_world.read().await.find_player_entity(&leaver_key).is_none() }).await,
            "a deliberate game_leave takes the player out of the world at once, not after the reconnect grace"
        );
        assert!(!state.link_dead.read().await.contains_key(&leaver_key), "and does not hold them as link-dead");
        assert!(state.live_conns.read().await.game_seat.get(&leaver_key).is_none(), "the game seat is given up");
        assert_eq!(live_count(&state, &leaver_key).await, 1, "the leaver's socket is still open");

        // 2. The dropper joins the world, then its socket simply closes, the
        //    way a lost connection looks to the relay. No game_leave.
        let (mut dropper, dropper_key) = bind_socket(&state, port, [46u8; 32], Some("Dropper"), 1).await;
        let dropper_conn = only_conn(&state, &dropper_key).await;
        join_game(&state, &mut dropper, &dropper_key, dropper_conn).await;
        dropper.close(None).await.ok();
        // The teardown runs the seat departures before it leaves the live set,
        // so once the count drops, whatever it was going to do is done.
        assert!(
            wait_until(|| async { live_count(&state, &dropper_key).await == 0 }).await,
            "the relay noticed the dropped socket"
        );
        assert!(
            state.game_world.read().await.find_player_entity(&dropper_key).is_some(),
            "a dropped socket keeps its place in the world for the grace"
        );
        assert!(
            state.link_dead.read().await.contains_key(&dropper_key),
            "held as link-dead, so the sweep collects it if it never comes back"
        );

        leaver.close(None).await.ok();
    }

    /// THE LINE FOR THE SHARED WORLD, over the wire (2026-12-23, world_line.rs): with room for one, the second person
    /// to ask is told their place and is not in the world, while their chat goes on; the first leaves, the ticket says
    /// it is their turn, and the same `game_join` lets them in. Whoever is in the world joins again freely (a resync).
    #[tokio::test]
    async fn the_second_person_waits_until_the_first_leaves() {
        let (state, port) = spawn_relay("world_line", Features::default()).await;
        // Kept as Server Settings keeps it: the task reads the rules again every ten seconds.
        let one = [("people".to_string(), serde_json::json!(1))].into_iter().collect();
        state.line().rules = <crate::relay::world_line::Rules as crate::relay::owner_rules::OwnerRules>::change(&state.db, &one).unwrap();
        let ticking = tokio::spawn(crate::relay::world_line::run(state.clone()));

        let (mut first, first_key) = bind_socket(&state, port, [51u8; 32], Some("First"), 1).await;
        let first_conn = only_conn(&state, &first_key).await;
        join_game(&state, &mut first, &first_key, first_conn).await;
        join_game(&state, &mut first, &first_key, first_conn).await;
        let (mut second, second_key) = bind_socket(&state, port, [52u8; 32], Some("Second"), 1).await;
        let join = serde_json::json!({ "type": "game_join", "player_name": "Second", "character_mode": "local" });
        send_json(&mut second, join.clone()).await;
        let told = next_game_of(&mut second, &["game_line", "game_welcome"]).await.expect("an answer to the join");
        assert_eq!((told["type"].as_str(), told["place"].as_u64(), told["of"].as_u64()), (Some("game_line"), Some(1), Some(1)), "{told}");
        assert!(state.game_world.read().await.find_player_entity(&second_key).is_none(), "in the world without a place in it");

        let ticket = told["ticket"].as_str().unwrap().to_string();
        let url = format!("http://127.0.0.1:{port}/api/world-line?ticket={ticket}");
        let ask = || async { state.http_client.get(&url).send().await.unwrap().json::<Value>().await.unwrap() };
        assert_eq!(ask().await["place"], 1);
        send_json(&mut first, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { ask().await["turn"] == true }).await, "the place that came free is nobody's");
        send_json(&mut second, join).await;
        assert!(next_game_of(&mut second, &["game_welcome"]).await.is_some(), "it is their turn and they are not let in");
        assert!(state.game_world.read().await.find_player_entity(&second_key).is_some());
        ticking.abort();
    }

    /// The rule for who may enter the shared world, as an owner sets it in Server Settings.
    fn verified_only(state: &crate::relay::relay::RelayState, on: bool) {
        open_to(state, if on { "verified" } else { "everybody" });
    }

    /// Who may enter the shared world, as the owner sets it (world_line.rs `Who`).
    fn open_to(state: &crate::relay::relay::RelayState, who: &str) {
        use crate::relay::owner_rules::OwnerRules;
        let rule = [("who".to_string(), serde_json::json!(who))].into_iter().collect();
        state.line().rules = crate::relay::world_line::Rules::change(&state.db, &rule).unwrap();
    }

    /// What the relay says to a `game_join` sent straight away, with no place in line asked for: "in", or the owner to write to.
    async fn enters(sock: &mut TestSocket, name: &str) -> Result<(), String> {
        send_json(sock, serde_json::json!({ "type": "game_join", "player_name": name, "character_mode": "local" })).await;
        let told = next_game_of(sock, &["game_line", "game_welcome"]).await.expect("an answer to the join");
        if told["type"] == "game_welcome" {
            return Ok(());
        }
        assert_eq!(told["verified_only"], true, "{told}");
        Err(told["owner"].as_str().unwrap().to_string())
    }

    /// THE SHARED WORLD OF A NEW SERVER IS FOR VERIFIED PEOPLE (the operator, 2026-12-28), without anybody turning a switch.
    #[test]
    fn a_new_servers_shared_world_is_for_verified_people() {
        use crate::relay::owner_rules::OwnerRules;
        assert_eq!(crate::relay::world_line::Rules::from_file().who, crate::relay::world_line::Who::Verified);
    }

    /// ONLY VERIFIED PEOPLE COME IN: whoever sends the join straight away is refused all the same, is told whom to write to, and is
    /// nowhere in the world. The verified, a moderator and the owner come in. A restart changes nothing, and when the owner opens the
    /// world to everybody, everybody comes in.
    #[tokio::test]
    async fn only_verified_people_enter_the_shared_world() {
        let (state, port) = spawn_relay("world_lock", Features::default()).await;
        verified_only(&state, true);
        let mut people = Vec::new();
        for (seed, name, role) in [(61u8, "Olive", "owner"), (62, "Mia", ""), (63, "Vera", "verified"), (64, "Mo", "mod")] {
            let (sock, key) = bind_socket(&state, port, [seed; 32], Some(name), 1).await;
            match role {
                "" => {}
                "owner" => assert!(state.db.claim_owner(&key, 0).unwrap()),
                _ => state.db.set_role(&key, role).unwrap(),
            }
            people.push((sock, key, name));
        }
        let (mut stranger, strangers_key) = bind_socket(&state, port, [65; 32], None, 1).await;
        assert_eq!(enters(&mut stranger, "Nobody").await, Err("Olive".to_string()), "a stranger");
        for (sock, key, name) in &mut people {
            let may = *name != "Mia";
            assert_eq!(enters(sock, name).await.is_ok(), may, "{name}");
            assert_eq!(state.game_world.read().await.find_player_entity(key).is_some(), may, "{name}");
        }
        assert!(state.game_world.read().await.find_player_entity(&strangers_key).is_none());

        // A restart reads the rule and the badges from the database again.
        let after = crate::relay::world_line::WorldLine::load(&state.db, std::time::Instant::now());
        assert_eq!(after.rules.who, crate::relay::world_line::Who::Verified);
        *state.line() = after;
        let mia = people.iter_mut().find(|(_, _, name)| *name == "Mia").unwrap();
        assert_eq!(enters(&mut mia.0, "Mia").await, Err("Olive".to_string()), "after a restart");

        verified_only(&state, false);
        assert_eq!(enters(&mut mia.0, "Mia").await, Ok(()), "open to everybody");
    }

    /// NOBODY WAITS FOR WHAT IS NOT OPEN TO THEM: the line, asked for a place by a signed request, says so at once and gives none.
    #[tokio::test]
    async fn whoever_is_not_verified_gets_no_place_in_line() {
        let (state, port) = spawn_relay("world_lock_line", Features::default()).await;
        verified_only(&state, true);
        let (_mia, key) = bind_socket(&state, port, [66; 32], Some("Mia"), 1).await;
        let ask = || async {
            use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
            let at = crate::relay::signed_request::next_test_timestamp();
            let words = crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{port}"), crate::relay::world_line_api::PURPOSE, at);
            let sig = hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[66; 32])).sign(words.as_bytes()));
            let body = serde_json::json!({ "key": key, "timestamp": at, "sig": sig });
            let r = state.http_client.post(format!("http://127.0.0.1:{port}/api/world-line")).json(&body).send().await.unwrap();
            r.json::<Value>().await.unwrap()
        };
        let told = ask().await;
        assert_eq!((told["verified_only"].as_bool(), told.get("ticket")), (Some(true), None), "{told}");
        state.db.set_role(&key, "verified").unwrap();
        let told = ask().await;
        assert!(told["verified_only"].is_null(), "verified now: {told}");
    }

    /// NOTHING ABOUT THE WORLD IS DONE FOR SOMEBODY WHO MAY NOT COME IN: they take no bunk and no home, and hear why. What only reads
    /// still answers.
    #[tokio::test]
    async fn whoever_is_not_verified_takes_nothing_in_the_world() {
        let (state, port) = spawn_relay("world_lock_rest", Features::default()).await;
        verified_only(&state, true);
        let (mut mia, key) = bind_socket(&state, port, [67; 32], Some("Mia"), 1).await;
        for kind in ["game_take_bunk", "game_choose_home", "game_position_update", "game_put_down", "game_fleet_give"] {
            send_json(&mut mia, serde_json::json!({ "type": kind, "position": [0.0, 1.7, 0.0] })).await;
            let told = next_game_of(&mut mia, &["game_line"]).await.unwrap_or_else(|| panic!("no word about {kind}"));
            assert_eq!(told["verified_only"], true, "{kind}: {told}");
        }
        let id = crate::relay::flood::key_id(&key);
        for kind in ["game_leave", "game_home_request", "chat"] {
            assert!(!crate::relay::world_line::refuses(&state, &key, &id, kind), "{kind}");
        }
    }

    /// A BADGE TAKEN AWAY ENDS THE VISIT: at the next look they are out of the world and told why, and whoever kept theirs stays.
    #[tokio::test]
    async fn whoever_loses_the_badge_leaves_the_shared_world() {
        let (state, port) = spawn_relay("world_lock_badge", Features::default()).await;
        verified_only(&state, true);
        let (mut vera, veras) = bind_socket(&state, port, [68; 32], Some("Vera"), 1).await;
        let (mut finn, finns) = bind_socket(&state, port, [69; 32], Some("Finn"), 1).await;
        for key in [&veras, &finns] {
            state.db.set_role(key, "verified").unwrap();
        }
        assert_eq!((enters(&mut vera, "Vera").await, enters(&mut finn, "Finn").await), (Ok(()), Ok(())));
        state.db.set_role(&veras, "member").unwrap();
        for second in 0..10 {
            crate::relay::world_line::badges_are_looked_at(&state, second).await;
        }
        let here = |key: String| { let state = state.clone(); async move { state.game_world.read().await.find_player_entity(&key).is_some() } };
        assert_eq!((here(veras).await, here(finns).await), (false, true));
        let told = next_game_of(&mut vera, &["game_line"]).await.expect("she is told why");
        assert_eq!(told["verified_only"], true, "{told}");
    }

    /// A FRIEND IN THE WORLD BRINGS ONE AHEAD OF THE LINE, over the wire (2026-12-24, world_line.rs `bring`). With one
    /// place in the world, taken, and two people waiting: the welcome says that friends may go ahead, the message moves the second
    /// of the two to the front, and whoever asks is told the same for somebody who is not here at all.
    #[tokio::test]
    async fn a_friend_in_the_world_brings_one_ahead_of_the_line() {
        let (state, port) = spawn_relay("friends_ahead", Features::default()).await;
        let rules = [("people".to_string(), serde_json::json!(1)), ("friends_share_percent".to_string(), serde_json::json!(50))].into_iter().collect();
        state.line().rules = <crate::relay::world_line::Rules as crate::relay::owner_rules::OwnerRules>::change(&state.db, &rules).unwrap();
        let join = |name: &str| serde_json::json!({ "type": "game_join", "player_name": name, "character_mode": "local" });
        let id = |key: &str| humanity_protocol::did::code_of(&humanity_protocol::did::fingerprint_of_text(key));

        let (mut first, first_key) = bind_socket(&state, port, [61u8; 32], Some("First"), 1).await;
        send_json(&mut first, join("First")).await;
        let welcome = next_game_of(&mut first, &["game_welcome"]).await.expect("in the world");
        assert_eq!(welcome["friends_ahead"], true);
        let (mut waits, _) = bind_socket(&state, port, [62u8; 32], Some("Waits"), 1).await;
        send_json(&mut waits, join("Waits")).await;
        assert_eq!(next_game_of(&mut waits, &["game_line"]).await.unwrap()["place"], 1);
        let (mut friend, friend_key) = bind_socket(&state, port, [63u8; 32], Some("Friend"), 1).await;
        send_json(&mut friend, join("Friend")).await;
        let told = next_game_of(&mut friend, &["game_line"]).await.unwrap();
        assert_eq!((told["place"].as_u64(), told["friend"].as_bool()), (Some(2), Some(false)), "{told}");

        // Whoever waits brings nobody; whoever is in the world does.
        send_json(&mut waits, serde_json::json!({ "type": "game_bring", "id": id(&friend_key) })).await;
        assert_eq!(next_game_of(&mut waits, &["game_brought"]).await.unwrap()["why_not"], "outside");
        for who in [friend_key.as_str(), "somebody-who-is-not-here"] {
            send_json(&mut first, serde_json::json!({ "type": "game_bring", "id": id(who) })).await;
            let said = next_game_of(&mut first, &["game_brought"]).await.unwrap();
            assert_eq!(said, serde_json::json!({ "type": "game_brought", "id": id(who), "why_not": null }), "the same for both");
        }
        send_json(&mut first, serde_json::json!({ "type": "game_bring", "id": id(&first_key) })).await;
        send_json(&mut friend, join("Friend")).await;
        let told = next_game_of(&mut friend, &["game_line"]).await.unwrap();
        assert_eq!((told["place"].as_u64(), told["friend"].as_bool()), (Some(1), Some(true)), "{told}");
    }

    /// SOMEBODY'S WHOLE KEY GOES OVER A CONNECTION ONCE (2026-12-26, keys_once.rs) to an app that says it can read the number that
    /// stands for it after that: a chat line was 4 KB to each person there. One that does not say so gets it whole every time.
    #[tokio::test]
    async fn a_writers_whole_key_comes_once() {
        use futures::StreamExt;
        let (state, port) = spawn_relay("keys_once", Features::default()).await;
        let (app, _) = bind_socket_saying(&state, port, [68u8; 32], Some("KeysAnn"), 1, None, serde_json::json!({ "keys_once": true })).await;
        let (small, _) = bind_socket(&state, port, [69u8; 32], Some("KeysBot"), 1).await;
        let writer = "ab".repeat(humanity_protocol::keys_once::LETTERS / 2);
        for (n, mut sock) in [app, small].into_iter().enumerate() {
            let mut brought = humanity_protocol::keys_once::Brought::default();
            let mut letters = Vec::new();
            for line in ["the first", "the second"] {
                let _ = state.broadcast_tx.send(crate::relay::relay::RelayMessage::Chat {
                    from: writer.clone(),
                    from_name: Some("Writer".into()),
                    content: line.into(),
                    timestamp: 1,
                    signature: None,
                    channel: "global".into(),
                    reply_to: None,
                    thread_count: None,
                    message_id: None,
                });
                let read = async {
                    loop {
                        let text = sock.next().await.expect("open").expect("a frame").into_text().unwrap_or_default().to_string();
                        let sent = text.len();
                        let v: Value = serde_json::from_str(&brought.whole(text).expect("a number it knows")).unwrap_or_default();
                        if v["content"] == line {
                            return (sent, v["from"].as_str().map(str::to_string));
                        }
                    }
                };
                let (sent, from) = tokio::time::timeout(std::time::Duration::from_secs(5), read).await.expect("the line arrives");
                assert!(from.as_ref() == Some(&writer), "whose line it is");
                letters.push(sent);
            }
            let whole = |i: usize| letters[i] > writer.len();
            assert_eq!((whole(0), whole(1)), (true, n == 1), "{letters:?}, the {n}th of the app and the small program");
        }
    }

    /// HOW LATE SOMEBODY SEES THE OTHERS IS MEASURED ON THEIR OWN CONNECTION (2026-12-26, world_room.rs): a ping goes out behind what
    /// they are sent, their app answers by itself, and the server says how many it has room for.
    #[tokio::test]
    async fn the_server_measures_whether_people_are_on_time() {
        use futures::StreamExt;
        let (state, port) = spawn_relay("on_time", Features::default()).await;
        let (mut ann, ann_key) = bind_socket(&state, port, [66u8; 32], Some("TimeAnn"), 1).await;
        welcome_after_join(&mut ann, "TimeAnn").await;
        // Somebody walks up and down before her: whoever is sent nothing is not asked.
        let (mut ben, ben_key) = bind_socket(&state, port, [67u8; 32], Some("TimeBen"), 1).await;
        welcome_after_join(&mut ben, "TimeBen").await;
        // (Side by side, over the roofs, where no home is shut to him: of somebody over 25 m away she is sent every fourth beat, and
        // that is no flow.)
        let mut at = relay_position(&state, &ann_key).await;
        at[1] += 10.0;
        for key in [&ann_key, &ben_key] {
            stand_at(&state, key, at).await;
        }
        let walks = async {
            for n in 0.. {
                step_to(&mut ben, [at[0] + if n % 2 == 0 { 0.1 } else { 0.0 }, at[1], at[2]]).await;
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        };
        let looks = tokio::spawn(crate::relay::world_line::run(state.clone()));
        let most = std::time::Duration::from_millis(1_000);
        assert_eq!(state.game_world.crowd.late(most).of, 0, "nothing to say before the first answer");
        // Her app reads, and that alone answers.
        let reads = async { while let Some(Ok(_)) = ann.next().await {} };
        let told = wait_until(|| async {
            let late = state.game_world.crowd.late(most);
            (late.late, late.of) == (0, 1) && state.line().status()["room_now"].as_u64().is_some_and(|n| n >= 50)
        });
        tokio::select! {
            _ = reads => panic!("her connection ended"),
            _ = walks => {}
            told = told => assert!(told, "no answer came, or the server says nothing of its room: {:?}, {}", state.game_world.crowd.late(most), state.line().status()),
        }
        looks.abort();
    }

    /// SIGNED OUT MEANS CLOSED, AT ONCE (2026-12-26): the connection of a device somebody took away ends by itself, with nobody else
    /// saying a word. (When every connection still read everybody's messages, the next one to anybody woke it.)
    #[tokio::test]
    async fn a_signed_out_devices_connection_closes_by_itself() {
        let (state, port) = spawn_relay("signed_out", Features::default()).await;
        use futures::StreamExt;
        let (mut ann, key) = bind_socket(&state, port, [65u8; 32], Some("OutAnn"), 1).await;
        let quiet = std::time::Duration::from_millis(2_500);
        while tokio::time::timeout(quiet, ann.next()).await.is_ok() {}
        crate::relay::handlers::profile_gate::close_sockets_of(&state, &[key]).await;
        let told = |v: &Value| v["message"].as_str().filter(|m| m.contains("kicked")).map(Value::from);
        let soon = tokio::time::timeout(quiet / 2, next_frame_with(&mut ann, told)).await;
        assert!(matches!(soon, Ok(Some(_))), "it stays open until something else is said");
    }

    /// A SKIP IS MADE GOOD OVER A REAL SOCKET (2026-12-24, flood-defense.md section 20): the app is told that its connection
    /// missed messages, names whom it draws, and is told to take away the one who is not there any more.
    #[tokio::test]
    async fn after_a_skip_whoever_is_gone_is_taken_away() {
        let (state, port) = spawn_relay("skip_view", Features::default()).await;
        let (mut ann, _) = bind_socket(&state, port, [64u8; 32], Some("SkipAnn"), 1).await;
        welcome_after_join(&mut ann, "SkipAnn").await;
        // (Nothing else runs between these sends, so her socket falls behind.)
        (0..2_000).for_each(|n| state.broadcast_tx.send(crate::relay::relay::RelayMessage::System { message: format!("line {n}") }));
        next_frame_with(&mut ann, |v| (v["type"] == "resync").then(|| v.clone())).await.expect("Ann's app is told that it skipped");
        assert!(wait_until(|| async { state.queue_watch.summary(0, std::time::Instant::now())["skips"] == 1 }).await, "and the owner sees that somebody did");
        send_json(&mut ann, serde_json::json!({ "type": "game_view_again", "drawn": [424_242] })).await;
        let gone = |v: &Value| v["message"].as_str().filter(|m| m.contains("game_out_of_view") && m.contains("424242")).map(Value::from);
        assert!(next_frame_with(&mut ann, gone).await.is_some(), "whom she draws and who is not there");
        ann.close(None).await.ok();
    }

    /// A GAME BAN TAKES THE PLAYER OUT OF THE WORLD AT ONCE (2026-10-03,
    /// found by the review of the deliberate-leave fix above). The ban
    /// handler used the dropped-socket path, so with the reconnect grace on
    /// (90 s by default) a banned player was only marked link-dead and kept
    /// their seat: their figure stayed in the world, and their movement kept
    /// reaching everyone, for the whole grace. Their chat socket stays open.
    ///
    /// Seen red 2026-10-03: `handle_game_ban` put back to calling
    /// `handle_game_disconnect` FAILED at "a game ban takes the player out of the world at once, not after
    /// the reconnect grace".
    #[tokio::test]
    async fn a_game_ban_takes_the_player_out_of_the_world_at_once() {
        use crate::relay::relay::RelayState;
        use std::sync::Arc;

        let db = crate::relay::storage::Storage::open_temp("featws_ban");
        let mut st = RelayState::new(db);
        st.features = Features::default();
        st.reconnect_grace = std::time::Duration::from_secs(90);
        let state = Arc::new(st);
        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });

        let (mut admin, admin_key) = bind_socket(&state, port, [47u8; 32], Some("BanAdmin"), 1).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let (mut target, target_key) = bind_socket(&state, port, [48u8; 32], Some("Banned"), 1).await;
        let target_conn = only_conn(&state, &target_key).await;
        join_game(&state, &mut target, &target_key, target_conn).await;

        send_json(&mut admin, serde_json::json!({ "type": "game_ban", "target": target_key, "reason": "test" })).await;
        assert!(
            wait_until(|| async { state.game_world.read().await.find_player_entity(&target_key).is_none() }).await,
            "a game ban takes the player out of the world at once, not after the reconnect grace"
        );
        assert!(!state.link_dead.read().await.contains_key(&target_key), "not held as link-dead");
        assert!(state.live_conns.read().await.game_seat.get(&target_key).is_none(), "the game seat is given up");
        assert_eq!(live_count(&state, &target_key).await, 1, "their chat socket stays open");

        admin.close(None).await.ok();
        target.close(None).await.ok();
    }

    /// The next frame on `sock`, within 10 s, that `pick` turns into a value.
    async fn next_frame_with(sock: &mut TestSocket, pick: impl Fn(&Value) -> Option<Value>) -> Option<Value> {
        use futures::StreamExt;
        tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Some(Ok(msg)) = sock.next().await {
                let Ok(text) = msg.into_text() else { continue };
                let Ok(v) = serde_json::from_str::<Value>(&text) else { continue };
                if let Some(hit) = pick(&v) {
                    return Some(hit);
                }
            }
            None
        })
        .await
        .unwrap_or(None)
    }

    /// The game message a `system` frame carries (`__game__:{...}`), if it is one.
    fn game_payload(v: &Value) -> Option<Value> {
        let m = v.get("message")?.as_str()?.strip_prefix("__game__:")?;
        serde_json::from_str(m).ok()
    }

    /// THE SHARED WORLD'S CLOCK, CHANGED FROM INSIDE THE APP (operator,
    /// 2026-10-04: "let's do 72x but, make sure there's admin tools for me to
    /// adjust it from inside the app"; that evening the default became real
    /// time: "For normal mode, especially for my MMO server, let's have
    /// everything be real time, not the 72x."). A new server runs the world
    /// at 1x. An admin's `server_settings_update` with `world_time_scale` (Server
    /// Settings > ADMIN > Shared world clock sends exactly this) changes the
    /// running world's clock at once and saves it, and a game in the world
    /// hears a `game_time_sync` with the new speed straight away, not at the
    /// next 5-second word, with the clock's date carried on. A player who is
    /// not an admin is refused and changes nothing.
    ///
    /// Seen red 2026-10-04 with `set_world_clock` left out of the update
    /// handler: "the player's game hears the new speed at once" failed after
    /// the 10 s wait (the setting was saved, the world and the games never
    /// heard).
    /// BUG-178 (2026-10-10): a pin, an edit or a reaction names the channel its message was in,
    /// and the relay stored and broadcast all three for any name it was given. An admin pinning a
    /// message in a DM or a P2P group would have kept that private text here and shown it to
    /// everyone connected; a reaction there told everyone who reacted to whom. Only this server's
    /// own rooms are accepted now; a pin in a room still works.
    ///
    /// Seen red 2026-10-10 with the `is_room` checks taken out of relay.rs: "a pin in a DM is
    /// refused" failed (the admin got no refusal, and the bystander was sent the pin).
    #[tokio::test]
    async fn pins_edits_and_reactions_are_only_for_this_servers_rooms() {
        let (state, port) = spawn_relay("only_rooms", Features::default()).await;
        crate::relay::default_channels::make_missing(&state.db, true); // the relay makes them at start (relay/mod.rs)
        let (mut admin, admin_key) = bind_socket(&state, port, [51u8; 32], Some("Admin"), 1).await;
        state.db.set_role(&admin_key, "admin").unwrap();
        let (mut bystander, _) = bind_socket(&state, port, [52u8; 32], Some("Bystander"), 1).await;
        let private_word = |v: &Value| v.get("message").and_then(|m| m.as_str()).map(str::to_string);

        for ch in ["dm:aa", "p2pgroup:bb"] {
            send_json(&mut admin, serde_json::json!({
                "type": "pin_request", "from_key": "someone", "from_name": "Someone",
                "content": "a private word", "timestamp": 1_791_000_000_000u64, "channel": ch,
            })).await;
            let said = next_frame_with(&mut admin, |v| private_word(v).filter(|m| m.contains("can be pinned")).map(Value::String)).await;
            assert!(said.is_some(), "a pin in a DM is refused ({ch})");
            assert!(state.db.get_pinned_messages(ch).unwrap().is_empty(), "and nothing is kept ({ch})");

            send_json(&mut admin, serde_json::json!({
                "type": "edit", "from": admin_key, "timestamp": 1_791_000_000_000u64,
                "new_content": "a private word", "channel": ch,
            })).await;
            let said = next_frame_with(&mut admin, |v| private_word(v).filter(|m| m.contains("can be edited")).map(Value::String)).await;
            assert!(said.is_some(), "an edit in a DM is refused ({ch})");

            send_json(&mut admin, serde_json::json!({
                "type": "reaction", "target_from": "someone", "target_timestamp": 1_791_000_000_000u64,
                "emoji": "👍", "channel": ch,
            })).await;
        }
        // A pin in a room still works, and is the first thing of its kind the bystander hears:
        // nothing from the DM or the group reached them before it.
        send_json(&mut admin, serde_json::json!({
            "type": "pin_request", "from_key": "someone", "from_name": "Someone",
            "content": "a public word", "timestamp": 1_791_000_000_001u64, "channel": "global",
        })).await;
        let first = next_frame_with(&mut bystander, |v| {
            let t = v.get("type").and_then(|t| t.as_str()).unwrap_or("");
            (t == "pin_added" || t == "reaction" || t == "edit").then(|| v.clone())
        })
        .await
        .expect("the bystander hears the room's pin");
        assert_eq!(first["type"], "pin_added", "nothing from a DM or a group reached the bystander first: {first}");
        assert_eq!(first["channel"], "global");
        assert!(!first.to_string().contains("a private word"), "no private text was sent to them");
        assert!(state.db.load_channel_reactions("dm:aa", 10).unwrap().is_empty(), "no reaction kept for a DM");
        assert!(state.db.load_channel_reactions("p2pgroup:bb", 10).unwrap().is_empty(), "nor for a group");
    }

    #[tokio::test]
    async fn a_world_clock_change_reaches_every_connected_game() {
        let (state, port) = spawn_relay("world_clock", Features::default()).await;
        assert_eq!(state.game_world.read().await.time_scale, 1.0, "a new server runs the shared world at 1x (real time)");
        state.game_world.write().await.game_time = 5_000.0;

        let (mut admin, admin_key) = bind_socket(&state, port, [61u8; 32], Some("ClockAdmin"), 1).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let (mut player, player_key) = bind_socket(&state, port, [62u8; 32], Some("ClockPlayer"), 1).await;
        let conn = only_conn(&state, &player_key).await;
        join_game(&state, &mut player, &player_key, conn).await;

        send_json(&mut admin, serde_json::json!({ "type": "server_settings_update", "world_time_scale": 24.0 })).await;
        let sync = next_frame_with(&mut player, |v| game_payload(v).filter(|g| g["type"] == "game_time_sync")).await;
        let sync = sync.expect("the player's game hears the new speed at once");
        assert_eq!(sync["time_scale"].as_f64(), Some(24.0), "the sync carries the new speed: {sync}");
        assert!(sync["game_time"].as_f64().unwrap_or(0.0) >= 5_000.0, "the clock keeps its date: {sync}");
        assert_eq!(state.game_world.read().await.time_scale, 24.0, "the running world's clock changed");
        assert_eq!(state.db.get_server_settings().unwrap().world_time_scale, 24.0, "and is saved for the next start");

        send_json(&mut player, serde_json::json!({ "type": "server_settings_update", "world_time_scale": 500.0 })).await;
        let refused = next_frame_with(&mut player, |v| {
            v.to_string().contains("Only admins can update server settings").then(|| v.clone())
        })
        .await;
        assert!(refused.is_some(), "a player who is not an admin is told no");
        assert_eq!(state.game_world.read().await.time_scale, 24.0, "and the clock is unchanged");
        assert_eq!(state.db.get_server_settings().unwrap().world_time_scale, 24.0);

        // THE SHARED WORLD'S DATE (one calendar per world): an admin sets it, every game hears it at
        // once, the clock runs on as it stood, and a start later the world is still on that date.
        state.game_world.write().await.game_time = 3.5 * 86_400.0;
        send_json(&mut player, serde_json::json!({ "type": "server_settings_update", "world_date": "2030-01-01" })).await;
        send_json(&mut admin, serde_json::json!({ "type": "server_settings_update", "world_date": "the first of May" })).await;
        send_json(&mut admin, serde_json::json!({ "type": "server_settings_update", "world_date": "2027-05-01" })).await;
        let dated = next_frame_with(&mut player, |v| game_payload(v).filter(|g| g["type"] == "game_time_sync" && g["date"] == "2027-05-01")).await;
        let dated = dated.expect("the player's game hears the new date at once");
        assert_eq!(dated["starts_on"], "2027-04-28", "three days in: {dated}");
        assert!(state.game_world.read().await.game_time >= 3.5 * 86_400.0, "the clock runs on");
        let mut next_start = crate::relay::handlers::game_state::GameWorld::new();
        assert!(next_start.restore_from_db(&state.db));
        assert_eq!(humanity_core::civil_date::day_text(next_start.date()), "2027-05-01", "and is saved for the next start");

        admin.close(None).await.ok();
        player.close(None).await.ok();
    }

    /// Voice follows the same rule: the socket that joined a room holds the
    /// voice seat. A tab closing changes nothing; the voice socket closing
    /// takes the person out of the room though another socket stays open.
    /// Seen red 2026-10-02 by deleting the `depart_owned_seats` call from the
    /// teardown: "closing the socket in voice takes the person out of voice"
    /// failed, the roster kept them.
    #[tokio::test]
    async fn closing_the_socket_in_voice_leaves_voice_while_another_stays_open() {
        let (state, port) = spawn_relay("voice_seat", Features::default()).await;
        state.db.create_channel("lounge", "Lounge", None, "test", humanity_protocol::chat_access::PostLevel::Members).expect("a voice-enabled channel");
        let in_voice = |key: String| {
            let state = state.clone();
            async move {
                state.voice_rooms.read().await.values().any(|r| r.participants.iter().any(|(k, _)| *k == key))
            }
        };
        let seed = [46u8; 32];
        let (mut caller, key) = bind_socket(&state, port, seed, Some("OnACall"), 1).await;
        let caller_conn = only_conn(&state, &key).await;
        let (mut tab, _) = bind_socket(&state, port, seed, Some("OnACall"), 2).await;
        send_json(&mut caller, serde_json::json!({ "type": "voice_room", "action": "join", "room_id": "lounge" })).await;
        assert!(
            wait_until(|| async {
                in_voice(key.clone()).await
                    && state.live_conns.read().await.voice_seat.get(&key) == Some(&caller_conn)
            })
            .await,
            "the join put the person in voice on the caller's socket"
        );

        tab.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "the tab left");
        assert!(in_voice(key.clone()).await, "a tab closing does not end the call");

        let (mut other, _) = bind_socket(&state, port, seed, Some("OnACall"), 2).await;
        caller.close(None).await.ok();
        assert!(
            wait_until(|| async { !in_voice(key.clone()).await }).await,
            "closing the socket in voice takes the person out of voice"
        );
        assert_eq!(live_count(&state, &key).await, 1, "the other socket is still signed in");

        other.close(None).await.ok();
    }

    /// A NAMELESS SECOND SOCKET (2026-10-02). The web Tasks board signs in
    /// without a name; its socket took over the registration with none, and
    /// the hand-over on the named socket's close kept it, so other clients
    /// showed the person as "Anonymous". The registration must keep the name.
    /// Seen red 2026-10-02 by making `settle_name` return what was offered:
    /// the first assertion failed with `None`.
    #[tokio::test]
    async fn a_nameless_second_socket_keeps_the_persons_name() {
        let (state, port) = spawn_relay("nameless_tab", Features::default()).await;
        let seed = [45u8; 32];
        let name_of = |key: String| {
            let state = state.clone();
            async move { state.peers.read().await.get(&key).and_then(|p| p.display_name.clone()) }
        };
        let (mut chat, key) = bind_socket(&state, port, seed, Some("Named"), 1).await;
        let (mut tasks, _) = bind_socket(&state, port, seed, None, 2).await;
        assert_eq!(
            name_of(key.clone()).await.as_deref(),
            Some("Named"),
            "the nameless socket now owns the registration, under the person's name"
        );

        chat.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "the named socket left");
        assert_eq!(
            name_of(key.clone()).await.as_deref(),
            Some("Named"),
            "the registration handed to the Tasks socket keeps the name"
        );

        tasks.close(None).await.ok();
    }

    /// A NAMELESS SIGN-IN AFTER A RENAME (review, 2026-10-02). The person
    /// signed in as Aold and changed to Znew; then a nameless socket (the Tasks
    /// board) signs in. It must be registered as Znew, and the member row must
    /// stay Znew: the fallback used to take the key's OLDEST registered name
    /// and write it over the member row, undoing the rename. Also: closing the
    /// Znew socket clears the status text saved under Znew.
    /// Seen red 2026-10-02 twice: with the key's oldest name taken in `settle_name`
    /// the registration came back "Aold"; with it taken in the teardown's
    /// status clear, "the status text was cleared under the name in use"
    /// failed (it cleared Aold's).
    #[tokio::test]
    async fn a_nameless_sign_in_after_a_rename_keeps_the_new_name() {
        let (state, port) = spawn_relay("renamed", Features::default()).await;
        let seed = [47u8; 32];
        let (mut renamed, key) = bind_socket(&state, port, seed, Some("Aold"), 1).await;
        send_json(&mut renamed, serde_json::json!({ "type": "name_change", "name": "Znew" })).await;
        assert!(wait_until(|| async { state.db.current_name_for_key(&key).ok().flatten().as_deref() == Some("Znew") }).await, "renamed");
        send_json(&mut renamed, serde_json::json!({ "type": "set_status", "status": "away", "text": "brb" })).await;
        let status = |name: &'static str| {
            let state = state.clone();
            async move { state.db.load_user_status(name).ok().flatten() }
        };
        assert!(
            wait_until(|| async { status("Znew").await == Some(("away".into(), "brb".into())) }).await,
            "the status was saved under Znew"
        );
        renamed.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 0 }).await, "Znew left");
        assert!(
            wait_until(|| async { status("Znew").await == Some(("away".into(), String::new())) }).await,
            "the status text was cleared under the name in use"
        );

        let (mut tasks, _) = bind_socket(&state, port, seed, None, 1).await;
        // The member row's own name: not `get_member`, which is the public directory's lookup and
        // since BUG-241 (2026-11-03) finds only someone who chose to be listed.
        let member_name = |state: &std::sync::Arc<crate::relay::relay::RelayState>| {
            state
                .db
                .with_read_conn(|c| c.query_row("SELECT name FROM server_members WHERE public_key = ?1", [&key], |r| r.get::<_, Option<String>>(0)))
                .ok()
                .flatten()
        };
        let settled = wait_until(|| async {
            let registered = state.peers.read().await.get(&key).and_then(|p| p.display_name.clone());
            registered.as_deref() == Some("Znew") && member_name(&state).as_deref() == Some("Znew")
        })
        .await;
        assert!(
            settled,
            "registration {:?}, member {:?}",
            state.peers.read().await.get(&key).and_then(|p| p.display_name.clone()),
            member_name(&state)
        );

        tasks.close(None).await.ok();
    }

    /// Every JSON frame that arrives until the socket has been quiet for `idle_ms`.
    async fn frames_until_quiet(sock: &mut TestSocket, idle_ms: u64) -> Vec<Value> {
        use futures::StreamExt;
        let idle = std::time::Duration::from_millis(idle_ms);
        let mut out = Vec::new();
        while let Ok(Some(Ok(msg))) = tokio::time::timeout(idle, sock.next()).await {
            if let Some(v) = msg.into_text().ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
                out.push(v);
            }
        }
        out
    }

    /// The real relay with a voice-enabled channel, "lounge".
    async fn voice_relay(
        tag: &str,
    ) -> (std::sync::Arc<crate::relay::relay::RelayState>, u16) {
        let (state, port) = spawn_relay(tag, Features::default()).await;
        state.db.create_channel("lounge", "Lounge", None, "test", humanity_protocol::chat_access::PostLevel::Members).expect("a voice-enabled channel");
        (state, port)
    }

    /// How many times `key` is listed in the lounge (more than once is a bug).
    async fn times_listed(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str) -> usize {
        state
            .voice_rooms
            .read()
            .await
            .get("lounge")
            .map_or(0, |r| r.participants.iter().filter(|(k, _)| k == key).count())
    }

    async fn voice_join(sock: &mut TestSocket) {
        send_json(sock, serde_json::json!({ "type": "voice_room", "action": "join", "room_id": "lounge" })).await;
    }

    /// EACH PERSON IS SENT ONLY THE VOICE ROOMS THEY MAY JOIN (2026-12-22, handlers/voice_access.rs), over
    /// real sockets: at sign-in and in every list after it, someone who may not read a channel is
    /// sent neither its voice room nor who is in it, and their join is refused in the words of a
    /// channel they can't read; someone who may read it is sent both.
    ///
    /// Seen red 2026-12-22: "the list at
    /// sign-in named a room they may not join", "the list sent to everyone named a room they may not
    /// join", and, without the list after a skip, "the list comes right after a skip".
    #[tokio::test]
    async fn each_person_is_sent_only_the_voice_rooms_they_may_join() {
        use humanity_protocol::chat_access::{PostLevel, ReadLevel};
        let (state, port) = voice_relay("voice_list_each").await;
        state.db.create_channel("crew", "Crew", None, "test", PostLevel::Members).unwrap();
        state.db.set_channel_access("crew", ReadLevel::Verified, PostLevel::Verified).unwrap();
        let rooms_in = |v: &Value| -> Option<Vec<String>> {
            (v["type"] == "voice_channel_list")
                .then(|| v["channels"].as_array().into_iter().flatten().filter_map(|c| c["id"].as_str().map(str::to_string)).collect())
        };
        // A sign-in sends its own list first: the first one each socket hears.
        let (mut vic, vic_key) = bind_socket(&state, port, [71u8; 32], Some("Vic"), 1).await;
        state.db.set_role(&vic_key, "verified").unwrap();
        send_json(&mut vic, serde_json::json!({ "type": "voice_room", "action": "join", "room_id": "crew" })).await;
        let seated = || async { state.voice_rooms.read().await.get("crew").map_or(0, |r| r.participants.len()) };
        assert!(wait_until(|| async { seated().await == 1 }).await, "Vic, verified, is in the crew's room");

        let (mut mel, _) = bind_socket(&state, port, [72u8; 32], Some("Mel"), 1).await;
        let first = next_frame_with(&mut mel, |v| rooms_in(v).map(|r| serde_json::json!({ "rooms": r, "all": v.to_string() }))).await.expect("a list at sign-in");
        let names = |f: &Value| f["rooms"].as_array().unwrap().iter().any(|r| r == "crew") || f["all"].as_str().unwrap().contains(&vic_key);
        assert!(!names(&first), "the list at sign-in named a room they may not join: {first}");
        assert!(first["rooms"].as_array().unwrap().iter().any(|r| r == "lounge"), "and has the ones they may: {first}");

        // Refused, in the words of a channel they can't read, and not seated.
        send_json(&mut mel, serde_json::json!({ "type": "voice_room", "action": "join", "room_id": "crew" })).await;
        let words = "This channel is for verified people on this server.";
        let told = next_frame_with(&mut mel, |v| v["message"].as_str().filter(|m| m.contains(words)).map(|m| m.into())).await;
        assert!(told.is_some(), "Mel is told why");
        assert_eq!(seated().await, 1, "and is not in the room");

        // A list sent to everyone: each socket's own copy.
        send_json(&mut mel, serde_json::json!({ "type": "voice_room", "action": "join", "room_id": "lounge" })).await;
        let after = next_frame_with(&mut mel, |v| rooms_in(v).map(|r| serde_json::json!({ "rooms": r, "all": v.to_string() }))).await.expect("a list after the join");
        assert!(!names(&after), "the list sent to everyone named a room they may not join: {after}");
        let vics = next_frame_with(&mut vic, |v| rooms_in(v).filter(|_| v.to_string().contains("Mel")).map(|r| serde_json::json!({ "rooms": r, "all": v.to_string() }))).await;
        assert!(vics.as_ref().is_some_and(|f| names(f)), "Vic's own copy has the crew's room: {vics:?}");

        // A socket that falls behind skips messages, a list among them perhaps, so it is sent its own
        // again right after it is told so. (Nothing else runs between these sends, so it falls behind.)
        let fall_behind = || (0..2_000).for_each(|n| state.broadcast_tx.send(crate::relay::relay::RelayMessage::System { message: format!("line {n}") }));
        fall_behind();
        next_frame_with(&mut mel, |v| (v["type"] == "resync").then(|| v.clone())).await.expect("Mel's socket is told it skipped");
        let next = next_frame_with(&mut mel, |v| Some(v.clone())).await.expect("a frame after it");
        let again = rooms_in(&next).map(|r| serde_json::json!({ "rooms": r, "all": next.to_string() }));
        assert!(again.is_some(), "the list comes right after a skip: {next}");
        assert!(!names(&again.unwrap()), "Mel's own copy, without the crew's room");
        vic.close(None).await.ok();
        mel.close(None).await.ok();
    }

    /// A MUTE HOLDS OVER A REAL SOCKET (BUG-676, handlers/mute.rs): it is asked before anything acts on
    /// a message, so an edit never reaches the edit; and whoever is muted while in voice is taken out,
    /// told why, and sent a list with no room in it, on which their app leaves.
    ///
    /// Seen red 2026-12-22 with the gate gone from relay.rs: "the mute is asked first".
    #[tokio::test]
    async fn a_mute_holds_over_a_real_socket() {
        let (state, port) = voice_relay("mute_socket").await;
        let (mut mel, key) = bind_socket(&state, port, [73u8; 32], Some("Mel"), 1).await;
        voice_join(&mut mel).await;
        assert!(wait_until(|| async { times_listed(&state, &key).await == 1 }).await, "Mel is in the lounge");
        let edit = serde_json::json!({ "type": "edit", "from": key, "timestamp": 1, "new_content": "worse words", "channel": "lounge" });
        let muted = crate::relay::handlers::mute::WORDS;
        // The answer to an edit: that there is no such line, or that they are muted.
        let answer = |v: &Value| v["message"].as_str().filter(|m| *m == muted || m.contains("Edit failed")).map(|m| Value::from(m));
        send_json(&mut mel, edit.clone()).await;
        let before = next_frame_with(&mut mel, answer).await.expect("there is no such line to edit");
        assert_ne!(before, muted, "before the mute the edit is looked at");

        state.db.mute_user(&key, "Mel").unwrap();
        send_json(&mut mel, edit).await;
        let told = next_frame_with(&mut mel, answer).await.expect("an answer to the edit");
        assert_eq!(told, muted, "the mute is asked first");

        crate::relay::handlers::voice_access::take_out_the_refused(&state).await;
        assert_eq!(times_listed(&state, &key).await, 0, "Mel is out of voice");
        let list = next_frame_with(&mut mel, |v| (v["type"] == "voice_channel_list").then(|| v["channels"].clone()).filter(|c| c.as_array().is_some_and(|c| c.is_empty()))).await;
        assert!(list.is_some(), "Mel's own list has no room in it");
        mel.close(None).await.ok();
    }

    /// CALL FORWARDER CREDENTIALS OVER A REAL SOCKET (2026-10-09, call_credentials.rs,
    /// blocking-and-safe-mode.md 10f). Someone in the voice room asks and is answered on their own
    /// socket, in the shape the clients build against; someone else signed in at the same moment
    /// is sent no credentials at all (the send loop routes them by `to`; an unrouted variant goes
    /// to everyone). With voice switched off the request is refused like any voice message.
    ///
    /// Seen red 2026-10-09 with `CallCredentials` taken out of its routing line in relay.rs's send
    /// loop: "the bystander was sent someone else's call credentials".
    #[tokio::test]
    async fn call_credentials_reach_only_the_asker_and_need_voice() {
        let (state, port) = voice_relay("call_creds").await;
        state.calls.set_listening("127.0.0.1", 3478);
        let (mut asker, key) = bind_socket(&state, port, [61u8; 32], Some("Asker"), 1).await;
        let (mut bystander, _) = bind_socket(&state, port, [62u8; 32], Some("Bystander"), 1).await;
        voice_join(&mut asker).await;
        assert!(wait_until(|| async { times_listed(&state, &key).await == 1 }).await, "the asker is in the lounge");
        frames_until_quiet(&mut bystander, 300).await;

        send_json(&mut asker, serde_json::json!({ "type": "call_credentials", "room": "lounge" })).await;
        let creds = next_frame_with(&mut asker, |v| (v["type"] == "call_credentials").then(|| v.clone())).await.expect("the asker is answered");
        assert_eq!(creds["room"], "lounge");
        assert_eq!(creds["urls"], serde_json::json!(["turn:127.0.0.1:3478?transport=udp", "stun:127.0.0.1:3478"]));
        assert_eq!(creds["ttl"], 3600);
        assert!(creds["username"].as_str().is_some_and(|u| u.contains(':')) && creds["credential"].as_str().is_some());
        let leaked = frames_until_quiet(&mut bystander, 700).await.into_iter().any(|v| v["type"] == "call_credentials");
        assert!(!leaked, "the bystander was sent someone else's call credentials");

        // Someone NOT in the room is refused at once, on their own socket only.
        send_json(&mut bystander, serde_json::json!({ "type": "call_credentials", "room": "lounge" })).await;
        let refusal = next_frame_with(&mut bystander, |v| (v["type"] == "call_credentials").then(|| v.clone())).await.expect("a refusal");
        assert_eq!(refusal, serde_json::json!({ "type": "call_credentials", "room": "lounge", "refused": true }));
        assert!(!frames_until_quiet(&mut asker, 500).await.into_iter().any(|v| v["type"] == "call_credentials"), "the refusal is the bystander's alone");

        // Voice switched off: the feature gate refuses it, with the gate's notice and the
        // refusal reply, so the client stops waiting at once.
        let mut off = Features::default();
        off.set(Feature::Voice, false);
        let (quiet, quiet_port) = spawn_relay("call_creds_off", off).await;
        quiet.calls.set_listening("127.0.0.1", 3478);
        let (mut sock, _) = bind_socket(&quiet, quiet_port, [63u8; 32], Some("NoVoice"), 1).await;
        frames_until_quiet(&mut sock, 300).await;
        send_json(&mut sock, serde_json::json!({ "type": "call_credentials", "room": "lounge" })).await;
        let frames = frames_until_quiet(&mut sock, 700).await;
        assert!(
            frames.iter().any(|v| v["message"].as_str().is_some_and(|m| m.contains("'voice' disabled"))),
            "the gate's notice: {frames:?}"
        );
        let replies: Vec<&Value> = frames.iter().filter(|v| v["type"] == "call_credentials").collect();
        assert_eq!(replies, vec![&serde_json::json!({ "type": "call_credentials", "room": "lounge", "refused": true })], "refused with voice off");
    }

    /// The socket that is not `not`, while exactly two are open.
    async fn other_conn(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str, not: u64) -> u64 {
        let live = state.live_conns.read().await;
        *live.sockets[key].iter().find(|c| **c != not).expect("a second socket")
    }

    /// VOICE THROUGH A NETWORK BLIP, part (a) (2026-10-02). Socket A is in
    /// voice; its network blips and the client's new socket B signs in before
    /// the relay notices A closed, then re-sends its voice join (both clients
    /// do this once identify is accepted). The join must move the seat to B
    /// without listing the person twice, and A's close must then leave them in
    /// the room. Before the seat moved, A's close took them off every roster
    /// while their call audio kept playing. Seen red 2026-10-02 by moving the
    /// `take_voice_seat` call in the voice join (msg_handlers.rs) inside the
    /// "not yet listed" branch, so a re-join kept the seat where it was: "the
    /// re-sent join moves the seat to the new socket" failed.
    #[tokio::test]
    async fn a_voice_rejoin_on_a_new_socket_keeps_the_person_in_the_room() {
        let (state, port) = voice_relay("voice_rejoin").await;
        let seed = [48u8; 32];
        let (mut a, key) = bind_socket(&state, port, seed, Some("Blip"), 1).await;
        let a_conn = only_conn(&state, &key).await;
        voice_join(&mut a).await;
        assert!(
            wait_until(|| async {
                times_listed(&state, &key).await == 1 && state.live_conns.read().await.voice_seat.get(&key) == Some(&a_conn)
            })
            .await,
            "A joined voice"
        );

        let (mut b, _) = bind_socket(&state, port, seed, Some("Blip"), 2).await;
        let b_conn = other_conn(&state, &key, a_conn).await;
        voice_join(&mut b).await;
        assert!(
            wait_until(|| async { state.live_conns.read().await.voice_seat.get(&key) == Some(&b_conn) }).await,
            "the re-sent join moves the seat to the new socket"
        );
        assert_eq!(times_listed(&state, &key).await, 1, "listed once, not twice");

        a.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "A's close was handled");
        assert_eq!(times_listed(&state, &key).await, 1, "still in the room after A's close");
        assert_eq!(state.live_conns.read().await.voice_seat.get(&key), Some(&b_conn), "on B's seat");

        b.close(None).await.ok();
    }

    /// VOICE THROUGH A NETWORK BLIP, part (b): what the others in the room
    /// see. A's teardown arrives after B's re-join, so it must leave B's seat
    /// alone, and nobody else may be shown a roster without the person or be
    /// told they are a new participant (that would make them dial again).
    /// Seen red 2026-10-02 by making `give_up_seat` in live_conns.rs report
    /// every seat as the closing socket's: the watcher got a roster without
    /// the person.
    #[tokio::test]
    async fn the_old_sockets_close_after_a_voice_rejoin_changes_nothing_others_see() {
        let (state, port) = voice_relay("voice_rejoin_seen").await;
        let (mut watcher, watcher_key) = bind_socket(&state, port, [49u8; 32], Some("Watcher"), 1).await;
        voice_join(&mut watcher).await;
        assert!(wait_until(|| async { times_listed(&state, &watcher_key).await == 1 }).await, "the watcher is in the room");

        let seed = [50u8; 32];
        let (mut a, key) = bind_socket(&state, port, seed, Some("Blinker"), 1).await;
        let a_conn = only_conn(&state, &key).await;
        voice_join(&mut a).await;
        assert!(wait_until(|| async { times_listed(&state, &key).await == 1 }).await, "A joined voice");
        let (mut b, _) = bind_socket(&state, port, seed, Some("Blinker"), 2).await;
        let b_conn = other_conn(&state, &key, a_conn).await;
        // Everything the watcher was sent up to here is before the re-join.
        frames_until_quiet(&mut watcher, 300).await;

        voice_join(&mut b).await;
        assert!(
            wait_until(|| async { state.live_conns.read().await.voice_seat.get(&key) == Some(&b_conn) }).await,
            "B holds the seat"
        );
        a.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "A's close was handled");

        for frame in frames_until_quiet(&mut watcher, 300).await {
            match frame["type"].as_str() {
                Some("voice_channel_list") => {
                    let lounge = frame["channels"].as_array().and_then(|c| c.iter().find(|c| c["id"] == "lounge"));
                    let people = lounge.and_then(|l| l["participants"].as_array()).cloned().unwrap_or_default();
                    let listed = people.iter().any(|p| p["public_key"].as_str() == Some(key.as_str()));
                    let names: Vec<&str> = people.iter().filter_map(|p| p["display_name"].as_str()).collect();
                    assert!(listed, "a roster without the person was broadcast: {names:?}");
                }
                Some("voice_room_signal") => {
                    assert_ne!(frame["signal_type"], "new_participant", "the re-join was announced as new: {frame}");
                }
                _ => {}
            }
        }
        assert_eq!(state.live_conns.read().await.voice_seat.get(&key), Some(&b_conn), "A left B's seat alone");
        assert_eq!(times_listed(&state, &key).await, 1);

        b.close(None).await.ok();
        watcher.close(None).await.ok();
    }

    // ── Homes on plots (increment 1b of docs/design/ship-homes-and-logistics.md) ──
    //
    // The relay hands every player a plot of the ship and spawns them on it.
    // These tests read the ship from data/ the way the game does (1a's
    // assembly, with the SHIPPED home design: `load_and_assemble_shipped`, never
    // the checkout's own home), never from the relay's own answer, so a relay
    // that spawned at the wrong point would disagree with the game and fail here.
    //
    // Seen red 2026-10-03 on the 1a relay (the commit before 1b), every one of
    // them: the failure texts are in each test's comment.

    /// The ship file's plots a join asking for no particular home is given, in the order the
    /// relay hands them out: those of the default start's kind, the homesteads. (Ship homes
    /// increment 6: the ship held cabins too, which only a join or a choice asking for a cabin
    /// was given, so the tests written for a ship of homesteads count the homesteads. Since
    /// 2026-12-18 every plot of the shipped ship is a homestead.)
    fn ship_plot_ids() -> Vec<String> {
        let ship = humanity_ship::ship_structure::ShipPlots::load(std::path::Path::new("data")).expect("the ship loads");
        let kind = humanity_ship::starts::Starts::load(std::path::Path::new("data")).default_start().plot_kind.clone();
        ship.nearest_first().filter(|p| p.kind == kind).map(|p| p.id.clone()).collect()
    }

    /// The second and the third home the ship gives out, by its own order: which they are goes by the columns
    /// data/ship/homes.ron has open. The second, r0-32-0, stands back to back with the first.
    fn next_homes() -> (String, String) {
        let ids = ship_plot_ids();
        (ids[1].clone(), ids[2].clone())
    }

    /// Where the game puts a player whose home stands on plot `id`: 1a's
    /// assembly at that plot, then its spawn (ship metres, eye height).
    fn game_spawn_on(id: &str) -> [f32; 3] {
        let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(std::path::Path::new("data"), Some(id))
            .unwrap_or_else(|e| panic!("the home assembles on {id}: {e}"));
        let s = ship.home_spawn_world().expect("the home design has a spawn");
        [s.x, s.y, s.z]
    }

    /// The real relay on the database at `path`, with its server task, so a
    /// test can stop it and open another on the same file (a restart). Each
    /// relay keeps a share of the test's guard, so the file is deleted only after
    /// the last relay on it is gone (BUG-159).
    async fn relay_on(
        path: &std::sync::Arc<humanity_core::test_temp::TempPath>,
    ) -> (std::sync::Arc<crate::relay::relay::RelayState>, u16, tokio::task::JoinHandle<()>) {
        let db = crate::relay::storage::Storage::open_sharing(path);
        let mut state = crate::relay::relay::RelayState::new(db);
        state.features = Features::default();
        let state = std::sync::Arc::new(state);
        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        crate::relay::crowd::start(state.clone());
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });
        (state, port, server)
    }

    /// The test's guard for a plots database: every relay started on it keeps a
    /// share (`relay_on`, `Storage::open_sharing`), and the file goes with the last.
    fn plots_db(tag: &str) -> std::sync::Arc<humanity_core::test_temp::TempPath> {
        std::sync::Arc::new(humanity_core::test_temp::db(&format!("plots_{tag}")))
    }

    /// The ship hash this relay and the game both compute from data/.
    fn our_ship_hash() -> String {
        humanity_ship::ship_structure::ShipPlots::load(std::path::Path::new("data")).expect("the ship loads").ship_hash
    }

    /// The two plot fields a real game puts in its `game_join`
    /// (engine/home_plot.rs `add_join_fields`): this ship's hash, and the
    /// shipped home design's door, plot-local.
    /// Worked out once for all the tests: twenty people joining at once, each building the ship first, kept a busy computer
    /// longer than the ten seconds a welcome may take.
    fn game_join_fields() -> Value {
        static FIELDS: std::sync::OnceLock<Value> = std::sync::OnceLock::new();
        let made = || {
            let ship = humanity_ship::ship_structure::ShipStructure::load_and_assemble_shipped(std::path::Path::new("data"), None)
                .expect("the ship assembles");
            let (x, z) = ship.home_arrival_local().expect("the shipped home names its door");
            serde_json::json!({ "ship_hash": ship.ship_hash(), "home_spawn": [x, z] })
        };
        FIELDS.get_or_init(made).clone()
    }

    /// Send `game_join` as the game sends it (`game_join_fields`) and return
    /// the relay's `game_welcome` (the JSON after "__game__:"). Fails the test
    /// with what did arrive when none comes.
    async fn welcome_after_join(sock: &mut TestSocket, name: &str) -> Value {
        welcome_after_join_with(sock, name, serde_json::json!({})).await
    }

    /// `welcome_after_join` with fields of `extra` added to or replacing the
    /// game's; a field set to null in `extra` is left out of the join. Coming in gives nobody a home, so whoever
    /// names this ship picks the first one of their kind before, as on the game's Where you live card.
    async fn welcome_after_join_with(sock: &mut TestSocket, name: &str, extra: Value) -> Value {
        if extra.get("ship_hash").is_none() {
            let start = extra["start"].as_str().unwrap_or("homestead");
            send_json(sock, serde_json::json!({ "type": "game_choose_home", "start": start })).await;
        }
        let (g, seen) = game_reply_after_join(sock, name, extra, "game_welcome").await;
        g.unwrap_or_else(|| panic!("no game_welcome for {name}; game messages seen: {seen:?}"))
    }

    /// Send a `game_join` (the game's fields, then `extra`'s: null removes
    /// one) and wait up to 10 s for the first game message of type `want`.
    /// Returns it, or None, with the types of every other game message seen.
    async fn game_reply_after_join(sock: &mut TestSocket, name: &str, extra: Value, want: &str) -> (Option<Value>, Vec<String>) {
        use futures::StreamExt;
        let mut join = serde_json::json!({ "type": "game_join", "player_name": name, "character_mode": "local" });
        for fields in [game_join_fields(), extra] {
            if let (Some(j), Some(e)) = (join.as_object_mut(), fields.as_object()) {
                for (k, v) in e {
                    if v.is_null() {
                        j.remove(k);
                    } else {
                        j.insert(k.clone(), v.clone());
                    }
                }
            }
        }
        send_json(sock, join).await;
        let mut seen = Vec::new();
        let found = tokio::time::timeout(std::time::Duration::from_secs(10), async {
            while let Some(Ok(msg)) = sock.next().await {
                let Some(v) = msg.into_text().ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { continue };
                let game = v
                    .get("message")
                    .and_then(|m| m.as_str())
                    .and_then(|m| m.strip_prefix("__game__:"))
                    .and_then(|g| serde_json::from_str::<Value>(g).ok());
                if let Some(g) = game {
                    if g["type"] == want {
                        return Some(g);
                    }
                    seen.push(g["type"].as_str().unwrap_or("?").to_string());
                }
            }
            None
        })
        .await
        .ok()
        .flatten();
        (found, seen)
    }

    /// The plot id a welcome gave, or None for a guest (home_plot null).
    /// Fails the test when the welcome carries no home_plot field at all.
    fn welcome_plot(w: &Value) -> Option<String> {
        let hp = w.get("home_plot").unwrap_or_else(|| panic!("the welcome carries no home_plot field: {w}"));
        if hp.is_null() {
            return None;
        }
        Some(hp["id"].as_str().unwrap_or_else(|| panic!("home_plot has no id: {hp}")).to_string())
    }

    /// Where the relay holds this player right now.
    async fn relay_position(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str) -> [f32; 3] {
        let world = state.game_world.read().await;
        let id = world.find_player_entity(key).expect("the player is in the world");
        world.entities[&id].position
    }

    fn dist(a: [f32; 3], b: [f32; 3]) -> f32 {
        ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
    }

    /// THE RED CASE (the design names it): the second player's home is r0-30-0,
    /// and the relay must hold them THERE, or their client's first update
    /// from their own front door is refused by the 100 m rule and they are
    /// frozen in everyone else's view.
    ///
    /// Seen red 2026-10-03 on the 1a relay: "the relay refused the second
    /// player's first update from p2's spawn: it holds them at [4.0, 5.0,
    /// 10.0], 139.1 m away (the 100 m rule)". (The design's 138.7 m is to the
    /// spawn itself; the update here is one 0.5 m step past it.)
    #[tokio::test]
    async fn the_player_on_p2_can_move_from_their_own_front_door() {
        let path = plots_db("red_case");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        assert!(ids.len() >= 2, "the shipped ship has at least two plots: {ids:?}");
        let (mut a, _) = bind_socket(&state, port, [60u8; 32], Some("PlotFirst"), 1).await;
        let (mut b, b_key) = bind_socket(&state, port, [61u8; 32], Some("PlotSecond"), 1).await;
        welcome_after_join(&mut a, "PlotFirst").await;
        welcome_after_join(&mut b, "PlotSecond").await;

        // The second player's game stands at r0-30-0's spawn and takes one step.
        let spawn = game_spawn_on(&ids[1]);
        let step = [spawn[0], spawn[1], spawn[2] + 0.5];
        send_json(
            &mut b,
            serde_json::json!({ "type": "game_position_update", "position": step, "rotation": [0.0, 0.0, 0.0, 1.0], "velocity": [0.0, 0.0, 1.0], "timestamp": 1.0 }),
        )
        .await;
        let moved = wait_until(|| async { dist(relay_position(&state, &b_key).await, step) < 1e-3 }).await;
        let held = relay_position(&state, &b_key).await;
        assert!(
            moved,
            "the relay refused the second player's first update from {}'s spawn: it holds them at {:?}, {:.1} m away (the 100 m rule)",
            ids[1],
            held,
            dist(held, step)
        );

        a.close(None).await.ok();
        b.close(None).await.ok();
        server.abort();
    }

    /// Two players get two different plots, in the ship's order, and each
    /// spawns exactly where the game puts its own camera on that plot.
    ///
    /// Seen red 2026-10-03 on the 1a relay: "the welcome carries no home_plot
    /// field".
    #[tokio::test]
    async fn two_players_get_two_plots_and_spawn_on_their_own() {
        let path = plots_db("two_plots");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let (mut a, a_key) = bind_socket(&state, port, [62u8; 32], Some("PlotAda"), 1).await;
        let (mut b, b_key) = bind_socket(&state, port, [63u8; 32], Some("PlotBo"), 1).await;
        let wa = welcome_after_join(&mut a, "PlotAda").await;
        let wb = welcome_after_join(&mut b, "PlotBo").await;
        let (pa, pb) = (welcome_plot(&wa), welcome_plot(&wb));
        assert_eq!(pa.as_deref(), Some(ids[0].as_str()), "the first joiner gets the first plot");
        assert_eq!(pb.as_deref(), Some(ids[1].as_str()), "the second joiner gets the second plot");

        // The spawn is the plot's spawn, exactly as the game computes it.
        for (key, plot) in [(&a_key, &ids[0]), (&b_key, &ids[1])] {
            let at = relay_position(&state, key).await;
            let want = game_spawn_on(plot);
            assert!(dist(at, want) < 1e-3, "on {plot} the relay spawned at {at:?}, the game stands at {want:?}");
        }
        // The plot record matches the ship file's, and the ship is named.
        let ship = humanity_ship::ship_structure::ShipStructure::load_ship_file(std::path::Path::new("data")).unwrap();
        let rec = ship.plots.iter().find(|p| p.id == ids[1]).unwrap();
        let hp = &wb["home_plot"];
        assert_eq!(hp["kind"], rec.kind.as_str());
        assert_eq!(hp["origin"], serde_json::json!([rec.origin.0, rec.origin.1, rec.origin.2]));
        assert_eq!(hp["size"], serde_json::json!([rec.size.0, rec.size.1, rec.size.2]));
        let hash = wa["ship"]["hash"].as_str().unwrap_or("");
        assert!(!hash.is_empty(), "the welcome names the ship's hash: {}", wa["ship"]);
        assert_eq!(wa["ship"], wb["ship"], "one relay, one ship");

        a.close(None).await.ok();
        b.close(None).await.ok();
        server.abort();
    }

    /// A player keeps their plot when their socket closes and when the relay
    /// restarts: after the restart they join FIRST, which would hand them the
    /// first plot if the relay had forgotten them.
    ///
    /// Seen red 2026-10-03 on the 1a relay: "the welcome carries no home_plot
    /// field".
    #[tokio::test]
    async fn a_player_keeps_their_plot_across_a_socket_close_and_a_relay_restart() {
        let path = plots_db("keeps");
        let ids = ship_plot_ids();
        let (state, port, server) = relay_on(&path).await;
        let (mut a, _) = bind_socket(&state, port, [64u8; 32], Some("PlotStays"), 1).await;
        let (mut b, b_key) = bind_socket(&state, port, [65u8; 32], Some("PlotReturns"), 1).await;
        welcome_after_join(&mut a, "PlotStays").await;
        let first = welcome_plot(&welcome_after_join(&mut b, "PlotReturns").await);
        assert_eq!(first.as_deref(), Some(ids[1].as_str()));

        // The socket closes; a new one joins again.
        b.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &b_key).await == 0 }).await, "the socket closed");
        let (mut b2, _) = bind_socket(&state, port, [65u8; 32], Some("PlotReturns"), 1).await;
        let again = welcome_plot(&welcome_after_join(&mut b2, "PlotReturns").await);
        assert_eq!(again, first, "the same player keeps their plot across a socket close");
        a.close(None).await.ok();
        b2.close(None).await.ok();

        // The relay restarts on the same database. The returning player joins
        // first this time.
        server.abort();
        drop(state);
        let (state, port, server) = relay_on(&path).await;
        let (mut b3, b3_key) = bind_socket(&state, port, [65u8; 32], Some("PlotReturns"), 1).await;
        let after = welcome_plot(&welcome_after_join(&mut b3, "PlotReturns").await);
        assert_eq!(after, first, "the same player keeps their plot across a relay restart");
        let at = relay_position(&state, &b3_key).await;
        assert!(dist(at, game_spawn_on(&ids[1])) < 1e-3, "and spawns on it, at {at:?}");

        b3.close(None).await.ok();
        server.abort();
    }

    /// Joining first is no privilege: swap the order on a fresh relay and the
    /// plots swap with it.
    ///
    /// Seen red 2026-10-03 on the 1a relay: "the welcome carries no home_plot
    /// field".
    #[tokio::test]
    async fn swapping_the_join_order_swaps_the_plots() {
        let ids = ship_plot_ids();
        let mut got = Vec::new();
        for (tag, order) in [("order_ab", [66u8, 67u8]), ("order_ba", [67u8, 66u8])] {
            let path = plots_db(tag);
            let (state, port, server) = relay_on(&path).await;
            let mut by_seed = std::collections::HashMap::new();
            let mut socks = Vec::new();
            for s in order {
                let name = format!("PlotOrder{s}");
                let (mut sock, _) = bind_socket(&state, port, [s; 32], Some(&name), 1).await;
                by_seed.insert(s, welcome_plot(&welcome_after_join(&mut sock, &name).await));
                socks.push(sock);
            }
            got.push((by_seed[&66].clone(), by_seed[&67].clone()));
            for mut s in socks {
                s.close(None).await.ok();
            }
            server.abort();
        }
        assert_eq!(got[0], (Some(ids[0].clone()), Some(ids[1].clone())), "66 first: 66 on the first plot");
        assert_eq!(got[1], (Some(ids[1].clone()), Some(ids[0].clone())), "67 first: the plots swap");
    }

    /// Give the homes of the ship nobody holds yet to made-up households, who pick one and come in
    /// (homes_away.rs `picks_and_joins`): the ship is full after it, without a connection a household (56 homes
    /// since 2026-12-23). Each gets a home of their own and arrives on it.
    async fn fill_the_ship(state: &std::sync::Arc<crate::relay::relay::RelayState>) {
        let world = state.game_world.read().await;
        let join = crate::relay::handlers::game_state::JoinHome { ship_hash: Some(world.ship_plots.ship_hash.clone()), ..Default::default() };
        let mut given = std::collections::HashSet::new();
        for n in 0.. {
            let got = crate::relay::handlers::homes_away::picks_and_joins(&world, &state.db, &format!("f111{n:04x}"), &join);
            let Some(plot) = got.plot else { break };
            let [x, _, z] = got.spawn;
            let on = |v: f32, from: f32, size: f32| v >= from && v <= from + size;
            assert!(on(x, plot.origin.0, plot.size.0) && on(z, plot.origin.2, plot.size.2), "household {n} arrives on {}, at {:?}", plot.id, got.spawn);
            assert!(given.insert(plot.id.clone()), "{} is given out twice", plot.id);
        }
        // (All but the one nobody is ever given, the hens'.)
        let free = crate::relay::handlers::homes_away::homes_for(&world, &state.db, &world.starts.default_start().plot_kind, "");
        assert_eq!(state.db.free_of(&world.ship_plots.ship_id, &free).expect("the count"), 0, "homes nobody was given");
    }

    /// A full ship: one more player than there are homes gets no plot
    /// (home_plot null) and arrives as a guest, by the map in the first town's square.
    ///
    /// Seen red 2026-10-03 on the 1a relay: "the welcome carries no home_plot
    /// field".
    #[tokio::test]
    async fn a_full_ship_makes_the_next_player_a_guest() {
        let path = plots_db("full");
        let (state, port, server) = relay_on(&path).await;
        fill_the_ship(&state).await;
        let (mut guest, guest_key) = bind_socket(&state, port, [90u8; 32], Some("PlotGuest"), 1).await;
        let w = welcome_after_join(&mut guest, "PlotGuest").await;
        assert_eq!(welcome_plot(&w), None, "a full ship gives home_plot null");

        let at = relay_position(&state, &guest_key).await;
        assert!(on_an_arrival_spot(&state, at).await, "the guest spawned at {at:?}, not by the first town's map");

        guest.close(None).await.ok();
        server.abort();
    }

    /// Whether `at` is one of the spots on or round the map in the first town's square that newcomers arrive on
    /// (humanity_ship::arrivals).
    async fn on_an_arrival_spot(state: &std::sync::Arc<crate::relay::relay::RelayState>, at: [f32; 3]) -> bool {
        let world = state.game_world.read().await;
        let arrivals = &world.ship_plots.arrivals;
        arrivals.spots[..arrivals.at_the_map].iter().any(|s| dist(at, s.to_array()) < 1e-3)
    }

    /// NEWCOMERS WHILE HOMES ARE CLOSED, the way the server ships (operator, 2026-12-27: "Our main focus is getting the mmo
    /// test without home claiming up and running"): twenty people with new keys, all joining at the same moment. Each is a
    /// guest and is told that homes are not open yet, not that the ship is full; no home is given out; and each stands on a
    /// spot of their own by the map in the first town's square, a clear step from everybody. Whoever comes after they have walked
    /// off has a spot there too.
    #[tokio::test]
    async fn newcomers_arrive_apart_while_homes_are_closed() {
        use crate::relay::owner_rules::OwnerRules;
        let path = plots_db("newcomers");
        let (state, port, server) = relay_on(&path).await;
        let closed = serde_json::json!({ "open": false, "map": false });
        crate::relay::handlers::homes_away::Rules::change(&state.db, closed.as_object().unwrap()).unwrap();
        let mut people = Vec::new();
        for k in 0..20u8 {
            let name = format!("New{k}");
            let (sock, key) = bind_socket_from(&state, port, [180 + k; 32], Some(&name), 1, Some(&format!("10.44.0.{}", k + 1))).await;
            people.push((sock, key, name));
        }
        let welcomes = futures::future::join_all(people.iter_mut().map(|(sock, _, name)| welcome_after_join(sock, name))).await;
        for w in &welcomes {
            assert_eq!(welcome_plot(w), None, "no home while homes are closed: {:?}", welcome_plot(w));
            assert_eq!((w["home_not_open"].as_bool(), w.get("home_full")), (Some(true), None), "and why");
        }
        let mut at = Vec::new();
        for (_, key, name) in &people {
            let here = relay_position(&state, key).await;
            assert!(on_an_arrival_spot(&state, here).await, "{name} arrived at {here:?}, not by the first town's map");
            for (other, there) in &at {
                assert!(dist(here, *there) >= 2.5 - 0.02, "{name} at {here:?} and {other} at {there:?}");
            }
            at.push((name.clone(), here));
        }

        // They leave, and somebody else comes.
        for (sock, _, _) in &mut people {
            send_json(sock, serde_json::json!({ "type": "game_leave" })).await;
        }
        let gone = async {
            while state.game_world.read().await.entities.values().any(|e| e.entity_type == "player") {
                tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            }
        };
        tokio::time::timeout(std::time::Duration::from_secs(10), gone).await.expect("everybody has left");
        let (mut late, late_key) = bind_socket_from(&state, port, [220u8; 32], Some("NewLate"), 1, Some("10.44.1.1")).await;
        welcome_after_join(&mut late, "NewLate").await;
        let here = relay_position(&state, &late_key).await;
        assert!(on_an_arrival_spot(&state, here).await, "the newcomer after them arrives at {here:?}");

        late.close(None).await.ok();
        for (mut sock, ..) in people {
            sock.close(None).await.ok();
        }
        server.abort();
    }

    /// Join `n` households, each on its own connection (`bind_socket_from`, address
    /// 10.`net`.0.`k`), and return each one's socket, key, name and the plot its welcome gave,
    /// failing the test when one is given none.
    async fn join_households(
        state: &std::sync::Arc<crate::relay::relay::RelayState>,
        port: u16,
        n: usize,
        net: u8,
        seed0: u8,
    ) -> Vec<(TestSocket, String, String, String)> {
        let ships_plots = ship_plot_ids().len();
        let mut out = Vec::new();
        for k in 0..n {
            let name = format!("Plots{net}H{k}");
            let ip = format!("10.{net}.0.{}", k + 1);
            let (mut sock, key) = bind_socket_from(state, port, [seed0 + k as u8; 32], Some(&name), 1, Some(&ip)).await;
            let w = welcome_after_join(&mut sock, &name).await;
            let plot = welcome_plot(&w).unwrap_or_else(|| {
                panic!("household {} of {n} ({name}) was given no plot: a guest, on a ship of {ships_plots} plot(s)", k + 1)
            });
            out.push((sock, key, name, plot));
        }
        out
    }

    /// EVERY HOME IS GIVEN OUT, AND THE NEXT HOUSEHOLD IS A GUEST (2026-10-04 with twelve homes; every
    /// home of the two columns beside Main Street since 2026-12-23, the operator's "Let's make every plot
    /// assignable."). Twelve households joining, each on a
    /// connection of its own, get twelve DIFFERENT plots, in the ship's order, on both sides of Main Street,
    /// each spawned at its
    /// own door on its own plot (where the game stands its camera, `game_spawn_on`); the rest of the
    /// ship's homes are given to as many more households (`fill_the_ship`); and the
    /// next one is a guest, as a guest has always been: its welcome's home_plot is null and it
    /// arrives by the first town's map, where its game puts its home away and tells it, when it presses B,
    /// the guest's sentence (engine/home_plot.rs `guest_no_editor()`, which the rig's guest order
    /// checks on screen).
    ///
    /// Seen red 2026-10-04 on the two-plot ship file: "household 3 of 12 (Plots12H2) was given no
    /// plot: a guest, on a ship of 2 plot(s)".
    #[tokio::test]
    async fn every_home_is_given_out_and_the_next_household_is_a_guest() {
        let path = plots_db("twelve");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let homes = join_households(&state, port, 12, 12, 130).await;
        let got: Vec<&str> = homes.iter().map(|h| h.3.as_str()).collect();
        let distinct: std::collections::HashSet<&str> = got.iter().copied().collect();
        assert_eq!(distinct.len(), 12, "twelve households, twelve different plots: {got:?}");
        assert_eq!(got, ids.iter().take(12).map(|s| s.as_str()).collect::<Vec<_>>(), "handed out in the ship's order");
        for (_, key, name, plot) in &homes {
            let at = relay_position(&state, key).await;
            let want = game_spawn_on(plot);
            assert!(dist(at, want) < 1e-3, "{name} on {plot}: the relay spawned at {at:?}, the game stands at {want:?}");
        }
        let columns: std::collections::HashSet<u64> = got.iter().filter_map(|id| humanity_ship::home_cells::PlotKey::of(id)).map(|k| k.out).collect();
        assert!(columns.len() >= 2, "on both sides of Main Street: {got:?}");
        // The rest of the homes, then one household more: a guest.
        fill_the_ship(&state).await;
        let (mut guest, guest_key) = bind_socket_from(&state, port, [150u8; 32], Some("PlotsOneMore"), 1, Some("10.12.1.1")).await;
        let w = welcome_after_join(&mut guest, "PlotsOneMore").await;
        assert_eq!(welcome_plot(&w), None, "every home is held: home_plot null");
        let at = relay_position(&state, &guest_key).await;
        assert!(on_an_arrival_spot(&state, at).await, "the guest spawned at {at:?}, not by the first town's map");

        guest.close(None).await.ok();
        for (mut s, ..) in homes {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A FULL SHIP STILL GIVES HOMES BACK (2026-10-04). With every home held and the
    /// next household a guest: an admin's release of a plot by its id (its holder has
    /// stepped out; refused while they stood in the world) gives it to the next household that
    /// joins, not a guest place; and erasing the account of another plot's holder, standing in the world,
    /// takes their figure out and gives that plot to the next one.
    ///
    /// Seen red 2026-10-04 on the two-plot ship file: "household 3 of 12 (Plots13H2) was given no
    /// plot: a guest, on a ship of 2 plot(s)".
    #[tokio::test]
    async fn a_full_ship_gives_homes_back_by_release_and_by_erase() {
        let path = plots_db("full_ship");
        let (state, port, server) = relay_on(&path).await;
        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        let (mut admin, admin_key) = bind_socket_from(&state, port, [170u8; 32], Some("PlotsAdmin"), 1, Some("10.13.1.1")).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let mut homes = join_households(&state, port, 2, 13, 150).await;
        fill_the_ship(&state).await;
        let (mut guest, _) = bind_socket_from(&state, port, [171u8; 32], Some("PlotsGuestNow"), 1, Some("10.13.1.2")).await;
        assert_eq!(welcome_plot(&welcome_after_join(&mut guest, "PlotsGuestNow").await), None, "every plot is held: a guest");
        let answer = |r: Option<Value>| r.expect("an answer");

        // The first plot's holder steps out; the admin gives it back by its id; the next household gets it.
        let (key, released) = (homes[0].1.clone(), homes[0].3.clone());
        send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": released })).await;
        let r = answer(next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await);
        assert_eq!(r["type"], "game_admin_error", "refused while {released}'s holder stands in the world: {r}");
        send_json(&mut homes[0].0, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&key).is_none() }).await, "{released}'s holder left");
        send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": released })).await;
        let r = answer(next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await);
        assert_eq!(r["type"], "game_admin_notice", "{r}");
        assert!(r["message"].as_str().unwrap_or("").contains(&format!("Released the home at {}", plain_address(&released))), "{r}");
        let (mut next, _) = bind_socket_from(&state, port, [172u8; 32], Some("PlotsNextIn"), 1, Some("10.13.1.3")).await;
        let got = welcome_plot(&welcome_after_join(&mut next, "PlotsNextIn").await);
        assert_eq!(got.as_deref(), Some(released.as_str()), "the next household gets the plot the admin released");

        // The second plot's holder erases their account while standing in the world: the figure goes and the
        // plot is free for the next one.
        let (erased_key, name, erased) = (homes[1].1.clone(), homes[1].2.clone(), homes[1].3.clone());
        erase_and_wait(&state, &mut homes[1].0, &erased_key, &name).await;
        assert!(wait_until(|| async { state.db.plot_holder(&ship, &erased).ok().flatten().is_none() }).await, "the erase gave {erased} back");
        assert!(state.game_world.read().await.find_player_entity(&erased_key).is_none(), "the erased holder's figure is out of the world");
        let (mut after, _) = bind_socket_from(&state, port, [173u8; 32], Some("PlotsAfterErase"), 1, Some("10.13.1.4")).await;
        let got = welcome_plot(&welcome_after_join(&mut after, "PlotsAfterErase").await);
        assert_eq!(got.as_deref(), Some(erased.as_str()), "the next household gets the erased account's plot");

        for mut s in [admin, guest, next, after] {
            s.close(None).await.ok();
        }
        for (mut s, ..) in homes {
            s.close(None).await.ok();
        }
        server.abort();
    }

    // ── Ship homes increment 6: the kind of home you ask for ─────────────────────

    /// A relay on a fresh plots database whose ship has two kinds of home: the shipped homesteads
    /// and, on its last six homes, a cottage made by hand with a start not offered beside it
    /// (game_state.rs `with_a_second_kind`, `with_a_start_not_offered`; until 2026-12-18 the
    /// shipped ship's sixteen cabins and the Apartment, which went with the seed ship, "Yes, delete
    /// them"), and whose 200 ms limit reads a clock the test moves (`home_ask` moves it past the
    /// limit before each ask).
    async fn relay_with_two_kinds(tag: &str) -> (std::sync::Arc<crate::relay::relay::RelayState>, u16, tokio::task::JoinHandle<()>, std::sync::Arc<humanity_core::test_clock::ManualClock>, std::sync::Arc<humanity_core::test_temp::TempPath>) {
        let path = plots_db(tag);
        let (state, port, server) = relay_on(&path).await;
        {
            let mut w = state.game_world.write().await;
            crate::relay::handlers::game_state::with_a_second_kind(&mut w, 6);
            crate::relay::handlers::game_state::with_a_start_not_offered(&mut w);
        }
        let clock = humanity_core::test_clock::ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
        (state, port, server, clock, path)
    }

    /// Send a `game_home_request` (no `start`) or a `game_choose_home` (with one) past the 200 ms
    /// limit, and return the `game_home` answer.
    async fn home_ask(sock: &mut TestSocket, clock: &humanity_core::test_clock::ManualClock, start: Option<&str>) -> Value {
        clock.advance(std::time::Duration::from_millis(250));
        let msg = match start {
            Some(s) => serde_json::json!({ "type": "game_choose_home", "start": s }),
            None => serde_json::json!({ "type": "game_home_request" }),
        };
        send_json(sock, msg).await;
        next_game_of(sock, &["game_home"]).await.expect("a game_home answer")
    }

    /// An answer's free count for a start.
    fn free_in(answer: &Value, start: &str) -> Option<u64> {
        answer["starts"].as_array()?.iter().find(|s| s["id"] == start)?["free"].as_u64()
    }

    /// TWO KINDS OF HOME ON ONE SHIP, on a real relay (ship homes increment 6, plan 3.5): Ann's
    /// join asks for a cottage (the hand-made second kind; the Cabin until 2026-12-18) and gets the
    /// first cottage; Bo's asks for nothing and gets the first homestead; Cy chooses a cottage before
    /// she ever joins (the second cottage), and her join, asking for nothing, gets that cottage; Dee
    /// asks where she lives and is told none, with the counts, and nothing of Ann, Bo or Cy. No log
    /// line written here names a key or a DID.
    ///
    /// Seen red 2026-10-12 with `assign_home` ignoring `start` (`resolve(None)`): "Ann was given
    /// p1, a homestead, asking for a cabin" (at her join, the first check).
    #[tokio::test]
    async fn two_kinds_of_home_on_one_ship() {
        use crate::relay::handlers::game_state::{NOT_OFFERED, SECOND_KIND};
        let log = LogLines::default();
        let _listening = log.listen();
        let (state, port, server, clock, _path) = relay_with_two_kinds("two_kinds").await;
        let (cottages, homesteads) = {
            let w = state.game_world.read().await;
            let ids = |k: &str| crate::relay::handlers::homes_away::homes_for(&w, &state.db, k, "").iter().map(|s| s.to_string()).collect::<Vec<_>>();
            (ids(SECOND_KIND), ids("homestead"))
        };
        let (mut ann, ann_key) = bind_socket(&state, port, [190u8; 32], Some("HomeAnn"), 1).await;
        let (mut bo, bo_key) = bind_socket(&state, port, [191u8; 32], Some("HomeBo"), 1).await;
        let (mut cy, cy_key) = bind_socket(&state, port, [192u8; 32], Some("HomeCy"), 1).await;
        let (mut dee, dee_key) = bind_socket(&state, port, [193u8; 32], Some("HomeDee"), 1).await;

        let w = welcome_after_join_with(&mut ann, "HomeAnn", serde_json::json!({ "start": SECOND_KIND })).await;
        let hp = &w["home_plot"];
        assert!(
            hp["kind"] == SECOND_KIND,
            "Ann was given {}, a {}, asking for a cottage",
            hp["id"].as_str().unwrap_or("nothing"),
            hp["kind"].as_str().unwrap_or("guest")
        );
        assert_eq!((hp["id"].as_str(), hp["start"].as_str()), (Some(cottages[0].as_str()), Some(SECOND_KIND)), "the first cottage: {hp}");
        assert!(w.get("home_full").is_none() && w.get("home_free").is_none(), "a player with a home is told nothing of the others: {w}");
        let at = relay_position(&state, &ann_key).await;
        let (o, s) = (hp["origin"].as_array().unwrap(), hp["size"].as_array().unwrap());
        let inside = |i: usize, v: f32| o[i].as_f64().unwrap() as f32 - 1e-3 <= v && v <= (o[i].as_f64().unwrap() + s[i].as_f64().unwrap()) as f32 + 1e-3;
        assert!(inside(0, at[0]) && inside(2, at[2]), "Ann arrives on her cottage, at {at:?}: {hp}");

        let w = welcome_after_join(&mut bo, "HomeBo").await;
        assert_eq!((welcome_plot(&w), w["home_plot"]["start"].as_str()), (Some(homesteads[0].clone()), Some("homestead")), "Bo asked for nothing: the first homestead");

        let a = home_ask(&mut cy, &clock, Some(SECOND_KIND)).await;
        assert_eq!(a["chose"], true, "Cy chose a cottage before joining: {a}");
        assert_eq!((a["plot"]["id"].as_str(), a["plot"]["kind"].as_str()), (Some(cottages[1].as_str()), Some(SECOND_KIND)), "{a}");
        let w = welcome_after_join(&mut cy, "HomeCy").await;
        assert_eq!(welcome_plot(&w), Some(cottages[1].clone()), "Cy's join, asking for nothing, gets the cottage she chose");

        let a = home_ask(&mut dee, &clock, None).await;
        assert!(a["plot"].is_null(), "Dee holds no home: {a}");
        assert_eq!(free_in(&a, SECOND_KIND), Some(cottages.len() as u64 - 2), "two cottages held: {a}");
        assert_eq!(free_in(&a, "homestead"), Some(homesteads.len() as u64 - 1), "one homestead held: {a}");
        assert_eq!(free_in(&a, NOT_OFFERED), Some(0));
        let text = a.to_string();
        for (who, key) in [("Ann", &ann_key), ("Bo", &bo_key), ("Cy", &cy_key)] {
            assert!(!text.contains(humanity_core::text::prefix(&key, 16)) && !text.contains(&crate::relay::storage::plot_owner_id(key)), "Dee's answer names {who}: {text}");
        }
        for id in [&cottages[0], &cottages[1], &homesteads[0]] {
            assert!(!text.contains(&format!("\"{id}\"")), "Dee's answer names the plot {id}: {text}");
        }

        // The relay's log: the choice is there, by kind, and no line written for it names anyone.
        let lines = log.text();
        assert!(lines.contains(&format!("Game: home chosen ({SECOND_KIND})")), "the choice is logged: {lines}");
        for line in lines.lines().filter(|l| l.contains("home chosen") || l.contains("home asked")) {
            for key in [&ann_key, &bo_key, &cy_key, &dee_key] {
                assert!(!line.contains(humanity_core::text::prefix(&key, 12)) && !line.contains(&crate::relay::storage::plot_owner_id(key)), "a home line names a key: {line}");
            }
            for id in [&cottages[0], &cottages[1], &homesteads[0]] {
                assert!(!line.contains(id.as_str()), "a home line names a plot: {line}");
            }
        }

        for mut s in [ann, bo, cy, dee] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A GUEST CHOOSES A FREE PLOT OF ANOTHER KIND, AND THE NEXT WELCOME GIVES IT (plan 3.5 and
    /// 3.7): households hold every homestead; Gil, asking for nothing, is a guest, and his welcome
    /// says the homesteads were full and how many cottages are free; standing in the world, he
    /// chooses a cottage and is answered `chose: true` with it; he steps out and joins again (what
    /// his game does on that answer) and the welcome gives him the cottage, where the relay spawns
    /// him. (The cottage is the hand-made second kind, `relay_with_two_kinds`: until 2026-12-18 the
    /// shipped Cabin.)
    ///
    /// Seen red 2026-10-12 with a choice refused for anyone standing in the world (answered
    /// `again`): "Gil, a guest in the world, chose a cabin: {\"message\":\"The server is busy; try
    /// again in a moment.\",\"plot\":null,\"refused\":\"again\",\"starts\":[],\"type\":\"game_home\"}".
    #[tokio::test]
    async fn a_guest_chooses_a_free_plot_of_another_kind_and_the_next_welcome_gives_it() {
        use crate::relay::handlers::game_state::SECOND_KIND;
        let (state, port, server, clock, _path) = relay_with_two_kinds("guest_chooses").await;
        let cottages: Vec<String> = state.game_world.read().await.plot_ids_of_kind(SECOND_KIND).iter().map(|s| s.to_string()).collect();
        fill_the_ship(&state).await;

        let (mut gil, gil_key) = bind_socket_from(&state, port, [220u8; 32], Some("HomeGil"), 1, Some("10.61.1.1")).await;
        let w = welcome_after_join(&mut gil, "HomeGil").await;
        assert_eq!(welcome_plot(&w), None, "every homestead held: Gil is a guest");
        assert_eq!(w["home_full"], "homestead", "his welcome says the homesteads were full: {w}");
        assert_eq!(w["home_free"][SECOND_KIND], cottages.len() as u64, "and how many cottages are free: {w}");
        assert_eq!(w["home_free"]["homestead"], 0, "{w}");
        assert!(state.game_world.read().await.find_player_entity(&gil_key).is_some(), "Gil stands in the world");

        let a = home_ask(&mut gil, &clock, Some(SECOND_KIND)).await;
        assert!(a["chose"] == true, "Gil, a guest in the world, chose a cottage: {a}");
        assert_eq!(a["plot"]["id"].as_str(), Some(cottages[0].as_str()), "the first cottage: {a}");

        send_json(&mut gil, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&gil_key).is_none() }).await, "Gil stepped out");
        let w = welcome_after_join(&mut gil, "HomeGil").await;
        assert_eq!(welcome_plot(&w), Some(cottages[0].clone()), "the next welcome gives him the cottage");
        assert_eq!((w["home_plot"]["kind"].as_str(), w["home_plot"]["start"].as_str()), (Some(SECOND_KIND), Some(SECOND_KIND)));
        assert!(w.get("home_full").is_none(), "no longer a guest: {w}");
        let at = relay_position(&state, &gil_key).await;
        let plot = state.game_world.read().await.ship_plots.plot(&cottages[0]).cloned().unwrap();
        assert!(
            (plot.origin.0..=plot.origin.0 + plot.size.0).contains(&at[0]) && (plot.origin.2..=plot.origin.2 + plot.size.2).contains(&at[2]),
            "Gil arrives on {}: the relay holds him at {at:?}",
            plot.id
        );

        gil.close(None).await.ok();
        server.abort();
    }

    // ── Increment 3: the relay's world is the ship ────────────────────────────

    /// Walk from `from` to `to` the way the relay's speed check takes (increment 4): legs of at
    /// most 15 m, half a second apart, ending at `to`. Between the two they go over the roofs: the
    /// straight way between two places of the ship crosses homes that are shut to them.
    async fn walk_steps(sock: &mut TestSocket, from: [f32; 3], to: [f32; 3]) {
        let n = (dist(from, to) / 15.0).ceil().max(1.0) as usize;
        for k in 1..=n {
            let t = k as f32 / n as f32;
            let over = if k < n { 10.0 } else { 0.0 };
            step_to(sock, [from[0] + (to[0] - from[0]) * t, from[1] + (to[1] - from[1]) * t + over, from[2] + (to[2] - from[2]) * t]).await;
            if k < n {
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        }
    }

    /// A game's step to `p`, as the game sends it.
    async fn step_to(sock: &mut TestSocket, p: [f32; 3]) {
        send_json(sock, serde_json::json!({ "type": "game_position_update", "position": p, "rotation": [0.0, 0.0, 0.0, 1.0], "velocity": [0.0, 0.0, 0.0], "timestamp": 1.0 })).await;
    }

    /// THE SHARED WORLD IS THE SHIP, end to end on a real relay (increment 3): the welcome
    /// names the ship's rooms, every zone and room of the ship file, and every crew member in it
    /// stands in the Commons, on no plot; the player's explore quest has its "find your home" step
    /// on the plot they hold, and counts every place and home; visiting every place and walking
    /// home finishes it; and a meal taken at the mess hall's stores comes off the stock the crew
    /// eat from.
    ///
    /// Until the seed ship was deleted on 2026-12-18 the rooms were listed by hand (the Commons
    /// with its mess hall and recreation room, First Street, the cabin block's hall and washroom,
    /// General Services with its barracks and medbay, the South Commons with its mess hall) and
    /// the walk from the door went through each of them over the socket, but for the South
    /// Commons, 750 m down First Street, visited in the world itself. On the generated ship
    /// (ring_plots.rs) the places run the ship's length, so every place is visited
    /// in the world itself, and the walk over the socket is from their door into their street,
    /// out onto Main Street and home (under the relay's speed check). The streets are the ways to the
    /// places and none themselves since 2026-12-23 (`is_quest_place`): only the step home counts.
    ///
    /// Seen red 2026-10-04 with the relay's rooms read from data/ships/starter_fleet.ron again
    /// (and the previous chores and crew put through this code): "the welcome's rooms are not
    /// the ship's: [\"bridge\", \"cargo\", \"engineering\", \"hydroponics\", \"medbay\",
    /// \"quarters\"]".
    #[tokio::test]
    async fn the_shared_world_is_the_ship_and_its_quest_ends_at_home() {
        let path = plots_db("ship_world");
        let (state, port, server) = relay_on(&path).await;
        let (mut sock, walker_key) = bind_socket(&state, port, [93u8; 32], Some("ShipWalker"), 1).await;
        let w = welcome_after_join(&mut sock, "ShipWalker").await;
        assert_eq!(welcome_plot(&w).as_deref(), Some("r0-33-0"), "the first joiner holds r0-33-0");

        let ship = humanity_ship::ship_structure::ShipStructure::ship_for_relay(std::path::Path::new("data")).expect("the ship loads");
        let ship_rooms = crate::relay::handlers::ship_world::shared_rooms(&ship);
        // Every place, and of the streets those in view of where they stand.
        let mut want: Vec<String> = {
            let world = state.game_world.read().await;
            let at = world.entities[&world.find_player_entity(&walker_key).expect("the walker is in the world")].position;
            world.rooms_told(at).iter().map(|r| r.id.clone()).collect()
        };
        want.sort();
        for r in ship_rooms.iter().filter(|r| r.room_type != humanity_ship::ring_plots::STREET_PURPOSE) {
            assert!(want.contains(&r.id), "{} is a place, told to everyone", r.id);
        }
        assert!(want.len() < ship_rooms.len(), "a street a kilometre off is not told");
        let mut rooms: Vec<String> = w["rooms"].as_array().unwrap().iter().map(|r| r["id"].as_str().unwrap().to_string()).collect();
        rooms.sort();
        assert_eq!(rooms, want, "the welcome's rooms are not the ship's: {rooms:?}");
        let ship_plots = humanity_ship::ship_structure::ShipPlots::load(std::path::Path::new("data")).unwrap();
        // The shared places (the town centre with General Services' rooms, the town hall's and its
        // square since 2026-12-22, home-grid.md section 11; the South Commons since ship homes
        // increment 6), Main Street, and their own street.
        for must in ["commons", "mess-hall", "recreation", "town-centre", "gs-hall", "gs-barracks", "gs-medbay", "council-chamber", "town-square", "commons-2", "mess-hall-2", humanity_ship::ring_plots::SPINE_ID] {
            assert!(rooms.iter().any(|r| r == must), "{must} is one of the ship's rooms: {rooms:?}");
        }
        let (_, street) = ship_plots.door_zones.iter().find(|(p, _)| p == "r0-33-0").expect("r0-33-0's street");
        assert!(rooms.contains(street), "their street {street} is one of the rooms told: {rooms:?}");
        let q = &w["current_quest"];
        assert_eq!(q["home_plot"], "r0-33-0", "their quest names their plot: {q}");
        let places = ship_rooms.iter().filter(|r| crate::relay::handlers::ship_world::is_quest_place(r)).count();
        assert_eq!(q["total_rooms"], serde_json::json!(places + 1), "every place and home: {q}");

        let plots = ship_plots.plots.clone();
        let cz = ship.zones.iter().find(|z| z.id == "commons").expect("the ship has a Commons");
        let commons = (cz.origin.0 as f64, cz.origin.2 as f64, (cz.origin.0 + cz.body.width) as f64, (cz.origin.2 + cz.body.depth) as f64);
        let crew: Vec<&Value> = w["world_snapshot"].as_array().unwrap().iter().filter(|e| e["components"].get("dialog").is_some()).collect();
        assert!(crew.len() >= 5, "the welcome carries the crew: {}", crew.len());
        let mut store = None;
        for e in w["world_snapshot"].as_array().unwrap() {
            let p: Vec<f32> = e["position"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
            if e["entity_type"] == "food_store" && e["components"]["store_id"] == "mess-hall-stores" {
                store = Some((e["entity_id"].as_u64().unwrap(), [p[0], p[1], p[2]]));
            }
            if e["entity_type"] == "player" {
                continue;
            }
            assert!(crate::relay::handlers::ship_world::plot_at(&plots, [p[0], p[1], p[2]]).is_none(), "{} stands on a plot at {p:?}", e["entity_type"]);
        }
        for c in &crew {
            let p: Vec<f64> = c["position"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect();
            let name = c["components"]["name"].as_str().unwrap_or("?");
            assert!(p[0] >= commons.0 && p[0] <= commons.2 && p[2] >= commons.1 && p[2] <= commons.3, "{name} is not in the Commons: {p:?}");
        }

        // Every place, visited in the world itself: at a spot of
        // the place that is in no smaller room (the Commons' middle is clear of its mess hall and
        // recreation room; General Services' is in its barracks).
        let own_street = ship_plots.door_zones.iter().find(|(p, _)| p == "r0-33-0").map(|(_, z)| z.clone()).expect("r0-33-0's street");
        let spine = humanity_ship::ring_plots::SPINE_ID;
        let (street_room, spine_room) = {
            let mut world = state.game_world.write().await;
            let id = world.find_player_entity(&walker_key).expect("the walker is in the world");
            let rooms_now = world.rooms.clone();
            for r in rooms_now.iter().filter(|r| crate::relay::handlers::ship_world::is_quest_place(r)) {
                let spot = (1..10)
                    .flat_map(|i| (1..10).map(move |j| (i, j)))
                    .map(|(i, j)| crate::relay::handlers::ship_world::room_point(r, Some((r.size[0] * i as f32 / 10.0, r.size[2] * j as f32 / 10.0))))
                    .find(|p| world.room_for_position(*p).is_some_and(|got| got.id == r.id))
                    .unwrap_or_else(|| panic!("{} has a spot in no smaller room", r.id));
                let got = world.quest_step_at(id, spot).0.unwrap_or_else(|| panic!("no quest progress in {}", r.id));
                assert_eq!(got.step_id, r.id);
            }
            let find = |id: &str| rooms_now.iter().find(|r| r.id == id).cloned().unwrap_or_else(|| panic!("the room {id}"));
            (find(&own_street), find(spine))
        };
        // From their door into their own street, out onto Main Street, and home.
        let door = game_spawn_on("r0-33-0");
        let street_at = crate::relay::handlers::ship_world::room_point(&street_room, None);
        let spine_at = [street_at[0], street_at[1], spine_room.position[2] + spine_room.size[2] * 0.5];
        // (where, the room, the quest's last step, whether stepping in counts a visit)
        let walk = [(street_at, own_street.as_str(), false, false), (spine_at, spine, false, false), (door, "home", true, true)];
        // Walked, not jumped (increment 4: the relay corrects a move faster than anyone can go):
        // legs of at most 15 m half a second apart, 30 m/s, under the 31.25 m/s the relay allows.
        let mut at = door;
        for (p, step, last, counts) in walk {
            // Half a second before each walk as between its legs: the relay judges a leg's
            // speed by the time since the last one.
            tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            walk_steps(&mut sock, at, p).await;
            at = p;
            if !counts {
                continue;
            }
            let got = next_game_of(&mut sock, &["game_quest_progress", "game_quest_completed"]).await;
            let got = got.unwrap_or_else(|| panic!("no quest progress for the step into {step} at {p:?}"));
            assert_eq!(got["step_id"], step, "{got}");
            assert_eq!(got["complete"], last, "{got}");
        }

        // A meal from the mess hall's stores, in the STOCKED mode this test was written for (a
        // new server's fleet has been unlimited since 2026-10-04, when a meal leaves the stock
        // alone; the fleet ledger's test below covers that one).
        let (store_id, at) = store.expect("the welcome carries the ship's food stores");
        state.game_world.write().await.fleet_supply = crate::relay::handlers::ship_stores::FleetSupply::Stocked;
        let before = state.game_world.read().await.entities[&store_id].components["meals"].as_f64().unwrap();
        walk_steps(&mut sock, door, [at[0] + 1.0, 1.7, at[2] + 1.0]).await;
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        send_json(&mut sock, serde_json::json!({ "type": "game_interact", "entity_id": store_id, "action": "take_meal" })).await;
        let r = next_game_of(&mut sock, &["game_interact_result"]).await.expect("an answer to take_meal");
        assert_eq!(r["success"], true, "{r}");
        assert_eq!(r["meals_left"].as_f64(), Some(before - 1.0), "{r}");

        sock.close(None).await.ok();
        server.abort();
    }

    /// THE FLEET LEDGER, end to end on a real relay (the operator, 2026-10-04: "the fleet has
    /// unlimited of everything and just track what they player uses and contributes. That way
    /// they can be in the red or black"). A player joins, walks to the mess hall's stores and
    /// takes a meal (served from an unlimited fleet: the stock is not drawn on), gives two
    /// loaves of bread there, and reads their ledger: one meal used, two loaves given, in the
    /// red by the difference. Another player asking for a ledger, even naming the first one's
    /// key, gets only their own (empty); the fleet's totals are refused to them and shown to an
    /// admin; and the admin's switch to the stocked mode changes the running world and is saved,
    /// with the first player's ledger untouched.
    ///
    /// Seen red 2026-10-04 with the fleet ledger's dispatch arm taken out of relay.rs: "no answer
    /// to game_fleet_give" (the message fell through to the ordinary handling, unanswered).
    ///
    /// The 200 ms rate limit reads a clock this test moves by hand (BUG-152). Against the wall
    /// clock, "two gives sent at once" meant "two gives the relay reached within 200 ms", and
    /// between them the relay writes the first give to the database and flushes it to disk:
    /// about 4 ms on an idle machine, 45 ms under a 96-thread CPU load, and on a machine busy
    /// enough past 200 ms, when the second give was let through and this test failed with
    /// nothing wrong in the relay. Now the gives meant to come at once are 0 ms apart however
    /// long the relay takes, and the ones meant to come later are 250 ms apart because the test
    /// says so, not because a sleep ran. Only the limit's clock is the test's: the waits for the
    /// relay's answers keep their 5 s of wall-clock time (`next_game_of`, `wait_until`).
    #[tokio::test]
    async fn the_fleet_ledger_end_to_end() {
        use crate::relay::handlers::ship_stores::FleetSupply;
        let path = plots_db("fleet_ledger");
        let (state, port, server) = relay_on(&path).await;
        let limit_clock = humanity_core::test_clock::ManualClock::new();
        assert!(state.perception_clock.set(limit_clock.clone()).is_ok(), "a new relay has no test clock yet");
        let after_the_limit = || limit_clock.advance(std::time::Duration::from_millis(250));
        let (mut admin, admin_key) = bind_socket(&state, port, [97u8; 32], Some("FleetAdmin"), 1).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let (mut sock, key) = bind_socket(&state, port, [95u8; 32], Some("FleetGiver"), 1).await;
        let (mut other, _) = bind_socket(&state, port, [96u8; 32], Some("FleetOther"), 1).await;
        let w = welcome_after_join(&mut sock, "FleetGiver").await;
        // The Commons' store (since ship homes increment 6 the South Commons has one too).
        let store = w["world_snapshot"]
            .as_array()
            .unwrap()
            .iter()
            .find(|e| e["entity_type"] == "food_store" && e["components"]["store_id"] == "mess-hall-stores")
            .expect("the welcome carries the ship's stores")
            .clone();
        let store_id = store["entity_id"].as_u64().unwrap();
        let at: Vec<f32> = store["position"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap() as f32).collect();
        assert_eq!(state.game_world.read().await.fleet_supply, FleetSupply::Unlimited, "a new server's fleet is unlimited");

        // To the stores from the door, walked in legs of 15 m half a second apart under the
        // relay's speed check. (Until 2026-12-18 two steps, by the seed ship's Commons at (66, 1.7,
        // 40), each short enough to pass; the generated ship's mess hall is 95 m from r0-33-0's door.)
        walk_steps(&mut sock, game_spawn_on("r0-33-0"), [at[0] + 1.0, 1.7, at[2] + 1.0]).await;
        tokio::time::sleep(std::time::Duration::from_millis(300)).await;
        let stock = state.game_world.read().await.entities[&store_id].components["meals"].as_f64().unwrap();

        // A meal: served, a "used" line of a Basic Ration's weight, the stock not drawn on.
        send_json(&mut sock, serde_json::json!({ "type": "game_interact", "entity_id": store_id, "action": "take_meal" })).await;
        let r = next_game_of(&mut sock, &["game_interact_result"]).await.expect("an answer to take_meal");
        assert_eq!(r["success"], true, "{r}");
        assert_eq!((r["supply"].as_str(), r["ledger"]["measure"].as_str()), (Some("unlimited"), Some("kg")), "{r}");
        let meal = r["ledger"]["counts"].as_f64().unwrap();
        assert_eq!(state.game_world.read().await.entities[&store_id].components["meals"].as_f64(), Some(stock), "an unlimited fleet's stock is not drawn on");

        // A give: two loaves of bread, a "contributed" line, and the ledger after it.
        let give = serde_json::json!({ "type": "game_fleet_give", "give_id": "e2e-give-1", "home": "e2e-home", "entity_id": store_id, "item_id": "bread_0", "quantity": 2 });
        send_json(&mut sock, give.clone()).await;
        let g = next_game_of(&mut sock, &["game_fleet_give_result"]).await.expect("no answer to game_fleet_give");
        assert_eq!((g["success"].as_bool(), g["already"].as_bool(), g["quantity"].as_f64()), (Some(true), Some(false), Some(2.0)), "{g}");
        let bread = g["counts"].as_f64().unwrap();
        // Sent again (as a game does when the answer was lost): the same line. (After the
        // 200 ms a player waits between gives, the interaction rate limit.)
        after_the_limit();
        send_json(&mut sock, give).await;
        let again = next_game_of(&mut sock, &["game_fleet_give_result"]).await.expect("an answer to the repeated give");
        assert_eq!((again["already"].as_bool(), &again["counts"]), (Some(true), &g["counts"]), "{again}");
        assert!(again.get("entry_id").is_none(), "no shared row number in the answer: {again}");

        // Two gives 0 ms apart (a double click): the second is turned away by the rate limit
        // and ANSWERED, with its id, so the game sends it again (findings 4 and 13 of the
        // 2026-10-04 review). Seen red 2026-10-04 with the fleet's give gate put back on
        // check_perception_rate, which answers only with a game_error that names no give: "no
        // answer to the second of two gives sent at once".
        after_the_limit();
        for id in ["e2e-fast-1", "e2e-fast-2"] {
            send_json(&mut sock, serde_json::json!({ "type": "game_fleet_give", "give_id": id, "home": "e2e-home", "entity_id": store_id, "item_id": "bread_0", "quantity": 1 })).await;
        }
        let first = next_game_of(&mut sock, &["game_fleet_give_result"]).await.expect("an answer to the first of two gives sent at once");
        let second = next_game_of(&mut sock, &["game_fleet_give_result"]).await.expect("no answer to the second of two gives sent at once");
        let answers = [first, second];
        let fast2 = answers.iter().find(|a| a["give_id"] == "e2e-fast-2").unwrap_or_else(|| panic!("the second is answered by its id: {answers:?}"));
        assert_eq!((fast2["success"].as_bool(), fast2["error"].as_str()), (Some(false), Some("rate_limited")), "{fast2}");
        assert!(state.db.fleet_give_of(&key, "e2e-fast-2").unwrap().is_none(), "a turned-away give writes nothing");

        // The ledger: one meal used, two loaves and then one given, in the red by the difference.
        after_the_limit();
        send_json(&mut sock, serde_json::json!({ "type": "game_fleet_ledger_request" })).await;
        let l = next_game_of(&mut sock, &["game_fleet_ledger"]).await.expect("a ledger");
        let given = bread * 1.5;
        let b = &l["balances"][0];
        assert_eq!(b["used"].as_f64(), Some(meal), "{l}");
        assert!((b["contributed"].as_f64().unwrap() - given).abs() < 1e-6, "{l}");
        assert_eq!(b["standing"], if given > meal { "black" } else { "red" }, "{l}");
        assert_eq!(l["recent"].as_array().map(|a| a.len()), Some(3), "three lines: {l}");

        // Someone else asking, naming the first player's key, gets their own empty ledger.
        send_json(&mut other, serde_json::json!({ "type": "game_fleet_ledger_request", "public_key": key })).await;
        let o = next_game_of(&mut other, &["game_fleet_ledger"]).await.expect("their own ledger");
        assert_eq!((o["recent"].as_array().map(|a| a.len()), o["balances"][0]["used"].as_f64()), (Some(0), Some(0.0)), "only their own: {o}");
        // The fleet's totals: not for them, for the admin.
        send_json(&mut other, serde_json::json!({ "type": "game_fleet_totals_request" })).await;
        let refused = next_game_of(&mut other, &["game_fleet_totals", "game_admin_error"]).await.expect("an answer");
        assert_eq!(refused["type"], "game_admin_error", "{refused}");
        send_json(&mut admin, serde_json::json!({ "type": "game_fleet_totals_request" })).await;
        let t = next_game_of(&mut admin, &["game_fleet_totals", "game_admin_error"]).await.expect("the totals");
        // One player has a ledger, under the three others a sum needs to hide anyone in it:
        // the totals are held back, no sums.
        assert_eq!((t["type"].as_str(), t["players"].as_i64(), t["withheld"].as_bool()), (Some("game_fleet_totals"), Some(1), Some(true)), "{t}");
        assert!(t.get("balances").is_none(), "{t}");

        // The admin switches to the stocked mode: the running world and the saved setting
        // change; the ledger does not.
        send_json(&mut admin, serde_json::json!({ "type": "server_settings_update", "fleet_supply_mode": "stocked" })).await;
        let switched = wait_until(|| async { state.game_world.read().await.fleet_supply == FleetSupply::Stocked }).await;
        assert!(switched, "the running world's stores switched to stocked");
        assert_eq!(state.db.get_server_settings().unwrap().fleet_supply_mode, "stocked", "and it is saved");
        assert_eq!(state.db.fleet_ledger_of(&key, 50).unwrap().1.len(), 3, "the ledger is untouched");

        sock.close(None).await.ok();
        other.close(None).await.ok();
        admin.close(None).await.ok();
        server.abort();
    }

    /// Wait up to 5 s for the next game message (the JSON after "__game__:")
    /// whose type is one of `types`. None when none came.
    async fn next_game_of(sock: &mut TestSocket, types: &[&str]) -> Option<Value> {
        use futures::StreamExt;
        tokio::time::timeout(std::time::Duration::from_secs(5), async {
            while let Some(Ok(msg)) = sock.next().await {
                if let Some(g) = game_of(msg).filter(|g| types.iter().any(|t| g["type"] == *t)) {
                    return Some(g);
                }
            }
            None
        })
        .await
        .ok()
        .flatten()
    }

    /// The game message in a frame: the JSON after "__game__:", or for movement, which comes in bytes,
    /// `{"type": "game_moves", "bytes": [...]}` ([`moves_in`] reads them).
    fn game_of(msg: tokio_tungstenite::tungstenite::Message) -> Option<Value> {
        if let tokio_tungstenite::tungstenite::Message::Binary(b) = &msg {
            return (b.first() == Some(&humanity_core::move_row::KIND)).then(|| serde_json::json!({ "type": "game_moves", "bytes": b.to_vec() }));
        }
        let v: Value = serde_json::from_str(&msg.into_text().ok()?).ok()?;
        serde_json::from_str(v.get("message")?.as_str()?.strip_prefix("__game__:")?).ok()
    }

    /// The rows of a `game_moves` (humanity_core::move_row) as somebody at `near` reads them, each as an object with
    /// how they stand and what they use when it says something.
    fn moves_in(g: &Value, near: [f32; 3]) -> Vec<Value> {
        let bytes: Vec<u8> = g["bytes"].as_array().into_iter().flatten().map(|b| b.as_u64().unwrap() as u8).collect();
        let read = humanity_core::move_row::Reader::default().read(&bytes, near);
        let rows = read.into_iter().map(|(r, _)| {
            let mut m = serde_json::json!({ "player_id": r.player_id, "position": r.position });
            if let Some(stance) = r.stance.to_json() {
                m["stance"] = stance;
            }
            r.doing.write_json(&mut m);
            m
        });
        rows.collect()
    }

    /// The next move of another player this socket, somewhere near `near`, is sent.
    async fn next_move(sock: &mut TestSocket, near: [f32; 3]) -> Option<Value> {
        moves_in(&next_game_of(sock, &["game_moves"]).await?, near).into_iter().next()
    }

    /// How near to where it was a place in a row is, metres (a few millimetres).
    const ROW_M: f32 = 0.005;

    // ── Increment 4: getting around at ship scale ─────────────────────────────

    /// A game's position update to `p` as a game of increment 4 sends it: with the newest
    /// correction it applied (`correction`).
    async fn step_applied(sock: &mut TestSocket, p: [f32; 3], applied: u64) {
        send_json(sock, serde_json::json!({ "type": "game_position_update", "position": p, "rotation": [0.0, 0.0, 0.0, 1.0], "velocity": [0.0, 0.0, 0.0], "timestamp": 1.0, "correction": applied })).await;
    }

    /// AN OVERSIZED JUMP IS CORRECTED, AND THE NEXT MOVE REACHES THE OTHERS, on a real relay: a
    /// step from the door is passed on to the other player; a 60 m jump (more than anyone can go
    /// in one update) is answered to the jumper with `game_position_correction` naming where the
    /// relay holds them, nothing of it reaches the other player, and the relay still holds the
    /// jumper at their step; their next update, which says it applied the correction, is passed
    /// on: corrected, never frozen.
    ///
    /// Seen red 2026-10-04 with the relay's judging put back to the increment 3 rule (refuse past
    /// 100 m without a word, take anything else): "no correction for a 60.0 m jump; the relay holds
    /// them at [53.5, 1.7, 101.0]" (the rule took the 60 m jump).
    #[tokio::test]
    async fn an_oversized_jump_is_corrected_and_the_next_move_reaches_the_others() {
        let path = plots_db("speed_check");
        let (state, port, server) = relay_on(&path).await;
        let (mut a, a_key) = bind_socket(&state, port, [101u8; 32], Some("JumpA"), 1).await;
        let (mut b, _) = bind_socket(&state, port, [102u8; 32], Some("WatchB"), 1).await;
        welcome_after_join(&mut a, "JumpA").await;
        welcome_after_join(&mut b, "WatchB").await;
        let door = relay_position(&state, &a_key).await;
        let step = [door[0], door[1], door[2] + 0.5];
        step_applied(&mut a, step, 0).await;
        let seen = next_move(&mut b, step).await.expect("the other player sees the step");
        assert!(dist_v(&seen["position"], step) < ROW_M, "{seen}");

        let far = [step[0], step[1], step[2] + 60.0];
        step_applied(&mut a, far, 0).await;
        let c = next_game_of(&mut a, &["game_position_correction"]).await;
        let held_now = relay_position(&state, &a_key).await;
        let c = c.unwrap_or_else(|| panic!("no correction for a 60.0 m jump; the relay holds them at {held_now:?}"));
        assert_eq!(c["position"], serde_json::json!(step), "the correction names where the relay holds them: {c}");
        assert_eq!(c["seq"], 1);
        assert_eq!(c["reason"], "too_fast");
        let leaked: Vec<Value> = game_messages_for(&mut b, 400).await.into_iter().flat_map(|g| moves_in(&g, far)).filter(|m| dist_v(&m["position"], far) < 1.0).collect();
        assert!(leaked.is_empty(), "the jump reached the other player: {leaked:?}");
        assert!(dist(relay_position(&state, &a_key).await, step) < 1e-3, "the relay holds the jumper where they stepped");

        // The game stood back at its step, and says so: its next move is passed on.
        let next = [step[0] + 0.5, step[1], step[2]];
        step_applied(&mut a, next, 1).await;
        let seen = next_move(&mut b, next).await.expect("the move after the correction reaches the other player");
        assert!(dist_v(&seen["position"], next) < ROW_M, "{seen}");

        a.close(None).await.ok();
        b.close(None).await.ok();
        server.abort();
    }

    /// A PLAYER'S STANCE REACHES THE OTHERS, CLAMPED (character animation rung 2a, 2026-11-09;
    /// humanity_core::stance), on a real relay: a step sent crouching in the air (`"stance": 129`)
    /// reaches the other player with that stance; a step sent standing (no field, as an older app
    /// sends it) reaches them with no field at all, the same message as before; and a stance that
    /// is not one (`999`, a string) is passed on as standing, never as sent.
    /// Seen red 2026-11-09 with the relay's update built without the stance: "the crouch reaches the
    /// other player" (left: Null, right: Number(129)).
    #[tokio::test]
    async fn a_players_stance_reaches_the_others_clamped() {
        let path = plots_db("stance");
        let (state, port, server) = relay_on(&path).await;
        let (mut a, a_key) = bind_socket(&state, port, [111u8; 32], Some("CrouchA"), 1).await;
        let (mut b, _) = bind_socket(&state, port, [112u8; 32], Some("WatchB"), 1).await;
        welcome_after_join(&mut a, "CrouchA").await;
        welcome_after_join(&mut b, "WatchB").await;
        let door = relay_position(&state, &a_key).await;
        let mut at = door;
        for (sent, seen_as) in [(Some(serde_json::json!(129)), Some(129)), (None, None), (Some(serde_json::json!(999)), None), (Some(serde_json::json!("1")), None), (Some(serde_json::json!(1)), Some(1))] {
            at[2] += 0.3;
            let mut msg = serde_json::json!({ "type": "game_position_update", "position": at, "rotation": [0.0, 0.0, 0.0, 1.0], "velocity": [0.0, 0.0, 0.0], "timestamp": 1.0, "correction": 0 });
            if let Some(s) = &sent {
                msg["stance"] = s.clone();
            }
            send_json(&mut a, msg).await;
            let seen = next_move(&mut b, at).await.expect("the other player sees the step");
            assert!(dist_v(&seen["position"], at) < ROW_M, "the step as sent, {at:?}: {seen}");
            match seen_as {
                Some(n) => assert_eq!(seen["stance"], serde_json::json!(n), "the crouch reaches the other player (sent {sent:?})"),
                None => assert!(seen.get("stance").is_none(), "standing, or a stance that is not one ({sent:?}), goes as no field: {seen}"),
            }
        }
        a.close(None).await.ok();
        b.close(None).await.ok();
        server.abort();
    }

    /// A PLAYER'S PITCH AND ACT REACH THE OTHERS, CLAMPED (character animation rung 2b, 2026-11-10;
    /// humanity_core::stance::Doing), on a real relay: a step sent looking down 30 degrees while
    /// seated (`"act": ["chair_seat", 1]`) reaches the other player with both; a step sent idle (no
    /// fields, as an older app sends it) reaches them with neither; an anchor the shipped game does
    /// not know, a phase out of range and a pitch past straight up are dropped or clamped, never
    /// passed on as sent.
    /// Seen red 2026-11-10 with the relay's update built without them (the Doing read but not
    /// written into the update): "the pitch reaches the other player (sent Some(Number(-30)))"
    /// (left: Null, right: Number(-30)).
    #[tokio::test]
    async fn a_players_pitch_and_act_reach_the_others_clamped() {
        let path = plots_db("doing");
        let (state, port, server) = relay_on(&path).await;
        let (mut a, a_key) = bind_socket(&state, port, [113u8; 32], Some("SitA"), 1).await;
        let (mut b, _) = bind_socket(&state, port, [114u8; 32], Some("WatchB2"), 1).await;
        welcome_after_join(&mut a, "SitA").await;
        welcome_after_join(&mut b, "WatchB2").await;
        let door = relay_position(&state, &a_key).await;
        let mut at = door;
        let cases: [(Option<Value>, Option<Value>, Option<i64>, Option<Value>); 5] = [
            (Some(serde_json::json!(-30)), Some(serde_json::json!(["chair_seat", 1])), Some(-30), Some(serde_json::json!(["chair_seat", 1]))),
            (None, None, None, None),
            (Some(serde_json::json!(200)), Some(serde_json::json!(["throne", 1])), Some(89), None),
            (Some(serde_json::json!("12")), Some(serde_json::json!(["ladder_climb", 7])), None, None),
            (None, Some(serde_json::json!(["ladder_climb", 0])), None, Some(serde_json::json!(["ladder_climb", 0]))),
        ];
        for (pitch, act, pitch_seen, act_seen) in cases {
            at[2] += 0.3;
            let mut msg = serde_json::json!({ "type": "game_position_update", "position": at, "rotation": [0.0, 0.0, 0.0, 1.0], "velocity": [0.0, 0.0, 0.0], "timestamp": 1.0, "correction": 0 });
            if let Some(p) = &pitch {
                msg["pitch"] = p.clone();
            }
            if let Some(x) = &act {
                msg["act"] = x.clone();
            }
            send_json(&mut a, msg).await;
            let seen = next_move(&mut b, at).await.expect("the other player sees the step");
            assert!(dist_v(&seen["position"], at) < ROW_M, "the step as sent, {at:?}: {seen}");
            match pitch_seen {
                Some(n) => assert_eq!(seen["pitch"], serde_json::json!(n), "the pitch reaches the other player (sent {pitch:?})"),
                None => assert!(seen.get("pitch").is_none(), "level, or a pitch that is not one ({pitch:?}), goes as no field: {seen}"),
            }
            match &act_seen {
                Some(x) => assert_eq!(&seen["act"], x, "the act reaches the other player (sent {act:?})"),
                None => assert!(seen.get("act").is_none(), "no act, an unknown anchor or a phase out of range ({act:?}) goes as no field: {seen}"),
            }
        }
        a.close(None).await.ok();
        b.close(None).await.ok();
        server.abort();
    }

    fn dist_v(v: &Value, p: [f32; 3]) -> f32 {
        let a: Vec<f32> = v.as_array().map(|a| a.iter().filter_map(|x| x.as_f64()).map(|x| x as f32).collect()).unwrap_or_default();
        if a.len() != 3 {
            return f32::INFINITY;
        }
        dist([a[0], a[1], a[2]], p)
    }

    /// GAME MESSAGES GO ONLY TO THE PLAYERS WHO HAVE THE MOVER IN VIEW, never to a socket that
    /// is only chatting: with a 10 m view, the players at the two front doors (16 m apart, back to back) are
    /// sent nothing of each other's steps, and the chatting socket nothing at all; once the view
    /// is the shipped 250 m, the next step brings the mover into the other's view (sent whole,
    /// `game_in_view`) and its moves follow, while the chatting socket still gets none.
    ///
    /// Seen red 2026-10-04 with delivery put back to the increment 3 way (every game message to
    /// every socket): "a player 99 m away, out of view, was sent the step: [Object {\"player_id\":
    /// Number(20), ...}]".
    #[tokio::test]
    async fn game_moves_go_only_to_the_players_who_have_them_in_view() {
        let path = plots_db("in_view");
        let (state, port, server) = relay_on(&path).await;
        let view = |in_m: f32, out_m: f32| {
            let state = state.clone();
            async move {
                let mut world = state.game_world.write().await;
                (world.rules.delivery.in_view_m, world.rules.delivery.out_of_view_m) = (in_m, out_m);
            }
        };
        view(10.0, 12.0).await;
        let (mut a, _) = bind_socket(&state, port, [103u8; 32], Some("ViewA"), 1).await;
        let (mut b, b_key) = bind_socket(&state, port, [104u8; 32], Some("ViewB"), 1).await;
        let (mut chat, _) = bind_socket(&state, port, [105u8; 32], Some("OnlyChat"), 1).await;
        // ViewB lets everybody know who they are (handlers/names_shown.rs).
        send_json(&mut b, serde_json::json!({ "type": "reach_set", "settings": { "name": "anyone" } })).await;
        welcome_after_join(&mut a, "ViewA").await;
        welcome_after_join(&mut b, "ViewB").await;
        let door_b = relay_position(&state, &b_key).await;
        step_applied(&mut b, [door_b[0], door_b[1], door_b[2] + 0.5], 0).await;
        let to_a: Vec<Value> = game_messages_for(&mut a, 600).await.into_iter().filter(|g| g["type"] == "game_moves").collect();
        assert!(to_a.is_empty(), "a player 16 m away, out of view, was sent the step: {to_a:?}");
        let to_chat: Vec<Value> = game_messages_for(&mut chat, 300).await.into_iter().filter(|g| g["type"] == "game_moves" || g["type"] == "game_npc_update").collect();
        assert!(to_chat.is_empty(), "a socket that is only chatting was sent game moves: {to_chat:?}");

        view(250.0, 300.0).await;
        let next = [door_b[0], door_b[1], door_b[2] + 1.0];
        step_applied(&mut b, next, 0).await;
        // (Some of the crew are in view now too.)
        let came = loop {
            let came = next_game_of(&mut a, &["game_in_view"]).await.expect("the mover came into view, whole, with its name");
            if came["entity"]["components"]["name"] == "ViewB" {
                break came;
            }
        };
        // And who it is (2026-10-10), so a player who blocked them can leave them undrawn: some 60 letters, never the whole key.
        assert_eq!(came["entity"]["components"]["is"], serde_json::json!(humanity_protocol::did::WhoIs::of(&b_key)), "and who it is: {came}");
        assert!(!came.to_string().contains(&b_key), "the whole key goes to whoever asks for it: {came}");
        let moved = next_move(&mut a, next).await.expect("and its move followed");
        // To within what a row keeps (humanity_core::move_row).
        assert!(dist_v(&moved["position"], next) < ROW_M, "its move followed to {}, not {next:?}", moved["position"]);
        let to_chat: Vec<Value> = game_messages_for(&mut chat, 300).await.into_iter().filter(|g| g["type"] == "game_moves").collect();
        assert!(to_chat.is_empty(), "the chatting socket still gets no moves: {to_chat:?}");

        for mut s in [a, b, chat] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// JOINING AGAIN ON THE SAME SOCKET MOVES NOBODY FURTHER (the review of increment 4, M4).
    /// Every `game_join` that found the player still in the world counted as a reconnect: one
    /// move as far as the time since their last update allowed, on top of the allowance the same
    /// time had refilled, and a pending correction forgiven. A modified game could send
    /// `game_join` again on its live socket every few seconds and jump about 138 m each time,
    /// or shrug off a correction. Only a reconnect earns that now: the relay held the player for
    /// the grace after their socket dropped, or a new socket took their seat. A join on the
    /// socket that already holds it is welcomed again and changes nothing about how fast they
    /// may move. A real reconnect still may move as far as the time away allows.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "a 60 m move after joining again on the same
    /// socket was taken: the relay holds them at [53.5, 1.7, 100.5]".
    #[tokio::test]
    async fn joining_again_on_the_same_socket_moves_nobody_further() {
        use crate::relay::relay::RelayState;
        let path = plots_db("join_again");
        let db = crate::relay::storage::Storage::open_sharing(&path);
        let mut st = RelayState::new(db);
        st.features = Features::default();
        st.reconnect_grace = std::time::Duration::from_secs(90);
        let state = std::sync::Arc::new(st);
        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });
        let (mut a, key) = bind_socket(&state, port, [110u8; 32], Some("JoinAgain"), 1).await;
        welcome_after_join(&mut a, "JoinAgain").await;
        let door = relay_position(&state, &key).await;
        // 2.5 s standing still, then the same socket joins again.
        tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
        let w = welcome_after_join(&mut a, "JoinAgain").await;
        assert_eq!(w["rejoin"], serde_json::json!(true), "the relay found them in the world");
        // 60 m off along Main Street, where everyone may walk: in a home no step would be taken, whatever its length (home_doors.rs).
        let across = -5.75 - door[2];
        let far = [door[0] + (60.0f32 * 60.0 - across * across).sqrt(), door[1], door[2] + across];
        step_applied(&mut a, far, 0).await;
        let c = next_game_of(&mut a, &["game_position_correction"]).await;
        let held = relay_position(&state, &key).await;
        assert!(c.is_some(), "a 60 m move after joining again on the same socket was taken: the relay holds them at {held:?}");
        assert!(dist(held, door) < 1e-3, "and holds them at their door");

        // A real reconnect: the socket drops, and 2.5 s later a new one joins inside the grace.
        a.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 0 }).await, "the socket closed");
        tokio::time::sleep(std::time::Duration::from_millis(2500)).await;
        let (mut b, _) = bind_socket(&state, port, [110u8; 32], Some("JoinAgain"), 1).await;
        let w = welcome_after_join(&mut b, "JoinAgain").await;
        assert_eq!(w["rejoin"], serde_json::json!(true), "a reconnect inside the grace");
        step_applied(&mut b, far, 1).await;
        let moved = wait_until(|| async { dist(relay_position(&state, &key).await, far) < 1e-3 }).await;
        assert!(moved, "after 2.5 s away a reconnect's 60 m first move was not taken: the relay holds them at {:?}", relay_position(&state, &key).await);
        b.close(None).await.ok();
        server.abort();
    }

    /// AN INTERACTION GOES TO THE PLAYERS WHO SEE IT, NOT TO EVERY SOCKET (the review of
    /// increment 4, P5). `game_entity_interacted` names the player and the thing they used,
    /// which stands within 5 m of them, so it says where they are; it went to every socket on the
    /// server, chat-only ones included, while the design notes said nothing positional does any
    /// more. Now it goes to the players who have the actor in view, and to the actor.
    ///
    /// Seen red 2026-10-04 on the code before the fix: "a socket that is only chatting was told who
    /// used what, and so where they stand: [Object {\"action\": String(\"talk\"), \"dialog_line\":
    /// String(\"[CB-7] Tables wiped. Resuming patrol.\"), \"entity_id\": Number(16), \"player_key\":
    /// String(\"46d77a6b...\"), \"speaker\": String(\"CB-7\"), \"type\": String(\"game_entity_interacted\")}]".
    #[tokio::test]
    async fn an_interaction_goes_only_to_the_players_who_see_it() {
        let path = plots_db("interacted");
        let (state, port, server) = relay_on(&path).await;
        let (mut a, a_key) = bind_socket(&state, port, [111u8; 32], Some("TalkA"), 1).await;
        let (mut b, b_key) = bind_socket(&state, port, [112u8; 32], Some("SeeB"), 1).await;
        let (mut chat, _) = bind_socket(&state, port, [113u8; 32], Some("OnlyChatC"), 1).await;
        welcome_after_join(&mut a, "TalkA").await;
        welcome_after_join(&mut b, "SeeB").await;
        // Stand A beside a crew member, in the relay's own world (nothing walks there), and B 20 m
        // off, in view (since 2026-12-19 the plots stand 74 m apart, and B's own plot, where B
        // arrives, is out of view of the crew in the shared places).
        let crew = {
            let mut w = state.game_world.write().await;
            let (crew_id, at) = w.entities.iter().find(|(_, e)| e.components.get("chore_agent").is_some() && e.components.get("interactable").and_then(|i| i.as_bool()) == Some(true)).map(|(id, e)| (*id, e.position)).expect("a crew member");
            let id = w.find_player_entity(&a_key).expect("A in the world");
            w.update_position(id, [at[0] + 1.0, at[1], at[2]], [0.0, 0.0, 0.0, 1.0]);
            let bid = w.find_player_entity(&b_key).expect("B in the world");
            w.update_position(bid, [at[0] + 20.0, at[1], at[2]], [0.0, 0.0, 0.0, 1.0]);
            crew_id
        };
        let _ = game_messages_for(&mut chat, 200).await;
        send_json(&mut a, serde_json::json!({ "type": "game_interact", "entity_id": crew, "action": "talk" })).await;
        let to_b = next_game_of(&mut b, &["game_entity_interacted"]).await;
        assert!(to_b.is_some(), "the player who has them in view was not told");
        let to_chat: Vec<Value> = game_messages_for(&mut chat, 600).await.into_iter().filter(|g| g["type"] == "game_entity_interacted").collect();
        assert!(to_chat.is_empty(), "a socket that is only chatting was told who used what, and so where they stand: {to_chat:?}");
        for mut s in [a, b, chat] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// Every game message a socket receives in the next `ms` milliseconds.
    async fn game_messages_for(sock: &mut TestSocket, ms: u64) -> Vec<Value> {
        use futures::StreamExt;
        let mut out = Vec::new();
        let _ = tokio::time::timeout(std::time::Duration::from_millis(ms), async {
            while let Some(Ok(msg)) = sock.next().await {
                out.extend(game_of(msg));
            }
        })
        .await;
        out
    }

    /// A join naming ANOTHER ship is refused at the join (the second review
    /// of 1b): `game_join_denied`, reason "other_ship", the one plain sentence
    /// and this relay's ship, and NOTHING spawned or broadcast (it used to be
    /// spawned, welcomed, and seen by everyone to join and leave at once).
    /// Only a join naming THIS ship holds a plot: one naming none (a scripted
    /// player that did not ask /api/server-info, which names the ship too) is
    /// a guest in the Commons, so test bots no longer fill the ship for good.
    ///
    /// Seen red 2026-10-03:
    ///  - with the refusal at the join taken out (the 65b3e2c0c relay):
    ///    "no game_join_denied for PlotOtherShip; game messages seen:
    ///    [\"game_player_joined\", \"game_welcome\", \"game_player_joined\"]";
    ///  - with a join naming no ship claiming a plot (the 65b3e2c0c rule):
    ///    "a join naming no ship holds a plot: Some(\"r0-30-0\")".
    #[tokio::test]
    async fn a_join_naming_another_ship_is_refused_and_only_this_ship_holds_a_plot() {
        let path = plots_db("other_ship");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let ours = our_ship_hash();
        let (mut watcher, _) = bind_socket(&state, port, [91u8; 32], Some("PlotWatcher"), 1).await;
        let (mut other, other_key) = bind_socket(&state, port, [92u8; 32], Some("PlotOtherShip"), 1).await;
        let (mut script, script_key) = bind_socket(&state, port, [93u8; 32], Some("PlotScripted"), 1).await;
        let (mut right, _) = bind_socket(&state, port, [96u8; 32], Some("PlotRightShip"), 1).await;
        let w = welcome_after_join(&mut watcher, "PlotWatcher").await;
        assert_eq!(welcome_plot(&w).as_deref(), Some(ids[0].as_str()), "the watcher's game holds the first plot");

        let (denied, seen) =
            game_reply_after_join(&mut other, "PlotOtherShip", serde_json::json!({ "ship_hash": "0123456789abcdef" }), "game_join_denied").await;
        let denied = denied.unwrap_or_else(|| panic!("no game_join_denied for PlotOtherShip; game messages seen: {seen:?}"));
        assert_eq!(denied["reason"], "other_ship");
        assert_eq!(denied["message"], humanity_ship::ship_structure::OTHER_SHIP_SENTENCE);
        assert_eq!(denied["ship"]["hash"], ours.as_str(), "it names this relay's ship, so the game can say why");
        assert!(state.game_world.read().await.find_player_entity(&other_key).is_none(), "nothing was spawned for it");
        let heard = game_messages_for(&mut watcher, 800).await;
        let phantom: Vec<&Value> = heard
            .iter()
            .filter(|g| (g["type"] == "game_in_view" && g["entity"]["entity_type"] == "player") || g["type"] == "game_player_joined" || g["type"] == "game_player_left")
            .collect();
        assert!(phantom.is_empty(), "the others heard of a join that was refused: {phantom:?}");

        // No ship named: a guest, no plot claimed.
        let w = welcome_after_join_with(&mut script, "PlotScripted", serde_json::json!({ "ship_hash": null, "home_spawn": null })).await;
        assert_eq!(welcome_plot(&w), None, "a join naming no ship holds a plot: {:?}", welcome_plot(&w));
        let at = relay_position(&state, &script_key).await;
        assert!(on_an_arrival_spot(&state, at).await, "by the first town's map, at {at:?}");
        // So the next plot is still free for a game naming this ship.
        let w = welcome_after_join(&mut right, "PlotRightShip").await;
        assert_eq!(welcome_plot(&w).as_deref(), Some(ids[1].as_str()), "the right ship gets the next plot, still free");

        // /api/server-info names the same ship, for clients that draw none.
        let info = crate::relay::api::get_server_info(axum::extract::State(state.clone())).await.0;
        assert_eq!(info.ship, w["ship"], "server-info names the ship every welcome names");

        for mut s in [watcher, other, script, right] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// WHO WAKES AFTER A DEATH IS TOLD OF AS WAKING, so whoever is near sees the burst of light
    /// (docs/design/game-setting-and-intro.md 2.1): the join a respawn makes says so to the others, and neither a
    /// first join nor that of somebody who only comes in where they live does.
    #[tokio::test]
    async fn the_others_hear_that_somebody_woke_and_not_that_somebody_came() {
        let path = plots_db("woke");
        let (state, port, server) = relay_on(&path).await;
        // Guests all. Whoever comes in stands in the Commons, and whoever wakes at General Services' respawner, out of view
        // of each other: so each has a watcher of their own, who came the same way and stands where they do. Each pair comes
        // from an address of its own, since one address may sign up five new people an hour (`bind_socket_from`).
        let guest = |wake: &Value| serde_json::json!({ "ship_hash": null, "home_spawn": null, "wake": wake });
        let mut heard = Vec::new();
        for (seed, name, wake) in [(102u8, "WokeComes", Value::Null), (103, "WokeRests", serde_json::json!({ "place": "town-centre", "rest": true })), (104, "WokeWakes", serde_json::json!({ "place": "town-centre" }))] {
            let from = format!("203.0.113.{seed}");
            let (mut watcher, _) = bind_socket_from(&state, port, [seed + 10; 32], Some(&format!("{name}Watcher")), 1, Some(&from)).await;
            welcome_after_join_with(&mut watcher, &format!("{name}Watcher"), guest(&wake)).await;
            let (mut sock, _) = bind_socket_from(&state, port, [seed; 32], Some(name), 1, Some(&from)).await;
            send_json(&mut sock, serde_json::json!({ "type": "reach_set", "settings": { "name": "anyone" } })).await;
            welcome_after_join_with(&mut sock, name, guest(&wake)).await;
            let told = game_messages_for(&mut watcher, 800).await;
            let joined = told.iter().find(|g| g["type"] == "game_player_joined" && g["name"] == name);
            heard.push((name, joined.unwrap_or_else(|| panic!("the watcher never heard of {name}: {told:?}"))["woke"].clone()));
            sock.close(None).await.ok();
            watcher.close(None).await.ok();
        }
        assert_eq!(heard, vec![("WokeComes", false.into()), ("WokeRests", false.into()), ("WokeWakes", true.into())]);
        server.abort();
    }

    /// Every welcome says whether the relay found the player still in the
    /// world (`rejoin`), so the game knows when to stand where the relay
    /// holds it (engine/home_plot.rs `stand_where_held`). A first join, and
    /// a join after a deliberate `game_leave` (solo play, Dev travel), are
    /// fresh spawns; a join inside the reconnect grace after the socket
    /// dropped is a rejoin of the same entity.
    ///
    /// Seen red 2026-10-03 with the `rejoin` field taken out of the welcome
    /// (the 65b3e2c0c relay): "a first join is a fresh spawn: left: Null, right:
    /// Bool(false)".
    #[tokio::test]
    async fn a_welcome_says_whether_the_relay_kept_the_player() {
        use crate::relay::relay::RelayState;
        let path = plots_db("rejoin_flag");
        let db = crate::relay::storage::Storage::open_sharing(&path);
        let mut st = RelayState::new(db);
        st.features = Features::default();
        st.reconnect_grace = std::time::Duration::from_secs(90);
        let state = std::sync::Arc::new(st);
        let app = crate::relay::build_router(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let _ = state.own_names.set(crate::relay::audience::OwnNames::loopback(listener.local_addr().unwrap())); // the names it answers to (audience.rs)
        let server = tokio::spawn(async move {
            let _ = axum::serve(listener, app.into_make_service_with_connect_info::<std::net::SocketAddr>()).await;
        });

        let (mut a, key) = bind_socket(&state, port, [97u8; 32], Some("PlotRejoin"), 1).await;
        let w = welcome_after_join(&mut a, "PlotRejoin").await;
        assert_eq!(w["rejoin"], serde_json::json!(false), "a first join is a fresh spawn");
        let first = w["player_id"].clone();

        // Stepping out on purpose and back in: a fresh spawn, a new entity.
        send_json(&mut a, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&key).is_none() }).await, "the leave took them out");
        let w = welcome_after_join(&mut a, "PlotRejoin").await;
        assert_eq!(w["rejoin"], serde_json::json!(false), "a join after a game_leave is a fresh spawn");
        assert_ne!(w["player_id"], first, "a new entity");
        let second = w["player_id"].clone();

        // The socket drops; a new one joins inside the grace: the same entity.
        a.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 0 }).await, "the socket closed");
        assert!(state.game_world.read().await.find_player_entity(&key).is_some(), "held for the grace");
        let (mut b, _) = bind_socket(&state, port, [97u8; 32], Some("PlotRejoin"), 1).await;
        let w = welcome_after_join(&mut b, "PlotRejoin").await;
        assert_eq!(w["rejoin"], serde_json::json!(true), "a join inside the grace is a rejoin");
        assert_eq!(w["player_id"], second, "of the same entity");

        b.close(None).await.ok();
        server.abort();
    }

    /// An admin gives a player's plot back from Server Settings
    /// (`game_release_plot`, the in-app control the second review asked for):
    /// refused for a non-admin, refused while the holder is in the world (two
    /// homes would stand on one plot), and once they have left the plot goes
    /// to the next player who joins without one.
    ///
    /// Seen red 2026-10-03 with the `game_release_plot` dispatch taken out
    /// (nothing answered it, the 65b3e2c0c relay): "a non-admin's release is refused with a reason: None".
    #[tokio::test]
    async fn an_admin_releases_a_plot_for_the_next_player() {
        let path = plots_db("release");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let (mut admin, admin_key) = bind_socket(&state, port, [98u8; 32], Some("PlotAdmin"), 1).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let (mut holder, holder_key) = bind_socket(&state, port, [99u8; 32], Some("PlotHolder"), 1).await;
        let (mut nobody, _) = bind_socket(&state, port, [100u8; 32], Some("PlotNobody"), 1).await;
        let (mut next, _) = bind_socket(&state, port, [101u8; 32], Some("PlotNext"), 1).await;
        assert_eq!(welcome_plot(&welcome_after_join(&mut holder, "PlotHolder").await).as_deref(), Some(ids[0].as_str()));
        let release = serde_json::json!({ "type": "game_release_plot", "target": holder_key });

        send_json(&mut nobody, release.clone()).await;
        let r = next_game_of(&mut nobody, &["game_admin_error", "game_admin_notice"]).await;
        assert!(r.as_ref().is_some_and(|r| r["type"] == "game_admin_error"), "a non-admin's release is refused with a reason: {r:?}");

        send_json(&mut admin, release.clone()).await;
        let r = next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await.expect("an answer");
        assert_eq!(r["type"], "game_admin_error", "refused while the holder is in the world: {r}");
        assert!(r["message"].as_str().unwrap_or("").contains("in the world"), "{r}");

        send_json(&mut holder, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&holder_key).is_none() }).await);
        send_json(&mut admin, release.clone()).await;
        let r = next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await.expect("an answer");
        assert_eq!(r["type"], "game_admin_notice", "{r}");
        assert!(r["message"].as_str().unwrap_or("").contains(&format!("Released the home at {}", plain_address(&ids[0]))), "{r}");
        // The freed plot goes to the next player, not the second plot.
        let got = welcome_plot(&welcome_after_join(&mut next, "PlotNext").await);
        assert_eq!(got.as_deref(), Some(ids[0].as_str()), "the next player gets the released plot");
        // Releasing someone who holds none says so.
        send_json(&mut admin, release).await;
        let r = next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await.expect("an answer");
        assert!(r["message"].as_str().unwrap_or("").contains("has no home"), "{r}");

        for mut s in [admin, holder, nobody, next] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// The third review of 1b, two findings on the admin's release:
    ///  - the holder's key pasted in UPPER case got past "refused while they are in the
    ///    world" (the check compared keys as text, the release decoded them as hex), and
    ///    their plot was handed on while their home stood on it;
    ///  - a plot whose holder's key nobody has any more (their account was erased) could not
    ///    be freed from the app at all. The admin now names a plot by its id, refused the same
    ///    way while its holder is in the world.
    ///
    /// Seen red 2026-10-03 with the a504c5cd9 release (the presence check by the key's text,
    /// no release by plot id): "an upper-case key gets past the in-world refusal:
    /// {\"message\":\"Released plot r0-32-0, held by D7B592A5E68559CC.... The next player to join
    /// without a plot gets it.\",\"type\":\"game_admin_notice\"}".
    #[tokio::test]
    async fn an_admin_releases_by_plot_id_and_no_spelling_of_a_key_gets_past_the_holder_in_the_world() {
        let path = plots_db("release_by_id");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let (mut admin, admin_key) = bind_socket(&state, port, [107u8; 32], Some("PlotIdAdmin"), 1).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let (mut holder, holder_key) = bind_socket(&state, port, [108u8; 32], Some("PlotIdHolder"), 1).await;
        let (mut next, _) = bind_socket(&state, port, [109u8; 32], Some("PlotIdNext"), 1).await;
        assert_eq!(welcome_plot(&welcome_after_join(&mut holder, "PlotIdHolder").await).as_deref(), Some(ids[0].as_str()));
        let answer = |r: Option<Value>| r.expect("an answer");

        // The holder is in the world: refused, however their key is written, or by the plot.
        for target in [holder_key.to_uppercase(), ids[0].clone()] {
            send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": target })).await;
            let r = answer(next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await);
            assert_eq!(r["type"], "game_admin_error", "an upper-case key gets past the in-world refusal: {r}");
            assert!(r["message"].as_str().unwrap_or("").contains("in the world"), "{r}");
        }

        // Out of the world: released by its address alone, and the next player gets it.
        send_json(&mut holder, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&holder_key).is_none() }).await);
        send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": plain_address(&ids[0]).to_lowercase() })).await;
        let r = answer(next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await);
        assert_eq!(r["type"], "game_admin_notice", "{r}");
        assert!(r["message"].as_str().unwrap_or("").contains(&format!("Released the home at {}", plain_address(&ids[0]))), "{r}");
        let got = welcome_plot(&welcome_after_join(&mut next, "PlotIdNext").await);
        assert_eq!(got.as_deref(), Some(ids[0].as_str()), "the next player gets the plot released by its address");
        // A plot nobody holds says so.
        send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": ids[1] })).await;
        let r = answer(next_game_of(&mut admin, &["game_admin_error", "game_admin_notice"]).await);
        assert!(r["message"].as_str().unwrap_or("").contains(&format!("Nobody lives at {}", plain_address(&ids[1]))), "{r}");

        for mut s in [admin, holder, next] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A relay that has no ship (its ship file and the built-in copy both failed to load)
    /// refuses a game's join with its own reason, "no_ship", and the sentence that says so,
    /// not "a different ship from yours" (the third review of 1b). Nothing is spawned. A join
    /// naming no ship (a scripted player) still joins, as a guest with no plot.
    ///
    /// Seen red 2026-10-03 on the a504c5cd9 relay: "a relay with no ship says why:
    /// String(\"other_ship\")".
    #[tokio::test]
    async fn a_relay_with_no_ship_says_so_when_a_game_joins() {
        let path = plots_db("no_ship");
        let (state, port, server) = relay_on(&path).await;
        state.game_world.write().await.ship_plots = Default::default();
        let (mut game, game_key) = bind_socket(&state, port, [110u8; 32], Some("PlotNoShipGame"), 1).await;
        let (mut script, _) = bind_socket(&state, port, [111u8; 32], Some("PlotNoShipScript"), 1).await;
        let (denied, seen) = game_reply_after_join(&mut game, "PlotNoShipGame", serde_json::json!({}), "game_join_denied").await;
        let denied = denied.unwrap_or_else(|| panic!("no game_join_denied for a game on a relay with no ship; game messages seen: {seen:?}"));
        assert_eq!(denied["reason"], "no_ship", "a relay with no ship says why: {:?}", denied["reason"]);
        assert_eq!(denied["message"], humanity_ship::ship_structure::NO_SHIP_SENTENCE);
        assert!(state.game_world.read().await.find_player_entity(&game_key).is_none(), "nothing was spawned for it");
        let w = welcome_after_join_with(&mut script, "PlotNoShipScript", serde_json::json!({ "ship_hash": null, "home_spawn": null })).await;
        assert_eq!(welcome_plot(&w), None, "a scripted player is a guest");

        for mut s in [game, script] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// ROUND 4 of the 1b review (finding 1): a join whose `ship_hash` is EMPTY names no ship
    /// its game draws (the first 1b game sent "" when its own ship had not loaded, on the frame
    /// Enter World was pressed, before the world loaded). It is refused with its own reason,
    /// "no_ship_named", and the sentence that says the joiner's own ship did not load, on a
    /// relay with a ship (it read "a different ship from yours") and on one with none (where
    /// "" equalled the relay's empty hash and the join was taken as this ship's). Nothing is
    /// spawned and no plot is claimed.
    ///
    /// Seen red 2026-10-03 on db551f530: "an empty ship hash is refused as no ship named (a
    /// relay with no ship: false): String(\"other_ship\")".
    #[tokio::test]
    async fn a_join_naming_an_empty_ship_is_refused_on_any_relay() {
        for no_ship in [false, true] {
            let path = plots_db(if no_ship { "empty_hash_none" } else { "empty_hash" });
            let (state, port, server) = relay_on(&path).await;
            if no_ship {
                state.game_world.write().await.ship_plots = Default::default();
            }
            let (mut game, key) = bind_socket(&state, port, [112u8 + no_ship as u8; 32], Some("PlotEmptyHash"), 1).await;
            let (denied, seen) = game_reply_after_join(&mut game, "PlotEmptyHash", serde_json::json!({ "ship_hash": "" }), "game_join_denied").await;
            let denied = denied.unwrap_or_else(|| panic!("no game_join_denied for an empty ship hash (a relay with no ship: {no_ship}); game messages seen: {seen:?}"));
            assert_eq!(denied["reason"], "no_ship_named", "an empty ship hash is refused as no ship named (a relay with no ship: {no_ship}): {:?}", denied["reason"]);
            assert_eq!(denied["message"], humanity_ship::ship_structure::OWN_SHIP_SENTENCE);
            assert!(state.game_world.read().await.find_player_entity(&key).is_none(), "nothing was spawned for it");
            if !no_ship {
                let ship = state.game_world.read().await.ship_plots.ship_id.clone();
                for id in ship_plot_ids() {
                    assert_eq!(state.db.plot_holder(&ship, &id).unwrap(), None, "no plot was claimed for it");
                }
            }
            game.close(None).await.ok();
            server.abort();
        }
    }

    /// ROUND 4 of the 1b review (finding 3): erasing an account while its figure stands in the
    /// world. The erase gave its plot to the next joiner at once, while the holder's figure
    /// still stood on it and their game still drew their home there: two homes on one plot.
    /// Now the erase takes them out of the world and frees the plot in one step, under the
    /// world's lock that every join holds while it claims a plot. And their progress in the
    /// shared world goes with the account (finding 11): taking them out does not write it back.
    ///
    /// Seen red 2026-10-03 on db551f530: "the next player was given p1 while the erased
    /// holder's figure still stands on it".
    #[tokio::test]
    async fn erasing_an_account_in_the_world_takes_its_figure_out_before_its_plot_goes_to_the_next_player() {
        let path = plots_db("erase_in_world");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        let (mut holder, holder_key) = bind_socket(&state, port, [122u8; 32], Some("PlotEraser"), 1).await;
        let w = welcome_after_join(&mut holder, "PlotEraser").await;
        assert_eq!(welcome_plot(&w).as_deref(), Some(ids[0].as_str()), "the holder lives on the first plot");
        send_json(&mut holder, serde_json::json!({ "type": "account_delete", "confirm_name": "PlotEraser" })).await;
        let freed = wait_until(|| async { state.db.plot_holder(&ship, &ids[0]).ok().flatten().is_none() }).await;
        assert!(freed, "the erase gave the plot back");
        let (mut next, _) = bind_socket(&state, port, [123u8; 32], Some("PlotNextOne"), 1).await;
        let wn = welcome_after_join(&mut next, "PlotNextOne").await;
        let present = state.game_world.read().await.find_player_entity(&holder_key).is_some();
        if welcome_plot(&wn).as_deref() == Some(ids[0].as_str()) {
            assert!(!present, "the next player was given {} while the erased holder's figure still stands on it", ids[0]);
        }
        // Their game stepping out afterwards writes no progress back for the erased account
        // (a game_leave of a figure still in the world saves its progress, despawn_player_now).
        send_json(&mut holder, serde_json::json!({ "type": "game_leave" })).await;
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
        assert!(state.db.load_player_progress(&holder_key).unwrap().is_none(), "the erased account's progress was written back");
        holder.close(None).await.ok();
        next.close(None).await.ok();
        server.abort();
    }

    /// ROUND 5 of the 1b review (findings 2 and 4): an account erased while its figure stands
    /// in the world. The relay took the figure out and told everyone with a game_player_left,
    /// which the erasing game reads as somebody else leaving, so it went on showing the shared
    /// world: every update it sent was dropped (the relay has no figure for it), it never
    /// joined again (it thought it was in), and Respawn joined it again, claiming a new plot
    /// for the account just erased. Now the erasing game is told privately, with one sentence
    /// that says how to come back (engine/home_plot.rs `join_denied_sentence`), and nobody
    /// else is.
    ///
    /// Seen red 2026-10-04 on c8b3a8d54: "the erasing game was never told it left the shared
    /// world".
    #[tokio::test]
    async fn erasing_in_the_world_tells_the_erasing_game_it_left() {
        let path = plots_db("erase_tells");
        let (state, port, server) = relay_on(&path).await;
        let (mut holder, _) = bind_socket(&state, port, [124u8; 32], Some("PlotErasedTold"), 1).await;
        let (mut other, _) = bind_socket(&state, port, [125u8; 32], Some("PlotStaysOn"), 1).await;
        welcome_after_join(&mut holder, "PlotErasedTold").await;
        welcome_after_join(&mut other, "PlotStaysOn").await;
        send_json(&mut holder, serde_json::json!({ "type": "account_delete", "confirm_name": "PlotErasedTold" })).await;
        let told = next_game_of(&mut holder, &["game_join_denied"]).await;
        let told = told.unwrap_or_else(|| panic!("the erasing game was never told it left the shared world"));
        assert_eq!(told["reason"], "account_erased");
        assert_eq!(told["message"], humanity_ship::ship_structure::ERASED_SENTENCE);
        let heard = game_messages_for(&mut other, 800).await;
        assert!(
            heard.iter().all(|g| g["type"] != "game_join_denied"),
            "another player was told someone else's account was erased: {heard:?}"
        );
        holder.close(None).await.ok();
        other.close(None).await.ok();
        server.abort();
    }

    /// BUG-135: after an erase the clients stayed connected, so the next automatic reconnect
    /// (every deploy restarts the relay) identified again, registering the erased name again,
    /// and the game joined and claimed a new plot. The erase now ends with `account_erased` to
    /// the erasing account's clients, AFTER the receipt the person reads and after the user
    /// list broadcast (whose arrival would otherwise refill what the client clears), on which
    /// the clients disconnect and redial only when the person presses Connect. Nobody else
    /// hears it, and an erase made outside the world (before Enter World) sends it too.
    ///
    /// Seen red 2026-10-04 on 1c41de3b9 with the message defined but not sent: "the erasing
    /// client was never told to disconnect: [Object {\"peers\": Array [...".
    #[tokio::test]
    async fn an_erase_tells_only_the_erasing_account_to_disconnect() {
        let path = plots_db("erase_disconnect");
        let (state, port, server) = relay_on(&path).await;
        let (mut holder, holder_key) = bind_socket(&state, port, [129u8; 32], Some("EraseLeaves"), 1).await;
        let (mut other, _) = bind_socket(&state, port, [130u8; 32], Some("EraseStays"), 1).await;
        send_json(&mut holder, serde_json::json!({ "type": "account_delete", "confirm_name": "EraseLeaves" })).await;
        let heard = frames_until_quiet(&mut holder, 1500).await;
        let is_receipt = |f: &Value| {
            f["type"] == "system" && f["message"].as_str().is_some_and(|m| m.starts_with("Your account and its data were erased"))
        };
        let receipt = heard.iter().position(is_receipt).unwrap_or_else(|| panic!("no erase receipt: {heard:?}"));
        let erased = heard.iter().position(|f| f["type"] == "account_erased");
        let erased = erased.unwrap_or_else(|| panic!("the erasing client was never told to disconnect: {heard:?}"));
        assert!(erased > receipt, "the signal came before the receipt the person reads");
        assert!(
            heard[erased..].iter().all(|f| f["type"] != "members"),
            "a user list arrived after the signal and refills the roster the client cleared"
        );
        assert_eq!(heard[erased]["to"], holder_key);
        assert_eq!(heard[erased]["partial"], false, "a whole erase was reported as unfinished");
        let others = frames_until_quiet(&mut other, 500).await;
        assert!(others.iter().all(|f| f["type"] != "account_erased"), "another account was told to disconnect: {others:?}");
        holder.close(None).await.ok();
        other.close(None).await.ok();
        server.abort();
    }

    /// Review of BUG-135: an erase where one part fails on the relay (storage/account.rs
    /// `delete_account` records `<table>_FAILED` and goes on with the rest) still ends with
    /// `account_erased`, since leaving is still right, but says `"partial": true`, so the
    /// client tells the person the erase did not finish instead of that Connect signs them up
    /// again as a new account (the old one may still partly exist). Forced here by dropping a
    /// table the erase deletes from.
    ///
    /// Seen red 2026-10-04 on 825aa0af4 with the handler always sending `partial: false`:
    /// "assertion `left == right` failed: an erase with a failed part was reported as finished
    /// / left: Bool(false)".
    #[tokio::test]
    async fn an_erase_with_a_failed_part_says_it_did_not_finish() {
        let path = plots_db("erase_partial");
        let (state, port, server) = relay_on(&path).await;
        let (mut holder, holder_key) = bind_socket(&state, port, [131u8; 32], Some("EraseHalfway"), 1).await;
        state.db.with_conn(|c| c.execute_batch("DROP TABLE friend_codes")).expect("the table drops");
        send_json(&mut holder, serde_json::json!({ "type": "account_delete", "confirm_name": "EraseHalfway" })).await;
        let heard = frames_until_quiet(&mut holder, 1500).await;
        let erased = heard.iter().find(|f| f["type"] == "account_erased");
        let erased = erased.unwrap_or_else(|| panic!("the erasing client was never told to disconnect: {heard:?}"));
        assert_eq!(erased["to"], holder_key);
        assert_eq!(erased["partial"], true, "an erase with a failed part was reported as finished");
        holder.close(None).await.ok();
        server.abort();
    }

    // ── An admin erases another person's data (blocking-and-safe-mode.md 10i) ──

    /// `admin_erase` from `sock`, and every frame it heard until quiet.
    async fn admin_erase_from(sock: &mut TestSocket, target: &str, typed: &str) -> Vec<Value> {
        send_json(sock, serde_json::json!({ "type": "admin_erase", "target": target, "confirm_name": typed })).await;
        frames_until_quiet(sock, 700).await
    }

    // Every log line the relay writes on this test's thread (relay/test_log.rs, shared since BUG-517).
    use crate::relay::test_log::LogLines;

    /// The same rows for two accounts, so their erases can be compared: two messages, a sealed
    /// DM waiting, a task, a "who can reach me" choice, a sealed block list and a friend code.
    fn seed_account(state: &crate::relay::relay::RelayState, key: &str, name: &str) {
        for (n, text) in ["first", "second"].iter().enumerate() {
            state
                .db
                .with_conn(|c| {
                    c.execute(
                        "INSERT INTO messages (msg_type, from_key, from_name, content, timestamp, raw_json) VALUES ('chat', ?1, ?2, ?3, ?4, '{}')",
                        rusqlite::params![key, name, text, 1_000 + n as i64],
                    )
                })
                .expect("a message is stored");
        }
        state.db.mailbox_put(key, "sealed").unwrap();
        state.db.create_task("A task", "", "backlog", "medium", None, key, "").unwrap();
        state.db.set_reach_settings(key, &[("message", "friends")]).unwrap();
        assert!(state.db.keep_block_list(key, "c2VhbGVk", 0).unwrap());
        let in_a_day = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64 + 86_400_000;
        state.db.create_friend_code(key, in_a_day, 1).unwrap();
    }

    /// 10i, the refusals: a plain member, a moderator, the admin themselves, an unknown key, an
    /// admin, the owner and a wrong name are each refused with a `Private` notice of their own
    /// (handlers/account_erase.rs `Refused`), and nothing changes: the target keeps their name,
    /// their membership and their sockets, nobody is told `account_erased` or `admin_erase_done`,
    /// and no erase is remembered. Every case is checked before the test fails, so one run lists
    /// every case that went wrong.
    ///
    /// Seen red 2026-10-10 with `handle_admin_erase` going on to `carry_out` after a refusal
    /// (the notice still sent): "the target was erased by a refused admin_erase".
    #[tokio::test]
    async fn an_admin_erase_that_is_refused_changes_nothing_and_says_why() {
        use crate::relay::handlers::account_erase::Refused;
        let (state, port) = spawn_relay("admin_erase_refused", Features::default()).await;
        let (mut admin, admin_key) = bind_socket(&state, port, [180u8; 32], Some("RefusingAdmin"), 1).await;
        let (mut moderator, mod_key) = bind_socket(&state, port, [181u8; 32], Some("JustAModerator"), 1).await;
        let (mut target, target_key) = bind_socket(&state, port, [182u8; 32], Some("StaysHere"), 1).await;
        state.db.set_role(&admin_key, "admin").unwrap();
        state.db.set_role(&mod_key, "mod").unwrap();
        // Two more staff accounts with no socket: the check reads only the registration and role.
        state.db.register_name("OtherAdmin", "0a0a").unwrap();
        state.db.set_role("0a0a", "admin").unwrap();
        state.db.register_name("TheOwner", "0b0b").unwrap();
        state.db.claim_owner("0b0b", 0).unwrap();
        for sock in [&mut admin, &mut moderator, &mut target] {
            frames_until_quiet(sock, 300).await;
        }
        let mut heard_all = Vec::new();
        let mut wrong = Vec::new();
        let mut expect = |case: &str, heard: Vec<Value>, why: Refused| {
            if !heard.iter().any(|f| f["type"] == "system" && f["message"] == why.words()) {
                wrong.push(format!("{case}: expected {why:?}, heard {heard:?}"));
            }
            heard_all.extend(heard);
        };
        expect("a plain member", admin_erase_from(&mut target, &mod_key, "JustAModerator").await, Refused::NotAnAdmin);
        expect("a moderator", admin_erase_from(&mut moderator, &target_key, "StaysHere").await, Refused::NotAnAdmin);
        expect("themselves", admin_erase_from(&mut admin, &admin_key, "RefusingAdmin").await, Refused::Yourself);
        expect("an unknown key", admin_erase_from(&mut admin, "0c0c", "Nobody").await, Refused::NoAccount);
        expect("an admin", admin_erase_from(&mut admin, "0a0a", "OtherAdmin").await, Refused::AnAdmin);
        // The owner has their own refusal since 2026-11-20 (nobody can erase the owner).
        expect("the owner", admin_erase_from(&mut admin, "0b0b", "TheOwner").await, Refused::TheOwner);
        expect("a name in other letters", admin_erase_from(&mut admin, &target_key, "stayshere").await, Refused::WrongName);
        expect("a different name", admin_erase_from(&mut admin, &target_key, "Stays Here").await, Refused::WrongName);
        let erased_target = state.db.current_name_for_key(&target_key).unwrap().is_none() || !state.db.is_member(&target_key);
        assert!(!erased_target, "the target was erased by a refused admin_erase");
        assert!(wrong.is_empty(), "a refusal was not said as it should be:\n{}", wrong.join("\n"));
        assert!(!state.db.erased_account_remembered(&target_key), "a refused erase was remembered");
        for (key, name) in [(admin_key.as_str(), "RefusingAdmin"), ("0a0a", "OtherAdmin"), ("0b0b", "TheOwner"), (mod_key.as_str(), "JustAModerator")] {
            assert_eq!(state.db.current_name_for_key(key).unwrap().as_deref(), Some(name), "{name} lost their registration");
        }
        assert!(
            heard_all.iter().all(|f| f["type"] != "admin_erase_done" && f["type"] != "account_erased"),
            "a refused erase was answered as done: {heard_all:?}"
        );
        let target_heard = frames_until_quiet(&mut target, 300).await;
        assert!(target_heard.iter().all(|f| f["type"] != "account_erased"), "the target was told to leave: {target_heard:?}");
        assert_eq!(live_count(&state, &target_key).await, 1, "the target's socket went");
        for sock in [&mut admin, &mut moderator, &mut target] {
            sock.close(None).await.ok();
        }
    }

    /// 10i, a success: an admin's erase of someone removes exactly what that person's own erase
    /// removes. Two accounts with the same rows (`seed_account`), both with a home on the ship;
    /// one erases themselves, the admin erases the other, and the two receipts are the same.
    /// Both are then fully gone and remembered. Only the erased person's own sockets (both of
    /// them) are told `account_erased`, last, with `by_admin: true`; the person's own erase
    /// still says `by_admin: false`. The admin is sent `admin_erase_done` with the name they
    /// typed, the receipt and `partial: false`, in exactly those fields; nobody else hears
    /// either. And the relay's log during the admin's erase says that an admin erased an
    /// account, with the counts, and names neither key nor either name.
    ///
    /// Seen red 2026-10-10 with `by_admin: false` sent by `carry_out` for an admin's erase:
    /// "the erased person was not told an admin did it". And with the admin's key and the
    /// target's name put into the log line: "the log of an admin's erase names a key or a name".
    #[tokio::test]
    async fn an_admin_erase_removes_what_the_persons_own_erase_removes_and_tells_only_them() {
        let path = plots_db("admin_erase_done");
        let (state, port, server) = relay_on(&path).await;
        let (mut admin, admin_key) = bind_socket(&state, port, [183u8; 32], Some("ErasingAdmin"), 1).await;
        let (mut own, own_key) = bind_socket(&state, port, [184u8; 32], Some("ErasesSelf"), 1).await;
        let (mut gone, gone_key) = bind_socket(&state, port, [185u8; 32], Some("ErasedByAdmin"), 1).await;
        let (mut gone_too, _) = bind_socket(&state, port, [185u8; 32], Some("ErasedByAdmin"), 2).await;
        let (mut bystander, _) = bind_socket(&state, port, [186u8; 32], Some("JustWatching"), 1).await;
        state.db.set_role(&admin_key, "admin").unwrap();
        welcome_after_join(&mut own, "ErasesSelf").await;
        welcome_after_join(&mut gone, "ErasedByAdmin").await;
        seed_account(&state, &own_key, "ErasesSelf");
        seed_account(&state, &gone_key, "ErasedByAdmin");
        for sock in [&mut admin, &mut own, &mut gone, &mut gone_too, &mut bystander] {
            frames_until_quiet(sock, 300).await;
        }

        // The person's own erase: its receipt sentence holds the counts.
        send_json(&mut own, serde_json::json!({ "type": "account_delete", "confirm_name": "ErasesSelf" })).await;
        let own_heard = frames_until_quiet(&mut own, 1500).await;
        let sentence = own_heard
            .iter()
            .find_map(|f| f["message"].as_str().filter(|m| m.starts_with("Your account and its data were erased")))
            .unwrap_or_else(|| panic!("no receipt for the person's own erase: {own_heard:?}"))
            .to_string();
        let own_counts = sentence["Your account and its data were erased from this server (".len()..sentence.find("). Local data").unwrap()].to_string();
        let own_told = own_heard.iter().find(|f| f["type"] == "account_erased").expect("the person's own erase tells them");
        assert_eq!(own_told["by_admin"], false, "the person's own erase was said to be an admin's");
        for sock in [&mut admin, &mut gone, &mut gone_too, &mut bystander] {
            frames_until_quiet(sock, 300).await;
        }

        // The admin's erase, with what the relay logs while it runs.
        let log = LogLines::default();
        let listening = log.listen();
        let admin_heard = admin_erase_from(&mut admin, &gone_key, "  ErasedByAdmin ").await;
        let gone_heard = frames_until_quiet(&mut gone, 800).await;
        let gone_too_heard = frames_until_quiet(&mut gone_too, 300).await;
        drop(listening);
        let done = admin_heard.iter().find(|f| f["type"] == "admin_erase_done");
        let done = done.unwrap_or_else(|| panic!("the admin was never sent the receipt: {admin_heard:?}"));
        let mut fields: Vec<&str> = done.as_object().unwrap().keys().map(|k| k.as_str()).collect();
        fields.sort();
        assert_eq!(fields, ["name", "partial", "receipt", "type"], "admin_erase_done is not the agreed shape: {done}");
        assert_eq!(done["name"], "ErasedByAdmin", "the receipt names someone other than the name typed");
        assert_eq!(done["partial"], false, "a whole erase was reported as unfinished");
        let admin_counts: Vec<String> = done["receipt"]
            .as_array()
            .expect("the receipt is a list")
            .iter()
            .map(|row| format!("{}: {}", row[0].as_str().expect("a table"), row[1].as_u64().expect("a count")))
            .collect();
        let admin_counts = admin_counts.join(", ");
        assert_eq!(admin_counts, own_counts, "the admin's erase removed different rows from the person's own");
        for part in ["messages: 2", "dm_mailbox: 1", "friend_codes: 1", "tasks: 1", "membership: 1", "registered_name: 1", "reach_settings: 1", "block_lists: 1", "ship_plots: 1"] {
            assert!(admin_counts.contains(part), "the receipt is missing {part}: {admin_counts}");
        }
        assert!(admin_heard.iter().all(|f| f["type"] != "account_erased"), "the admin was told to leave: {admin_heard:?}");

        // Both of the erased person's sockets are told, last, that an admin erased their data.
        for (which, heard) in [("the first", &gone_heard), ("the second", &gone_too_heard)] {
            let at = heard.iter().position(|f| f["type"] == "account_erased");
            let at = at.unwrap_or_else(|| panic!("{which} socket of the erased person was never told: {heard:?}"));
            assert_eq!(heard[at]["to"], gone_key.as_str());
            assert_eq!(heard[at]["by_admin"], true, "the erased person was not told an admin did it");
            assert_eq!(heard[at]["partial"], false);
            assert_eq!(heard[at]["earlier"], false);
            assert!(heard[at..].iter().all(|f| f["type"] != "members"), "a user list came after the signal: {heard:?}");
            assert!(
                heard.iter().all(|f| !f["message"].as_str().is_some_and(|m| m.starts_with("Your account and its data were erased"))),
                "{which} socket was sent the words for the person's own erase: {heard:?}"
            );
            assert!(heard.iter().all(|f| f["type"] != "admin_erase_done"), "the erased person was sent the admin's receipt");
        }
        let others = frames_until_quiet(&mut bystander, 300).await;
        assert!(
            others.iter().all(|f| f["type"] != "account_erased" && f["type"] != "admin_erase_done"),
            "someone else heard about the erase: {others:?}"
        );

        // Both accounts are gone, and both erases are remembered.
        for (key, name) in [(&own_key, "ErasesSelf"), (&gone_key, "ErasedByAdmin")] {
            assert_eq!(state.db.current_name_for_key(key).unwrap(), None, "{name} is still registered");
            assert!(!state.db.erase_left_rows(key), "{name}'s erase left rows behind");
            assert!(state.db.erased_account_remembered(key), "{name}'s erase is not remembered");
        }
        assert!(state.game_world.read().await.find_player_entity(&gone_key).is_none(), "the erased person still stands in the world");

        // The log says what happened and names nobody.
        let logged = log.text();
        assert!(logged.contains(&format!("An admin erased an account ({admin_counts})")), "the admin's erase was not logged with its counts:\n{logged}");
        let named: Vec<&str> = [admin_key.as_str(), gone_key.as_str(), "ErasingAdmin", "ErasedByAdmin"]
            .into_iter()
            .filter(|told| logged.contains(told))
            .collect();
        assert!(named.is_empty(), "the log of an admin's erase names a key or a name: {named:?}\n{logged}");

        for sock in [&mut admin, &mut own, &mut gone, &mut gone_too, &mut bystander] {
            sock.close(None).await.ok();
        }
        server.abort();
    }

    /// 10i: an admin's erase where a part fails says so to both sides, as the person's own erase
    /// does (`an_erase_with_a_failed_part_says_it_did_not_finish`): the admin's receipt lists the
    /// failed table and says `partial`, and the erased person's clients are told `partial` too.
    ///
    /// Seen red 2026-10-10 with `partial: false` in `handle_admin_erase`'s receipt: "the admin
    /// was told a failed erase finished".
    #[tokio::test]
    async fn an_admin_erase_with_a_failed_part_says_so_to_both() {
        let (state, port) = spawn_relay("admin_erase_partial", Features::default()).await;
        let (mut admin, admin_key) = bind_socket(&state, port, [187u8; 32], Some("HalfwayAdmin"), 1).await;
        let (mut gone, gone_key) = bind_socket(&state, port, [188u8; 32], Some("HalfErased"), 1).await;
        state.db.set_role(&admin_key, "admin").unwrap();
        frames_until_quiet(&mut admin, 300).await;
        frames_until_quiet(&mut gone, 300).await;
        state.db.with_conn(|c| c.execute_batch("DROP TABLE friend_codes")).expect("the table drops");
        let heard = admin_erase_from(&mut admin, &gone_key, "HalfErased").await;
        let done = heard.iter().find(|f| f["type"] == "admin_erase_done");
        let done = done.unwrap_or_else(|| panic!("the admin was never sent the receipt: {heard:?}"));
        assert_eq!(done["partial"], true, "the admin was told a failed erase finished");
        let failed = done["receipt"].as_array().unwrap().iter().any(|row| row[0] == "friend_codes_FAILED");
        assert!(failed, "the receipt does not list the part that failed: {done}");
        let told = frames_until_quiet(&mut gone, 800).await;
        let told = told.iter().find(|f| f["type"] == "account_erased").cloned();
        let told = told.unwrap_or_else(|| panic!("the erased person was never told"));
        assert_eq!(told["partial"], true, "the erased person was told a failed erase finished");
        assert_eq!(told["by_admin"], true);
        admin.close(None).await.ok();
        gone.close(None).await.ok();
    }

    /// Review of BUG-135 option 2, second round, finding 10: every native sign-in now asks for
    /// the server's settings, so the answer goes to the client that asked, not to everyone (a
    /// reconnect wave after a deploy grew with the square of the clients). An admin's saved
    /// change still reaches every client, which is how the others learn of it.
    ///
    /// Seen red 2026-10-04 on 8695b08d4 (the answer was broadcast): "a client that did not ask
    /// was sent the answer: [String(\"server_settings_state\"), String(\"role_list\")]".
    #[tokio::test]
    async fn a_settings_request_is_answered_to_the_asker_and_a_save_to_everyone() {
        let (state, port) = spawn_relay("settings_unicast", Features::default()).await;
        let (mut asker, _) = bind_socket(&state, port, [152u8; 32], Some("SettingsAsker"), 1).await;
        let (mut other, other_key) = bind_socket(&state, port, [153u8; 32], Some("SettingsBystander"), 1).await;
        frames_until_quiet(&mut asker, 300).await;
        frames_until_quiet(&mut other, 300).await;
        send_json(&mut asker, serde_json::json!({ "type": "server_settings_request" })).await;
        let heard = frames_until_quiet(&mut asker, 800).await;
        assert!(heard.iter().any(|f| f["type"] == "server_settings_state"), "the asker got no settings: {heard:?}");
        assert!(heard.iter().any(|f| f["type"] == "role_list"), "the asker got no role list: {heard:?}");
        let overheard: Vec<Value> = frames_until_quiet(&mut other, 500).await;
        let types: Vec<&Value> = overheard.iter().map(|f| &f["type"]).collect();
        assert!(
            overheard.iter().all(|f| f["type"] != "server_settings_state" && f["type"] != "role_list"),
            "a client that did not ask was sent the answer: {types:?}"
        );
        // An admin's save still reaches everyone.
        state.db.set_role(&other_key, "admin").unwrap();
        send_json(&mut other, serde_json::json!({ "type": "server_settings_update", "dm_mailbox_ttl_days": 40 })).await;
        let after = frames_until_quiet(&mut asker, 800).await;
        assert!(
            after.iter().any(|f| f["type"] == "server_settings_state" && f["settings"]["dm_mailbox_ttl_days"] == 40),
            "an admin's saved change did not reach another client: {after:?}"
        );
        asker.close(None).await.ok();
        other.close(None).await.ok();
    }

    /// Connect to `/ws` and complete the Dilithium identify handshake with `extra` merged into
    /// the identify (`{"sign_up_again": true}`, the field only the person's Connect or Enter
    /// sets). Returns at once, without waiting to be signed in: a key whose erase this relay
    /// remembers is never signed in (handlers/sign_ups.rs).
    async fn identify_with(port: u16, seed: [u8; 32], name: &str, extra: Value) -> (TestSocket, String) {
        use futures::StreamExt;
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&seed));
        let pubkey = hex::encode(dil.public_key());
        let (mut sock, _) = tokio_tungstenite::connect_async(format!("ws://127.0.0.1:{port}/ws")).await.expect("client connects to /ws");
        let mut identify = serde_json::json!({ "type": "identify", "public_key": pubkey, "display_name": name });
        if let (Some(i), Some(e)) = (identify.as_object_mut(), extra.as_object()) {
            i.extend(e.clone());
        }
        send_json(&mut sock, identify).await;
        let challenge: Value = serde_json::from_str(&sock.next().await.unwrap().unwrap().into_text().unwrap()).unwrap();
        let nonce = challenge["nonce"].as_str().expect("an identify challenge").to_string();
        send_json(&mut sock, crate::relay::audience::test_identify_response(&dil, &format!("127.0.0.1:{port}"), &nonce, &pubkey)).await;
        (sock, pubkey)
    }

    /// True when the relay closed `sock` within `ms` (a close frame, an error, or the end of
    /// the stream); false when it was still open at the deadline.
    async fn closed_within(sock: &mut TestSocket, ms: u64) -> bool {
        use futures::StreamExt;
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(ms);
        loop {
            match tokio::time::timeout_at(deadline, sock.next()).await {
                Err(_) => return false,
                Ok(None) | Ok(Some(Err(_))) => return true,
                Ok(Some(Ok(tokio_tungstenite::tungstenite::Message::Close(_)))) => return true,
                Ok(Some(Ok(_))) => continue,
            }
        }
    }

    /// Erase `name`'s account from its socket and wait until the relay has erased it.
    async fn erase_and_wait(state: &std::sync::Arc<crate::relay::relay::RelayState>, sock: &mut TestSocket, key: &str, name: &str) {
        send_json(sock, serde_json::json!({ "type": "account_delete", "confirm_name": name })).await;
        let erased = wait_until(|| async { state.db.current_name_for_key(key).ok().flatten().is_none() }).await;
        assert!(erased, "the erase ran");
    }

    /// BUG-135, the operator's option 2 (2026-10-04): a device that was offline during the
    /// erase comes back with the same key. The relay remembers the erase, so that identify is
    /// answered with `account_erased` (`earlier`: true) and NOTHING is signed up: no name
    /// registered, no member row, the socket never signed in, and a game join on it claims no
    /// plot. Another key connecting at the same time signs up as usual.
    ///
    /// Seen red 2026-10-04 with the identify gate taken out of relay.rs (`if false && ...`):
    /// "the reconnecting device was never told the account was erased here: [Object
    /// {\"peers\": ..." (the frames were the signed-in welcome: peer_list, full_user_list,
    /// channel_list, ..., and a member_joined for the erased name: signed up again). And
    /// with the relay answering but leaving the socket open (`continue`, as on c0c04fc39;
    /// review finding 10): "the relay left the refused socket open".
    #[tokio::test]
    async fn an_erased_account_reconnecting_from_another_device_is_not_signed_up_again() {
        let path = plots_db("erased_reconnect");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        let seed = [140u8; 32];
        let (mut first, key) = bind_socket(&state, port, seed, Some("GoneFromHere"), 1).await;
        erase_and_wait(&state, &mut first, &key, "GoneFromHere").await;
        assert!(state.db.erased_account_remembered(&key), "the erase is remembered");
        first.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 0 }).await, "the erasing device left");

        // The other device, offline during the erase, reconnects by itself (no field).
        let (mut later, _) = identify_with(port, seed, "GoneFromHere", serde_json::json!({})).await;
        let heard = frames_until_quiet(&mut later, 1200).await;
        let told = heard.iter().find(|f| f["type"] == "account_erased");
        let told = told.unwrap_or_else(|| panic!("the reconnecting device was never told the account was erased here: {heard:?}"));
        assert_eq!(told["to"], key.as_str());
        assert_eq!(told["earlier"], true, "it says the erase was earlier");
        assert_eq!(told["partial"], false);
        assert!(heard.iter().all(|f| f["type"] != "peer_list"), "the erased key was signed in: {heard:?}");
        assert_eq!(state.db.current_name_for_key(&key).unwrap(), None, "the name was registered again");
        assert!(!state.db.is_member(&key), "a member row was made again");
        assert_eq!(live_count(&state, &key).await, 0, "the socket signed in");
        // Told, then closed at once (review finding 10): left open, the socket sat until the
        // 30-second identify timeout, and a page that did not know the message retried. So no
        // game join can even be sent on it.
        assert!(closed_within(&mut later, 3000).await, "the relay left the refused socket open");
        assert!(state.game_world.read().await.find_player_entity(&key).is_none(), "the erased key was spawned");
        assert_eq!(state.db.plot_holder(&ship, &ids[0]).unwrap(), None, "a plot was claimed for the erased key");
        assert!(state.db.erased_account_remembered(&key), "an automatic reconnect never forgets the erase");

        // A different key, at the same time, signs up as usual.
        let (mut other, other_key) = bind_socket(&state, port, [141u8; 32], Some("NewcomerHere"), 1).await;
        assert_eq!(state.db.current_name_for_key(&other_key).unwrap().as_deref(), Some("NewcomerHere"), "another key was not signed up");
        let theirs = frames_until_quiet(&mut other, 500).await;
        assert!(theirs.iter().all(|f| f["type"] != "account_erased"), "another key was told it was erased: {theirs:?}");

        later.close(None).await.ok();
        other.close(None).await.ok();
        server.abort();
    }

    /// The person chooses to come back: the Connect (native) or Enter (web) after an erase
    /// sends `sign_up_again`, so the relay forgets the erase and signs them up again as a new
    /// account, name registered, and their game joins and gets a plot. A later automatic
    /// reconnect is an ordinary sign-in.
    ///
    /// Seen red 2026-10-04 with `sign_up_again` ignored by the gate in relay.rs (`false &&
    /// pending.sign_up_again`): "the socket never signed in (1 live expected)", the relay
    /// having answered the person's Connect with `account_erased` again.
    #[tokio::test]
    async fn pressing_connect_after_an_erase_signs_up_again_and_forgets_it() {
        let path = plots_db("erased_comes_back");
        let (state, port, server) = relay_on(&path).await;
        let seed = [142u8; 32];
        let (mut first, key) = bind_socket(&state, port, seed, Some("BackAgain"), 1).await;
        erase_and_wait(&state, &mut first, &key, "BackAgain").await;
        first.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 0 }).await);

        let (mut back, _) = identify_with(port, seed, "BackAgain", serde_json::json!({ "sign_up_again": true })).await;
        assert!(wait_until(|| async { live_count(&state, &key).await == 1 }).await, "the socket never signed in (1 live expected)");
        let heard = frames_until_quiet(&mut back, 800).await;
        assert!(heard.iter().all(|f| f["type"] != "account_erased"), "the person's Connect was refused: {heard:?}");
        assert_eq!(state.db.current_name_for_key(&key).unwrap().as_deref(), Some("BackAgain"), "signed up again under the name");
        assert!(!state.db.erased_account_remembered(&key), "the erase is forgotten once they came back");
        let w = welcome_after_join(&mut back, "BackAgain").await;
        assert!(welcome_plot(&w).is_some(), "their game gets a plot again");

        // Later, an automatic reconnect (no field) is an ordinary sign-in.
        back.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &key).await == 0 }).await);
        let (mut again, _) = bind_socket(&state, port, seed, Some("BackAgain"), 1).await;
        let heard = frames_until_quiet(&mut again, 500).await;
        assert!(heard.iter().all(|f| f["type"] != "account_erased"), "a returned account was refused: {heard:?}");

        again.close(None).await.ok();
        server.abort();
    }

    /// A device of the account still connected at the erase is told `account_erased` and then
    /// signed out: the relay closes its socket, so nothing it sends after the erase arrives, and it
    /// can claim no plot for the erased account (2026-11-29, the third critic's review: an erased
    /// account's sockets stayed signed in under its name). Until then such a device stayed, and its
    /// game join was refused with the erase's own reason (`refused_erased_join`, kept as the floor
    /// for a join already on its way when the erase lands).
    ///
    /// Seen red 2026-10-04 with the `refused_erased_join` call taken out of `refused_join`:
    /// "no game_join_denied for the erased account; game messages seen: [\"game_welcome\",
    /// \"game_player_joined\"]". Seen red 2026-11-29 with relay.rs's send task no longer closing
    /// after `account_erased`: "the device still connected is signed out" failed.
    #[tokio::test]
    async fn a_device_still_connected_at_the_erase_is_signed_out() {
        use futures::SinkExt;
        let path = plots_db("erased_still_connected");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        let seed = [143u8; 32];
        let (mut erasing, key) = bind_socket(&state, port, seed, Some("TwoDevices"), 1).await;
        let (mut stays, _) = bind_socket(&state, port, seed, Some("TwoDevices"), 2).await;
        erase_and_wait(&state, &mut erasing, &key, "TwoDevices").await;
        let heard = frames_until_quiet(&mut stays, 500).await;
        assert!(heard.iter().any(|f| f["type"] == "account_erased"), "the device still connected is told: {heard:?}");

        let join = serde_json::json!({ "type": "game_join", "player_name": "TwoDevices", "character_mode": "local" });
        let sent = stays.send(tokio_tungstenite::tungstenite::Message::Text(join.to_string().into())).await;
        assert!(sent.is_err(), "the device still connected is signed out");
        frames_until_quiet(&mut stays, 300).await;
        assert!(state.game_world.read().await.find_player_entity(&key).is_none(), "nothing was spawned");
        assert_eq!(state.db.plot_holder(&ship, &ids[0]).unwrap(), None, "no plot was claimed");

        erasing.close(None).await.ok();
        stays.close(None).await.ok();
        server.abort();
    }

    /// ROUND 5 of the 1b review (finding 3): an erase and then a crash before the next world
    /// save. The erase deleted the account's progress, but the stored world (written every
    /// 30 s, `GameWorld::save_to_db`) still held its figure, so the restore at the next start
    /// reaped it as a ghost and wrote its progress back, under the key just erased, for good.
    /// Now the stored world loses the figure in the same step that takes it out.
    ///
    /// Seen red 2026-10-04 on c8b3a8d54: "the restore after a crash wrote the erased account's
    /// progress back".
    #[tokio::test]
    async fn an_erase_then_a_crash_does_not_bring_back_the_erased_progress() {
        let path = plots_db("erase_crash");
        let (state, port, server) = relay_on(&path).await;
        let (mut holder, holder_key) = bind_socket(&state, port, [126u8; 32], Some("PlotErasedCrash"), 1).await;
        welcome_after_join(&mut holder, "PlotErasedCrash").await;
        // The periodic world save ran while they stood in the world: nobody aboard is in it (2027-01-01).
        state.game_world.read().await.save_to_db(&state.db).expect("the world saves");
        let key = crate::relay::handlers::game_state::GameWorld::PERSIST_KEY;
        let saved = state.db.load_game_world(key).unwrap().unwrap();
        assert!(!saved.snapshot_json.contains(&holder_key), "the stored world says who was aboard");
        // One stored before that holds their figure.
        let mut older: serde_json::Value = serde_json::from_str(&saved.snapshot_json).unwrap();
        older["entities"]["999999"] = serde_json::json!({ "entity_type": "player", "position": [0.0, 1.0, 0.0], "rotation": [0.0, 0.0, 0.0, 1.0], "owner": holder_key, "components": {}, "last_update": 0.0 });
        state.db.save_game_world(key, &older.to_string(), saved.game_time, saved.next_entity_id).unwrap();
        // And a start kept a world it could not read all of (stored_world.rs), with them in it.
        let kept = crate::relay::handlers::stored_world::unread_key();
        state.db.copy_game_world(crate::relay::handlers::game_state::GameWorld::PERSIST_KEY, &kept).unwrap();
        assert!(state.db.load_game_world(&kept).unwrap().unwrap().snapshot_json.contains(&holder_key));
        send_json(&mut holder, serde_json::json!({ "type": "account_delete", "confirm_name": "PlotErasedCrash" })).await;
        let erased = wait_until(|| async { state.db.current_name_for_key(&holder_key).ok().flatten().is_none() }).await;
        assert!(erased, "the erase ran");
        assert!(state.db.load_player_progress(&holder_key).unwrap().is_none(), "the erase deleted their progress");
        assert!(!state.db.load_game_world(&kept).unwrap().unwrap().snapshot_json.contains(&holder_key), "the world that was kept to be looked at still holds them");
        // The relay crashes here, before its next world save; the next start restores the world.
        let mut restored = crate::relay::handlers::game_state::GameWorld::new();
        assert!(restored.restore_from_db(&state.db), "a stored world to restore");
        assert!(
            state.db.load_player_progress(&holder_key).unwrap().is_none(),
            "the restore after a crash wrote the erased account's progress back"
        );
        holder.close(None).await.ok();
        server.abort();
    }

    /// A game whose home cannot stand on the plot it was given leaves with
    /// `give_up_plot` (engine/home_plot.rs, "does not fit"), and that plot goes
    /// back for the next player; a plain leave keeps the plot.
    ///
    /// Seen red 2026-10-03 with `handle_game_leave` ignoring `give_up_plot`
    /// (the 65b3e2c0c relay): "after giving up p1 the next player got
    /// Some(\"r0-30-0\")".
    #[tokio::test]
    async fn a_game_whose_home_does_not_fit_gives_its_plot_back() {
        let path = plots_db("give_up");
        let (state, port, server) = relay_on(&path).await;
        let ids = ship_plot_ids();
        let (mut misfit, misfit_key) = bind_socket(&state, port, [102u8; 32], Some("PlotMisfit"), 1).await;
        let (mut next, _) = bind_socket(&state, port, [103u8; 32], Some("PlotAfter"), 1).await;
        let (mut keeper, keeper_key) = bind_socket(&state, port, [104u8; 32], Some("PlotKeeper"), 1).await;
        let (mut last, _) = bind_socket(&state, port, [105u8; 32], Some("PlotLast"), 1).await;
        assert_eq!(welcome_plot(&welcome_after_join(&mut misfit, "PlotMisfit").await).as_deref(), Some(ids[0].as_str()));
        send_json(&mut misfit, serde_json::json!({ "type": "game_leave", "give_up_plot": true })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&misfit_key).is_none() }).await);
        let got = welcome_plot(&welcome_after_join(&mut next, "PlotAfter").await);
        assert_eq!(got.as_deref(), Some(ids[0].as_str()), "after giving up {} the next player got {got:?}", ids[0]);

        // A plain leave keeps the plot: the last one is given the next free plot, never the
        // keeper's.
        assert_eq!(welcome_plot(&welcome_after_join(&mut keeper, "PlotKeeper").await).as_deref(), Some(ids[1].as_str()));
        send_json(&mut keeper, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&keeper_key).is_none() }).await);
        let after_keeper = welcome_plot(&welcome_after_join(&mut last, "PlotLast").await);
        assert_eq!(after_keeper, ids.get(2).cloned(), "a plain leave keeps the plot: the last one got {after_keeper:?}");

        for mut s in [misfit, next, keeper, last] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// The player arrives at THEIR OWN home's front door: the game sends its
    /// home design's spawn (plot-local metres) and the relay spawns them there
    /// on the plot it hands out, kept inside that plot's box. A join that
    /// names no door (a home with no authored door) arrives in the middle of
    /// the plot handed out, where the game's own `plot_spawn` puts such a home
    /// on it. A player who moved their door with the build-mode avatar
    /// otherwise arrived up to 72 m from it on this ship.
    ///
    /// Seen red 2026-10-03 on the first 1b relay: "a join naming its door at
    /// (12.5, 30) on p1 spawned at [53.5, 1.7, 40.5]". The no-door case seen
    /// red 2026-10-03 on 65b3e2c0c (the default design's door for a join
    /// naming none): "a join naming no door
    /// on p1 spawned at [53.5, 1.7, 40.5], not the plot's middle [27.5, 1.7, 44.5]".
    #[tokio::test]
    async fn a_join_that_names_its_door_arrives_there() {
        let path = plots_db("own_door");
        let (state, port, server) = relay_on(&path).await;
        let ship = humanity_ship::ship_structure::ShipStructure::load_ship_file(std::path::Path::new("data")).unwrap();
        let (mut a, a_key) = bind_socket(&state, port, [94u8; 32], Some("PlotOwnDoor"), 1).await;
        let (mut b, b_key) = bind_socket(&state, port, [95u8; 32], Some("PlotWildDoor"), 1).await;

        let w = welcome_after_join_with(&mut a, "PlotOwnDoor", serde_json::json!({ "home_spawn": [12.5, 30.0] })).await;
        let id = welcome_plot(&w).expect("a plot");
        let p = ship.plots.iter().find(|p| p.id == id).unwrap();
        // The first home handed out is on an odd row, and stands turned half round with its door (`Plot::home_to_ship`).
        assert!(p.half_turn(), "home number 1 stands turned half round: {id}");
        let want = p.home_to_ship(glam::Vec3::new(12.5, 1.7, 30.0)).to_array();
        let at = relay_position(&state, &a_key).await;
        assert!(dist(at, want) < 1e-3, "a join naming its door at (12.5, 30) on {id} spawned at {at:?}, not {want:?}");

        // A door outside the plot (or not a number) is kept on the plot's edge.
        let w = welcome_after_join_with(&mut b, "PlotWildDoor", serde_json::json!({ "home_spawn": [1000.0, -5.0] })).await;
        let id = welcome_plot(&w).expect("a plot");
        let p = ship.plots.iter().find(|p| p.id == id).unwrap();
        // The edge of the home's own file.
        let want = p.home_to_ship(glam::Vec3::new(p.size.0, 1.7, 0.0)).to_array();
        let at = relay_position(&state, &b_key).await;
        assert!(dist(at, want) < 1e-3, "a door at (1000, -5) on {id} spawned at {at:?}, not on the plot's edge {want:?}");

        // No door named: the middle of the plot handed out.
        let (mut c, c_key) = bind_socket(&state, port, [106u8; 32], Some("PlotNoDoor"), 1).await;
        // Both plots are taken: the first player leaves and their plot is given back, so
        // this join gets a plot, not a guest place.
        send_json(&mut a, serde_json::json!({ "type": "game_leave", "give_up_plot": true })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&a_key).is_none() }).await);
        let w = welcome_after_join_with(&mut c, "PlotNoDoor", serde_json::json!({ "home_spawn": null })).await;
        let id = welcome_plot(&w).expect("a plot");
        let p = ship.plots.iter().find(|p| p.id == id).unwrap();
        let want = [p.origin.0 + p.size.0 * 0.5, p.origin.1 + 1.7, p.origin.2 + p.size.2 * 0.5];
        let at = relay_position(&state, &c_key).await;
        assert!(dist(at, want) < 1e-3, "a join naming no door on {id} spawned at {at:?}, not the plot's middle {want:?}");

        a.close(None).await.ok();
        b.close(None).await.ok();
        c.close(None).await.ok();
        server.abort();
    }

    /// The OTHER door onto the server owner's disk, over the WebSocket.
    ///
    /// `/api/vault/sync` is not the only way to park data on someone else's
    /// relay: `sync_save` accepts up to 512 KB of user data per key over `/ws`.
    /// An owner who said "do not use my relay as a backup" and only got the REST
    /// route gated would still be hosting everybody's blobs, and no HTTP test
    /// would notice. This proves the switch closes BOTH doors — and that the
    /// write genuinely does not land in the database.
    /// A settings-sync copy shaped as the website seals one (the server keeps nothing else,
    /// BUG-283): a 12-byte nonce and a ciphertext past the 16-byte tag, in base64.
    const SEALED_SYNC: &str = r#"{"v":1,"iv":"BwcHBwcHBwcHBwcH","encrypted":"CQkJCQkJCQkJCQkJCQkJCQkJCQk="}"#;

    #[tokio::test]
    async fn disabling_relay_backup_also_stops_the_websocket_save_path() {
        // ── Backup OFF: the save is refused and nothing is written.
        let mut off = Features::default();
        off.set(Feature::VaultBackup, false);
        let (state, port) = spawn_relay("off", off).await;

        let seed = [23u8; 32];
        let dil_seed = humanity_protocol::pq_crypto::derive_dilithium_seed(&seed);
        let pubkey =
            hex::encode(humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&dil_seed).public_key());

        let reply = identify_then_send(
            port,
            seed,
            "backupuser",
            serde_json::json!({ "type": "sync_save", "data": SEALED_SYNC }),
            &["vault_backup", "sync_ack"],
        )
        .await
        .expect("the relay answers a sync_save attempt");
        assert!(
            reply.contains("vault_backup"),
            "a disabled backup must refuse the WS save path, got: {reply}"
        );
        assert!(!reply.contains("sync_ack"), "the save must NOT be acknowledged: {reply}");
        assert!(
            state.db.load_user_data(&pubkey).unwrap_or(None).is_none(),
            "refusing must actually stop the write — nothing may be stored for this key"
        );

        // ── Backup ON: the very same request succeeds. Without this half, a
        //    gate that refused everything would look correct.
        let (on_state, on_port) = spawn_relay("on", Features::default()).await;
        let reply = identify_then_send(
            on_port,
            seed,
            "backupuser",
            serde_json::json!({ "type": "sync_save", "data": SEALED_SYNC }),
            &["vault_backup", "sync_ack"],
        )
        .await
        .expect("the relay answers a sync_save attempt");
        assert!(
            reply.contains("sync_ack"),
            "with backup enabled the save must still work, got: {reply}"
        );
        assert!(
            on_state.db.load_user_data(&pubkey).unwrap_or(None).is_some(),
            "with backup enabled the blob must actually be stored"
        );
    }

    /// THE COMPLETENESS GATE. Every inbound WS message type must be either
    /// classified by `ws_message_feature` or named in `WS_ALWAYS_ON`.
    ///
    /// WHY THIS EXISTS: `ws_message_feature` returns Option, so an
    /// unclassified type FAILS OPEN. On 2026-08-12 that shipped `market`,
    /// `tasks`, `chat` and `live_video` half-enforced - the REST routes
    /// refused while the same features stayed fully usable over /ws, and a
    /// reviewer proved it by creating a listing on a server with the Market
    /// switched off. No test could have caught it, because the map was
    /// self-consistent; only its INCOMPLETENESS was wrong.
    ///
    /// The authoritative list is the `#[serde(rename = "...")]` values on
    /// RelayMessage, read from the source. A new variant therefore fails this
    /// test until somebody decides which feature owns it - which is the whole
    /// point: the decision becomes mandatory rather than forgotten.
    #[test]
    fn every_inbound_ws_type_is_classified_or_explicitly_always_on() {
        let src = std::fs::read_to_string(
            std::path::Path::new(env!("HUMANITY_REPO_ROOT"))
                .join("src").join("relay").join("relay.rs"),
        )
        .expect("relay.rs reads");

        let mut types: Vec<String> = Vec::new();
        for line in src.lines() {
            let t = line.trim();
            if let Some(rest) = t.strip_prefix("#[serde(rename = \"") {
                if let Some(end) = rest.find('"') {
                    types.push(rest[..end].to_string());
                }
            }
        }
        assert!(
            types.len() > 50,
            "only found {} RelayMessage type tags - the extraction broke, and a              broken extraction would make this gate silently vacuous",
            types.len()
        );

        let mut unclassified: Vec<&str> = types
            .iter()
            .map(|s| s.as_str())
            .filter(|t| ws_message_feature(t).is_none() && !WS_ALWAYS_ON.contains(t))
            .collect();
        unclassified.sort_unstable();
        unclassified.dedup();

        assert!(
            unclassified.is_empty(),
            "these inbound WS message types belong to no feature and are not in \
             WS_ALWAYS_ON, so they FAIL OPEN - they stay fully usable even when \
             the owner switches their feature off:\n  {}\n\nClassify each in \
             ws_message_feature, or add it to WS_ALWAYS_ON with a reason.",
            unclassified.join("\n  ")
        );
    }

    /// "Who can reach me" over a real socket (handlers/reach.rs, blocking-and-safe-mode.md 10c):
    /// the relay sends the person's settings, every kind filled in, as soon as they are signed
    /// in, and `reach_set` changes them and is answered, with EVERY feature switched off.
    /// Choosing who can reach you is a person's own protection, so no owner's choice of features
    /// can take it away (`WS_ALWAYS_ON`).
    ///
    /// Seen red 2026-10-09 with "reach_set" mapped to `Feature::Chat` in `ws_message_feature`:
    /// "reach_set is answered with every feature off" (the relay sent its feature-disabled
    /// notice instead, and no settings came back).
    #[tokio::test]
    async fn who_can_reach_me_works_over_the_socket_with_every_feature_off() {
        let mut off = Features::default();
        for f in Feature::ALL {
            off.set(f, false);
        }
        let (state, port) = spawn_relay("reach_all_off", off).await;
        let (mut sock, key) = bind_socket(&state, port, [77u8; 32], Some("Reacher"), 1).await;
        let settings_frame = |v: &Value| (v["type"] == "reach_settings").then(|| v.clone());
        let first = next_frame_with(&mut sock, settings_frame).await.expect("the settings arrive after identify");
        assert_eq!(
            first,
            serde_json::json!({ "type": "reach_settings", "settings": { "message": "friends", "voice_message": "friends", "call": "chosen", "give": "friends", "name": "friends" } }),
            "the safe defaults, every kind filled in"
        );
        send_json(&mut sock, serde_json::json!({ "type": "reach_set", "settings": { "message": "anyone" } })).await;
        let answer = next_frame_with(&mut sock, settings_frame).await.expect("reach_set is answered with every feature off");
        assert_eq!(answer["settings"]["message"], "anyone", "{answer}");
        assert_eq!(state.db.reach_audience_of(&key, "message").as_deref(), Some("anyone"), "and saved");
        sock.close(None).await.ok();
    }

    /// A person's sealed block list over real sockets (handlers/block_lists.rs, BUG-437), with EVERY
    /// feature switched off: each of their devices is told what is held as it signs in, before the
    /// channel list (an app fetches its mail on that), and again after every put; a put over a
    /// version its device had not read is not kept; and nobody else hears of any of it.
    #[tokio::test]
    async fn a_block_list_reaches_every_device_of_its_owner_and_nobody_else() {
        let mut off = Features::default();
        for f in Feature::ALL {
            off.set(f, false);
        }
        let (state, port) = spawn_relay("block_lists", off).await;
        let told = |v: &Value| matches!(v["type"].as_str(), Some("block_list" | "channel_list")).then(|| v.clone());
        let held = |data: Value, version: u64| serde_json::json!({ "type": "block_list", "data": data, "version": version });
        let put = |data: &str, after: u64| serde_json::json!({ "type": "block_list_put", "data": data, "after": after });

        let (mut phone, key) = bind_socket(&state, port, [78u8; 32], Some("Blocker"), 1).await;
        assert_eq!(next_frame_with(&mut phone, told).await, Some(held(Value::Null, 0)), "told as it signs in, before the channel list");
        let (mut other, _) = bind_socket(&state, port, [79u8; 32], Some("Another"), 1).await;
        next_frame_with(&mut other, |v| (v["type"] == "block_list").then(|| v.clone())).await.expect("their own");

        send_json(&mut phone, put("Zmlyc3Q=", 0)).await;
        let only = |v: &Value| (v["type"] == "block_list").then(|| v.clone());
        assert_eq!(next_frame_with(&mut phone, only).await, Some(held("Zmlyc3Q=".into(), 1)), "kept with every feature off");

        let (mut laptop, same) = bind_socket(&state, port, [78u8; 32], Some("Blocker"), 2).await;
        assert_eq!(same, key);
        assert_eq!(next_frame_with(&mut laptop, told).await, Some(held("Zmlyc3Q=".into(), 1)), "a second device is told as it signs in");
        send_json(&mut laptop, put("c2Vjb25k", 1)).await;
        for sock in [&mut phone, &mut laptop] {
            assert_eq!(next_frame_with(sock, only).await, Some(held("c2Vjb25k".into(), 2)), "each device hears of a change at once");
        }
        send_json(&mut phone, put("bGF0ZQ==", 1)).await;
        assert_eq!(next_frame_with(&mut phone, only).await, Some(held("c2Vjb25k".into(), 2)), "a put over a version it had not read is not kept");

        // The other person asks something of their own; no block list came before its answer.
        send_json(&mut other, serde_json::json!({ "type": "reach_set", "settings": { "message": "anyone" } })).await;
        let next = next_frame_with(&mut other, |v| (v["type"] == "block_list" || v["settings"]["message"] == "anyone").then(|| v.clone())).await.expect("their answer");
        assert_eq!(next["type"], "reach_settings", "nobody else hears of it: {next}");

        // A server that cannot keep it says that (told the old copy, each device would put again), and
        // so does one that cannot read it, as it signs a device in: never that it holds nothing.
        let failed = Some(serde_json::json!({ "type": "block_list", "failed": true }));
        state.db.with_conn_mut(|c| c.execute_batch("CREATE TRIGGER full BEFORE INSERT ON block_lists BEGIN SELECT RAISE(ABORT, 'full'); END")).unwrap();
        send_json(&mut phone, put("bW9yZQ==", 2)).await;
        assert_eq!(next_frame_with(&mut phone, only).await, failed, "could not be kept");
        state.db.with_conn_mut(|c| c.execute("DROP TABLE block_lists", [])).unwrap();
        let (mut tablet, _) = bind_socket(&state, port, [78u8; 32], Some("Blocker"), 3).await;
        assert_eq!(next_frame_with(&mut tablet, told).await, failed, "could not be read");
    }

    /// Asking for key cards over a real socket (handlers/key_cards.rs, docs/design/key-cards.md),
    /// with EVERY feature switched off: the asker is answered with the card exactly as its owner
    /// signed it and the key nobody published a card for named as missing, and the answer reaches
    /// only the asker (the send loop routes `key_cards` by key). Every private thing a person
    /// sends is sealed only to a key that checks out against its card, so checking a key is a
    /// person's own protection and no choice of features may take it away (`WS_ALWAYS_ON`).
    ///
    /// Seen red 2026-10-24 with "key_card_request" mapped to `Feature::Chat` in
    /// `ws_message_feature`: "key_card_request is answered with every feature off" (the relay
    /// sent its feature-disabled notice instead).
    #[tokio::test]
    async fn key_cards_are_handed_out_over_the_socket_with_every_feature_off() {
        let mut off = Features::default();
        for f in Feature::ALL {
            off.set(f, false);
        }
        let (state, port) = spawn_relay("key_cards_all_off", off).await;
        let owner_seed = [95u8; 32];
        let (mut owner, owner_key) = bind_socket(&state, port, owner_seed, Some("Carded"), 1).await;
        let (mut asker, _) = bind_socket(&state, port, [96u8; 32], Some("Asker"), 1).await;
        let card = humanity_protocol::key_card::sign_card(&owner_seed, 1_760_000_000_000).expect("a card signs");
        assert_eq!(card.key, owner_key, "the card is the owner's");
        state.db.store_key_card(&card).expect("the card is kept");
        frames_until_quiet(&mut owner, 300).await;
        frames_until_quiet(&mut asker, 300).await;

        let nobody = "ab".repeat(1952);
        send_json(&mut asker, serde_json::json!({ "type": "key_card_request", "keys": [owner_key, nobody] })).await;
        let is_cards = |v: &Value| (v["type"] == "key_cards").then(|| v.clone());
        let answer = next_frame_with(&mut asker, is_cards).await.expect("key_card_request is answered with every feature off");
        assert_eq!(answer["cards"], serde_json::json!([humanity_protocol::key_card::card_json(&card)]), "{answer}");
        assert_eq!(answer["missing"], serde_json::json!([nobody]), "{answer}");
        let seen = frames_until_quiet(&mut owner, 700).await;
        assert!(!seen.iter().any(|v| v["type"] == "key_cards"), "the card's owner was sent the asker's answer: {seen:?}");
        owner.close(None).await.ok();
        asker.close(None).await.ok();
    }

    /// The answer to a `dm_put` over a real socket (spec 10l, handlers/dm_answer.rs): the sender
    /// is answered `dm_put_ok` with their ref, and the recipient, signed in at the same moment,
    /// gets the mail and never the answer (the send loop routes it by the sender's key; an
    /// unrouted variant goes to everyone). With chat switched off the feature gate answers the
    /// ref "other", so the app stops waiting at once instead of after its 30 seconds.
    ///
    /// Seen red 2026-10-10 with `DmPutOk` and `DmPutRefused` taken out of their routing line in
    /// relay.rs's send loop: "the recipient was sent the sender's answer".
    #[tokio::test]
    async fn a_dm_puts_answer_reaches_only_its_sender() {
        let is_answer = |v: &Value| v["type"].as_str().is_some_and(|t| t.starts_with("dm_put_"));
        let envelope = serde_json::json!({ "v": 2, "ek_ct_b64": "QUJD", "nonce_b64": "REVG", "ct_b64": "R0hJ" }).to_string();
        let (state, port) = spawn_relay("dm_answer", Features::default()).await;
        let (mut sender, _) = bind_socket(&state, port, [91u8; 32], Some("Writer"), 1).await;
        let (mut inbox, inbox_key) = bind_socket(&state, port, [92u8; 32], Some("Reader"), 1).await;
        state.db.set_reach_settings(&inbox_key, &[("message", "anyone")]).unwrap();
        frames_until_quiet(&mut inbox, 300).await;

        send_json(&mut sender, serde_json::json!({ "type": "dm_put", "to": inbox_key, "content": envelope, "ref": "pass-91" })).await;
        let answer = next_frame_with(&mut sender, |v| is_answer(v).then(|| v.clone())).await.expect("the sender is answered");
        assert_eq!(answer, serde_json::json!({ "type": "dm_put_ok", "ref": "pass-91" }));
        let seen = frames_until_quiet(&mut inbox, 700).await;
        assert!(seen.iter().any(|v| v["type"] == "dm_new"), "the recipient gets the mail: {seen:?}");
        assert!(!seen.iter().any(|v| is_answer(v)), "the recipient was sent the sender's answer");

        // Chat switched off: the gate refuses the put, and answers its ref.
        let mut off = Features::default();
        off.set(Feature::Chat, false);
        let (quiet, quiet_port) = spawn_relay("dm_answer_off", off).await;
        let (mut gated, _) = bind_socket(&quiet, quiet_port, [93u8; 32], Some("Gated"), 1).await;
        frames_until_quiet(&mut gated, 300).await;
        send_json(&mut gated, serde_json::json!({ "type": "dm_put", "to": inbox_key, "content": envelope, "ref": "pass-93" })).await;
        let frames = frames_until_quiet(&mut gated, 700).await;
        let answers: Vec<&Value> = frames.iter().filter(|v| is_answer(v)).collect();
        assert_eq!(
            answers,
            vec![&serde_json::json!({ "type": "dm_put_refused", "ref": "pass-93", "reason": "other" })],
            "refused with chat off: {frames:?}"
        );
    }

    /// Reporting over a real socket (handlers/reports.rs, blocking-and-safe-mode.md 10e), with
    /// EVERY feature switched off: a member's signed report is received, an admin's
    /// `reports_list` is answered with it, and neither the receipt nor the list (whose evidence is
    /// readable text) reaches anyone else's socket, the reported person's included. Reporting is
    /// a person's own protection and reviewing is the owner administering their own server, so
    /// no choice of features takes either away (`WS_ALWAYS_ON`); the send loop routes both by key.
    ///
    /// Seen red 2026-10-09 with "report_v2" mapped to `Feature::Chat` in `ws_message_feature`:
    /// "the report is received with every feature off"; and with the `Reports` routing taken out
    /// of the send loop (relay.rs): "the reported person was sent the reports list".
    #[tokio::test]
    async fn reporting_works_over_the_socket_with_every_feature_off_and_reaches_only_the_asker() {
        let mut off = Features::default();
        for f in Feature::ALL {
            off.set(f, false);
        }
        let (state, port) = spawn_relay("reports_all_off", off).await;
        let reporter_seed = [81u8; 32];
        let (mut reporter, reporter_key) = bind_socket(&state, port, reporter_seed, Some("Reporter"), 1).await;
        let (mut admin, admin_key) = bind_socket(&state, port, [82u8; 32], Some("Admin"), 1).await;
        let (mut reported, reported_key) = bind_socket(&state, port, [83u8; 32], Some("Reported"), 1).await;
        state.db.set_role(&admin_key, "admin").unwrap();

        let evidence = serde_json::json!([{ "kind": "group_text", "from": reported_key, "ts": 1, "text": "rude" }]);
        let ts = 1_760_000_000_000u64;
        let sig = humanity_protocol::pq_crypto::build_report_sig(&reporter_seed, &reporter_key, &reported_key, "harassment", &evidence.to_string(), ts);
        send_json(
            &mut reporter,
            serde_json::json!({ "type": "report_v2", "target": reported_key, "context": "group", "reason": "harassment", "note": "", "evidence": evidence, "ts": ts, "sig": sig }),
        )
        .await;
        let got = next_frame_with(&mut reporter, |v| (v["type"] == "report_received").then(|| v.clone()))
            .await
            .expect("the report is received with every feature off");
        let id = got["id"].as_i64().expect("an id");

        send_json(&mut admin, serde_json::json!({ "type": "reports_list", "state": "open" })).await;
        let list = next_frame_with(&mut admin, |v| (v["type"] == "reports").then(|| v.clone()))
            .await
            .expect("the admin's list is answered with every feature off");
        assert_eq!(list["items"][0]["id"], id, "{list}");
        assert_eq!(list["items"][0]["evidence"][0]["text"], "rude");

        let leaked = tokio::time::timeout(std::time::Duration::from_millis(1_500), async {
            next_frame_with(&mut reported, |v| matches!(v["type"].as_str(), Some("reports" | "report_received")).then(|| v.clone())).await
        })
        .await
        .ok()
        .flatten();
        assert!(leaked.is_none(), "the reported person was sent the reports list or the receipt: {leaked:?}");
        for mut s in [reporter, admin, reported] {
            s.close(None).await.ok();
        }
    }

    // ── Increment 5: building only on your own plot ───────────────────────────
    //
    // The relay's side of building in the shared world, on a real relay over its socket
    // (handlers/shared_build.rs; the same rules without sockets are its shared_build_tests.rs).
    // Every builder's requests go 250 ms apart on a clock the test moves (BUG-152), so the
    // relay's 200 ms limit never decides a result by how fast this machine is.

    /// The messages a game is sent about building in the shared world (shared.rs `msg`).
    const SHARED_BUILD_TYPES: [&str; 5] = ["game_built", "game_unbuilt", "game_pieces", "game_view", "game_build_refused"];

    /// The relay's rate limit reads `clock` from now on.
    fn limit_clock(state: &std::sync::Arc<crate::relay::relay::RelayState>) -> std::sync::Arc<humanity_core::test_clock::ManualClock> {
        let clock = humanity_core::test_clock::ManualClock::new();
        assert!(state.perception_clock.set(clock.clone()).is_ok(), "a new relay has no test clock yet");
        clock
    }

    /// 250 ms on the rate limit's clock: the next request of every kind is let through.
    fn later(clock: &humanity_core::test_clock::ManualClock) {
        clock.advance(std::time::Duration::from_millis(250));
    }

    /// A player with seed `[n; 32]` signs in on a connection of their own (10.55.0.`n`) and joins
    /// the shared world as the game does: their socket, key, and the plot their welcome gave.
    async fn joiner(state: &std::sync::Arc<crate::relay::relay::RelayState>, port: u16, n: u8, name: &str) -> (TestSocket, String, Option<String>) {
        let (mut sock, key) = bind_socket_from(state, port, [n; 32], Some(name), 1, Some(&format!("10.55.0.{n}"))).await;
        let w = welcome_after_join(&mut sock, name).await;
        (sock, key, welcome_plot(&w))
    }

    /// The size data/blueprints/basic.ron gives `blueprint` ([1, 1, 1] for one it lacks): the
    /// scale a game sends with it.
    fn blueprint_size(blueprint: &str) -> [f32; 3] {
        let text = std::fs::read_to_string("data/blueprints/basic.ron").expect("basic.ron reads");
        let reg = humanity_systems::construction::BlueprintRegistry::from_ron(text.as_bytes()).expect("basic.ron parses");
        reg.get(blueprint).map_or([1.0, 1.0, 1.0], |b| b.size)
    }

    /// A `game_build` as the game sends it: `blueprint` at `at` (metres from `frame`'s corner),
    /// turned `turns` quarter turns the way the game's placement turns it, at its own size.
    fn build_msg(req_id: u32, frame: &str, blueprint: &str, at: [f32; 3], turns: u8) -> Value {
        serde_json::json!({
            "type": "game_build", "req_id": req_id, "frame": frame, "blueprint_id": blueprint, "position": at,
            "rotation": humanity_systems::construction::placement::quarter_turn(turns).to_array(), "scale": blueprint_size(blueprint),
        })
    }

    /// A `game_unbuild` of piece `piece_id`.
    fn unbuild_msg(req_id: u32, piece_id: u64) -> Value {
        serde_json::json!({ "type": "game_unbuild", "req_id": req_id, "piece_id": piece_id })
    }

    /// `msg` carrying household permit `p`.
    fn with_permit(mut msg: Value, p: &humanity_core::build_permission::Permit) -> Value {
        msg["permit"] = serde_json::to_value(p).expect("a permit serialises");
        msg
    }

    /// The household permit the player with seed `[issuer; 32]` (key `issuer_key`) signs for
    /// `grantee` (a did:hum) on `plot` of the server the giver's app opened as `aud`, running out
    /// at `expiry`, minted at `minted`, as the game mints one (pq_crypto.rs `build_plot_permit`),
    /// under a fresh serial; one to build (permit v4).
    fn mint_permit(issuer: u8, issuer_key: &str, aud: &str, plot: &str, grantee: &str, expiry: u64, minted: u64) -> humanity_core::build_permission::Permit {
        let serial = humanity_protocol::pq_crypto::new_friend_cert_serial().expect("randomness");
        let sig = humanity_protocol::pq_crypto::build_plot_permit(&[issuer; 32], aud, plot, grantee, "build", &serial, expiry, minted).expect("minted");
        humanity_core::build_permission::Permit { issuer: issuer_key.into(), aud: aud.into(), plot: plot.into(), grantee: grantee.into(), may: humanity_core::build_permission::PermitMay::Build, serial, expiry, sig }
    }

    /// The relay's clock, Unix seconds.
    fn unix_now() -> u64 {
        std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_secs()
    }

    /// The relay's answer to request `req_id`: the next `game_built`, `game_unbuilt` or
    /// `game_build_refused` carrying it. Fails the test when none comes within 10 s.
    async fn answer(sock: &mut TestSocket, req_id: u32) -> Value {
        let types = ["game_built", "game_unbuilt", "game_build_refused"];
        next_frame_with(sock, |v| game_payload(v).filter(|g| types.iter().any(|t| g["type"] == *t) && g["req_id"] == req_id))
            .await
            .unwrap_or_else(|| panic!("no answer to request {req_id}"))
    }

    /// The next whole list of `frame` a socket is sent (`game_pieces`, every part), other messages
    /// passed over: its `seq`, its pieces in the order sent, and each part's (part, parts). Ends
    /// at the part numbered as the last, or when nothing more comes for 10 s.
    async fn whole_list(sock: &mut TestSocket, frame: &str) -> (u64, Vec<Value>, Vec<(u64, u64)>) {
        let (mut seq, mut pieces, mut parts) = (0, Vec::new(), Vec::new());
        let of_it = |g: &Value| g["type"] == "game_pieces" && g["frame"] == frame;
        while let Some(g) = next_frame_with(sock, |v| game_payload(v).filter(of_it)).await {
            seq = g["seq"].as_u64().unwrap_or(u64::MAX);
            pieces.extend(g["pieces"].as_array().cloned().unwrap_or_default());
            let (part, of) = (g["part"].as_u64().unwrap_or(0), g["parts"].as_u64().unwrap_or(0));
            parts.push((part, of));
            if part >= of {
                break;
            }
        }
        (seq, pieces, parts)
    }

    /// The pieces' numbers in a list.
    fn ids_of(pieces: &[Value]) -> Vec<u64> {
        pieces.iter().map(|p| p["piece_id"].as_u64().unwrap_or(0)).collect()
    }

    /// The frames `messages` bring a list of.
    fn frames_come(messages: &[Value]) -> std::collections::BTreeSet<String> {
        messages.iter().filter(|g| g["type"] == "game_pieces").filter_map(|g| g["frame"].as_str()).map(String::from).collect()
    }

    /// The frames `messages` say have left the view.
    fn frames_gone(messages: &[Value]) -> std::collections::BTreeSet<String> {
        messages.iter().filter(|g| g["type"] == "game_view").filter_map(|g| g["gone"].as_array()).flatten().filter_map(|f| f.as_str().map(String::from)).collect()
    }

    /// The building messages a socket is sent in the next `ms` milliseconds.
    async fn shared_build_messages_for(sock: &mut TestSocket, ms: u64) -> Vec<Value> {
        game_messages_for(sock, ms).await.into_iter().filter(|g| SHARED_BUILD_TYPES.iter().any(|t| g["type"] == *t)).collect()
    }

    /// The same, a second at a time until `enough` of it came, ten at most: on a busy computer a message takes longer than a second
    /// (seen on GitHub 2026-12-26 and 2026-12-28, and right alone each time). What else comes in that second is in it too.
    async fn shared_build_messages_until(sock: &mut TestSocket, enough: impl Fn(&[Value]) -> bool) -> Vec<Value> {
        let mut news = shared_build_messages_for(sock, 1000).await;
        for _ in 0..9 {
            if enough(&news) {
                break;
            }
            news.extend(shared_build_messages_for(sock, 1000).await);
        }
        news
    }

    /// Keep `n` foundations in `frame` straight in the relay's world (rows and all), built by
    /// `owner`, as if built: for a frame nobody in the test holds, or a list too long to build by
    /// hand. Their numbers.
    async fn keep_pieces(state: &std::sync::Arc<crate::relay::relay::RelayState>, frame: &str, n: usize, owner: &str) -> Vec<u64> {
        use crate::relay::handlers::shared_build::{keep, Accepted};
        let mut world = state.game_world.write().await;
        let mut ids = Vec::new();
        for i in 0..n {
            let piece = crate::relay::storage::NewPiece {
                world_id: world.ship_plots.ship_id.clone(),
                frame: frame.into(),
                blueprint_id: "wood_foundation".into(),
                position: [2.0 + (i % 50) as f32, 0.0, 2.0 + (i / 50) as f32 * 4.0],
                rotation: [0.0, 0.0, 0.0, 1.0],
                scale: [4.0, 0.2, 4.0],
                owner_did: owner.into(),
                placed_at_ms: 1_000,
            };
            let (kept, _) = keep(&mut world, &state.db, Accepted { piece, name: "Wood Foundation".into() }).expect("kept");
            ids.push(kept.piece_id);
        }
        ids
    }

    /// The rows the relay keeps in `frame`.
    fn rows_in(state: &std::sync::Arc<crate::relay::relay::RelayState>, frame: &str) -> Vec<u64> {
        let ship = humanity_ship::ship_structure::ShipPlots::load(std::path::Path::new("data")).expect("the ship loads").ship_id;
        state.db.load_world_pieces(&ship).unwrap().iter().filter(|p| p.frame == frame).map(|p| p.piece_id).collect()
    }

    /// Put the player with `key` at `to` in the relay's own world (no move judged, no view
    /// changed: the next accepted move judges their view from there).
    async fn stand_at(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str, to: [f32; 3]) {
        let mut w = state.game_world.write().await;
        let id = w.find_player_entity(key).expect("in the world");
        w.update_position(id, to, [0.0, 0.0, 0.0, 1.0]);
    }

    /// The frames of the shipped ship whose floor comes within `m` metres of `at`, across the deck
    /// (the relay's view, increment 4's 250 and 300 m), by id. Until the seed ship was deleted on
    /// 2026-12-18 the tests listed these by hand; the generated ship's are worked out from the ship
    /// as it stands.
    fn frames_within(at: [f32; 3], m: f32) -> std::collections::BTreeSet<String> {
        let ship = humanity_ship::ship_structure::ShipStructure::ship_for_relay(std::path::Path::new("data")).expect("the ship loads");
        humanity_ship::build_frames::BuildFrames::of_ship(&ship).frames.iter().filter(|f| f.floor_distance(glam::Vec3::from(at)) <= m).map(|f| f.id.clone()).collect()
    }

    /// Where the relay holds the player with `key`.
    async fn where_stands(state: &std::sync::Arc<crate::relay::relay::RelayState>, key: &str) -> [f32; 3] {
        let w = state.game_world.read().await;
        let id = w.find_player_entity(key).expect("in the world");
        w.entities[&id].position
    }

    /// The one sentence shared.rs keeps for a refusal, as a relay sends it.
    fn sentence(action: &str, piece: &str, reason: &str, why: Option<&str>) -> String {
        use humanity_systems::construction::shared::{refusal_message, Action, Reason};
        use humanity_core::build_permission::Why;
        let action: Action = serde_json::from_value(serde_json::json!(action)).unwrap();
        let reason: Reason = serde_json::from_value(serde_json::json!(reason)).unwrap();
        let why: Option<Why> = why.map(|w| serde_json::from_value(serde_json::json!(w)).unwrap());
        refusal_message(action, piece, reason, why)
    }

    /// A BUILD ON YOUR OWN PLOT REACHES THE NEIGHBOUR, AND A BUILD IN THEIRS IS REFUSED (the
    /// design's named case, the operator's "build only in your own home", 2026-10-03). Ann holds
    /// r0-33-0 and Bo the second home, each other's neighbours. Ann's foundation on r0-33-0 is kept: her answer carries
    /// her request's number and `mine`, and Bo, who has r0-33-0 in view, is sent the same piece with
    /// neither. Bo's foundation inside Ann's plot is refused `not_allowed` / `not_your_plot` with
    /// the one sentence for it, and nothing of it reaches Ann. One row is kept.
    ///
    /// Seen red 2026-10-05 with `may_build` answering Ok for every plot: "Bo's build inside Ann's
    /// plot is refused: {\"frame\":\"plot:r0-32-0\",...,\"type\":\"game_built\"}".
    #[tokio::test]
    async fn a_build_on_your_own_plot_reaches_the_neighbour_and_a_build_in_theirs_is_refused() {
        let (second, _) = next_homes();
        let path = plots_db("sb_own_plot");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, _, ann_plot) = joiner(&state, port, 41, "BuildAnn").await;
        let (mut bo, _, bo_plot) = joiner(&state, port, 42, "BuildBo").await;
        assert_eq!((ann_plot.as_deref(), bo_plot.as_deref()), (Some("r0-33-0"), Some(second.as_str())));

        // (Spots inside the generated ship's 21 x 34 m plots since 2026-12-18; the seed ship's
        // were 55 x 89 m, and Ann built at (48, 0, 36), Bo at (40, 0, 36).)
        send_json(&mut ann, build_msg(7, "plot:r0-33-0", "wood_foundation", [14.0, 0.0, 26.0], 0)).await;
        let hers = answer(&mut ann, 7).await;
        assert_eq!(hers["type"], "game_built", "Ann's build on her own plot: {hers}");
        assert_eq!((hers["frame"].as_str(), hers["piece"]["mine"].as_bool()), (Some("plot:r0-33-0"), Some(true)), "{hers}");
        assert_eq!(hers["piece"]["position"], serde_json::json!([14.0, 0.0, 26.0]), "{hers}");
        let id = hers["piece"]["piece_id"].as_u64().expect("a piece number");
        let theirs = next_game_of(&mut bo, &["game_built"]).await.expect("Bo, Ann's neighbour, is told of her piece");
        assert_eq!(theirs["piece"]["piece_id"], id);
        assert!(theirs.get("req_id").is_none() && theirs["piece"].get("mine").is_none(), "Bo's copy carries neither her request nor mine: {theirs}");
        assert_eq!(theirs["seq"], hers["seq"]);

        later(&clock);
        send_json(&mut bo, build_msg(9, "plot:r0-33-0", "wood_foundation", [6.0, 0.0, 26.0], 0)).await;
        let r = answer(&mut bo, 9).await;
        assert_eq!(r["type"], "game_build_refused", "Bo's build inside Ann's plot is refused: {r}");
        assert_eq!((r["action"].as_str(), r["reason"].as_str(), r["why"].as_str()), (Some("build"), Some("not_allowed"), Some("not_your_plot")), "{r}");
        assert_eq!(r["message"], sentence("build", "Wood Foundation", "not_allowed", Some("not_your_plot")));
        let to_ann = shared_build_messages_for(&mut ann, 400).await;
        assert!(to_ann.is_empty(), "a refused build reached Ann: {to_ann:?}");
        assert_eq!(rows_in(&state, "plot:r0-33-0"), vec![id], "one row: Ann's");

        for mut s in [ann, bo] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// ONLY THE HOLDER TAKES DOWN WHAT STANDS ON THEIR PLOT (and the server's admins anything).
    /// On Ann's r0-33-0 stand her foundation and a piece someone else put up there (with her permit,
    /// say). Bo, a visitor, cannot take down hers: refused `not_allowed` / `not_your_plot`, the
    /// one take-down sentence, and it still stands. Ann takes down the other one, whoever built
    /// it; Ada, an admin, takes down Ann's. Each answer carries its request's number, and the
    /// players with r0-33-0 in view are told without it. No row is left.
    ///
    /// Seen red 2026-10-05 with `may_remove` answering Ok to everyone: "Bo, a visitor, cannot take
    /// down Ann's foundation: {\"frame\":\"plot:r0-32-0\",...,\"type\":\"game_unbuilt\"}".
    #[tokio::test]
    async fn only_the_holder_takes_down_what_stands_on_their_plot() {
        let path = plots_db("sb_take_down");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, _, _) = joiner(&state, port, 43, "TakeAnn").await;
        let (mut bo, _, _) = joiner(&state, port, 44, "TakeBo").await;
        let (mut ada, ada_key, _) = joiner(&state, port, 45, "TakeAda").await;
        state.db.set_role(&ada_key, "admin").expect("make admin");

        send_json(&mut ann, build_msg(1, "plot:r0-33-0", "wood_foundation", [6.0, 0.0, 20.0], 0)).await;
        let hers = answer(&mut ann, 1).await["piece"]["piece_id"].as_u64().expect("Ann's foundation is kept");
        let other = keep_pieces(&state, "plot:r0-33-0", 1, "did:hum:SomeoneWithHerPermit").await[0];

        later(&clock);
        send_json(&mut bo, unbuild_msg(2, hers)).await;
        let r = answer(&mut bo, 2).await;
        assert_eq!(r["type"], "game_build_refused", "Bo, a visitor, cannot take down Ann's foundation: {r}");
        assert_eq!((r["action"].as_str(), r["reason"].as_str(), r["why"].as_str()), (Some("unbuild"), Some("not_allowed"), Some("not_your_plot")), "{r}");
        assert_eq!(r["message"], sentence("unbuild", "Wood Foundation", "not_allowed", Some("not_your_plot")));
        assert!(rows_in(&state, "plot:r0-33-0").contains(&hers), "it still stands");

        later(&clock);
        send_json(&mut ann, unbuild_msg(3, other)).await;
        let took = answer(&mut ann, 3).await;
        assert_eq!((took["type"].as_str(), took["piece_id"].as_u64()), (Some("game_unbuilt"), Some(other)), "Ann takes down a piece she did not build: {took}");
        let seen = next_frame_with(&mut bo, |v| game_payload(v).filter(|g| g["type"] == "game_unbuilt" && g["piece_id"] == other)).await;
        let seen = seen.expect("Bo, with r0-33-0 in view, is told");
        assert!(seen.get("req_id").is_none(), "without Ann's request number: {seen}");

        later(&clock);
        send_json(&mut ada, unbuild_msg(4, hers)).await;
        let took = answer(&mut ada, 4).await;
        assert_eq!((took["type"].as_str(), took["piece_id"].as_u64()), (Some("game_unbuilt"), Some(hers)), "Ada, an admin, takes down Ann's: {took}");
        let told = next_frame_with(&mut ann, |v| game_payload(v).filter(|g| g["type"] == "game_unbuilt" && g["piece_id"] == hers)).await;
        assert!(told.is_some_and(|t| t.get("req_id").is_none()), "Ann is told her piece came down");
        assert!(rows_in(&state, "plot:r0-33-0").is_empty(), "no row is left");

        for mut s in [ann, bo, ada] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A HOUSEHOLD PERMIT LETS ITS HOLDER BUILD, AND TAKE DOWN ONLY THEIR OWN (ship homes section
    /// 4; the permit is checked without being stored, pq_crypto.rs `verify_plot_permit`). Ann
    /// holds r0-33-0, Cy the second home and Bo the third. Ann signs Bo a 30-day permit for r0-33-0, naming THIS relay's own
    /// did:hum (its /api/server-info `server_did`): Bo's foundation on r0-33-0 is kept and is his
    /// (`mine`); he cannot take down the foundation Ann put up beside it (`not_your_piece`), and
    /// she can take down his. Refused, each with its own `why`, and nothing kept: a permit that has
    /// run out (`permit_expired`); one Cy signed for r0-33-0, which Cy does not hold
    /// (`permit_not_from_holder`); Ann's r0-33-0 permit used on Cy's plot (`permit_bad`: the relay
    /// checks it against its own facts, never what the permit says it is for); one Ann gave on
    /// another server (`permit_bad`); and no permit at all (`not_your_plot`).
    ///
    /// Seen red 2026-10-05 with the permit branch taken out of `may_build` (a build on another's
    /// plot refused as if no permit came with it): "Bo builds on Ann's plot with her permit:
    /// {...\"reason\":\"not_allowed\",...,\"why\":\"not_your_plot\"}".
    #[tokio::test]
    async fn a_household_permit_lets_its_holder_build_and_take_down_only_their_own() {
        let (second, third) = next_homes();
        let second_frame = format!("plot:{second}");
        let path = plots_db("sb_permit");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, _) = joiner(&state, port, 46, "PermitAnn").await;
        let (cy, cy_key, _) = joiner(&state, port, 47, "PermitCy").await;
        let (mut bo, bo_key, bo_plot) = joiner(&state, port, 48, "PermitBo").await;
        assert_eq!(bo_plot.as_deref(), Some(third.as_str()), "Ann r0-33-0, Cy {second}, Bo {third}");
        let here = crate::relay::audience::test_pass_audience(&state); // a name of this relay any client may use
        let bo_did = crate::relay::storage::plot_owner_id(&bo_key);
        let now = unix_now();
        let day = 86_400;
        let good = mint_permit(46, &ann_key, &here, "r0-33-0", &bo_did, now + 30 * day, now);

        send_json(&mut bo, with_permit(build_msg(1, "plot:r0-33-0", "wood_foundation", [6.0, 0.0, 20.0], 0), &good)).await;
        let his = answer(&mut bo, 1).await;
        assert_eq!(his["type"], "game_built", "Bo builds on Ann's plot with her permit: {his}");
        assert_eq!(his["piece"]["mine"], true, "{his}");
        let his = his["piece"]["piece_id"].as_u64().unwrap();
        send_json(&mut ann, build_msg(2, "plot:r0-33-0", "wood_foundation", [14.0, 0.0, 20.0], 0)).await;
        let hers = answer(&mut ann, 2).await["piece"]["piece_id"].as_u64().expect("Ann's own foundation");

        later(&clock);
        send_json(&mut bo, with_permit(unbuild_msg(3, hers), &good)).await;
        let r = answer(&mut bo, 3).await;
        assert_eq!((r["reason"].as_str(), r["why"].as_str()), (Some("not_allowed"), Some("not_your_piece")), "Bo cannot take down Ann's: {r}");
        assert_eq!(r["message"], sentence("unbuild", "Wood Foundation", "not_allowed", Some("not_your_piece")));
        later(&clock);
        send_json(&mut ann, unbuild_msg(4, his)).await;
        assert_eq!(answer(&mut ann, 4).await["type"], "game_unbuilt", "Ann takes down Bo's");

        let refused = [
            ("a permit that has run out", "plot:r0-33-0", Some(mint_permit(46, &ann_key, &here, "r0-33-0", &bo_did, now - day, now - 10 * day)), "permit_expired"),
            ("a permit from Cy, who does not hold r0-33-0", "plot:r0-33-0", Some(mint_permit(47, &cy_key, &here, "r0-33-0", &bo_did, now + day, now)), "permit_not_from_holder"),
            ("Ann's r0-33-0 permit on Cy's plot", second_frame.as_str(), Some(good.clone()), "permit_bad"),
            ("a permit Ann gave on another server", "plot:r0-33-0", Some(mint_permit(46, &ann_key, "another.example", "r0-33-0", &bo_did, now + day, now)), "permit_bad"),
            ("no permit at all", "plot:r0-33-0", None, "not_your_plot"),
        ];
        for (k, (what, frame, permit, why)) in refused.iter().enumerate() {
            later(&clock);
            let req = 10 + k as u32;
            let msg = build_msg(req, frame, "wood_wall", [6.0, 0.2, 18.0], 0);
            send_json(&mut bo, match permit { Some(p) => with_permit(msg, p), None => msg }).await;
            let r = answer(&mut bo, req).await;
            assert_eq!((r["type"].as_str(), r["reason"].as_str(), r["why"].as_str()), (Some("game_build_refused"), Some("not_allowed"), Some(*why)), "{what}: {r}");
            assert_eq!(r["message"], sentence("build", "Wood Wall", "not_allowed", Some(*why)), "{what}");
        }
        assert_eq!(rows_in(&state, "plot:r0-33-0"), vec![hers], "only Ann's own foundation stands on r0-33-0");
        assert!(rows_in(&state, second_frame.as_str()).is_empty(), "nothing on Cy's plot");

        for mut s in [ann, cy, bo] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    // ── Ship homes 5b: does my permit work? ───────────────────────────────────
    //
    // `game_permit_check` on a real relay over its socket (shared_build.rs `permit_check`; the
    // judging alone is shared_build_tests.rs `a_permit_check_answers_as_a_build_would`).

    /// The relay key (Dilithium3 public key, hex) of the person whose seed is `[n; 32]`, for one
    /// who never connects.
    fn key_of_seed(n: u8) -> String {
        use humanity_protocol::pq_crypto::{derive_dilithium_seed, DilithiumKeypair};
        hex::encode(DilithiumKeypair::from_seed(&derive_dilithium_seed(&[n; 32])).public_key())
    }

    /// A `game_permit_check` numbered `req_id` for permit `p`, as the game sends it.
    fn permit_check_msg(req_id: u32, p: &humanity_core::build_permission::Permit) -> Value {
        serde_json::json!({ "type": "game_permit_check", "req_id": req_id, "permit": p })
    }

    /// THE SERVER ITSELF KEEPS A HOUSE SHUT, on a real relay: Bo walks into Ann's garden, which is everybody's to walk through, and she
    /// sees him there. Then his game sends a step into her house, as one that ignores every wall would. Without a permit he is put back
    /// before it and told why, and Ann never sees him in her house; once the relay has checked her permit for him, only to come in, the
    /// same step is taken and she does.
    #[tokio::test]
    async fn nobody_steps_into_a_home_they_were_not_let_into() {
        let path = plots_db("home_doors");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, ann_plot) = joiner(&state, port, 96, "DoorAnn").await;
        let (mut bo, bo_key, _) = joiner(&state, port, 97, "DoorBo").await;
        assert_eq!(ann_plot.as_deref(), Some("r0-33-0"));
        let (gate, garden, at) = {
            let w = state.game_world.read().await;
            let at = w.spots("r0-33-0");
            let gate = glam::Vec3::from(w.ground().outside_of("r0-33-0", at.garden));
            (gate.to_array(), (gate + (at.garden - gate).normalize() * 12.0).to_array(), at)
        };
        stand_at(&state, &bo_key, gate).await;
        step_applied(&mut bo, garden, 0).await;
        next_move(&mut ann, garden).await.expect("Ann sees him walk through her garden");

        let (before, room) = (at.before.to_array(), at.behind.to_array());
        stand_at(&state, &bo_key, before).await;
        step_applied(&mut bo, room, 0).await;
        let c = next_game_of(&mut bo, &["game_position_correction"]).await.expect("Bo is put back");
        assert_eq!((c["reason"].as_str(), c["position"].clone()), (Some("not_let_in"), serde_json::json!(before)), "{c}");
        let seen: Vec<Value> = game_messages_for(&mut ann, 400).await.into_iter().flat_map(|g| moves_in(&g, room)).filter(|m| dist_v(&m["position"], room) < 1.0).collect();
        assert!(seen.is_empty(), "Ann saw somebody in her house: {seen:?}");

        let here = crate::relay::audience::test_pass_audience(&state);
        let now = unix_now();
        let grantee = crate::relay::storage::plot_owner_id(&bo_key);
        let mut permit = mint_permit(96, &ann_key, &here, "r0-33-0", &grantee, now + 86_400, now);
        permit.may = humanity_core::build_permission::PermitMay::ComeIn;
        permit.sig = humanity_protocol::pq_crypto::build_plot_permit(&[96; 32], &here, "r0-33-0", &grantee, "come_in", &permit.serial, permit.expiry, now).expect("minted");
        later(&clock);
        send_json(&mut bo, permit_check_msg(1, &permit)).await;
        assert_eq!(permit_status_of(&mut bo, 1).await["ok"], true, "Ann's permit works");
        step_applied(&mut bo, room, 1).await;
        next_move(&mut ann, room).await.expect("Ann sees her guest come in");
        assert!(dist(relay_position(&state, &bo_key).await, room) < 1e-3, "the relay holds him in her house");

        ann.close(None).await.ok();
        bo.close(None).await.ok();
        server.abort();
    }

    /// The relay's answer to permit check `req_id`: the next `game_permit_status` carrying it.
    /// Fails the test when none comes within 10 s.
    async fn permit_status_of(sock: &mut TestSocket, req_id: u32) -> Value {
        next_frame_with(sock, |v| game_payload(v).filter(|g| g["type"] == "game_permit_status" && g["req_id"] == req_id))
            .await
            .unwrap_or_else(|| panic!("no answer to permit check {req_id}"))
    }

    /// The `game_permit_status` a permit that does not work is answered with: `why` and its words.
    fn permit_refused(req_id: u32, plot: &str, why: &str) -> Value {
        use humanity_systems::construction::shared::{why_words, Action, Reason};
        use humanity_core::build_permission::Why;
        let w: Why = serde_json::from_value(serde_json::json!(why)).unwrap();
        let message = why_words(Action::Build, Reason::NotAllowed, Some(w));
        serde_json::json!({ "type": "game_permit_status", "req_id": req_id, "plot": plot, "ok": false, "why": why, "message": message })
    }

    /// How many rows each table of the relay's database holds: what a test compares to show that
    /// something stored nothing.
    fn row_counts(state: &crate::relay::relay::RelayState) -> std::collections::BTreeMap<String, i64> {
        state
            .db
            .with_conn(|c: &rusqlite::Connection| -> rusqlite::Result<std::collections::BTreeMap<String, i64>> {
                let mut q = c.prepare("SELECT name FROM sqlite_master WHERE type = 'table' ORDER BY name")?;
                let names: Vec<String> = q.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
                let mut out = std::collections::BTreeMap::new();
                for n in names {
                    let count: i64 = c.query_row(&format!("SELECT COUNT(*) FROM \"{n}\""), [], |r| r.get(0))?;
                    out.insert(n, count);
                }
                Ok(out)
            })
            .expect("the tables count")
    }

    /// The keys and ids that `logged` names, from `who`: each key whole and its first 16
    /// characters (a key cut short to fit a line is still a key), and each `did:hum`.
    fn keys_named(logged: &str, who: &[&str]) -> Vec<String> {
        let mut named = Vec::new();
        for key in who {
            let did = crate::relay::storage::plot_owner_id(key);
            for told in [key.to_string(), humanity_core::text::prefix(&key, 16).to_string(), did] {
                if logged.contains(&told) {
                    named.push(told);
                }
            }
        }
        named
    }

    /// THE RELAY SAYS WHETHER A PERMIT WORKS, AND TELLS NOTHING ELSE (ship homes 5b, plan sections
    /// 3.5 and 3.11). Bo signs in and, before he joins the shared world, asks whether Ann's permit
    /// for r0-33-0 works: ask again later (`again`), since a game asks after its welcome. Ann holds r0-33-0
    /// and Bo the second home. Joined, Bo asks again: it works (`ok` and nothing more). A second check within
    /// 200 ms is `again`. Nothing is stored (every table keeps its count of rows), and Ann and a
    /// bystander admin are sent nothing at all. Ann steps out and the admin gives r0-33-0 back: the same
    /// permit now answers `permit_not_from_holder`, with its words, which name nobody. The relay's
    /// log has the two lines the proof rig reads, and no line the checks wrote carries any of the
    /// three keys, their first 16 characters, or their `did:hum`. (Older lines in the same log do
    /// name a key, by its first 16 characters since 2026-10-12: a player joining, leaving or losing
    /// their link, and an admin's release, in msg_handlers.rs and home_plots.rs. An admin needs to
    /// know who; they are not the permit check's, which must name nobody.)
    ///
    /// Seen red 2026-10-12 with the holder check skipped in `permit_lets_in`: "after Ann gave p1
    /// back, Bo's permit still works" failed, the answer
    /// `{"ok":true,"plot":"p1","req_id":4,"type":"game_permit_status"}`. The same day, with the
    /// answer sent to every player in the shared world: "Bo's permit checks reached Ann" failed;
    /// and with the check writing a withdrawal row: "a permit check stored something:
    /// [\"friend_cert_revocations: 1\"]" failed.
    #[tokio::test]
    async fn the_relay_says_whether_a_permit_works_and_tells_nothing_else() {
        let (second, _) = next_homes();
        let path = plots_db("permit_check");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let log = LogLines::default();
        let listening = log.listen();
        let (mut admin, admin_key) = bind_socket_from(&state, port, [90u8; 32], Some("CheckAdmin"), 1, Some("10.55.0.90")).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        let (mut ann, ann_key, ann_plot) = joiner(&state, port, 91, "CheckAnn").await;
        let (mut bo, bo_key) = bind_socket_from(&state, port, [92u8; 32], Some("CheckBo"), 1, Some("10.55.0.92")).await;
        let here = crate::relay::audience::test_pass_audience(&state); // a name of this relay any client may use
        let now = unix_now();
        let from_ann = mint_permit(91, &ann_key, &here, "r0-33-0", &crate::relay::storage::plot_owner_id(&bo_key), now + 30 * 86_400, now);

        send_json(&mut bo, permit_check_msg(1, &from_ann)).await;
        let not_joined = permit_status_of(&mut bo, 1).await;
        let again = |req_id: u32| serde_json::json!({ "type": "game_permit_status", "req_id": req_id, "plot": "r0-33-0", "ok": false, "again": true });
        assert_eq!(not_joined, again(1), "a check before joining is asked again later");
        let w = welcome_after_join(&mut bo, "CheckBo").await;
        assert_eq!((ann_plot.as_deref(), welcome_plot(&w).as_deref()), (Some("r0-33-0"), Some(second.as_str())), "Ann r0-33-0, Bo {second}");
        for s in [&mut admin, &mut ann, &mut bo] {
            frames_until_quiet(s, 300).await;
        }
        let rows_before = row_counts(&state);
        let tables = ["friend_cert_revocations", "game_plots", "world_pieces"];
        assert!(tables.iter().all(|t| rows_before.contains_key(*t)), "the count does not read every table: {rows_before:?}");

        later(&clock);
        send_json(&mut bo, permit_check_msg(2, &from_ann)).await;
        let works = permit_status_of(&mut bo, 2).await;
        assert_eq!(works, serde_json::json!({ "type": "game_permit_status", "req_id": 2, "plot": "r0-33-0", "ok": true }), "Ann's permit for Bo works");
        send_json(&mut bo, permit_check_msg(3, &from_ann)).await;
        assert_eq!(permit_status_of(&mut bo, 3).await, again(3), "a second check within 200 ms is asked again later");
        for (who, sock) in [("Ann", &mut ann), ("the admin", &mut admin)] {
            let heard = frames_until_quiet(sock, 400).await;
            assert!(heard.is_empty(), "Bo's permit checks reached {who}: {heard:?}");
        }
        let rows_after = row_counts(&state);
        let changed: Vec<String> = rows_after.iter().filter(|(t, n)| rows_before.get(t.as_str()) != Some(*n)).map(|(t, n)| format!("{t}: {n}")).collect();
        assert!(changed.is_empty(), "a permit check stored something: {changed:?}");

        // Ann steps out, and the admin gives her plot back.
        send_json(&mut ann, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&ann_key).is_none() }).await, "Ann stepped out");
        send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": "r0-33-0" })).await;
        let notice = next_game_of(&mut admin, &["game_admin_notice", "game_admin_error"]).await.expect("the admin is answered");
        assert!(notice["message"].as_str().is_some_and(|m| m.contains("Released the home at 2 Street 18")), "{notice}");
        later(&clock);
        send_json(&mut bo, permit_check_msg(4, &from_ann)).await;
        let gone = permit_status_of(&mut bo, 4).await;
        assert_eq!(gone, permit_refused(4, "r0-33-0", "permit_not_from_holder"), "after Ann gave r0-33-0 back, Bo's permit still works: {gone}");

        drop(listening);
        let logged = log.text();
        for line in ["Game: permit for r0-33-0 checked (ok)", "Game: permit for r0-33-0 checked (not_allowed/permit_not_from_holder)"] {
            assert!(logged.contains(line), "the log has no {line:?}:\n{logged}");
        }
        // Every line the building handlers wrote (the permit check's among them), by their target.
        let ours: String = logged.lines().filter(|l| l.contains("relay::handlers::shared_build:")).map(|l| format!("{l}\n")).collect();
        assert!(ours.lines().count() >= 4, "the permit checks wrote fewer lines than they made:\n{ours}");
        let named = keys_named(&ours, &[&admin_key, &ann_key, &bo_key]);
        assert!(named.is_empty(), "a permit check's log line carries a key: {named:?}\n{ours}");

        for mut s in [admin, ann, bo] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A PERMIT CHECK NEVER ANSWERS ABOUT SOMEONE ELSE'S PERMIT (ship homes 5b, plan section 3.11).
    /// Ann holds r0-33-0, Bo the second home and Cy the third. Cy holds three permits for r0-33-0: one from Ann; one from Dee,
    /// who holds no plot; and one Ann gave and then took back (`cert_revoke` on her own socket,
    /// answered `cert_revoked`). Cy, whose permits they are, is told the truth about each: it
    /// works, `permit_not_from_holder`, `permit_withdrawn`. Bo shows the same three and is told
    /// `permit_bad` each time, word for word the same answer: the signature is checked over Bo's
    /// own id before the withdrawal list or the plot's holder is read, so nothing Bo hears depends
    /// on who holds r0-33-0 or on what Ann took back. Ann and Cy are sent nothing of Bo's checks.
    ///
    /// Seen red 2026-10-12 with the holder read moved before the signature in `permit_lets_in`:
    /// "permit_not_from_holder told about Cy's permit (Dee's, for a plot Dee does not hold)"
    /// failed. And with the withdrawal list read before the signature: "permit_withdrawn told about
    /// Cy's permit (the one Ann took back)" failed.
    #[tokio::test]
    async fn a_permit_check_never_answers_about_someone_elses_permit() {
        let (second, third) = next_homes();
        let path = plots_db("permit_check_others");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, _) = joiner(&state, port, 93, "OthersAnn").await;
        let (mut bo, _, _) = joiner(&state, port, 94, "OthersBo").await;
        let (mut cy, cy_key, cy_plot) = joiner(&state, port, 95, "OthersCy").await;
        assert_eq!(cy_plot.as_deref(), Some(third.as_str()), "Ann r0-33-0, Bo {second}, Cy {third}");
        let dee_key = key_of_seed(96);
        let here = crate::relay::audience::test_pass_audience(&state); // a name of this relay any client may use
        let cy_did = crate::relay::storage::plot_owner_id(&cy_key);
        let now = unix_now();
        let month = now + 30 * 86_400;
        let from_ann = mint_permit(93, &ann_key, &here, "r0-33-0", &cy_did, month, now);
        let from_dee = mint_permit(96, &dee_key, &here, "r0-33-0", &cy_did, month, now);
        let taken_back = mint_permit(93, &ann_key, &here, "r0-33-0", &cy_did, month, now);
        send_json(&mut ann, serde_json::json!({ "type": "cert_revoke", "serial": taken_back.serial })).await;
        let serial = taken_back.serial.clone();
        let revoked = next_frame_with(&mut ann, |v| (v["type"] == "cert_revoked" && v["serial"] == serial.as_str()).then(|| v.clone())).await;
        assert!(revoked.is_some(), "Ann's withdrawal is answered");
        for s in [&mut ann, &mut bo, &mut cy] {
            frames_until_quiet(s, 300).await;
        }

        let permits = [("Ann's", &from_ann, None), ("Dee's, for a plot Dee does not hold", &from_dee, Some("permit_not_from_holder")), ("the one Ann took back", &taken_back, Some("permit_withdrawn"))];
        for (k, (what, p, why)) in permits.iter().enumerate() {
            later(&clock);
            let req = 10 + k as u32;
            send_json(&mut cy, permit_check_msg(req, p)).await;
            let r = permit_status_of(&mut cy, req).await;
            let want = match why {
                None => serde_json::json!({ "type": "game_permit_status", "req_id": req, "plot": "r0-33-0", "ok": true }),
                Some(w) => permit_refused(req, "r0-33-0", w),
            };
            assert_eq!(r, want, "Cy is told the truth about {what}");
        }
        let mut told = Vec::new();
        for (k, (what, p, _)) in permits.iter().enumerate() {
            later(&clock);
            let req = 20 + k as u32;
            send_json(&mut bo, permit_check_msg(req, p)).await;
            let r = permit_status_of(&mut bo, req).await;
            assert_eq!(r, permit_refused(req, "r0-33-0", "permit_bad"), "{} told about Cy's permit ({what}): {r}", r["why"].as_str().unwrap_or("something"));
            told.push(r.as_object().unwrap().iter().filter(|(f, _)| *f != "req_id").map(|(f, v)| format!("{f}={v}")).collect::<Vec<_>>());
        }
        assert!(told.windows(2).all(|w| w[0] == w[1]), "Bo heard different answers about Cy's permits: {told:?}");
        for (who, sock) in [("Ann", &mut ann), ("Cy", &mut cy)] {
            let heard = frames_until_quiet(sock, 400).await;
            assert!(heard.is_empty(), "Bo's checks reached {who}: {heard:?}");
        }

        for mut s in [ann, bo, cy] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A PERMIT CHECK SAYS WHEN A PERMIT WAS TAKEN BACK (ship homes 5b, amendment A1). Ann holds
    /// r0-33-0 and gives Bo (the second home) two permits for it. Bo's check of the first works. Ann takes it back
    /// over her own socket (`cert_revoke`, answered `cert_revoked`): Bo's next check of it says
    /// `permit_withdrawn` with its words, and a wall he builds on r0-33-0 with it is refused the same,
    /// while the second permit still works (a withdrawal names one permit).
    ///
    /// Seen red 2026-10-12 with the withdrawal lookup skipped in `permit_lets_in`: "after Ann took
    /// it back, Bo's permit still works" failed, the answer
    /// `{"ok":true,"plot":"p1","req_id":2,"type":"game_permit_status"}`.
    #[tokio::test]
    async fn a_permit_check_says_when_a_permit_was_taken_back() {
        let (second, _) = next_homes();
        let path = plots_db("permit_check_withdrawn");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, _) = joiner(&state, port, 97, "TakeBackAnn").await;
        let (mut bo, bo_key, bo_plot) = joiner(&state, port, 98, "TakeBackBo").await;
        assert_eq!(bo_plot.as_deref(), Some(second.as_str()), "Ann r0-33-0, Bo {second}");
        let here = crate::relay::audience::test_pass_audience(&state); // a name of this relay any client may use
        let bo_did = crate::relay::storage::plot_owner_id(&bo_key);
        let now = unix_now();
        let first = mint_permit(97, &ann_key, &here, "r0-33-0", &bo_did, now + 30 * 86_400, now);
        let second = mint_permit(97, &ann_key, &here, "r0-33-0", &bo_did, now + 30 * 86_400, now);

        send_json(&mut bo, permit_check_msg(1, &first)).await;
        assert_eq!(permit_status_of(&mut bo, 1).await["ok"], true, "before it is taken back, Bo's permit works");
        send_json(&mut ann, serde_json::json!({ "type": "cert_revoke", "serial": first.serial })).await;
        let serial = first.serial.clone();
        let revoked = next_frame_with(&mut ann, |v| (v["type"] == "cert_revoked" && v["serial"] == serial.as_str()).then(|| v.clone())).await;
        assert!(revoked.is_some(), "Ann's withdrawal is answered");

        later(&clock);
        send_json(&mut bo, permit_check_msg(2, &first)).await;
        let taken = permit_status_of(&mut bo, 2).await;
        assert_eq!(taken, permit_refused(2, "r0-33-0", "permit_withdrawn"), "after Ann took it back, Bo's permit still works: {taken}");
        later(&clock);
        send_json(&mut bo, with_permit(build_msg(3, "plot:r0-33-0", "wood_wall", [6.0, 0.2, 18.0], 0), &first)).await;
        let r = answer(&mut bo, 3).await;
        assert_eq!((r["type"].as_str(), r["reason"].as_str(), r["why"].as_str()), (Some("game_build_refused"), Some("not_allowed"), Some("permit_withdrawn")), "a build with it: {r}");
        later(&clock);
        send_json(&mut bo, permit_check_msg(4, &second)).await;
        assert_eq!(permit_status_of(&mut bo, 4).await["ok"], true, "the second permit still works");

        for mut s in [ann, bo] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A role that has the ship-editing rank and nothing else, as Server Settings > Roles makes
    /// one.
    fn shipwright_role() -> crate::relay::storage::RoleDef {
        crate::relay::storage::RoleDef {
            id: "shipwright".into(),
            label: "Shipwright".into(),
            built_in: false,
            trust_level: 2,
            base_tier: "verified".into(),
            can_edit_ship: true,
            ..Default::default()
        }
    }

    /// THE SHIP'S SHARED SPACES NEED THE RANK (decision 4 of the increment 5 plan). In the Commons
    /// Pat, a plain player, is refused `not_allowed` / `ship_rank` with the one sentence for it;
    /// Rae, whose role has `can_edit_ship`, builds a wall there, and Pat, with the Commons in view,
    /// sees it go up; Ada, an admin (the built-in role has the rank), builds another. Two rows,
    /// both in the Commons.
    ///
    /// Seen red 2026-10-05 with the shared spaces open to anyone in `may_build`: "Pat, a plain
    /// player, in the Commons: {...\"type\":\"game_built\"}".
    #[tokio::test]
    async fn the_ships_spaces_need_the_rank() {
        let path = plots_db("sb_rank");
        let (state, port, server) = relay_on(&path).await;
        let _clock = limit_clock(&state); // each of the three builds once: no wait needed
        state.db.upsert_role(&shipwright_role()).expect("a role with the rank");
        let (mut pat, _, _) = joiner(&state, port, 51, "RankPat").await;
        let (mut rae, rae_key, _) = joiner(&state, port, 52, "RankRae").await;
        let (mut ada, ada_key, _) = joiner(&state, port, 53, "RankAda").await;
        state.db.set_role(&rae_key, "shipwright").expect("Rae is a shipwright");
        state.db.set_role(&ada_key, "admin").expect("Ada is an admin");

        send_json(&mut pat, build_msg(1, "zone:commons", "wood_wall", [11.0, 0.0, 50.0], 0)).await;
        let r = answer(&mut pat, 1).await;
        assert_eq!(r["type"], "game_build_refused", "Pat, a plain player, in the Commons: {r}");
        assert_eq!((r["reason"].as_str(), r["why"].as_str()), (Some("not_allowed"), Some("ship_rank")), "{r}");
        assert_eq!(r["message"], sentence("build", "Wood Wall", "not_allowed", Some("ship_rank")));

        send_json(&mut rae, build_msg(2, "zone:commons", "wood_wall", [11.0, 0.0, 50.0], 0)).await;
        let built = answer(&mut rae, 2).await;
        assert_eq!((built["type"].as_str(), built["frame"].as_str()), (Some("game_built"), Some("zone:commons")), "Rae, a shipwright: {built}");
        let seen = next_frame_with(&mut pat, |v| game_payload(v).filter(|g| g["type"] == "game_built" && g["frame"] == "zone:commons")).await;
        assert!(seen.is_some(), "Pat, with the Commons in view, sees Rae's wall go up");
        send_json(&mut ada, build_msg(3, "zone:commons", "wood_wall", [11.0, 0.0, 46.0], 0)).await;
        assert_eq!(answer(&mut ada, 3).await["type"], "game_built", "Ada, an admin");
        assert_eq!(rows_in(&state, "zone:commons").len(), 2, "two rows in the Commons");

        for mut s in [pat, rae, ada] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// THE WELCOME SAYS WHAT THIS PLAYER MAY DO beyond their own plot (shared.rs `Ranks`): a plain
    /// player nothing; a shipwright (a role with `can_edit_ship`) builds in the ship's shared
    /// spaces; an admin and the owner also take down anything.
    ///
    /// Seen red 2026-10-05 on the welcome before the field: "RankPlain: null".
    #[tokio::test]
    async fn the_welcome_says_what_this_player_may_do() {
        let path = plots_db("sb_welcome_ranks");
        let (state, port, server) = relay_on(&path).await;
        state.db.upsert_role(&shipwright_role()).expect("a role with the rank");
        let cases = [(54u8, "RankPlain", None, false, false), (55, "RankWright", Some("shipwright"), true, false), (56, "RankAdmin", Some("admin"), true, true), (57, "RankOwner", Some("owner"), true, true)];
        for (n, name, role, can_edit_ship, take_down_any) in cases {
            let (mut sock, key) = bind_socket_from(&state, port, [n; 32], Some(name), 1, Some(&format!("10.55.0.{n}"))).await;
            if let Some(role) = role {
                if role == "owner" { state.db.claim_owner(&key, 0).expect("the owner"); } else { state.db.set_role(&key, role).expect("a role"); }
            }
            let w = welcome_after_join(&mut sock, name).await;
            let want = serde_json::json!({ "can_edit_ship": can_edit_ship, "take_down_any": take_down_any });
            assert_eq!(w["ranks"], want, "{name}: {}", w["ranks"]);
            sock.close(None).await.ok();
        }
        server.abort();
    }

    /// A JOIN GETS THE PLOTS IN VIEW AND NOT THE FAR ONES (increment 4's 250 m and 300 m, by each
    /// frame's floor). Pieces stand on r0-30-0 and on r0-18-0, at the far end of the row of plots, 382 m
    /// from r0-33-0. A player joining at r0-33-0's door has in view every frame whose floor comes
    /// within 250 m of where they stand (r0-33-0 to r0-38-0 and the Commons among them). They are sent r0-30-0's list, with its
    /// piece, and not a word of the others, where nobody has built. Walking along Main Street to 249 m from r0-18-0 brings r0-18-0's
    /// list, with its piece, and takes out of view every frame in view at the door that is now past 300 m (the
    /// far end of the row behind them); walking back to 301 m takes r0-18-0 out again, and they are told that.
    ///
    /// Until the seed ship was deleted on 2026-12-18 the frames were listed by hand: the Commons,
    /// First Street, r0-33-0 to r0-38-0, the cabin block's hall and its sixteen cabins and General Services
    /// at the door, r0-18-0 1 km up First Street. The generated ship's (ring_plots.rs) are worked out
    /// from the ship as it stands.
    ///
    /// Seen red 2026-12-24 with twelve columns of homes open and a message a frame (GitHub run 51535681473): "r0-18-0 came into
    /// view, with its piece / left: [] / right: [2]", over a hundred came and as many went in one step, more than the relay's send
    /// queue holds. And
    /// 2026-10-05 with every frame sent on a join: "the frames in view at p1's door /
    /// left: {\"plot:r0-32-0\", \"plot:r0-20-0\", \"plot:r0-48-0\", \"plot:r0-18-0\", ...".
    #[tokio::test]
    async fn a_join_gets_the_plots_in_view_and_not_the_far_ones() {
        let path = plots_db("sb_view");
        let (state, port, server) = relay_on(&path).await;
        let on_p2 = keep_pieces(&state, "plot:r0-30-0", 1, "did:hum:TheHolderOfP2").await[0];
        let on_p12 = keep_pieces(&state, "plot:r0-18-0", 1, "did:hum:TheHolderOfP12").await[0];
        let (mut j, j_key, plot) = joiner(&state, port, 58, "ViewJoiner").await;
        assert_eq!(plot.as_deref(), Some("r0-33-0"));
        let lists = shared_build_messages_until(&mut j, |n| !n.is_empty()).await;
        let in_view = frames_within(where_stands(&state, &j_key).await, 250.0);
        for must in ["plot:r0-33-0", "plot:r0-30-0", "plot:r0-38-0", "zone:commons"] {
            assert!(in_view.contains(must), "{must} is within 250 m of r0-33-0's door: {in_view:?}");
        }
        assert!(!in_view.contains("plot:r0-18-0"), "r0-18-0 is far from r0-33-0's door: {in_view:?}");
        let seen = |state: std::sync::Arc<crate::relay::relay::RelayState>, key: String| async move { state.game_world.read().await.pieces.in_view_of(&key) };
        assert_eq!(seen(state.clone(), j_key.clone()).await, in_view, "the frames in view at r0-33-0's door");
        assert_eq!(lists.len(), 1, "one message, the pieces on r0-30-0, and nothing of the other {} frames in view: {lists:?}", in_view.len() - 1);
        let p2 = lists.iter().find(|g| g["frame"] == "plot:r0-30-0").unwrap();
        assert_eq!(ids_of(p2["pieces"].as_array().unwrap()), vec![on_p2], "r0-30-0's list has its piece");

        // Along Main Street (z -0.5, just fore of the plots' ends) to 249 m from r0-18-0's floor.
        let p12_x = humanity_ship::ship_structure::ShipPlots::load(std::path::Path::new("data")).expect("the ship loads").plot("r0-18-0").expect("the ship has r0-18-0").origin.0;
        let there = [p12_x - 249.0, 1.7, -0.5];
        // A metre out of its view, and one step into it (what is in view is looked at again 25 metres from
        // where it last was, shared_build.rs `LOOK_AGAIN_M`: she stands far from there).
        stand_at(&state, &j_key, [there[0] - 2.2, 1.7, -0.5]).await;
        step_applied(&mut j, there, 0).await;
        let news = shared_build_messages_until(&mut j, |n| n.len() > 1 && n.iter().any(|g| g["frame"] == "plot:r0-18-0")).await;
        let p12 = news.iter().find(|g| g["frame"] == "plot:r0-18-0").expect("r0-18-0 came into view");
        assert_eq!(ids_of(p12["pieces"].as_array().unwrap()), vec![on_p12], "with its piece");
        let still = frames_within(there, 300.0);
        assert!(in_view.iter().any(|f| !still.contains(f)), "some frame at the door is past 300 m from here");
        let want: std::collections::BTreeSet<String> = in_view.iter().filter(|f| still.contains(*f)).cloned().chain(frames_within(there, 250.0)).collect();
        assert_eq!(seen(state.clone(), j_key.clone()).await, want, "the far end of the row behind is out of view");
        assert_eq!((frames_gone(&news), news.len()), (["plot:r0-30-0".to_string()].into(), 2), "of all that came and went, only these two have a piece on them: {news:?}");

        // Back to 311 m from r0-18-0's floor: out of view past 300 m, or up to 25 metres later (`LOOK_AGAIN_M`).
        stand_at(&state, &j_key, [p12_x - 309.0, 1.7, -0.5]).await;
        step_applied(&mut j, [p12_x - 311.0, 1.7, -0.5], 0).await;
        let news = shared_build_messages_until(&mut j, |n| !n.is_empty()).await;
        assert_eq!((frames_gone(&news), news.len()), (["plot:r0-18-0".to_string()].into(), 1), "r0-18-0 left the view by 311 m, and that is all they are told: {news:?}");

        j.close(None).await.ok();
        server.abort();
    }

    /// PIECES KEEP THEIR NUMBERS ACROSS A RECONNECT AND A RELAY RESTART (every piece is its row,
    /// written before anyone is told). Ann builds a foundation and a wall on r0-33-0; her socket
    /// closes and a new one joins: her list of r0-33-0 has both, by the same numbers, `mine`. The relay
    /// restarts on the same database: her list has both again, by the same numbers, with the
    /// frame's count of changes back at 1; and her next piece gets a number higher than any
    /// before.
    ///
    /// Seen red 2026-10-05 with the row's write skipped in `keep` (a number counted in memory):
    /// "after a restart / left: [] / right: [1, 2]".
    #[tokio::test]
    async fn pieces_keep_their_ids_across_a_reconnect_and_a_relay_restart() {
        let path = plots_db("sb_restart");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, _) = joiner(&state, port, 59, "KeepAnn").await;
        send_json(&mut ann, build_msg(1, "plot:r0-33-0", "wood_foundation", [6.0, 0.0, 20.0], 0)).await;
        let first = answer(&mut ann, 1).await["piece"]["piece_id"].as_u64().unwrap();
        later(&clock);
        send_json(&mut ann, build_msg(2, "plot:r0-33-0", "wood_wall", [6.0, 0.2, 18.0], 0)).await;
        let second = answer(&mut ann, 2).await["piece"]["piece_id"].as_u64().unwrap();
        let both = vec![first, second];

        ann.close(None).await.ok();
        assert!(wait_until(|| async { live_count(&state, &ann_key).await == 0 }).await, "the socket closed");
        let (mut again, _, _) = joiner(&state, port, 59, "KeepAnn").await;
        let (_, pieces, _) = whole_list(&mut again, "plot:r0-33-0").await;
        assert_eq!(ids_of(&pieces), both, "after a reconnect");
        assert!(pieces.iter().all(|p| p["mine"] == true), "both hers: {pieces:?}");
        again.close(None).await.ok();

        server.abort();
        drop(state);
        let (state, port, server) = relay_on(&path).await;
        let (mut after, _, _) = joiner(&state, port, 59, "KeepAnn").await;
        let (seq, pieces, _) = whole_list(&mut after, "plot:r0-33-0").await;
        assert_eq!(ids_of(&pieces), both, "after a restart / left: {:?} / right: {both:?}", ids_of(&pieces));
        assert_eq!(seq, 1, "a restarted relay counts the pieces it finds as the first change");
        assert!(pieces.iter().all(|p| p["mine"] == true), "both still hers: {pieces:?}");
        send_json(&mut after, build_msg(3, "plot:r0-33-0", "wood_foundation", [14.0, 0.0, 20.0], 0)).await;
        let third = answer(&mut after, 3).await["piece"]["piece_id"].as_u64().unwrap();
        assert!(third > second, "a new piece's number is higher than any before: {third} after {second}");

        after.close(None).await.ok();
        server.abort();
    }

    /// EVERY CHANGE MOVES ITS FRAME'S SEQ BY ONE, AND THE LIST CARRIES IT (shared.rs `seq`). Bo
    /// joins with nothing built anywhere, and is told nothing. Ann builds three pieces on r0-33-0 (answered 1, 2, 3, and
    /// Bo is told 1, 2, 3) and takes the second down (4, to both). Cy, joining after, is sent r0-33-0's
    /// list at 4 with the two pieces still standing, and Bo, asking for r0-33-0 again, the same. Lists
    /// asked for again come one a second per player, whichever frame (`PIECES_REQUEST_INTERVAL_MS`,
    /// the pace the game keeps): Bo's ask for r0-30-0 straight after is refused `rate_limited`, and a
    /// second later answered with r0-30-0's list, empty, in one part.
    ///
    /// Seen red 2026-10-05 with a take-down leaving its frame's count where it was: "Ann's
    /// take-down is change 4 / left: Number(3) / right: 4"; and with the limit kept per player
    /// AND frame (as first built): "another frame's list within the second:
    /// {\"frame\":\"plot:r0-30-0\",\"part\":1,\"parts\":1,\"pieces\":[],...,\"type\":\"game_pieces\"}".
    #[tokio::test]
    async fn every_change_moves_its_frames_seq_by_one_and_the_snapshot_carries_it() {
        let path = plots_db("sb_seq");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, _, _) = joiner(&state, port, 61, "SeqAnn").await;
        let (mut bo, _, _) = joiner(&state, port, 62, "SeqBo").await;
        let told = shared_build_messages_for(&mut bo, 500).await;
        assert!(told.is_empty(), "nobody has built anywhere, so Bo is told of no frame: {told:?}");

        let mut ids = Vec::new();
        // Inside r0-33-0's 21 m since 2026-12-18 (x 10, 20, 30 on the seed ship's 55 m plots).
        for (k, x) in [4.0f32, 10.0, 16.0].into_iter().enumerate() {
            later(&clock);
            let req = k as u32 + 1;
            send_json(&mut ann, build_msg(req, "plot:r0-33-0", "wood_foundation", [x, 0.0, 20.0], 0)).await;
            let a = answer(&mut ann, req).await;
            assert_eq!(a["seq"], req as u64, "Ann's build {req}: {a}");
            ids.push(a["piece"]["piece_id"].as_u64().unwrap());
            let b = next_game_of(&mut bo, &["game_built"]).await.expect("Bo is told");
            assert_eq!(b["seq"], req as u64, "Bo is told build {req}: {b}");
        }
        later(&clock);
        send_json(&mut ann, unbuild_msg(9, ids[1])).await;
        assert_eq!(answer(&mut ann, 9).await["seq"], 4, "Ann's take-down is change 4");
        let down = next_game_of(&mut bo, &["game_unbuilt"]).await.expect("Bo is told of the take-down");
        assert_eq!(down["seq"].as_u64(), Some(4), "Bo is told the take-down at 4 / left: {} / right: 4", down["seq"]);

        let (mut cy, _, _) = joiner(&state, port, 63, "SeqCy").await;
        let (seq, pieces, _) = whole_list(&mut cy, "plot:r0-33-0").await;
        assert_eq!((seq, ids_of(&pieces)), (4, vec![ids[0], ids[2]]), "Cy's list of r0-33-0");
        clock.advance(std::time::Duration::from_millis(1100));
        send_json(&mut bo, serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-33-0" })).await;
        let (seq, pieces, _) = whole_list(&mut bo, "plot:r0-33-0").await;
        assert_eq!((seq, ids_of(&pieces)), (4, vec![ids[0], ids[2]]), "Bo's list of r0-33-0, asked for again");
        // One list a second per player, whichever frame (the game asks again after a refusal).
        send_json(&mut bo, serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-30-0" })).await;
        let r = next_game_of(&mut bo, &["game_build_refused", "game_pieces"]).await.expect("an answer");
        let got = (r["type"].as_str(), r["action"].as_str(), r["reason"].as_str());
        assert_eq!(got, (Some("game_build_refused"), Some("pieces"), Some("rate_limited")), "another frame's list within the second: {r}");
        clock.advance(std::time::Duration::from_millis(1100));
        send_json(&mut bo, serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-30-0" })).await;
        let (_, p2, parts) = whole_list(&mut bo, "plot:r0-30-0").await;
        assert_eq!((p2.len(), parts), (0, vec![(1, 1)]), "a second later, r0-30-0's list: empty, one part");

        for mut s in [ann, bo, cy] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A LARGE PLOT ARRIVES IN PARTS (shared.rs `PIECES_PER_PART`, 128 to a message). With 300
    /// pieces on r0-33-0, a player joining is sent r0-33-0's list as parts 1, 2 and 3 of 3 (128, 128 and 44
    /// pieces), each at the frame's count of changes, every piece once; and an empty plot, asked for, as one
    /// part with no pieces.
    ///
    /// Seen red 2026-10-05 with the parts numbered from 0: "p1's list in three parts / left: [(0,
    /// 3), (1, 3), (2, 3)] / right: [(1, 3), (2, 3), (3, 3)]".
    #[tokio::test]
    async fn a_large_plot_arrives_in_parts() {
        let path = plots_db("sb_parts");
        let (state, port, server) = relay_on(&path).await;
        let kept = keep_pieces(&state, "plot:r0-33-0", 300, "did:hum:ABusyBuilder").await;
        let (mut j, _, _) = joiner(&state, port, 64, "PartsJoiner").await;
        let (seq, pieces, parts) = whole_list(&mut j, "plot:r0-33-0").await;
        assert_eq!(parts, vec![(1, 3), (2, 3), (3, 3)], "r0-33-0's list in three parts / left: {parts:?} / right: [(1, 3), (2, 3), (3, 3)]");
        assert_eq!(seq, 300, "every part at the frame's count of changes");
        let mut got = ids_of(&pieces);
        got.sort_unstable();
        assert_eq!(got, kept, "every piece once");
        send_json(&mut j, serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-38-0" })).await;
        let (_, empty, parts) = whole_list(&mut j, "plot:r0-38-0").await;
        assert_eq!((empty.len(), parts), (0, vec![(1, 1)]), "an empty plot is one part with no pieces");

        j.close(None).await.ok();
        server.abort();
    }

    /// A LIST ASKED FOR A FRAME OUT OF VIEW COMES ALL THE SAME, THEN THE WORD THAT IT IS OUT OF
    /// VIEW (review of increment 5, finding 2). A game settles a build or a take-down whose answer
    /// it lost by that frame's list, wherever the player stands: after a Respawn they stand at
    /// their door, and a piece they built in the Commons (with the rank) or the far end of their
    /// own plot can be out of view. Before the fix the relay answered such an ask with
    /// the word that it is out of view alone, so the build could never be settled. A piece stands on r0-18-0,
    /// 1 km from r0-33-0's door, where the player joins: asked for r0-18-0's list, they are sent it, with
    /// the piece, and then a `game_view` that says r0-18-0 is gone, so their game holds nothing of it
    /// afterwards; asked for a frame in view, they are sent its list alone.
    ///
    /// Seen red 2026-10-05 on inc5-integration (d6c327c62): "p12's list never came: [(\"game_frame_out_of_view\",
    /// \"plot:r0-18-0\")]".
    #[tokio::test]
    async fn a_list_asked_for_a_frame_out_of_view_comes_then_the_word_that_it_is_out_of_view() {
        let path = plots_db("sb_far_list");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let on_p12 = keep_pieces(&state, "plot:r0-18-0", 1, "did:hum:TheHolderOfP12").await[0];
        let (mut j, _, plot) = joiner(&state, port, 74, "FarListJoiner").await;
        assert_eq!(plot.as_deref(), Some("r0-33-0"));
        let _ = shared_build_messages_for(&mut j, 500).await;
        send_json(&mut j, serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-18-0" })).await;
        let got = shared_build_messages_for(&mut j, 800).await;
        let kinds: Vec<(&str, &str)> = got.iter().map(|g| (g["type"].as_str().unwrap_or(""), g["frame"].as_str().unwrap_or(""))).collect();
        assert_eq!(kinds, vec![("game_pieces", "plot:r0-18-0"), ("game_view", "")], "r0-18-0's list never came: {kinds:?}");
        assert_eq!((frames_gone(&got[1..]), frames_come(&got[1..]).len()), (["plot:r0-18-0".to_string()].into(), 0), "and it is out of view");
        assert_eq!(ids_of(got[0]["pieces"].as_array().unwrap()), vec![on_p12], "with its piece");
        clock.advance(std::time::Duration::from_millis(1100));
        send_json(&mut j, serde_json::json!({ "type": "game_pieces_request", "frame": "plot:r0-33-0" })).await;
        let got = shared_build_messages_for(&mut j, 800).await;
        let kinds: Vec<(&str, &str)> = got.iter().map(|g| (g["type"].as_str().unwrap_or(""), g["frame"].as_str().unwrap_or(""))).collect();
        assert_eq!(kinds, vec![("game_pieces", "plot:r0-33-0")], "a frame in view: its list alone");

        j.close(None).await.ok();
        server.abort();
    }

    /// EACH PLAYER'S CHECK NAMES THE FRAMES IN THEIR VIEW THAT WERE BUILT IN, EACH WITH ITS SEQ, AND THEIR RANKS AS THEY
    /// STAND NOW (the review of increment 5, findings 1 and 5). The relay's 5 s `game_time_sync`
    /// loop calls `send_checks`; here it is called directly. Ann joins at r0-33-0's door with no rank and
    /// builds a foundation on r0-33-0 (its first change). Her check names r0-33-0 at 1, and none of the others in her
    /// view, where nobody has built, and says she may do nothing beyond her own plot; Bo, at the second home, is sent a
    /// check of his own, the same. An admin gives Ann a role with `can_edit_ship` while she plays: her next
    /// check says so, without a rejoin, and her wall in the Commons is kept. The role taken away
    /// again, the check after says that too.
    ///
    /// Seen red 2026-10-05 with the check's ranks left at none (`Ranks::default()` in
    /// `check_messages`): "a rank given mid-session reaches the next check / left:
    /// {\"can_edit_ship\":false,\"take_down_any\":false} / right:
    /// {\"can_edit_ship\":true,\"take_down_any\":false}".
    #[tokio::test]
    async fn each_check_names_the_frames_in_view_with_their_seq_and_the_ranks_as_they_stand() {
        let (second, _) = next_homes();
        let second_frame = format!("plot:{second}");
        let path = plots_db("sb_check");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        state.db.upsert_role(&shipwright_role()).expect("a role with the rank");
        let (mut ann, ann_key, plot) = joiner(&state, port, 75, "CheckAnn").await;
        assert_eq!(plot.as_deref(), Some("r0-33-0"));
        let (mut bo, _, bo_plot) = joiner(&state, port, 76, "CheckBo").await;
        assert_eq!(bo_plot.as_deref(), Some(second.as_str()));
        send_json(&mut ann, build_msg(1, "plot:r0-33-0", "wood_foundation", [6.0, 0.0, 20.0], 0)).await;
        assert_eq!(answer(&mut ann, 1).await["seq"], 1, "r0-33-0's first change");
        let checks = |v: &Value| game_payload(v).filter(|g| g["type"] == "game_pieces_check");
        let none = serde_json::json!({ "can_edit_ship": false, "take_down_any": false });

        crate::relay::handlers::shared_build::send_checks(&state, None).await;
        let c = next_frame_with(&mut ann, checks).await.expect("Ann's check");
        let near = frames_within(where_stands(&state, &ann_key).await, 250.0);
        assert!(near.contains("zone:commons") && near.contains(&second_frame), "the Commons and {second} are in view of r0-33-0's door: {near:?}");
        let want = serde_json::json!({ "plot:r0-33-0": 1 });
        assert_eq!(c["frames"], want, "of the {} frames in view at r0-33-0's door, r0-33-0 at its one change: {c}", near.len());
        assert_eq!(c["ranks"], none, "no rank: {c}");
        let b = next_frame_with(&mut bo, checks).await.expect("Bo's check");
        assert_eq!(b["frames"], want, "Bo's own check: r0-33-0 is in his view too, and nobody has built on his plot: {b}");
        assert_eq!(b["ranks"], none);

        state.db.set_role(&ann_key, "shipwright").expect("the rank given");
        crate::relay::handlers::shared_build::send_checks(&state, None).await;
        let c = next_frame_with(&mut ann, checks).await.expect("Ann's next check");
        let given = serde_json::json!({ "can_edit_ship": true, "take_down_any": false });
        assert_eq!(c["ranks"], given, "a rank given mid-session reaches the next check / left: {} / right: {given}", c["ranks"]);
        later(&clock);
        send_json(&mut ann, build_msg(2, "zone:commons", "wood_wall", [11.0, 0.0, 50.0], 0)).await;
        assert_eq!(answer(&mut ann, 2).await["type"], "game_built", "her wall in the Commons is kept");

        state.db.set_role(&ann_key, "verified").expect("the rank taken away");
        crate::relay::handlers::shared_build::send_checks(&state, None).await;
        let c = next_frame_with(&mut ann, checks).await.expect("the check after");
        assert_eq!(c["ranks"], none, "taken away: {c}");
        assert_eq!(c["frames"]["zone:commons"], 1, "the Commons at its one change: {c}");

        for mut s in [ann, bo] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A REFUSED BUILD SAYS WHY AND STORES NOTHING (shared.rs `Reason`, each with the one sentence
    /// for it). On Ann's own r0-33-0, each of these is refused with its reason, its request's number
    /// and its sentence, and no row is kept: a foundation half a metre off the grid
    /// (`off_grid`); one tilted ten degrees (`bad_turn`); one a metre too wide (`bad_scale`); one
    /// whose x is JSON's NaN, null (`bad_shape`), or a number past f32's range (`bad_shape`); an
    /// unknown blueprint (`unknown_blueprint`); a furnace, which is not shareable
    /// (`not_shared`); a planet site and a plot this ship lacks (`bad_frame`); a foundation over
    /// r0-33-0's line (`outside_frame`); one below the deck (`out_of_bounds`). Then a build from a
    /// player not in the shared world (`not_in_game`); a second build within 200 ms of the first
    /// (`rate_limited`); and taking down a piece that is not there (`no_such_piece`). Every row is
    /// checked and the wrong ones are listed together.
    ///
    /// Seen red 2026-10-05, each row with its own check removed (all at once; every row is
    /// checked, so each shows its own failure), every one answered with something else:
    ///   - off the grid, tilted, too wide, below the deck, over r0-32-0's line, a furnace, a second
    ///     build within 200 ms: "expected <reason>, got {...\"type\":\"game_built\"}" (kept, and
    ///     the tilted and too-wide ones made exact, so nobody could tell);
    ///   - JSON's null read as 0: "expected bad_shape, got {...\"position\":[0.0,0.0,14.0],...
    ///     \"type\":\"game_built\"}";
    ///   - past f32's range, both finite checks removed: "expected bad_shape, got
    ///     {...\"position\":[null,0.0,14.0],...\"type\":\"game_built\"}" (a piece at infinity, sent
    ///     to everyone as null);
    ///   - an unknown blueprint taken as a foundation: "expected unknown_blueprint, got
    ///     {...\"reason\":\"bad_scale\",...}";
    ///   - a planet site and plot p99 taken as r0-32-0: "expected bad_frame, got {\"frame\":\"plot:r0-32-0\",
    ///     ...\"type\":\"game_built\"}";
    ///   - a player not in the world taken as a guest: "expected not_in_game, got
    ///     {...\"reason\":\"not_allowed\",...\"why\":\"guest\"}";
    ///   - a missing piece answered as taken down: "expected no_such_piece, got
    ///     {\"frame\":\"plot:r0-32-0\",\"piece_id\":999999,\"req_id\":23,\"seq\":0,\"type\":\"game_unbuilt\"}".
    #[tokio::test]
    async fn a_refused_build_says_why_and_stores_nothing() {
        let path = plots_db("sb_refused");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, _, _) = joiner(&state, port, 65, "RefuseAnn").await;
        let (mut out, _) = bind_socket_from(&state, port, [66u8; 32], Some("RefuseOutside"), 1, Some("10.55.0.66")).await;
        // Each row on a spot of its own, so one that slipped through would read as built (inside
        // r0-33-0's 21 x 34 m since 2026-12-18, the seed ship's plots having been 55 x 89 m).
        let found = |req: u32, at: [f32; 3]| build_msg(req, "plot:r0-33-0", "wood_foundation", at, 0);
        let tilted = {
            let mut m = found(2, [4.0, 0.0, 4.0]);
            let q = (glam::Quat::IDENTITY * glam::Quat::from_rotation_x(10f32.to_radians())).normalize();
            m["rotation"] = serde_json::json!(q.to_array());
            m
        };
        let wide = {
            let mut m = found(3, [16.0, 0.0, 4.0]);
            m["scale"] = serde_json::json!([5.0, 0.2, 4.0]);
            m
        };
        let nan = {
            let mut m = found(4, [10.0, 0.0, 10.0]);
            m["position"] = serde_json::json!([f32::NAN, 0.0, 10.0]);
            m
        };
        let huge: Value = serde_json::from_str(
            &found(5, [10.0, 0.0, 10.0]).to_string().replace("\"position\":[10.0,0.0,10.0]", "\"position\":[1e39,0.0,10.0]"),
        )
        .unwrap();
        assert_eq!(huge["position"][0].as_f64(), Some(1e39), "the message carries a number past f32's range");
        let rows: Vec<(&str, Value, &str, &str)> = vec![
            ("half a metre off the grid", found(1, [10.5, 0.0, 4.0]), "off_grid", "Wood Foundation"),
            ("tilted ten degrees", tilted, "bad_turn", "Wood Foundation"),
            ("a metre too wide", wide, "bad_scale", "Wood Foundation"),
            ("x is JSON's NaN (null)", nan, "bad_shape", "piece"),
            ("x past f32's range", huge, "bad_shape", "piece"),
            ("an unknown blueprint", build_msg(6, "plot:r0-33-0", "no_such_blueprint", [4.0, 0.0, 16.0], 0), "unknown_blueprint", "piece"),
            ("a furnace", build_msg(7, "plot:r0-33-0", "furnace", [10.0, 0.0, 16.0], 0), "not_shared", "Furnace"),
            ("a planet site", build_msg(8, "site:moon-1", "wood_foundation", [16.0, 0.0, 16.0], 0), "bad_frame", "piece"),
            ("a plot this ship lacks", build_msg(9, "plot:p99", "wood_foundation", [4.0, 0.0, 22.0], 0), "bad_frame", "piece"),
            // A 4 m foundation centred on r0-33-0's far edge, 34 m along (21 m until 2026-12-19).
            ("a foundation over r0-33-0's line", found(10, [34.0, 0.0, 22.0]), "outside_frame", "Wood Foundation"),
            ("a foundation below the deck", found(11, [10.0, -2.0, 28.0]), "out_of_bounds", "Wood Foundation"),
        ];
        let mut wrong = Vec::new();
        let mut check = |what: &str, r: &Value, action: &str, reason: &str, piece: &str| {
            let ok = r["type"] == "game_build_refused"
                && r["action"] == action
                && r["reason"] == reason
                && r.get("why").is_none()
                && r["message"] == sentence(action, piece, reason, None);
            if !ok {
                wrong.push(format!("{what}: expected {reason}, got {r}"));
            }
        };
        for (what, msg, reason, piece) in &rows {
            later(&clock);
            let req = msg["req_id"].as_u64().unwrap() as u32;
            send_json(&mut ann, msg.clone()).await;
            check(what, &answer(&mut ann, req).await, "build", reason, piece);
        }
        // Not in the shared world: signed in, never joined.
        send_json(&mut out, found(20, [16.0, 0.0, 22.0])).await;
        check("from a player not in the shared world", &answer(&mut out, 20).await, "build", "not_in_game", "piece");
        // Two builds 0 ms apart on the limit's clock: the second is turned away unjudged.
        later(&clock);
        send_json(&mut ann, found(21, [4.5, 0.0, 28.0])).await;
        send_json(&mut ann, found(22, [16.0, 0.0, 28.0])).await;
        let _ = answer(&mut ann, 21).await;
        check("a second build within 200 ms", &answer(&mut ann, 22).await, "build", "rate_limited", "piece");
        // A piece that is not there.
        later(&clock);
        send_json(&mut ann, unbuild_msg(23, 999_999)).await;
        check("taking down a piece that is not there", &answer(&mut ann, 23).await, "unbuild", "no_such_piece", "piece");

        let kept = state.db.load_world_pieces(&state.game_world.read().await.ship_plots.ship_id).unwrap();
        if !kept.is_empty() {
            wrong.push(format!("rows were kept: {kept:?}"));
        }
        assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));

        ann.close(None).await.ok();
        out.close(None).await.ok();
        server.abort();
    }

    /// NOBODY IS TOLD WHO BUILT WHAT (increment 4's rule that nobody is told who lives where,
    /// carried over to building). Ann builds two pieces on r0-33-0 and takes one down; Bo, her
    /// neighbour, is told each change, then leaves and joins again and is sent r0-33-0's list. Nothing
    /// Bo is sent about building carries a did:hum, an owner, a builder, a name, Ann's key or
    /// Ann's name, and none of it says `mine`. Ann's own copies do say `mine`, her answers and her
    /// list after she joins again.
    ///
    /// Seen red 2026-10-05 with the builder put back on the wire (an `owner` in `game_built`):
    /// "Bo was told who built what (did:hum): {\"frame\":\"plot:r0-32-0\",\"owner\":\"did:hum:PBT8...\",...".
    #[tokio::test]
    async fn nobody_is_told_who_built_what() {
        let path = plots_db("sb_nobody_told");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, _) = joiner(&state, port, 67, "TellsNoAnn").await;
        let (mut bo, _, _) = joiner(&state, port, 68, "TellsNoBo").await;
        let mut to_bo = Vec::new();
        let mut ids = Vec::new();
        // Inside r0-33-0's 21 m since 2026-12-18 (x 10 and 20 on the seed ship's 55 m plots).
        for (k, x) in [4.0f32, 10.0].into_iter().enumerate() {
            later(&clock);
            let req = k as u32 + 1;
            send_json(&mut ann, build_msg(req, "plot:r0-33-0", "wood_foundation", [x, 0.0, 20.0], 0)).await;
            let a = answer(&mut ann, req).await;
            assert_eq!(a["piece"]["mine"], true, "Ann's own copy says mine: {a}");
            ids.push(a["piece"]["piece_id"].as_u64().unwrap());
            to_bo.push(next_game_of(&mut bo, &["game_built"]).await.expect("Bo is told"));
        }
        later(&clock);
        send_json(&mut ann, unbuild_msg(3, ids[0])).await;
        let _ = answer(&mut ann, 3).await;
        to_bo.push(next_game_of(&mut bo, &["game_unbuilt"]).await.expect("Bo is told of the take-down"));
        to_bo.extend(shared_build_messages_for(&mut bo, 300).await);
        send_json(&mut bo, serde_json::json!({ "type": "game_leave" })).await;
        let (seq, pieces, _) = {
            let w = welcome_after_join(&mut bo, "TellsNoBo").await;
            assert!(w.get("ranks").is_some());
            whole_list(&mut bo, "plot:r0-33-0").await
        };
        assert_eq!((seq, ids_of(&pieces)), (3, vec![ids[1]]), "Bo's list of r0-33-0");
        to_bo.push(serde_json::json!({ "pieces": pieces }));
        to_bo.extend(shared_build_messages_for(&mut bo, 300).await);
        for m in &to_bo {
            let text = m.to_string();
            for told in ["did:hum", "owner", "builder", "name", ann_key.as_str(), "TellsNoAnn"] {
                assert!(!text.contains(told), "Bo was told who built what ({told}): {text}");
            }
            assert!(!text.contains("\"mine\""), "Bo's copies never say mine: {text}");
        }

        send_json(&mut ann, serde_json::json!({ "type": "game_leave" })).await;
        welcome_after_join(&mut ann, "TellsNoAnn").await;
        let (_, hers, _) = whole_list(&mut ann, "plot:r0-33-0").await;
        assert_eq!(hers.len(), 1);
        assert_eq!(hers[0]["mine"], true, "Ann's list says her piece is hers: {hers:?}");

        for mut s in [ann, bo] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// THE HOME OF SOMEBODY AWAY GOES TO WHOEVER ASKS ON A FULL SHIP, AND THEIR THINGS COME BACK (2026-12-24, question
    /// 19 of ship-homes-and-logistics.md), over real connections: Ann builds a foundation and is away for forty days;
    /// the ship fills up; Bo picks a home and has her plot, with nothing on it; Ann signs in, joins, and her welcome says
    /// that her home went and that one piece is kept; a home comes free, she picks it, and the answer says once that all
    /// her things are back; her next welcome has it, with her foundation on it, and says nothing of it again. Bo's welcome says nothing of any of it.
    #[tokio::test]
    async fn a_home_of_somebody_away_goes_and_their_things_come_back() {
        let path = plots_db("sb_away");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut ann, ann_key, ann_plot) = joiner(&state, port, 80, "AwayAnn").await;
        let ann_plot = ann_plot.expect("Ann has a home");
        send_json(&mut ann, build_msg(1, &format!("plot:{ann_plot}"), "wood_foundation", [6.0, 0.0, 20.0], 0)).await;
        assert_eq!(answer(&mut ann, 1).await["type"], "game_built");
        send_json(&mut ann, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&ann_key).is_none() }).await, "Ann stepped out");
        ann.close(None).await.ok();
        assert!(wait_until(|| async { !state.live_conns.read().await.sockets.contains_key(&ann_key) }).await, "Ann signed out");

        let (ship, plots) = {
            let w = state.game_world.read().await;
            // (The ship's parks are plots too, and nobody's home.)
            (w.ship_plots.ship_id.clone(), w.plot_ids_of_kind("homestead").iter().map(|id| id.to_string()).collect::<Vec<_>>())
        };
        let ann_did = crate::relay::storage::plot_owner_id(&ann_key);
        state.db.home_holder_here(&ann_did, crate::relay::storage::homes_away::today() - 40).unwrap();
        for plot in plots.iter().filter(|p| **p != ann_plot) {
            state.db.claim_plot(&ship, &format!("did:hum:neighbour-{plot}"), &[plot], &[plot]).unwrap();
        }

        let (mut bo, _) = bind_socket_from(&state, port, [81u8; 32], Some("AwayBo"), 1, Some("10.55.0.81")).await;
        let w = welcome_after_join(&mut bo, "AwayBo").await;
        assert_eq!((welcome_plot(&w), w.get("home_went")), (Some(ann_plot.clone()), None), "Bo is given the home of somebody away: {w}");
        assert!(rows_in(&state, &format!("plot:{ann_plot}")).is_empty(), "with nothing on it");

        let (mut ann, _) = bind_socket_from(&state, port, [80u8; 32], Some("AwayAnn"), 1, Some("10.55.0.80")).await;
        later(&clock);
        let w = welcome_after_join(&mut ann, "AwayAnn").await;
        assert_eq!((welcome_plot(&w), &w["home_went"]), (None, &serde_json::json!({ "days": 30, "kept": 1 })), "no home is free, and Ann is told what happened: {w}");
        send_json(&mut ann, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&ann_key).is_none() }).await);
        let freed = plots.iter().rev().find(|p| **p != ann_plot).unwrap();
        assert!(state.db.release_plot_by_id(&ship, freed).unwrap());
        let picked = home_ask(&mut ann, &clock, Some("homestead")).await;
        assert_eq!((&picked["chose"], &picked["went"]), (&serde_json::json!(true), &serde_json::json!({ "days": 30, "kept": 0 })), "{picked}");
        let w = welcome_after_join(&mut ann, "AwayAnn").await;
        assert_eq!((welcome_plot(&w).as_ref(), w.get("home_went")), (Some(freed), None), "the free home she picked is hers: {w}");
        assert_eq!(rows_in(&state, &format!("plot:{freed}")).len(), 1, "her foundation stands on it");

        ann.close(None).await.ok();
        bo.close(None).await.ok();
        server.abort();
    }

    /// GIVING BACK A PLOT TAKES DOWN WHAT STOOD ON IT (decision 2 of the increment 5 plan), and an
    /// erased account's pieces come down wherever they stand. Ann holds the second home, Bo the third, Cy r0-33-0; Ann and
    /// Cy each give Bo a permit. On the second home stand Ann's foundation and Bo's wall; on the third Bo's
    /// foundation; on r0-33-0 Bo's wall and Cy's foundation. Ann steps out and an admin gives the second home back:
    /// the notice says the 2 pieces came down, the second home keeps no row, and Cy, with the second home in view, is sent
    /// its empty list. Bo erases his account: his plot's foundation comes down with the plot, his
    /// wall on Cy's plot comes down with the account, the receipt counts the 2, no row of his is
    /// left, Cy's foundation stays, and Cy is sent the new lists of the third and r0-33-0.
    ///
    /// Seen red 2026-10-05 with a released plot's pieces left standing (no `take_down_plot` in
    /// the admin's release by plot id): "the release takes p1's pieces down / left: [1, 3] /
    /// right: []".
    ///
    /// Restated 2026-12-22: Cy comes first, onto the home with both the others in view, because a player on Bo's
    /// was sent nothing about Ann's 262 m away. Since 2026-12-23 Ann's is across Main Street from Cy's and Bo's is the
    /// next one along.
    #[tokio::test]
    async fn giving_back_a_plot_takes_down_what_stood_on_it() {
        let (second, third) = next_homes();
        let second_frame = format!("plot:{second}");
        let third_frame = format!("plot:{third}");
        let path = plots_db("sb_give_back");
        let (state, port, server) = relay_on(&path).await;
        let clock = limit_clock(&state);
        let (mut admin, admin_key) = bind_socket_from(&state, port, [69u8; 32], Some("GiveBackAdmin"), 1, Some("10.55.0.69")).await;
        state.db.set_role(&admin_key, "admin").expect("make admin");
        // Cy first, onto r0-33-0, which stands between the other two with both in view.
        let (mut cy, cy_key, _) = joiner(&state, port, 72, "GiveBackCy").await;
        let (mut ann, ann_key, _) = joiner(&state, port, 70, "GiveBackAnn").await;
        let (mut bo, bo_key, _) = joiner(&state, port, 71, "GiveBackBo").await;
        let here = crate::relay::audience::test_pass_audience(&state);
        let bo_did = crate::relay::storage::plot_owner_id(&bo_key);
        let now = unix_now();
        let from_ann = mint_permit(70, &ann_key, &here, second.as_str(), &bo_did, now + 86_400, now);
        let from_cy = mint_permit(72, &cy_key, &here, "r0-33-0", &bo_did, now + 86_400, now);

        send_json(&mut ann, build_msg(1, second_frame.as_str(), "wood_foundation", [6.0, 0.0, 20.0], 0)).await;
        assert_eq!(answer(&mut ann, 1).await["type"], "game_built");
        send_json(&mut cy, build_msg(2, "plot:r0-33-0", "wood_foundation", [6.0, 0.0, 20.0], 0)).await;
        let cys = answer(&mut cy, 2).await["piece"]["piece_id"].as_u64().unwrap();
        for (k, (frame, permit)) in [(second_frame.as_str(), Some(&from_ann)), (third_frame.as_str(), None), ("plot:r0-33-0", Some(&from_cy))].into_iter().enumerate() {
            later(&clock);
            let req = 10 + k as u32;
            let at = if permit.is_some() { [14.0, 0.2, 18.0] } else { [6.0, 0.0, 20.0] };
            let bp = if permit.is_some() { "wood_wall" } else { "wood_foundation" };
            let msg = build_msg(req, frame, bp, at, 0);
            send_json(&mut bo, match permit { Some(p) => with_permit(msg, p), None => msg }).await;
            assert_eq!(answer(&mut bo, req).await["type"], "game_built", "Bo's piece on {frame}");
        }
        assert_eq!(rows_in(&state, second_frame.as_str()).len(), 2);
        let _ = shared_build_messages_for(&mut cy, 300).await;

        // Ann steps out; the admin gives the second home back.
        send_json(&mut ann, serde_json::json!({ "type": "game_leave" })).await;
        assert!(wait_until(|| async { state.game_world.read().await.find_player_entity(&ann_key).is_none() }).await, "Ann stepped out");
        send_json(&mut admin, serde_json::json!({ "type": "game_release_plot", "target": second.as_str() })).await;
        let notice = next_game_of(&mut admin, &["game_admin_notice", "game_admin_error"]).await.expect("the admin is answered");
        let left = rows_in(&state, second_frame.as_str());
        assert!(left.is_empty(), "the release takes {second}'s pieces down / left: {left:?} / right: []");
        let said = notice["message"].as_str().unwrap_or("");
        assert!(said.contains(&format!("Released the home at {}", plain_address(&second))) && said.contains("The 2 pieces built on it came down with it."), "{notice}");
        let (_, p2, _) = whole_list(&mut cy, second_frame.as_str()).await;
        assert!(p2.is_empty(), "Cy, with {second} in view, is sent its empty list: {p2:?}");

        // Bo erases his account.
        erase_and_wait(&state, &mut bo, &bo_key, "GiveBackBo").await;
        let heard = frames_until_quiet(&mut bo, 800).await;
        let receipt = heard.iter().filter_map(|f| f["message"].as_str()).find(|m| m.starts_with("Your account and its data were erased"));
        let receipt = receipt.unwrap_or_else(|| panic!("no erase receipt: {heard:?}"));
        assert!(receipt.contains("world_pieces: 2"), "the receipt counts Bo's 2 pieces: {receipt}");
        assert!(receipt.contains("ship_plots: 1"), "and the plot given back: {receipt}");
        let ship = state.game_world.read().await.ship_plots.ship_id.clone();
        let rows = state.db.load_world_pieces(&ship).unwrap();
        assert!(rows.iter().all(|p| p.owner_did != bo_did), "no row of Bo's is left: {rows:?}");
        assert_eq!(rows_in(&state, "plot:r0-33-0"), vec![cys], "Cy's foundation stays");
        assert!(rows_in(&state, third_frame.as_str()).is_empty(), "Bo's plot is empty");
        let (_, p3, _) = whole_list(&mut cy, third_frame.as_str()).await;
        assert!(p3.is_empty(), "Cy is sent {third}'s empty list: {p3:?}");
        let (_, p1, _) = whole_list(&mut cy, "plot:r0-33-0").await;
        assert_eq!(ids_of(&p1), vec![cys], "Cy is sent r0-33-0's list without Bo's wall");
        let still = state.game_world.read().await.pieces.pieces_in("plot:r0-33-0").iter().map(|p| p.piece_id).collect::<Vec<_>>();
        assert_eq!(still, vec![cys], "and the relay's own copy agrees");

        for mut s in [admin, ann, bo, cy] {
            s.close(None).await.ok();
        }
        server.abort();
    }

    /// A BARE KEY PROVES NOTHING (the upload review, 2026-10-11): an upload and an asset delete
    /// that name a connected admin's key instead of carrying a session token are refused, before a
    /// byte of the file is read. Anyone can list the connected keys (GET /api/peers), so the old
    /// `?key=` let anyone upload as anyone connected (with their role's limit, under their name)
    /// and delete any asset as an admin. Seen red 2026-10-11 against the handler before the fix: "an upload with
    /// only a key is refused" got HTTP/1.1 200 OK, the file stored as the admin's.
    #[tokio::test]
    async fn a_bare_key_is_refused_for_uploads_and_asset_deletes() {
        use tokio::io::{AsyncReadExt, AsyncWriteExt};
        let path = plots_db("bare_key");
        let (state, port, server) = relay_on(&path).await;
        let (sock, admin_key) = bind_socket(&state, port, [151u8; 32], Some("KeyAdmin"), 1).await;
        state.db.set_role(&admin_key, "admin").unwrap();

        // One raw HTTP request; the status line of the answer and its body.
        let ask = |method: &'static str, target: String, body: Vec<u8>, content_type: &'static str| async move {
            let mut s = tokio::net::TcpStream::connect(("127.0.0.1", port)).await.unwrap();
            let head = format!(
                "{method} {target} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\nContent-Type: {content_type}\r\nContent-Length: {}\r\n\r\n",
                body.len()
            );
            s.write_all(head.as_bytes()).await.unwrap();
            let _ = s.write_all(&body).await;
            let mut out = Vec::new();
            let _ = s.read_to_end(&mut out).await;
            String::from_utf8_lossy(&out).to_string()
        };

        let boundary = "bareKeyBoundary";
        let form = format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.txt\"\r\nContent-Type: text/plain\r\n\r\nhello\r\n--{boundary}--\r\n").into_bytes();
        let up = ask("POST", format!("/api/upload?key={admin_key}"), form, "multipart/form-data; boundary=bareKeyBoundary").await;
        assert!(up.starts_with("HTTP/1.1 400"), "an upload with only a key is refused: {up}");
        assert!(up.contains("Missing upload token"), "{up}");

        let del = ask("DELETE", format!("/api/assets/whatever?key={admin_key}"), Vec::new(), "text/plain").await;
        assert!(del.starts_with("HTTP/1.1 400"), "an asset delete with only a key is refused: {del}");
        assert!(del.contains("Missing token"), "{del}");

        drop(sock);
        server.abort();
    }

    /// A device-to-device file's credentials refused on a server with voice off say so in file
    /// words; a call's, and anything else gated, keep the general notice.
    ///
    /// Seen red 2026-10-12 with `gate_notice` always giving the general notice: "a file's
    /// refusal names files" failed.
    #[test]
    fn a_files_refusal_with_voice_off_names_files() {
        let file = serde_json::json!({ "type": "call_credentials", "file": "ab".repeat(16), "peer": "k" });
        let call = serde_json::json!({ "type": "call_credentials", "call": "k" });
        let n = gate_notice(Feature::Voice, "call_credentials", &file);
        assert_eq!(n, crate::relay::call_credentials::FILES_NEED_VOICE, "a file's refusal names files");
        assert!(gate_notice(Feature::Voice, "call_credentials", &call).contains("'voice' disabled"), "a call's keeps the general notice");
        assert!(gate_notice(Feature::Game, "game_build", &serde_json::json!({})).contains("'game' disabled"));
    }

    /// A CLIENT'S OWN `file` ON A SIGNAL IS NEVER PASSED ON (the review of 2026-10-12): only the
    /// relay sets it, on a dial a file pass let in, so the file's sender trusts it to pick the one
    /// transfer it asks the forwarder for. Through the real socket path: a routing change that
    /// passed the frame's field along would fail here, where a test of the handler alone cannot.
    ///
    /// Seen red 2026-10-12 with `handle_webrtc_signal` putting a `file` on every signal that is
    /// not a dial: "a client's file is never passed on".
    #[tokio::test]
    async fn a_clients_own_file_on_a_signal_is_never_passed_on() {
        use futures::{SinkExt, StreamExt};
        use tokio_tungstenite::tungstenite::Message as WsMsg;
        let (state, port) = spawn_relay("signal_file", Features::default()).await;
        let (mut ann, _) = bind_socket(&state, port, [61u8; 32], Some("AnnSignal"), 1).await;
        let (mut bo, bo_key) = bind_socket(&state, port, [62u8; 32], Some("BoSignal"), 1).await;
        let frame = serde_json::json!({
            "type": "webrtc_signal", "to": bo_key, "signal_type": "dc_ice", "data": { "candidate": "c" }, "file": "ab".repeat(16)
        });
        ann.send(WsMsg::Text(frame.to_string().into())).await.unwrap();
        let heard = tokio::time::timeout(tokio::time::Duration::from_secs(10), async {
            while let Some(Ok(m)) = bo.next().await {
                if let Ok(text) = m.into_text() {
                    let v: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
                    if v["type"] == "webrtc_signal" {
                        return Some(v);
                    }
                }
            }
            None
        })
        .await
        .ok()
        .flatten()
        .expect("Bo hears the signal");
        assert_eq!(heard["signal_type"], "dc_ice");
        assert!(heard.get("file").is_none(), "a client's file is never passed on: {}", heard["file"]);
    }
    /// THE SERVER'S DATA FILES ARE WRITTEN ONLY BY ITS ADMINS (2026-10-20). Until then
    /// POST /api/data-files/write (then /api/files/write) took no signature, so anyone who could
    /// reach a server could rewrite its text files under data/. Now: no signature, a signature over
    /// other content, and a non-admin are all refused, and an admin's signed write lands.
    ///
    /// Seen red 2026-10-20 with all five checks switched off (the handler as it was): "no signature,
    /// no write / left: 200 / right: 401", and the unsigned write had really landed: the run left its
    /// scratch file in data/.
    #[tokio::test]
    async fn only_an_admin_with_a_signature_may_write_a_data_file() {
        let (state, port) = spawn_relay("datawrite", Features::default()).await;
        let client = humanity_protocol::http_client::client();
        let url = format!("http://127.0.0.1:{port}/api/data-files/write");
        // A scratch file of this test's own under the working folder's data/, removed at the end.
        let rel = format!("data/_test_data_write_{}.txt", std::process::id());
        let content = "written by the test";
        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[7u8; 32]));
        let key = hex::encode(dil.public_key());
        let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let signed = |path: &str, signed_content: &str, ts: u64| {
            let words = crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{port}"), &crate::relay::api::write_purpose(path, signed_content), ts);
            hex::encode(dil.sign(words.as_bytes()))
        };
        let post = |body: serde_json::Value| client.post(url.clone()).json(&body).send();

        let unsigned = post(serde_json::json!({ "path": rel, "content": content })).await.unwrap();
        assert_eq!(unsigned.status().as_u16(), 401, "no signature, no write");

        let ts = now();
        let other = post(serde_json::json!({ "path": rel, "content": content, "key": key, "timestamp": ts, "sig": signed(&rel, "something else", ts) })).await.unwrap();
        assert_eq!(other.status().as_u16(), 401, "a signature over other content does not count");

        let ts = now() + 1;
        let member = post(serde_json::json!({ "path": rel, "content": content, "key": key, "timestamp": ts, "sig": signed(&rel, content, ts) })).await.unwrap();
        assert_eq!(member.status().as_u16(), 403, "a signed write by someone who is not an admin is refused");
        assert!(!std::path::Path::new(&rel).exists(), "nothing was written by the refused requests");

        state.db.set_role(&key, "admin").unwrap();
        let ts = now() + 2;
        let admin = post(serde_json::json!({ "path": rel, "content": content, "key": key, "timestamp": ts, "sig": signed(&rel, content, ts) })).await.unwrap();
        let written = std::fs::read_to_string(&rel);
        let _ = std::fs::remove_file(&rel);
        assert_eq!(admin.status().as_u16(), 200, "an admin's signed write lands");
        assert_eq!(written.unwrap(), content);
    }

    /// THE SERVER'S DATA FOLDER IS LISTED AND READ ONLY BY ITS ADMINS (BUG-206, 2026-10-20). Until
    /// then GET /api/data-files and /api/data-files/read needed no sign-in and served any text file
    /// under data/, the claim code a fresh server writes among them (`data/owner-claim-code.txt`:
    /// typed as `/claim <code>`, it makes its reader the admin), and members-only uploads and
    /// uploads waiting to be published. Now both are signed POSTs, as the write is (BUG-205): no
    /// signature, a signature over another path, a GET, and a signed request from someone who is
    /// not an admin are all refused; an admin lists and reads.
    ///
    /// Seen red 2026-10-20 with `data_files_admin` answering Ok for the list and the read (the
    /// routes as open as they were, by POST): "no signature, no listing / left: 200 / right: 401".
    /// That run left its scratch file and the claim code in data/, which is why both now go in a
    /// guard that removes them however the test ends.
    #[tokio::test]
    async fn only_an_admin_with_a_signature_may_list_or_read_the_data_folder() {
        /// Removes the files it holds when dropped, a failed assertion included.
        struct Scratch(Vec<String>);
        impl Drop for Scratch {
            fn drop(&mut self) {
                for f in &self.0 {
                    let _ = std::fs::remove_file(f);
                }
            }
        }
        let (state, port) = spawn_relay("dataread", Features::default()).await;
        let client = humanity_protocol::http_client::client();
        let list_url = format!("http://127.0.0.1:{port}/api/data-files");
        let read_url = format!("http://127.0.0.1:{port}/api/data-files/read");
        // A scratch file of this test's own under the working folder's data/, removed at the end.
        let rel = format!("data/_test_data_read_{}.txt", std::process::id());
        let content = "read by the test";
        std::fs::write(&rel, content).unwrap();
        let mut scratch = Scratch(vec![rel.clone()]);
        // A fresh server's claim code, written the way run_relay writes it, unless this checkout's
        // data/ already holds one from a relay run here: then that one, left as it is.
        let claim = crate::relay::handlers::owner::CLAIM_CODE_FILE;
        if !std::path::Path::new(claim).exists() {
            crate::relay::handlers::owner::write_claim_code_file("0123456789ABCDEF").unwrap();
            scratch.0.push(claim.to_string());
        }
        let claim_text = std::fs::read_to_string(claim).unwrap();
        let code = claim_text.split_whitespace().nth(4).unwrap_or("0123456789ABCDEF").to_string();

        let dil = humanity_protocol::pq_crypto::DilithiumKeypair::from_seed(&humanity_protocol::pq_crypto::derive_dilithium_seed(&[8u8; 32]));
        let key = hex::encode(dil.public_key());
        let now = || std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_millis() as u64;
        let sign = |purpose: String, ts: u64| hex::encode(dil.sign(crate::relay::signed_request::request_preimage(&format!("127.0.0.1:{port}"), &purpose, ts).as_bytes()));
        let post = |url: &str, body: serde_json::Value| client.post(url).json(&body).send();
        let body_of = |r: reqwest::Response| async move { (r.status().as_u16(), r.text().await.unwrap_or_default()) };

        let (status, body) = body_of(post(&list_url, serde_json::json!({ "path": "data" })).await.unwrap()).await;
        assert_eq!(status, 401, "no signature, no listing");
        assert!(!body.contains("owner-claim-code"), "and no names: {body}");
        let (status, body) = body_of(post(&read_url, serde_json::json!({ "path": claim })).await.unwrap()).await;
        assert_eq!(status, 401, "no signature, no reading the claim code");
        assert!(!body.contains(&code), "and not its code: {body}");
        let (status, body) = body_of(client.get(format!("{list_url}?path=data")).send().await.unwrap()).await;
        assert_ne!(status, 200, "the listing is no longer a GET");
        assert!(!body.contains("owner-claim-code"));
        let (status, body) = body_of(client.get(format!("{read_url}?path={claim}")).send().await.unwrap()).await;
        assert_ne!(status, 200, "nor the reading");
        assert!(!body.contains(&code));

        let ts = now();
        let other = post(&read_url, serde_json::json!({ "path": claim, "key": key, "timestamp": ts, "sig": sign(crate::relay::api::read_purpose(&rel), ts) })).await.unwrap();
        assert_eq!(other.status().as_u16(), 401, "a signature over another file does not count");

        let ts = now() + 1;
        let (status, body) = body_of(post(&list_url, serde_json::json!({ "path": "data", "key": key, "timestamp": ts, "sig": sign(crate::relay::api::list_purpose("data"), ts) })).await.unwrap()).await;
        assert_eq!(status, 403, "a signed listing by someone who is not an admin is refused");
        assert!(!body.contains("owner-claim-code"));
        let ts = now() + 2;
        let (status, body) = body_of(post(&read_url, serde_json::json!({ "path": claim, "key": key, "timestamp": ts, "sig": sign(crate::relay::api::read_purpose(claim), ts) })).await.unwrap()).await;
        assert_eq!(status, 403, "a fresh server's claim code cannot be read without being its admin");
        assert!(!body.contains(&code), "and its code is nowhere in the answer: {body}");

        state.db.set_role(&key, "admin").unwrap();
        let ts = now() + 3;
        let (list_status, listed) = body_of(post(&list_url, serde_json::json!({ "path": "data", "key": key, "timestamp": ts, "sig": sign(crate::relay::api::list_purpose("data"), ts) })).await.unwrap()).await;
        let ts = now() + 4;
        let read = post(&read_url, serde_json::json!({ "path": rel, "key": key, "timestamp": ts, "sig": sign(crate::relay::api::read_purpose(&rel), ts) })).await.unwrap();
        let (read_status, read_body) = body_of(read).await;
        let again = post(&read_url, serde_json::json!({ "path": rel, "key": key, "timestamp": ts, "sig": sign(crate::relay::api::read_purpose(&rel), ts) })).await.unwrap();
        assert_eq!(list_status, 200, "an admin lists the folder");
        assert!(listed.contains(rel.trim_start_matches("data/")), "with the scratch file in it");
        assert_eq!(read_status, 200, "and reads a file");
        let read: serde_json::Value = serde_json::from_str(&read_body).unwrap();
        assert_eq!(read["content"], content);
        assert_eq!(again.status().as_u16(), 401, "a signed request is used once");
        // BUG-346 (2026-11-20): the claim code makes its reader the server's OWNER, so not even an
        // admin reads it or sees it listed here. Seen red the same day with the data-file routes'
        // refusal left out: the admin read the file (200, the code in the answer).
        assert!(!listed.contains("owner-claim-code"), "an admin does not see the claim code listed");
        let ts = now() + 5;
        let (claim_status, claim_body) = body_of(post(&read_url, serde_json::json!({ "path": claim, "key": key, "timestamp": ts, "sig": sign(crate::relay::api::read_purpose(claim), ts) })).await.unwrap()).await;
        assert_ne!(claim_status, 200, "not even an admin reads the claim code: {claim_body}");
        assert!(!claim_body.contains(&code), "and its code is nowhere in the answer");
    }
}
