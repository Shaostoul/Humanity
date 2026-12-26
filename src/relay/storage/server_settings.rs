//! Server settings singleton (v0.200.0).
//!
//! One row per server (id = 1, enforced by CHECK constraint). Holds
//! operator-tunable policies — message length limits per role tier,
//! file/image/voice/streaming toggles, max upload size, allowed
//! extensions. Exposed via the admin UI in Server Settings → Admin
//! section. See `docs/design/storage-architecture.md` for the wider
//! storage model.

use super::Storage;
use rusqlite::{params, Connection};
use serde::{Deserialize, Serialize};

/// How long a room keeps its messages on a server whose owner has not said (BUG-469; operator,
/// 2026-12-24): one year. The table's own DEFAULTs in storage/mod.rs say the same number, which
/// `a_new_server_keeps_room_messages_for_one_year` holds.
pub const ROOM_MINUTES_DEFAULT: i64 = humanity_protocol::keep_time::YEAR;

/// The `server_state` key saying the step below ran here.
const ROOMS_MOVED_KEY: &str = "room_messages_moved_to_one_year";

/// The admin log's row for the step below: what it was about, in words (it is no registry action,
/// so the log shows these words as its label), and what was done.
pub(super) const ROOMS_MOVED_ACTION: &str = "Room messages";
pub(super) const ROOMS_MOVED_SAID: &str = "Rooms now keep their messages for one year instead of forever. Pinned messages and #announcements stay. Change it in Server Settings.";

/// ONE TIME PER SERVER (BUG-469): until 2026-12-24 every server kept its room messages for ever
/// unless its owner said otherwise. The first start after that moves a server still at 0 to one
/// year. The step is marked done in `server_state` whatever the number was, so an owner who sets 0
/// afterwards keeps 0. True when the number was moved.
pub(super) fn move_rooms_to_a_year(conn: &Connection) -> Result<bool, rusqlite::Error> {
    if conn.execute("INSERT OR IGNORE INTO server_state (key, value) VALUES (?1, 'true')", params![ROOMS_MOVED_KEY])? == 0 {
        return Ok(false);
    }
    let moved = conn.execute("UPDATE server_settings SET message_keep_minutes = ?1 WHERE message_keep_minutes <= 0", params![ROOM_MINUTES_DEFAULT])? > 0;
    if moved {
        tracing::info!("Room messages: kept for one year from now on, not for ever (BUG-469). Pinned ones and #announcements stay. Set 0 in Server Settings to keep them all.");
    }
    Ok(moved)
}

/// Server-wide policy settings. Mirrors the `server_settings` SQLite
/// row exactly. Both sides of the WS protocol (relay + native client)
/// use this shape via serde.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ServerSettings {
    /// Max characters in a chat message for unverified users.
    pub max_chars_unverified: i64,
    /// Max characters for verified users.
    pub max_chars_verified: i64,
    /// Max characters for moderators.
    pub max_chars_mod: i64,
    /// Max characters for admins.
    pub max_chars_admin: i64,
    /// Whether image attachments are allowed (server-wide).
    pub image_sharing_enabled: bool,
    /// Whether file attachments are allowed (server-wide).
    pub file_sharing_enabled: bool,
    /// LEGACY (v0.200): single max upload MB. Kept for backward
    /// compatibility with old clients that haven't been updated. New
    /// code should use the per-role variants below. v0.201+ keeps this
    /// in sync with `max_upload_mb_unverified` so old clients see at
    /// least the most-conservative limit.
    pub max_upload_mb: i64,
    /// Max upload size (MB) for unverified users. Default 5.
    #[serde(default = "default_upload_unverified")]
    pub max_upload_mb_unverified: i64,
    /// Max upload size (MB) for verified users. Default 25.
    #[serde(default = "default_upload_verified")]
    pub max_upload_mb_verified: i64,
    /// Max upload size (MB) for moderators. Default 100.
    #[serde(default = "default_upload_mod")]
    pub max_upload_mb_mod: i64,
    /// Max upload size (MB) for admins. Default 500.
    #[serde(default = "default_upload_admin")]
    pub max_upload_mb_admin: i64,
    /// Whether voice channels can be created/used (server-wide).
    pub voice_channels_enabled: bool,
    /// Whether anyone may stream live video here (Go Live; live.rs `stream_refusal`): on until
    /// an admin turns it off, which also ends a stream already going.
    pub video_streaming_enabled: bool,
    /// LEGACY (v0.237): single per-user FIFO retention count. Kept so
    /// v0.237 clients keep working; v0.238+ uses the per-role variants
    /// below and keeps this synced with the unverified value (most
    /// conservative), mirroring how `max_upload_mb` shadows its
    /// per-role split.
    #[serde(default = "default_max_uploads_per_user")]
    pub max_uploads_per_user: i64,
    /// How many uploads to KEEP per user (FIFO) by role. When a user's
    /// upload count exceeds their role's limit, the oldest are deleted
    /// from disk. Trust ladder — more trusted users keep more history.
    /// v0.238 — operator: "expand the sensible settings to include per
    /// ranking such as unverified, verified, mod, admin."
    #[serde(default = "default_uploads_kept_unverified")]
    pub max_uploads_per_user_unverified: i64,
    #[serde(default = "default_uploads_kept_verified")]
    pub max_uploads_per_user_verified: i64,
    #[serde(default = "default_uploads_kept_mod")]
    pub max_uploads_per_user_mod: i64,
    #[serde(default = "default_uploads_kept_admin")]
    pub max_uploads_per_user_admin: i64,
    /// Server-wide total upload disk cap in MB. New uploads are rejected
    /// once the uploads directory would exceed this. NOT per-role — it's
    /// a physical disk constraint, one number for the whole relay.
    /// Default 500. v0.237 — was a hardcoded `500 * 1024 * 1024`.
    #[serde(default = "default_max_total_upload_mb")]
    pub max_total_upload_mb: i64,
    /// PQ migration Increment 3: when true, the relay REJECTS a chat
    /// message from an account that has a Dilithium3 key on file unless
    /// it carries a valid `pq_signature` (quantum-forgery resistance).
    /// Accounts with NO PQ key on file (old/incapable clients) are still
    /// accepted on Ed25519 — they're never locked out, they just aren't
    /// PQ-protected yet. Default FALSE: the operator flips this on once
    /// the `pq_dualsign` telemetry shows members have all reconnected on
    /// a PQ-capable client (v0.251+). Fully reversible.
    #[serde(default)]
    pub require_pq_signatures: bool,
    /// Release seeding: whether this server seeds its release downloads
    /// over BitTorrent (Server settings, Services). Default FALSE.
    /// /api/server-info serves it as `release_seeding`, and
    /// scripts/vps/regen-releases-manifest reads it there before each
    /// run: on, it makes a torrent beside each archive, hands it to
    /// transmission-daemon and lists the magnets; off, it takes every
    /// release torrent out of the daemon and lists none
    /// (docs/admin/torrent-infrastructure.md, GitHub issue 6, rung 1
    /// 2026-12-19). It changes nothing on a server without transmission,
    /// which scripts/provision-vps.sh installs only with
    /// HUMANITY_SEED_RELEASES=1. The daemon itself is started and stopped
    /// separately, through the service-control bridge (services.rs).
    #[serde(default)]
    pub p2p_distribution_enabled: bool,
    /// Operator-set description of this server, shown in the launcher's
    /// server-detail pane (v0.478). Plain text, empty by default. Editable by
    /// admins/owners via the same admin-gated server_settings_update path.
    #[serde(default)]
    pub server_description: String,
    /// Operator-set display name of this server (v0.480). Empty = fall back to
    /// the boot-time server-config.json / SERVER_NAME env default. Editable by
    /// admins/owners via the same admin-gated server_settings_update path.
    #[serde(default)]
    pub server_name: String,
    /// Guaranteed local-only room (v0.1132). While ON (the default) the
    /// relay keeps a #local channel seeded and REFUSES to federate any
    /// channel flagged local_only, so members always have a room that
    /// provably never leaves this server. Turning it off stops the seeding
    /// and lifts the refusal; the room (if present) becomes an ordinary
    /// channel an admin can federate or delete.
    #[serde(default = "default_local_channel_enabled")]
    pub local_channel_enabled: bool,
    /// Days a sealed DM envelope sits in the dm_mailbox before the relay
    /// expires it (sealed-sender store-and-forward, 2026-08-23). Clients
    /// keep long-term DM history locally; the server holds only this
    /// delivery window, so a subpoena/breach yields at most this many
    /// days of pseudonymous, sender-less ciphertext blobs. Minimum 1.
    #[serde(default = "default_dm_mailbox_ttl_days")]
    pub dm_mailbox_ttl_days: i64,
    /// Days a note that came through the organisation door waits in a mailbox (rung 0, D7,
    /// handlers/door.rs), self-copies included; a note its sender marks as carrying a pass waits
    /// `dm_mailbox_ttl_days` instead. Default 7, 1 to 365.
    #[serde(default = "default_org_mail_ttl_days")]
    pub org_mail_ttl_days: i64,
    /// MiB of door notes one sender may put in a day (rung 0, D2): past it, `dm_put_refused` reason
    /// `door_budget` until the next day. Kept in memory per sender; a restart starts it again.
    /// Default 256, 1 to 65,536.
    #[serde(default = "default_door_day_mib")]
    pub door_day_mib: i64,
    /// Minutes a room keeps its messages before the expiry pass deletes them (in days until
    /// 2026-12-24), unless the room has a time of its own (channels.rs `channel_keep_minutes`). One
    /// year unless the owner says otherwise (BUG-469; operator, 2026-12-24); 0 = keep forever.
    /// Pinned messages always stay (channels.rs `expire_rooms_in`).
    #[serde(default = "default_message_keep_minutes")]
    pub message_keep_minutes: i64,
    /// Days this relay remembers that an account was erased here, as a one-way fingerprint
    /// of its key and the day (storage/erased_accounts.rs, BUG-135, 2026-10-04), so the
    /// account's other devices are not signed up again by themselves. Older entries are
    /// deleted. Minimum 1, default 30.
    #[serde(default = "default_erased_accounts_ttl_days")]
    pub erased_accounts_ttl_days: i64,
    /// The most erased accounts remembered at once; when full, the oldest go first, so a
    /// flood of erases cannot grow the table without bound. Default 100,000.
    #[serde(default = "default_erased_accounts_cap")]
    pub erased_accounts_cap: i64,
    /// How fast the shared world's clock runs, game seconds per real second
    /// (operator, 2026-10-04: "let's do 72x but, make sure there's admin
    /// tools for me to adjust it from inside the app"; that evening: "For
    /// normal mode, especially for my MMO server, let's have everything be
    /// real time, not the 72x."). 1 by default, real time: a day takes a real
    /// day. Every game in the shared world follows it (`game_time_sync`
    /// carries it); an admin changes it from Server Settings > Rules of the
    /// game, live, no restart.
    #[serde(default = "default_world_time_scale")]
    pub world_time_scale: f64,
    /// Where the shared world's stores stand (the operator, 2026-10-04: "For the sake of
    /// simplicity during early development we'll say the fleet has unlimited of everything
    /// and just track what they player uses and contributes."): "unlimited", the default, the
    /// fleet never runs out and nobody misses a meal; or "stocked", the realistic mode built
    /// in ship homes increment 3, stores holding a stock the crew and players eat down and the
    /// ship's farms fill, an empty store a missed meal. Either way each player's fleet ledger
    /// keeps what they used and gave (storage/fleet_ledger.rs). An admin changes it from Server
    /// Settings > ADMIN > Fleet supply, live, no restart; a change never touches a ledger.
    #[serde(default = "default_fleet_supply_mode")]
    pub fleet_supply_mode: String,
    /// Who sees the Media page (docs/design/files-showcase.md, 2026-10-11): "public", the
    /// default, anyone (an item marked members-only still goes to members only); "members",
    /// nothing to anyone but a signed request from a member of this server (relay/files.rs).
    #[serde(default = "default_media_visibility")]
    pub media_visibility: String,
    /// The Media page's own storage budget in MB (default 2,048), apart from
    /// `max_total_upload_mb`, which stays for chat files. Every published item and every Media
    /// upload not yet published counts (storage/files.rs).
    #[serde(default = "default_media_budget_mb")]
    pub media_budget_mb: i64,
    /// Each person's share of the Media budget in MB (default 512).
    #[serde(default = "default_media_per_person_mb")]
    pub media_per_person_mb: i64,
    /// The line Server Settings shows under the Media page's public/members switch
    /// ([`MEDIA_MEMBERS_NOTE`]): sent with the settings so both apps show the relay's words, never
    /// stored, and never read from a client.
    #[serde(skip_deserializing, default = "media_members_note")]
    pub media_members_note: String,
    /// The gameplay rules every player in this server's shared world plays by (2026-11-21,
    /// storage/gameplay_rules.rs): a preset (Forgiving, a new server's, or Realistic) or Custom.
    /// Set from Server Settings > Rules of the game, live, no restart.
    #[serde(default)]
    pub gameplay_rules: super::GameplayRules,
    /// Last update unix-millis. 0 = never updated since creation.
    pub updated_at: i64,
    /// Public key of the admin who last touched it. Empty = never.
    pub updated_by: String,
}

// Per-role upload defaults (v0.201). Trust ladder — more trusted users
// get more bandwidth. Operators can tune via Server Settings → Admin.
fn default_upload_unverified() -> i64 { 5 }
fn default_upload_verified() -> i64 { 25 }
fn default_upload_mod() -> i64 { 100 }
fn default_upload_admin() -> i64 { 500 }
fn default_max_uploads_per_user() -> i64 { 4 }
fn default_max_total_upload_mb() -> i64 { 500 }
// Per-role FIFO retention defaults (v0.238). Trust ladder — unverified
// users keep the historical 4; trusted tiers keep more.
fn default_uploads_kept_unverified() -> i64 { 4 }
fn default_uploads_kept_verified() -> i64 { 20 }
fn default_uploads_kept_mod() -> i64 { 100 }
fn default_uploads_kept_admin() -> i64 { 500 }
fn default_local_channel_enabled() -> bool { true }
fn default_dm_mailbox_ttl_days() -> i64 { 30 }
fn default_org_mail_ttl_days() -> i64 { 7 }
fn default_message_keep_minutes() -> i64 { ROOM_MINUTES_DEFAULT }
fn default_door_day_mib() -> i64 { 256 }

/// The range `door_day_mib` is held to (MiB a sender may put through the door in a day).
pub const DOOR_DAY_MIB_RANGE: (i64, i64) = (1, 65_536);
fn default_erased_accounts_ttl_days() -> i64 { 30 }
fn default_erased_accounts_cap() -> i64 { 100_000 }
fn default_media_visibility() -> String { "public".to_string() }
fn default_media_budget_mb() -> i64 { 2048 }
fn default_media_per_person_mb() -> i64 { 512 }
fn media_members_note() -> String { MEDIA_MEMBERS_NOTE.to_string() }

/// What "members" means on the Media page, for the line under its public/members switch in
/// Server Settings (the Media review's F3, 2026-10-11): a member is anyone signed in to this
/// server, as everywhere else on the relay, so on an open server anyone can become one.
pub const MEDIA_MEMBERS_NOTE: &str =
    "Members are everyone signed in to this server. To keep it to people you let in, close it to new people: Server Settings, Security.";

/// The range the two Media sizes are held to, in MB (the relay clamps an update to it): at least
/// 1 MB, at most a million (about a terabyte).
pub const MEDIA_MB_RANGE: (i64, i64) = (1, 1_000_000);

/// A Media page visibility as it is stored: "public" or "members", whatever the case or spacing
/// it came in, or None for anything else (a bad message changes nothing). A stored word that is
/// neither reads, and is written, as "members": the page fails closed (the review's F7).
pub fn media_visibility_of(v: &str) -> Option<&'static str> {
    match v.trim().to_ascii_lowercase().as_str() {
        "public" => Some("public"),
        "members" => Some("members"),
        _ => None,
    }
}

/// The ranges the two erased-accounts settings are held to (the relay clamps an update to
/// them, the Server Settings page offers exactly them): at least a day and one entry; at most
/// a year, the mailbox's ceiling, and a million entries (about 100 MB of fingerprints).
pub const ERASED_ACCOUNTS_TTL_DAYS_RANGE: (i64, i64) = (1, 365);
pub const ERASED_ACCOUNTS_CAP_RANGE: (i64, i64) = (1, 1_000_000);

/// The shared world's clock speed on a new server: real time, the game's
/// Realistic speed (`systems::time::REALISTIC_TIME_SPEED`, 1), one number for
/// both, so joining a server is the same pace as a new solo game (the
/// operator, 2026-10-04 evening: "let's have everything be real time, not the
/// 72x"). The schema's `DEFAULT 1` (storage/mod.rs, in the CREATE TABLE and in
/// the ALTER that adds the column to an older database) is checked against it
/// by `a_fresh_database_runs_the_shared_world_in_real_time` and
/// `a_server_from_before_the_world_clock_upgrades_to_real_time`.
pub fn default_world_time_scale() -> f64 {
    f64::from(humanity_systems::time::REALISTIC_TIME_SPEED)
}

/// The fleet's supply on a new server, and on one whose stored value is not a mode this code
/// knows: "unlimited" (the operator's early-development decision of 2026-10-04). The schema's
/// `DEFAULT 'unlimited'` (storage/mod.rs) is checked against it by
/// `fleet_supply_mode_defaults_to_unlimited_and_round_trips`.
pub const DEFAULT_FLEET_SUPPLY_MODE: &str = "unlimited";

fn default_fleet_supply_mode() -> String {
    DEFAULT_FLEET_SUPPLY_MODE.to_string()
}

/// A fleet supply mode as it is stored: "unlimited" or "stocked", whatever the case or
/// spacing it came in, or None for anything else (a bad message changes nothing).
pub fn fleet_supply_mode_of(v: &str) -> Option<&'static str> {
    match v.trim().to_ascii_lowercase().as_str() {
        "unlimited" => Some("unlimited"),
        "stocked" => Some("stocked"),
        _ => None,
    }
}

/// A world clock speed from an admin, inside the range a player's own Time
/// setting has (`systems::time::MIN_TIME_SPEED..=MAX_TIME_SPEED`, 1 to
/// 1,000). None for a value that is not a number at all, so a bad message
/// leaves the clock as it was rather than stopping or racing it.
pub fn clamp_world_time_scale(v: f64) -> Option<f64> {
    use humanity_systems::time::{MAX_TIME_SPEED, MIN_TIME_SPEED};
    v.is_finite().then(|| v.clamp(f64::from(MIN_TIME_SPEED), f64::from(MAX_TIME_SPEED)))
}

impl Default for ServerSettings {
    fn default() -> Self {
        Self {
            max_chars_unverified: 280,
            max_chars_verified: 1000,
            max_chars_mod: 4000,
            max_chars_admin: 10000,
            image_sharing_enabled: true,
            file_sharing_enabled: true,
            max_upload_mb: 25, // legacy mirror of unverified value
            max_upload_mb_unverified: default_upload_unverified(),
            max_upload_mb_verified: default_upload_verified(),
            max_upload_mb_mod: default_upload_mod(),
            max_upload_mb_admin: default_upload_admin(),
            voice_channels_enabled: true,
            video_streaming_enabled: true,
            max_uploads_per_user: default_max_uploads_per_user(),
            max_uploads_per_user_unverified: default_uploads_kept_unverified(),
            max_uploads_per_user_verified: default_uploads_kept_verified(),
            max_uploads_per_user_mod: default_uploads_kept_mod(),
            max_uploads_per_user_admin: default_uploads_kept_admin(),
            max_total_upload_mb: default_max_total_upload_mb(),
            require_pq_signatures: false, // operator opts in when adoption is confirmed
            p2p_distribution_enabled: false, // off: seeding spends the server's transfer allowance, the owner's choice
            server_description: String::new(),
            server_name: String::new(),
            local_channel_enabled: default_local_channel_enabled(),
            dm_mailbox_ttl_days: default_dm_mailbox_ttl_days(),
            org_mail_ttl_days: default_org_mail_ttl_days(),
            door_day_mib: default_door_day_mib(),
            message_keep_minutes: default_message_keep_minutes(),
            erased_accounts_ttl_days: default_erased_accounts_ttl_days(),
            erased_accounts_cap: default_erased_accounts_cap(),
            world_time_scale: default_world_time_scale(),
            fleet_supply_mode: default_fleet_supply_mode(),
            media_visibility: default_media_visibility(),
            media_budget_mb: default_media_budget_mb(),
            media_per_person_mb: default_media_per_person_mb(),
            media_members_note: media_members_note(),
            gameplay_rules: super::GameplayRules::default(),
            updated_at: 0,
            updated_by: String::new(),
        }
    }
}

impl ServerSettings {
    /// Lookup the max-chars limit for a given role string.
    /// Falls back to `max_chars_unverified` for any unknown role.
    pub fn max_chars_for_role(&self, role: &str) -> i64 {
        match role {
            "admin" | "owner" => self.max_chars_admin,
            "mod" => self.max_chars_mod,
            "verified" => self.max_chars_verified,
            _ => self.max_chars_unverified,
        }
    }

    /// Lookup the max-upload-MB limit for a given role string (v0.201).
    /// Falls back to `max_upload_mb_unverified` for any unknown role.
    pub fn max_upload_mb_for_role(&self, role: &str) -> i64 {
        match role {
            "admin" | "owner" => self.max_upload_mb_admin,
            "mod" => self.max_upload_mb_mod,
            "verified" => self.max_upload_mb_verified,
            _ => self.max_upload_mb_unverified,
        }
    }

    /// Lookup the per-user FIFO retention count for a given role string
    /// (v0.238). Falls back to the unverified value for unknown roles.
    pub fn max_uploads_per_user_for_role(&self, role: &str) -> i64 {
        match role {
            "admin" | "owner" => self.max_uploads_per_user_admin,
            "mod" => self.max_uploads_per_user_mod,
            "verified" => self.max_uploads_per_user_verified,
            _ => self.max_uploads_per_user_unverified,
        }
    }
}

impl Storage {
    /// Read the singleton server_settings row. Returns Default if the
    /// row is missing for some reason (defensive — the migration
    /// inserts the row at startup).
    pub fn get_server_settings(&self) -> Result<ServerSettings, rusqlite::Error> {
        self.with_conn(|conn| {
            match conn.query_row(
                "SELECT max_chars_unverified, max_chars_verified, max_chars_mod, max_chars_admin,
                        image_sharing_enabled, file_sharing_enabled, max_upload_mb,
                        voice_channels_enabled, video_streaming_enabled,
                        updated_at, COALESCE(updated_by, ''),
                        max_upload_mb_unverified, max_upload_mb_verified,
                        max_upload_mb_mod, max_upload_mb_admin,
                        max_uploads_per_user, max_total_upload_mb,
                        max_uploads_per_user_unverified, max_uploads_per_user_verified,
                        max_uploads_per_user_mod, max_uploads_per_user_admin,
                        require_pq_signatures, p2p_distribution_enabled,
                        COALESCE(server_description, ''), COALESCE(server_name, ''),
                        COALESCE(local_channel_enabled, 1),
                        COALESCE(dm_mailbox_ttl_days, 30),
                        COALESCE(message_keep_minutes, 525600),
                        COALESCE(erased_accounts_ttl_days, 30),
                        COALESCE(erased_accounts_cap, 100000),
                        world_time_scale,
                        fleet_supply_mode,
                        media_visibility, media_budget_mb, media_per_person_mb,
                        gameplay_preset, gameplay_levels,
                        org_mail_ttl_days, door_day_mib
                 FROM server_settings WHERE id = 1",
                [],
                |row| {
                    let img: i32 = row.get(4)?;
                    let file: i32 = row.get(5)?;
                    let voice: i32 = row.get(7)?;
                    let video: i32 = row.get(8)?;
                    let req_pq: i32 = row.get(21)?;
                    let p2p: i32 = row.get(22)?;
                    let local_ch: i32 = row.get(25)?;
                    Ok(ServerSettings {
                        max_chars_unverified: row.get(0)?,
                        max_chars_verified: row.get(1)?,
                        max_chars_mod: row.get(2)?,
                        max_chars_admin: row.get(3)?,
                        image_sharing_enabled: img != 0,
                        file_sharing_enabled: file != 0,
                        max_upload_mb: row.get(6)?,
                        voice_channels_enabled: voice != 0,
                        video_streaming_enabled: video != 0,
                        updated_at: row.get(9)?,
                        updated_by: row.get(10)?,
                        max_upload_mb_unverified: row.get(11)?,
                        max_upload_mb_verified: row.get(12)?,
                        max_upload_mb_mod: row.get(13)?,
                        max_upload_mb_admin: row.get(14)?,
                        max_uploads_per_user: row.get(15)?,
                        max_total_upload_mb: row.get(16)?,
                        max_uploads_per_user_unverified: row.get(17)?,
                        max_uploads_per_user_verified: row.get(18)?,
                        max_uploads_per_user_mod: row.get(19)?,
                        max_uploads_per_user_admin: row.get(20)?,
                        require_pq_signatures: req_pq != 0,
                        p2p_distribution_enabled: p2p != 0,
                        server_description: row.get(23)?,
                        server_name: row.get(24)?,
                        local_channel_enabled: local_ch != 0,
                        dm_mailbox_ttl_days: row.get::<_, i64>(26)?.max(1),
                        message_keep_minutes: humanity_protocol::keep_time::server_time(row.get::<_, i64>(27)?),
                        erased_accounts_ttl_days: row.get::<_, i64>(28)?.max(1),
                        erased_accounts_cap: row.get::<_, i64>(29)?.max(1),
                        world_time_scale: clamp_world_time_scale(row.get::<_, f64>(30)?)
                            .unwrap_or_else(default_world_time_scale),
                        fleet_supply_mode: fleet_supply_mode_of(&row.get::<_, String>(31)?)
                            .unwrap_or(DEFAULT_FLEET_SUPPLY_MODE)
                            .to_string(),
                        media_visibility: media_visibility_of(&row.get::<_, String>(32)?)
                            .unwrap_or("members")
                            .to_string(),
                        media_budget_mb: row.get::<_, i64>(33)?.clamp(MEDIA_MB_RANGE.0, MEDIA_MB_RANGE.1),
                        media_per_person_mb: row.get::<_, i64>(34)?.clamp(MEDIA_MB_RANGE.0, MEDIA_MB_RANGE.1),
                        media_members_note: media_members_note(),
                        gameplay_rules: super::GameplayRules::from_columns(&row.get::<_, String>(35)?, &row.get::<_, String>(36)?),
                        org_mail_ttl_days: row.get::<_, i64>(37)?.clamp(1, 365),
                        door_day_mib: row.get::<_, i64>(38)?.clamp(DOOR_DAY_MIB_RANGE.0, DOOR_DAY_MIB_RANGE.1),
                    })
                },
            ) {
                Ok(s) => Ok(s),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(ServerSettings::default()),
                Err(e) => Err(e),
            }
        })
    }

    /// Persist the server_settings row, stamping updated_at + updated_by.
    /// Returns true on success. Caller (WS handler) is responsible for
    /// admin-permission validation BEFORE calling this.
    /// v0.201: also keeps the legacy `max_upload_mb` column synced with
    /// `max_upload_mb_unverified` so old clients still see a useful value.
    pub fn set_server_settings(
        &self,
        s: &ServerSettings,
        updated_by: &str,
    ) -> Result<bool, rusqlite::Error> {
        self.with_conn(|conn| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;
            let rows = conn.execute(
                "UPDATE server_settings SET
                    max_chars_unverified     = ?1,
                    max_chars_verified       = ?2,
                    max_chars_mod            = ?3,
                    max_chars_admin          = ?4,
                    image_sharing_enabled    = ?5,
                    file_sharing_enabled     = ?6,
                    max_upload_mb            = ?7,
                    voice_channels_enabled   = ?8,
                    video_streaming_enabled  = ?9,
                    max_upload_mb_unverified = ?10,
                    max_upload_mb_verified   = ?11,
                    max_upload_mb_mod        = ?12,
                    max_upload_mb_admin      = ?13,
                    max_uploads_per_user     = ?16,
                    max_total_upload_mb      = ?17,
                    max_uploads_per_user_unverified = ?18,
                    max_uploads_per_user_verified   = ?19,
                    max_uploads_per_user_mod        = ?20,
                    max_uploads_per_user_admin      = ?21,
                    require_pq_signatures           = ?22,
                    p2p_distribution_enabled        = ?23,
                    server_description              = ?24,
                    server_name                     = ?25,
                    local_channel_enabled           = ?26,
                    dm_mailbox_ttl_days             = ?27,
                    message_keep_minutes            = ?28,
                    erased_accounts_ttl_days        = ?29,
                    erased_accounts_cap             = ?30,
                    world_time_scale                = ?31,
                    fleet_supply_mode               = ?32,
                    media_visibility                = ?33,
                    media_budget_mb                 = ?34,
                    media_per_person_mb             = ?35,
                    gameplay_preset                 = ?36,
                    gameplay_levels                 = ?37,
                    org_mail_ttl_days               = ?38,
                    door_day_mib                    = ?39,
                    updated_at               = ?14,
                    updated_by               = ?15
                 WHERE id = 1",
                params![
                    s.max_chars_unverified,
                    s.max_chars_verified,
                    s.max_chars_mod,
                    s.max_chars_admin,
                    s.image_sharing_enabled as i32,
                    s.file_sharing_enabled as i32,
                    // Legacy single column tracks unverified (most conservative).
                    s.max_upload_mb_unverified,
                    s.voice_channels_enabled as i32,
                    s.video_streaming_enabled as i32,
                    s.max_upload_mb_unverified,
                    s.max_upload_mb_verified,
                    s.max_upload_mb_mod,
                    s.max_upload_mb_admin,
                    now,
                    updated_by,
                    // Legacy single col tracks unverified (most conservative).
                    s.max_uploads_per_user_unverified,
                    s.max_total_upload_mb,
                    s.max_uploads_per_user_unverified,
                    s.max_uploads_per_user_verified,
                    s.max_uploads_per_user_mod,
                    s.max_uploads_per_user_admin,
                    s.require_pq_signatures as i32,
                    s.p2p_distribution_enabled as i32,
                    s.server_description,
                    s.server_name,
                    s.local_channel_enabled as i32,
                    s.dm_mailbox_ttl_days.max(1),
                    humanity_protocol::keep_time::server_time(s.message_keep_minutes),
                    s.erased_accounts_ttl_days.max(1),
                    s.erased_accounts_cap.max(1),
                    clamp_world_time_scale(s.world_time_scale).unwrap_or_else(default_world_time_scale),
                    fleet_supply_mode_of(&s.fleet_supply_mode).unwrap_or(DEFAULT_FLEET_SUPPLY_MODE),
                    media_visibility_of(&s.media_visibility).unwrap_or("members"),
                    s.media_budget_mb.clamp(MEDIA_MB_RANGE.0, MEDIA_MB_RANGE.1),
                    s.media_per_person_mb.clamp(MEDIA_MB_RANGE.0, MEDIA_MB_RANGE.1),
                    s.gameplay_rules.preset,
                    s.gameplay_rules.levels_column(),
                    s.org_mail_ttl_days.clamp(1, 365),
                    s.door_day_mib.clamp(DOOR_DAY_MIB_RANGE.0, DOOR_DAY_MIB_RANGE.1),
                ],
            )?;
            Ok(rows > 0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh_db() -> Storage {
        Storage::open_temp("srvset")
    }

    /// PQ Inc 3: require_pq_signatures must default OFF and round-trip
    /// through the positional set/get SQL. Guards against an ?N column
    /// index mistake silently corrupting the toggle (which would either
    /// never enforce, or — worse — enforce unexpectedly and lock users
    /// out). Also re-checks an existing bool + an int so a shifted index
    /// is caught broadly.
    #[test]
    fn require_pq_signatures_roundtrips_and_defaults_off() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert!(!s.require_pq_signatures, "MUST default OFF (no surprise lockout)");
        assert!(s.image_sharing_enabled, "sanity: existing default intact");

        let mut updated = s.clone();
        updated.require_pq_signatures = true;
        updated.video_streaming_enabled = true;       // another bool
        updated.max_total_upload_mb = 1234;           // an int, same row
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));

        let got = db.get_server_settings().expect("get2");
        assert!(got.require_pq_signatures, "toggle must persist ON");
        assert!(got.video_streaming_enabled);
        assert_eq!(got.max_total_upload_mb, 1234, "no positional-index bleed");
        assert_eq!(got.updated_by, "admin_key");

        // Reversible.
        let mut off = got.clone();
        off.require_pq_signatures = false;
        assert!(db.set_server_settings(&off, "admin_key").expect("set3"));
        assert!(!db.get_server_settings().expect("get3").require_pq_signatures);
    }

    /// Server→Services (v0.262.16): p2p_distribution_enabled must
    /// default OFF (release seeding opens a port and spends the server's
    /// transfer allowance, so it is never silently "on"; GitHub issue 6)
    /// and round-trip cleanly through the positional set/get SQL.
    #[test]
    fn p2p_distribution_enabled_roundtrips_and_defaults_off() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert!(
            !s.p2p_distribution_enabled,
            "MUST default OFF: release seeding is the owner's choice, never silently on"
        );
        let mut on = s.clone();
        on.p2p_distribution_enabled = true;
        on.require_pq_signatures = true; // adjacent bool — catch index bleed
        assert!(db.set_server_settings(&on, "admin_key").expect("set"));
        let got = db.get_server_settings().expect("get2");
        assert!(got.p2p_distribution_enabled, "toggle must persist ON");
        assert!(got.require_pq_signatures, "no positional-index bleed");
        let mut off = got.clone();
        off.p2p_distribution_enabled = false;
        assert!(db.set_server_settings(&off, "admin_key").expect("set3"));
        assert!(!db.get_server_settings().expect("get3").p2p_distribution_enabled);
    }

    /// v0.478: server_description must default to "" and round-trip through
    /// the positional set/get SQL (a shifted ?N index would silently corrupt an
    /// adjacent column, so this also re-checks two neighbors).
    #[test]
    fn server_description_roundtrips_and_defaults_empty() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert_eq!(s.server_description, "", "MUST default empty");

        assert_eq!(s.server_name, "", "server_name MUST default empty too");

        let mut updated = s.clone();
        updated.server_description = "A cooperative homestead world. Be kind.".to_string();
        updated.server_name = "United Humanity".to_string();
        updated.p2p_distribution_enabled = true; // adjacent bool, catch index bleed
        updated.max_total_upload_mb = 777;       // an int, same row
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));

        let got = db.get_server_settings().expect("get2");
        assert_eq!(got.server_description, "A cooperative homestead world. Be kind.");
        assert_eq!(got.server_name, "United Humanity", "server_name must round-trip");
        assert!(got.p2p_distribution_enabled, "no positional-index bleed");
        assert_eq!(got.max_total_upload_mb, 777, "no positional-index bleed");
        assert_eq!(got.updated_by, "admin_key");
    }

    /// EVERY SETTING COMES BACK AS IT WAS SAVED, on a database that still has the column nothing reads any more
    /// (`allowed_file_extensions`, until 2026-12-25) as on a new one: each field is given a value of its own, so
    /// two that changed places in the long list of the statement are seen.
    /// Seen red 2026-12-25 with two of the numbers in each other's place.
    #[test]
    fn every_setting_comes_back_as_it_was_saved() {
        use serde_json::{json, Value};
        let old = humanity_core::test_temp::db("settings_old");
        drop(Storage::open(&old).expect("open"));
        rusqlite::Connection::open(&*old)
            .and_then(|c| c.execute_batch("ALTER TABLE server_settings ADD COLUMN allowed_file_extensions TEXT NOT NULL DEFAULT 'png,pdf';"))
            .expect("the database from before has one column more");
        for db in [fresh_db(), Storage::open(&old).expect("it opens")] {
            let mut wanted = serde_json::to_value(db.get_server_settings().expect("get")).expect("JSON");
            for (i, (name, value)) in wanted.as_object_mut().expect("an object").iter_mut().enumerate() {
                *value = match (name.as_str(), &*value) {
                    // Who saved it and when; a sentence that is the server's own; and the rules, a pair of columns with a
                    // test of their own.
                    ("updated_at" | "updated_by" | "media_members_note" | "gameplay_rules", _) => continue,
                    ("fleet_supply_mode", _) => json!("stocked"),
                    ("media_visibility", Value::String(now)) => json!(if now == "public" { "members" } else { "public" }),
                    (_, Value::Bool(on)) => json!(!on),
                    (_, Value::String(_)) => json!(format!("words of {name}")),
                    (_, n) if n.is_i64() => json!(100 + i),
                    (_, n) if n.is_f64() => json!(2.5),
                    (_, other) => panic!("{name}: {other} is of a kind this test does not know"),
                };
            }
            // The two single numbers from before each role had its own follow the newcomers'.
            wanted["max_upload_mb"] = wanted["max_upload_mb_unverified"].clone();
            wanted["max_uploads_per_user"] = wanted["max_uploads_per_user_unverified"].clone();
            let given: ServerSettings = serde_json::from_value(wanted.clone()).expect("settings");
            assert!(db.set_server_settings(&given, "admin_key").expect("set"));
            let got = serde_json::to_value(db.get_server_settings().expect("get again")).expect("JSON");
            for (name, value) in wanted.as_object().expect("an object").iter().filter(|(n, _)| !n.starts_with("updated_")) {
                assert_eq!(&got[name], value, "{name}");
            }
            assert_eq!(got["updated_by"], "admin_key");
        }
    }

    /// THE SHARED WORLD'S CLOCK SPEED (operator, 2026-10-04: adjustable in the
    /// app; real time by default since that evening). A new server runs the
    /// shared world at 1x (the schema's DEFAULT and the code's default are one
    /// number), an admin's value round-trips through the positional set/get
    /// SQL without bleeding into its neighbour, and a value outside the player
    /// setting's 1..=1000 is held to it; a value that is not a number is
    /// refused.
    ///
    /// Seen red 2026-10-04 with the get reading column 28 (the neighbour)
    /// for the speed, when the default was 72x: "assertion `left == right`
    /// failed: a new server runs the shared world at 72x, left: 1.0, right:
    /// 72.0" (retention's 0, held to the floor of 1). The round trip below
    /// (24x beside a retention of 90) still catches that bleed at a 1x
    /// default, which the first assertion alone no longer can.
    #[test]
    fn world_time_scale_defaults_to_real_time_and_round_trips() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert_eq!(s.world_time_scale, 1.0, "a new server runs the shared world at 1x");
        assert_eq!(s.world_time_scale, default_world_time_scale(), "the schema DEFAULT is the code's default");
        assert_eq!(ServerSettings::default().world_time_scale, 1.0);

        let mut updated = s.clone();
        updated.world_time_scale = 24.0;
        updated.message_keep_minutes = 90; // a neighbouring column
        updated.erased_accounts_cap = 4_321; // the column just before it (merged 2026-10-04)
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));
        let got = db.get_server_settings().expect("get2");
        assert_eq!(got.world_time_scale, 24.0, "the admin's speed persists");
        assert_eq!(got.message_keep_minutes, 90, "no positional-index bleed");
        assert_eq!(got.erased_accounts_cap, 4_321, "no positional-index bleed");

        updated.world_time_scale = 5000.0;
        assert!(db.set_server_settings(&updated, "admin_key").expect("set3"));
        assert_eq!(db.get_server_settings().expect("get3").world_time_scale, 1000.0, "held to the range");
        assert_eq!(clamp_world_time_scale(0.0), Some(1.0), "never slower than real time");
        assert_eq!(clamp_world_time_scale(f64::NAN), None, "not a number: refused");
    }

    /// A FRESH DATABASE RUNS THE SHARED WORLD IN REAL TIME (the operator, 2026-10-04
    /// evening, verbatim: "For normal mode, especially for my MMO server, let's have
    /// everything be real time, not the 72x. That way anyone joining isn't dealing with
    /// accelerated death."). Read raw from the row and from the schema, past
    /// get_server_settings' clamp to 1..=1000, which would read a stored 0 or 0.5 as 1: the
    /// row a new server writes holds exactly 1, the column's DEFAULT says 1, and the code's
    /// default is the game's Realistic speed, one number for all three. (A server whose
    /// database predates the column gets the ALTER's DEFAULT instead, checked by
    /// `a_server_from_before_the_world_clock_upgrades_to_real_time`.)
    #[test]
    fn a_fresh_database_runs_the_shared_world_in_real_time() {
        let db = fresh_db();
        let stored: f64 = db
            .with_conn(|c| c.query_row("SELECT world_time_scale FROM server_settings WHERE id = 1", [], |r| r.get(0)))
            .expect("a new server's settings row");
        assert_eq!(stored, 1.0, "a fresh database stores the shared world's clock at 1x");
        let schema_default: String = db
            .with_conn(|c| {
                c.query_row(
                    "SELECT dflt_value FROM pragma_table_info('server_settings') WHERE name = 'world_time_scale'",
                    [],
                    |r| r.get(0),
                )
            })
            .expect("the column has a DEFAULT");
        assert_eq!(schema_default.parse::<f64>().ok(), Some(1.0), "the column's DEFAULT is 1, not {schema_default}");
        assert_eq!(default_world_time_scale(), f64::from(humanity_systems::time::REALISTIC_TIME_SPEED), "the code's default is the Realistic speed");
        assert_eq!(db.get_server_settings().expect("get").world_time_scale, 1.0);
    }

    /// A NEW SERVER KEEPS ROOM MESSAGES FOR ONE YEAR (BUG-469): the row it starts with, the column's
    /// own DEFAULT and the code's default all say 525,600 minutes, and nothing is written in the admin
    /// log (no number was moved).
    ///
    /// Seen red 2026-12-24 with the table's DEFAULT back at 0: "left: 0 / right: 365" (days then).
    #[test]
    fn a_new_server_keeps_room_messages_for_one_year() {
        let db = fresh_db();
        assert_eq!(db.get_server_settings().expect("get").message_keep_minutes, 525_600);
        let schema_default: String = db
            .with_conn(|c| c.query_row("SELECT dflt_value FROM pragma_table_info('server_settings') WHERE name = 'message_keep_minutes'", [], |r| r.get(0)))
            .expect("the column has a DEFAULT");
        assert_eq!(schema_default, "525600", "the column's DEFAULT");
        assert_eq!(ServerSettings::default().message_keep_minutes, 525_600, "the code's default");
        assert!(db.admin_log_recent(10).unwrap().is_empty(), "a new server had nothing to move");
    }

    /// A SERVER THAT KEPT ROOM MESSAGES FOR EVER IS MOVED TO ONE YEAR ONCE (BUG-469): a database from
    /// before, at 0 and without the mark, opens at one year and says so in the admin log, under "this
    /// server" (nobody asked for it). An owner who then sets 0 keeps 0 through the next start, and
    /// one who had chosen a number of their own is never moved.
    ///
    /// Seen red 2026-12-24 with the step doing nothing: "a server still at 0 is moved to one year /
    /// left: 0 / right: 365".
    #[test]
    fn a_server_that_kept_rooms_for_ever_is_moved_to_one_year_once() {
        let path = humanity_core::test_temp::db("srvset_rooms_year");
        // As a server from before 2026-12-24 left it: this many days in the old column, and no mark.
        let before = |days: i64| {
            drop(Storage::open(&path).expect("open"));
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute("DELETE FROM server_state WHERE key = ?1", params![ROOMS_MOVED_KEY]).unwrap();
            conn.execute_batch(&format!(
                "ALTER TABLE server_settings DROP COLUMN message_keep_minutes;
                 ALTER TABLE server_settings ADD COLUMN message_retention_days INTEGER NOT NULL DEFAULT 365;
                 UPDATE server_settings SET message_retention_days = {days};"
            ))
            .unwrap();
        };
        before(0);
        {
            let db = Storage::open(&path).expect("the first start after the change");
            let mut s = db.get_server_settings().expect("get");
            assert_eq!(s.message_keep_minutes, 525_600, "a server still at 0 is moved to one year");
            let log = db.admin_log_recent(10).unwrap();
            assert_eq!(log.len(), 1, "told once: {log:?}");
            assert_eq!((log[0].action.as_str(), log[0].summary.as_str()), (ROOMS_MOVED_ACTION, ROOMS_MOVED_SAID));
            assert_eq!(db.admin_log_names().get(&log[0].admin_fingerprint).map(String::as_str), Some("this server"));
            s.message_keep_minutes = 0;
            assert!(db.set_server_settings(&s, "owner").expect("the owner chooses to keep everything"));
        }
        {
            let db = Storage::open(&path).expect("the next start");
            assert_eq!(db.get_server_settings().expect("get").message_keep_minutes, 0, "the owner's 0 stays");
            assert_eq!(db.admin_log_recent(10).unwrap().len(), 1, "and nothing more is said");
        }
        before(30);
        let db = Storage::open(&path).expect("open");
        assert_eq!(db.get_server_settings().unwrap().message_keep_minutes, 30 * 1_440, "a number the owner chose is kept, in minutes");
        assert!(db.with_conn(|c| c.prepare("SELECT message_retention_days FROM server_settings LIMIT 0").is_err()), "and the days are gone");
    }

    /// THE FLEET'S SUPPLY SETTING (operator, 2026-10-04: "the fleet has unlimited of
    /// everything" during early development): a new server is "unlimited"; an admin's
    /// "stocked" persists through the positional SQL without bleeding into the clock's column
    /// beside it; a value that is no mode is refused by `fleet_supply_mode_of` and a stored one
    /// reads back as the default.
    ///
    /// Seen red 2026-10-04 with the UPDATE's ?33 bound to the default instead of the admin's
    /// mode: "the admin's mode persists / left: \"unlimited\" / right: \"stocked\"". (Binding ?32,
    /// the clock's, into the column instead is caught before any test can read it: rusqlite
    /// refuses the statement, "InvalidParameterCount(33, 32)".)
    #[test]
    fn fleet_supply_mode_defaults_to_unlimited_and_round_trips() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert_eq!(s.fleet_supply_mode, "unlimited", "a new server's fleet is unlimited");
        assert_eq!(ServerSettings::default().fleet_supply_mode, DEFAULT_FLEET_SUPPLY_MODE);
        let mut updated = s.clone();
        updated.fleet_supply_mode = "stocked".into();
        updated.world_time_scale = 24.0; // the column just before it
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));
        let got = db.get_server_settings().expect("get2");
        assert_eq!(got.fleet_supply_mode, "stocked", "the admin's mode persists");
        assert_eq!(got.world_time_scale, 24.0, "no positional-index bleed");
        assert_eq!(fleet_supply_mode_of(" Stocked "), Some("stocked"));
        assert_eq!(fleet_supply_mode_of("plenty"), None, "not a mode: refused");
        db.with_conn(|c| c.execute("UPDATE server_settings SET fleet_supply_mode = 'plenty'", [])).unwrap();
        assert_eq!(db.get_server_settings().unwrap().fleet_supply_mode, "unlimited", "a stored value that is no mode reads as the default");
    }

    /// A NEW SERVER PLAYS FORGIVING, AND AN ADMIN'S RULESET PERSISTS (2026-11-21; the operator:
    /// "Let's make sure the first server we have setup, via united-humanity is the forgiving game
    /// mode"). A fresh database's rules are the Forgiving preset, the same as
    /// `ServerSettings::default()`; Custom's levels and Realistic round-trip through the positional
    /// SQL without bleeding into the Media columns before them.
    ///
    /// Seen red 2026-11-21 with the schema's DEFAULT 'realistic': "a new server plays Forgiving /
    /// left: \"realistic\" / right: \"forgiving\"".
    #[test]
    fn a_new_server_plays_forgiving_and_an_admins_rules_persist() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert_eq!(s.gameplay_rules.preset, "forgiving", "a new server plays Forgiving");
        assert_eq!(s.gameplay_rules, ServerSettings::default().gameplay_rules, "the schema's DEFAULT is the code's");
        let mut updated = s.clone();
        let mut levels = std::collections::BTreeMap::new();
        levels.insert("body_heat".to_string(), "off".to_string());
        updated.gameplay_rules = crate::relay::storage::GameplayRules::custom(levels.clone());
        updated.media_per_person_mb = 300; // the column just before them
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));
        let got = db.get_server_settings().expect("get2");
        assert_eq!((got.gameplay_rules.preset.as_str(), &got.gameplay_rules.levels), ("custom", &levels), "Custom's levels persist");
        assert_eq!(got.media_per_person_mb, 300, "no positional-index bleed");
        updated.gameplay_rules = crate::relay::storage::GameplayRules::preset("realistic").unwrap();
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));
        assert_eq!(db.get_server_settings().unwrap().gameplay_rules.preset, "realistic");
    }

    /// A SERVER FROM BEFORE THE GAMEPLAY RULES UPGRADES TO FORGIVING (2026-11-21): the live table
    /// without the two columns (BUG-046's shape) gains them by the guarded ALTERs, plays Forgiving,
    /// and keeps everything its owner had set.
    ///
    /// Seen red 2026-11-21 with the two guarded ALTERs taken out: "get_server_settings after the
    /// upgrade: SqlInputError { error: Error { code: Unknown, extended_code: 1 }, msg: \"no such
    /// column: gameplay_preset\", ...".
    #[test]
    fn a_server_from_before_the_rules_upgrades_to_forgiving() {
        let path = humanity_core::test_temp::db("srvset_rules");
        {
            let db = Storage::open(&path).expect("open");
            let mut s = db.get_server_settings().expect("get");
            s.message_keep_minutes = 7;
            assert!(db.set_server_settings(&s, "op_key").expect("set"));
        }
        {
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute_batch("ALTER TABLE server_settings DROP COLUMN gameplay_preset; ALTER TABLE server_settings DROP COLUMN gameplay_levels;").expect("drop columns");
        }
        let db = Storage::open(&path).expect("reopen must not fail");
        let got = db.get_server_settings().expect("get_server_settings after the upgrade");
        assert_eq!(got.gameplay_rules.preset, "forgiving", "the upgrade plays Forgiving");
        assert_eq!(got.message_keep_minutes, 7, "the owner's settings are kept");
    }

    /// A server whose database predates the clock setting upgrades to real
    /// time (1x, the ALTER's DEFAULT, read raw so get_server_settings' clamp
    /// to 1..=1000 cannot hide a DEFAULT below 1) and keeps everything its
    /// owner had set (the BUG-046 shape: the live table already exists
    /// without the column).
    ///
    /// Seen red 2026-10-04 with the guarded ALTER switched off: "get_server_settings
    /// after the upgrade: SqlInputError { error: Error { code: Unknown,
    /// extended_code: 1 }, msg: \"no such column: world_time_scale\", ...".
    #[test]
    fn a_server_from_before_the_world_clock_upgrades_to_real_time() {
        let path = humanity_core::test_temp::db("srvset_clock");
        {
            let db = Storage::open(&path).expect("open");
            let mut s = db.get_server_settings().expect("get");
            s.message_keep_minutes = 7;
            s.dm_mailbox_ttl_days = 10;
            assert!(db.set_server_settings(&s, "op_key").expect("set"));
        }
        {
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute_batch("ALTER TABLE server_settings DROP COLUMN world_time_scale;")
                .expect("drop column (SQLite >= 3.35)");
        }
        let db = Storage::open(&path).expect("reopen must not fail");
        let stored: f64 = db
            .with_conn(|c| c.query_row("SELECT world_time_scale FROM server_settings WHERE id = 1", [], |r| r.get(0)))
            .expect("the upgraded row has the column");
        assert_eq!(stored, 1.0, "the upgrade stores the clock at 1x (real time)");
        let got = db.get_server_settings().expect("get_server_settings after the upgrade");
        assert_eq!(got.world_time_scale, 1.0, "the upgrade starts the clock at 1x (real time)");
        assert_eq!(got.message_keep_minutes, 7, "the owner's settings are kept");
        assert_eq!(got.dm_mailbox_ttl_days, 10);
    }

    /// The two erased-accounts settings (BUG-135, 2026-10-04) default to 30 days and 100,000
    /// entries and round-trip through the positional set/get SQL without bleeding into their
    /// neighbours (a shifted ?N would silently swap them, or the retention day count).
    ///
    /// Seen red 2026-10-04 with ?30 and ?31 swapped in the UPDATE: "assertion `left == right`
    /// failed: the window round-trips / left: 12345 / right: 12".
    #[test]
    fn erased_accounts_settings_default_and_roundtrip() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        assert_eq!(s.erased_accounts_ttl_days, 30, "the window defaults to 30 days");
        assert_eq!(s.erased_accounts_cap, 100_000, "the cap defaults to 100,000");
        assert_eq!(ServerSettings::default().erased_accounts_ttl_days, 30);
        assert_eq!(ServerSettings::default().erased_accounts_cap, 100_000);
        let mut updated = s.clone();
        updated.erased_accounts_ttl_days = 12;
        updated.erased_accounts_cap = 12_345;
        updated.message_keep_minutes = 90; // the neighbour, to catch index bleed
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));
        let got = db.get_server_settings().expect("get2");
        assert_eq!(got.erased_accounts_ttl_days, 12, "the window round-trips");
        assert_eq!(got.erased_accounts_cap, 12_345, "the cap round-trips");
        assert_eq!(got.message_keep_minutes, 90, "no positional-index bleed");
        // An older client's settings JSON without the two fields still reads, with defaults.
        let mut v = serde_json::to_value(&got).unwrap();
        v.as_object_mut().unwrap().remove("erased_accounts_ttl_days");
        v.as_object_mut().unwrap().remove("erased_accounts_cap");
        let back: ServerSettings = serde_json::from_value(v).expect("reads without the two fields");
        assert_eq!((back.erased_accounts_ttl_days, back.erased_accounts_cap), (30, 100_000));
    }

    /// The three Media page settings (2026-10-11, docs/design/files-showcase.md) default to a
    /// public page, a 2,048 MB budget and a 512 MB share each, the
    /// same in the schema and in `ServerSettings::default()`; they round-trip through the
    /// positional set/get SQL without bleeding into each other; a visibility that is neither
    /// "public" nor "members" reads as public; and an older relay's settings without them read
    /// with the defaults.
    ///
    /// Seen red 2026-10-11 with ?35 and ?36 swapped in the UPDATE: "assertion `left == right`
    /// failed: the budget round-trips / left: 300 / right: 4096".
    #[test]
    fn media_settings_default_and_round_trip() {
        let db = fresh_db();
        let s = db.get_server_settings().expect("get");
        let d = ServerSettings::default();
        for (stored, coded) in [(&s, "the schema"), (&d, "ServerSettings::default()")] {
            let got = (stored.media_visibility.as_str(), stored.media_budget_mb, stored.media_per_person_mb);
            assert_eq!(got, ("public", 2048, 512), "the Media defaults in {coded}");
        }
        let mut updated = s.clone();
        updated.media_visibility = "members".into();
        updated.media_budget_mb = 4096;
        updated.media_per_person_mb = 300;
        assert!(db.set_server_settings(&updated, "admin_key").expect("set"));
        let got = db.get_server_settings().expect("get2");
        assert_eq!(got.media_visibility, "members");
        assert_eq!(got.media_budget_mb, 4096, "the budget round-trips");
        assert_eq!(got.media_per_person_mb, 300, "the share round-trips");
        assert_eq!(got.fleet_supply_mode, "unlimited", "no positional-index bleed into the neighbour");
        db.with_conn(|c| c.execute("UPDATE server_settings SET media_visibility = 'friends'", [])).unwrap();
        assert_eq!(db.get_server_settings().unwrap().media_visibility, "members", "a stored value that is no visibility reads as members only (F7)");
        let mut v = serde_json::to_value(&got).unwrap();
        for f in ["media_visibility", "media_budget_mb", "media_per_person_mb"] {
            v.as_object_mut().unwrap().remove(f);
        }
        let back: ServerSettings = serde_json::from_value(v).expect("reads without the three fields");
        assert_eq!((back.media_visibility.as_str(), back.media_budget_mb, back.media_per_person_mb), ("public", 2048, 512));
        assert_eq!(media_visibility_of(" Members "), Some("members"));
        assert_eq!(media_visibility_of("friends"), None);
    }

    /// A server whose database predates the Media page (the live table without the three columns,
    /// the BUG-046 shape) opens, gains them at their defaults, and keeps what its owner had set.
    ///
    /// Seen red 2026-10-11 with the Media ALTER loop in storage/mod.rs switched off:
    /// "get_server_settings after the upgrade: SqlInputError { error: Error { code: Unknown,
    /// extended_code: 1 }, msg: \"no such column: media_visibility\", ...".
    #[test]
    fn a_server_from_before_the_media_page_gains_its_settings() {
        let path = humanity_core::test_temp::db("srvset_media");
        {
            let db = Storage::open(&path).expect("open");
            let mut s = db.get_server_settings().expect("get");
            s.max_total_upload_mb = 777;
            assert!(db.set_server_settings(&s, "op_key").expect("set"));
        }
        {
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute_batch(
                "ALTER TABLE server_settings DROP COLUMN media_visibility;
                 ALTER TABLE server_settings DROP COLUMN media_budget_mb;
                 ALTER TABLE server_settings DROP COLUMN media_per_person_mb;
                 DROP TABLE media_picks; DROP TABLE media_items;
                 DROP TABLE media_categories; DROP TABLE media_category_suggestions;",
            )
            .expect("drop columns (SQLite >= 3.35)");
        }
        let db = Storage::open(&path).expect("reopen must not fail");
        let got = db.get_server_settings().expect("get_server_settings after the upgrade");
        assert_eq!((got.media_visibility.as_str(), got.media_budget_mb, got.media_per_person_mb), ("public", 2048, 512));
        assert_eq!(got.max_total_upload_mb, 777, "the owner's settings are kept");
        let names: Vec<String> = db.media_categories().expect("the Media tables are made").into_iter().map(|c| c.name).collect();
        assert_eq!(names, vec!["General".to_string()], "an older server starts its Files page with General");
    }

    /// Incident-class regression (2026-05-17 lesson): a relay whose DB
    /// predates the p2p_distribution_enabled column must upgrade WITHOUT
    /// panicking, default the new column OFF, and PRESERVE the
    /// operator's existing tuned values. Rewinds the live schema by
    /// dropping the column on a raw connection, then reopens Storage so
    /// the guarded ALTER runs the real migration path.
    #[test]
    fn upgrade_from_pre_p2p_server_settings_schema_does_not_panic() {
        let path = humanity_core::test_temp::db("srvset_upg");

        // 1. Fresh DB, then simulate an operator who tuned settings
        //    BEFORE this migration existed.
        {
            let db = Storage::open(&path).expect("open v1");
            let mut s = db.get_server_settings().expect("get v1");
            s.require_pq_signatures = true; // a bool the operator set
            s.max_total_upload_mb = 4321;   // an int the operator set
            assert!(db.set_server_settings(&s, "op_key").expect("set v1"));
        }
        // 2. Rewind: drop the new column so the file looks pre-v0.262.16.
        {
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute_batch(
                "ALTER TABLE server_settings DROP COLUMN p2p_distribution_enabled;",
            )
            .expect("drop column (SQLite >= 3.35)");
            assert!(
                conn.prepare("SELECT p2p_distribution_enabled FROM server_settings LIMIT 0")
                    .is_err(),
                "column must really be gone — test premise"
            );
        }
        // 3. Reopen Storage — the guarded ALTER must run the migration.
        let db = Storage::open(&path).expect("reopen MUST NOT panic (incident regression)");
        let got = db
            .get_server_settings()
            .expect("get_server_settings after upgrade MUST NOT error");
        assert!(
            !got.p2p_distribution_enabled,
            "migration backfill MUST default the new column OFF"
        );
        assert!(
            got.require_pq_signatures,
            "operator's pre-migration bool MUST be preserved"
        );
        assert_eq!(
            got.max_total_upload_mb, 4321,
            "operator's pre-migration int MUST be preserved (non-destructive upgrade)"
        );
    }
}
