//! Server storage for chat profiles (`profiles`, by name): bio, socials, avatar, banner, pronouns,
//! location, website, the privacy map, and the `accepts_files` word.
//! The privacy map keeps some fields for friends; `accepts_files` is nobody, friends or anyone.
//! The signed copy other servers keep is storage/signed_profiles.rs.
use super::Storage;
use humanity_protocol::profile_copy::kept_for_friends;
use humanity_protocol::profile_links;
use rusqlite::params;

/// The three words `accepts_files` may hold (2026-10-11, docs/design/files-showcase.md "Files on
/// the sender's device and in messages", part 3): who the person accepts files in messages from.
/// Protocol words, read by both apps: the receiving app enforces them, and a sender's app reads
/// them from the profile to say "Ann accepts files only from friends." before sending.
pub const ACCEPTS_FILES_WORDS: [&str; 3] = ["nobody", "friends", "anyone"];

/// What `accepts_files` reads as for a person who never chose: the column's default, and the
/// answer for someone with no profile row at all.
pub const ACCEPTS_FILES_DEFAULT: &str = "friends";

/// `value` as a copy anyone may see carries it: empty when the privacy map `privacy_json` keeps
/// `field` for friends ("private"). Read the one way every side reads it
/// (`core::profile_copy::kept_for_friends`, BUG-191): a map that is not an object leaves it
/// public. Until 2026-10-12 this parsed the map as words only, so ONE value that was not a word
/// made every field public.
pub fn public_field(privacy_json: &str, field: &str, value: &str) -> String {
    if kept_for_friends(privacy_json, field) { String::new() } else { value.to_string() }
}

/// After a name, or one key's hold on it, is let go (2026-11-29, the critics' reviews): every path
/// that releases a name or a key's registration (an admin's /name-release, /gc's inactive names, a
/// kick, a revoked device) calls this for each name touched; an account erase deletes the same rows
/// itself, holder-aware, before the key's registrations go (storage/account.rs `delete_account_in`).
/// - The name's profile and its status go once no key is registered to it, so the next person to
///   take the name never receives the last owner's profile (its location, privacy map and links
///   kept for friends included) or status text. A name still registered to a key keeps them.
/// - Every link code made for the name by a key that no longer holds it goes, so a revoked device or
///   a released name's last holder cannot link a device into the name with a code made before.
pub(crate) fn tidy_released_name(conn: &rusqlite::Connection, name: &str) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "DELETE FROM link_codes WHERE name = ?1 COLLATE NOCASE
         AND NOT EXISTS (SELECT 1 FROM registered_names r WHERE r.name = ?1 COLLATE NOCASE AND r.public_key = link_codes.created_by)",
        params![name],
    )?;
    conn.execute(
        "DELETE FROM user_status WHERE name = ?1 COLLATE NOCASE
         AND NOT EXISTS (SELECT 1 FROM registered_names WHERE name = ?1 COLLATE NOCASE)",
        params![name],
    )?;
    conn.execute(
        "DELETE FROM profiles WHERE name = ?1 COLLATE NOCASE
         AND NOT EXISTS (SELECT 1 FROM registered_names WHERE name = ?1 COLLATE NOCASE)",
        params![name],
    )
}

/// Whether the database removes everything kept under a placeholder name each time it opens
/// (`remove_placeholder_names`). One switch: the operator decides whether the live server runs the
/// cleanup (asked 2026-11-29); with it off, nothing under a placeholder name is removed at start,
/// and every other rule against placeholder names (no registration, no save, no link code) holds.
pub const REMOVE_PLACEHOLDER_ROWS_ON_OPEN: bool = true;

/// The standing rule that no placeholder name ("Player", "Anonymous", "DesktopUser_" and digits,
/// in any case: live_conns.rs `is_placeholder_name`) is ever registered or keeps a profile, a link
/// code or a status (2026-11-29, the second critic's review: `/link` registered sockets under them,
/// and their one profile row was shared by everyone using the name). Run when the database opens
/// while [`REMOVE_PLACEHOLDER_ROWS_ON_OPEN`] is on: every row of those four tables under such a
/// name is removed. The matcher and the deletes agree: both ignore case (the columns are COLLATE
/// NOCASE), so "desktopuser_1234" is a placeholder too (the third critic's review: the matcher was
/// case-sensitive, so a leftover "DesktopUser_1234" row took a real "desktopuser_1234" with it).
/// What it removes on a live server: any registration, profile, link code or status under "player",
/// "anonymous", an empty name, or "desktopuser_" and digits, whatever their case. Returns how many
/// rows went.
pub(crate) fn remove_placeholder_names(conn: &rusqlite::Connection) -> Result<usize, rusqlite::Error> {
    let mut names = std::collections::BTreeSet::new();
    for table in PLACEHOLDER_TABLES {
        let mut stmt = conn.prepare(&format!("SELECT DISTINCT name FROM {table}"))?;
        let rows = stmt.query_map([], |row| row.get::<_, String>(0))?;
        for name in rows {
            let name = name?;
            if crate::relay::handlers::live_conns::is_placeholder_name(&name) {
                names.insert(name);
            }
        }
    }
    let mut removed = 0;
    for name in &names {
        for table in PLACEHOLDER_TABLES {
            removed += conn.execute(&format!("DELETE FROM {table} WHERE name = ?1"), params![name])?;
        }
    }
    Ok(removed)
}

/// What [`Storage::save_profile_as`] did.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileSave {
    /// Saved: the "Accept files from" word kept now, and both link sets as kept (the ones sent, or
    /// put together link by link with what another device saved meanwhile).
    Saved { accepts_files: String, socials: String, socials_for_friends: String },
    /// The name is not registered to the key (any more): nothing saved.
    NotHolder,
    /// The links as they would be kept break a rule (a `profile_links` refusal code, or
    /// `"live_ahead"` for an "I'm live" time more than an hour ahead): nothing saved.
    LinksRefused(&'static str),
}

/// The links a save sends (`Storage::save_profile_as`): both sets, the friends' one None when not
/// sent (the stored one is kept), and `base`, the two sets the sending device's edit started from (its
/// last own copy), or None to keep the sent sets whole.
#[derive(Debug, Clone, Copy)]
pub struct LinksSent<'a> {
    pub socials: &'a str,
    pub socials_for_friends: Option<&'a str>,
    pub base: Option<(&'a str, &'a str)>,
}

/// Whether one of the fields a person writes breaks the relay's limits (the floor under the
/// handler's own checks): the save is then refused whole.
fn fields_refused(bio: &str, avatar_url: &str, banner_url: &str, pronouns: &str, location: &str, website: &str, privacy: &str, accepts_files: Option<&str>) -> bool {
    // Text a person writes is limited in characters (bytes until 2026-10-11, which refused Greek,
    // Hindi or Japanese, or emoji, well under the limit); links and maps stay in bytes.
    accepts_files.is_some_and(|w| accepts_files_word(w).is_none())
        || bio.chars().count() > 280
        || avatar_url.len() > 512
        || banner_url.len() > 512
        || pronouns.chars().count() > 64
        || location.chars().count() > 128
        || website.len() > 256
        || privacy.len() > 512
        || serde_json::from_str::<serde_json::Value>(privacy).is_err()
}

/// The upsert of a whole profile on `conn`, the "Accept files from" word kept after it returned.
/// ?10 or ?12 NULL (not sent): a new row takes the default, an existing row keeps its word or its
/// friends' links (in the DO UPDATE, a bare column name is the row as it was).
fn write_profile_on(
    conn: &rusqlite::Connection,
    name: &str,
    bio: &str,
    socials: &str,
    avatar_url: &str,
    banner_url: &str,
    pronouns: &str,
    location: &str,
    website: &str,
    privacy: &str,
    accepts_files: Option<&str>,
    socials_for_friends: Option<&str>,
) -> Result<String, rusqlite::Error> {
    conn.execute(
        "INSERT INTO profiles (name, bio, socials, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files, socials_for_friends)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, COALESCE(?10, ?11), COALESCE(?12, '{}'))
         ON CONFLICT(name) DO UPDATE SET
           bio = ?2, socials = ?3, avatar_url = ?4, banner_url = ?5,
           pronouns = ?6, location = ?7, website = ?8, privacy = ?9,
           accepts_files = COALESCE(?10, accepts_files),
           socials_for_friends = COALESCE(?12, socials_for_friends)",
        params![name, bio, socials, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files, ACCEPTS_FILES_DEFAULT, socials_for_friends],
    )?;
    conn.query_row("SELECT accepts_files FROM profiles WHERE name = ?1 COLLATE NOCASE", params![name], |row| row.get::<_, String>(0))
}

/// The tables `remove_placeholder_names` clears of placeholder names, each keyed by a name.
const PLACEHOLDER_TABLES: [&str; 4] = ["registered_names", "profiles", "link_codes", "user_status"];

/// `word` if it is one of [`ACCEPTS_FILES_WORDS`], exactly as written (no trimming or case
/// folding: these are protocol words an app sends, not something a person types).
pub fn accepts_files_word(word: &str) -> Option<&'static str> {
    ACCEPTS_FILES_WORDS.iter().copied().find(|w| *w == word)
}

impl Storage {
    // ── Profile methods ──

    /// Upsert a user profile (bio + socials JSON).
    /// Validates: bio max 280 chars, socials a link set (humanity_protocol::profile_links).
    pub fn save_profile(&self, name: &str, bio: &str, socials: &str) -> Result<(), rusqlite::Error> {
        // Validate bio length, in characters (2026-10-11: it counted bytes).
        if bio.chars().count() > 280 {
            return Err(rusqlite::Error::QueryReturnedNoRows); // abuse as validation error
        }
        // The public link set, in its one shape (humanity_protocol::profile_links, 2026-11-29).
        if profile_links::refusal(socials).is_some() {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        self.with_conn(|conn| {
            conn.execute(
                "INSERT INTO profiles (name, bio, socials) VALUES (?1, ?2, ?3)
                 ON CONFLICT(name) DO UPDATE SET bio = ?2, socials = ?3",
                params![name, bio, socials],
            )?;
            Ok(())
        })
    }

    /// Get a user's profile. Returns (bio, socials) or None.
    pub fn get_profile(&self, name: &str) -> Result<Option<(String, String)>, rusqlite::Error> {
        // Read-only single-row lookup. Read pool.
        self.with_read_conn(|conn| {
            match conn.query_row(
                "SELECT bio, socials FROM profiles WHERE name = ?1 COLLATE NOCASE",
                params![name],
                |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
            ) {
                Ok(profile) => Ok(Some(profile)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// Upsert the full extended profile (all fields including new columns).
    /// Validates per-field length limits and that both `socials` and `privacy` are valid JSON.
    ///
    /// `accepts_files`: `None` when the sender did not send it (an app from before the field,
    /// v0.1485.1 and older), and the stored word is KEPT (a new row takes
    /// [`ACCEPTS_FILES_DEFAULT`]), the same not-sent rule as the role limits
    /// (storage/roles.rs `LIMIT_NOT_SENT`). `Some` of anything but [`ACCEPTS_FILES_WORDS`] is an
    /// error and nothing is saved. Returns the word stored after the save, for the answer.
    pub fn save_profile_extended(
        &self,
        name: &str,
        bio: &str,
        socials: &str,
        avatar_url: &str,
        banner_url: &str,
        pronouns: &str,
        location: &str,
        website: &str,
        privacy: &str,
        accepts_files: Option<&str>,
        socials_for_friends: Option<&str>,
    ) -> Result<String, rusqlite::Error> {
        // Both link sets in their one shape (humanity_protocol::profile_links, 2026-11-29: until then
        // any JSON of at most 1,024 bytes). Not sent, the friends set keeps what is stored.
        if fields_refused(bio, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files)
            || profile_links::refusal(socials).is_some()
            || socials_for_friends.is_some_and(|t| profile_links::refusal(t).is_some())
        {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        self.with_conn(|conn| write_profile_on(conn, name, bio, socials, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files, socials_for_friends))
    }

    /// A person's save (`key`, signed in as `name`), as one write (2026-11-29, the second critic's
    /// review), the way the relay's profile save keeps it:
    /// - Only while `name` is registered to `key`, checked inside the write: a save that raced an
    ///   admin's release of the name, or the device's revoke, recreated the profile the release had
    ///   just taken, for the name's next holder to find.
    /// - The links put together with what is stored, when the save says what its edit started from
    ///   (`links.base`): `profile_links::merge_three`, the rule both apps use for a copy that
    ///   arrives while they edit. Two devices' saves in flight at once each overwrote both link sets
    ///   whole, so the second undid the first's links. A version check that refused the stale save
    ///   would need both apps to merge and send again, a retry each could lose again under the same
    ///   race; merging here, with the same rule, in the one write every save takes its turn in, gives
    ///   what that retry would give, in one round trip, and nothing is refused for having raced.
    /// - The links as they would be kept checked (a link set each, no link in both, "I'm live" at
    ///   most an hour past `now_ms`): a merge can make what neither save sent.
    ///
    /// Every other field is the save's, whole, as before. Err as `save_profile_extended` for a field
    /// over its limit or a sent set the rule refuses.
    pub fn save_profile_as(
        &self,
        key: &str,
        name: &str,
        bio: &str,
        avatar_url: &str,
        banner_url: &str,
        pronouns: &str,
        location: &str,
        website: &str,
        privacy: &str,
        accepts_files: Option<&str>,
        links: LinksSent,
        now_ms: u64,
    ) -> Result<ProfileSave, rusqlite::Error> {
        let sent_refused = profile_links::refusal(links.socials).is_some() || links.socials_for_friends.is_some_and(|t| profile_links::refusal(t).is_some());
        if fields_refused(bio, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files) || sent_refused {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        if links.base.is_some_and(|(p, f)| profile_links::refusal(p).is_some() || profile_links::refusal(f).is_some()) {
            return Ok(ProfileSave::LinksRefused("base_not_a_link_set"));
        }
        self.with_conn(|conn| {
            use rusqlite::OptionalExtension;
            if !super::messages::holds_name_on(conn, name, key)? {
                return Ok(ProfileSave::NotHolder);
            }
            let stored: (String, String) = conn
                .query_row("SELECT socials, socials_for_friends FROM profiles WHERE name = ?1 COLLATE NOCASE", params![name], |r| Ok((r.get(0)?, r.get(1)?)))
                .optional()?
                .unwrap_or_else(|| ("{}".to_string(), "{}".to_string()));
            let (socials, friends) = match links.base {
                Some(base) => profile_links::merge_three(base, (links.socials, links.socials_for_friends.unwrap_or(base.1)), (&stored.0, &stored.1)),
                None => (links.socials.to_string(), links.socials_for_friends.map_or(stored.1, str::to_string)),
            };
            let refused = profile_links::refusal(&socials).or_else(|| profile_links::refusal(&friends)).or_else(|| profile_links::both_refusal(&socials, &friends));
            if let Some(why) = refused {
                return Ok(ProfileSave::LinksRefused(why));
            }
            if [&socials, &friends].iter().any(|t| profile_links::parse(t).live.is_some_and(|at| profile_links::live_ahead(at, now_ms))) {
                return Ok(ProfileSave::LinksRefused("live_ahead"));
            }
            let accepts_files = write_profile_on(conn, name, bio, &socials, avatar_url, banner_url, pronouns, location, website, privacy, accepts_files, Some(&friends))?;
            Ok(ProfileSave::Saved { accepts_files, socials, socials_for_friends: friends })
        })
    }

    /// Who `name` accepts files in messages from: their stored word, or
    /// [`ACCEPTS_FILES_DEFAULT`] when they have no profile row (or a word this relay does not
    /// know, which only a hand-edited database could hold).
    pub fn accepts_files_of(&self, name: &str) -> String {
        let stored: Option<String> = self
            .with_read_conn(|conn| {
                use rusqlite::OptionalExtension;
                conn.query_row(
                    "SELECT accepts_files FROM profiles WHERE name = ?1 COLLATE NOCASE",
                    params![name],
                    |row| row.get::<_, String>(0),
                )
                .optional()
            })
            .unwrap_or_else(|e| {
                tracing::error!("profiles: could not read who a person accepts files from, using the default: {e}");
                None
            });
        stored
            .as_deref()
            .and_then(accepts_files_word)
            .unwrap_or(ACCEPTS_FILES_DEFAULT)
            .to_string()
    }

    /// Fetch the full extended profile row for internal use (all fields, no privacy filtering).
    pub fn get_profile_extended(
        &self,
        name: &str,
    ) -> Result<Option<(String, String, String, String, String, String, String, String)>, rusqlite::Error> {
        // Returns (bio, socials, avatar_url, banner_url, pronouns, location, website, privacy).
        // Read-only single-row lookup. Read pool.
        self.with_read_conn(|conn| {
            match conn.query_row(
                "SELECT bio, socials, avatar_url, banner_url, pronouns, location, website, privacy
                 FROM profiles WHERE name = ?1 COLLATE NOCASE",
                params![name],
                |row| Ok((
                    row.get::<_, String>(0)?,
                    row.get::<_, String>(1)?,
                    row.get::<_, String>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, String>(5)?,
                    row.get::<_, String>(6)?,
                    row.get::<_, String>(7)?,
                )),
            ) {
                Ok(p) => Ok(Some(p)),
                Err(rusqlite::Error::QueryReturnedNoRows) => Ok(None),
                Err(e) => Err(e),
            }
        })
    }

    /// Fetch a profile, filtering out private fields unless the requester is a friend.
    /// Returns a map of field name -> value for only the fields the requester may see.
    /// Fields omitted from the map should not be rendered on the client side.
    pub fn get_public_profile(
        &self,
        name: &str,
        requester_is_friend: bool,
    ) -> Result<Option<std::collections::HashMap<String, String>>, rusqlite::Error> {
        let row = match self.get_profile_extended(name)? {
            Some(r) => r,
            None => return Ok(None),
        };
        let (bio, socials, avatar_url, banner_url, pronouns, location, website, privacy_json) = row;

        // A field is hidden if the person keeps it for friends AND the requester is not a friend,
        // by the one reading of the privacy map every side uses (BUG-191).
        let is_private = |field: &str| -> bool { !requester_is_friend && kept_for_friends(&privacy_json, field) };

        let mut map = std::collections::HashMap::new();
        // bio and socials are always visible — they serve as the public-facing display.
        map.insert("bio".into(), bio);
        map.insert("socials".into(), socials);
        if !avatar_url.is_empty() { map.insert("avatar_url".into(), avatar_url); }
        if !banner_url.is_empty()  { map.insert("banner_url".into(), banner_url); }
        if !is_private("pronouns") && !pronouns.is_empty() {
            map.insert("pronouns".into(), pronouns);
        }
        if !is_private("location") && !location.is_empty() {
            map.insert("location".into(), location);
        }
        if !is_private("website") && !website.is_empty() {
            map.insert("website".into(), website);
        }
        // The links kept for friends (2026-11-29): only for someone holding the owner's pass, and
        // only when there are some.
        if requester_is_friend {
            let kept = self.socials_for_friends_of(name)?;
            if !profile_links::parse(&kept).links.is_empty() {
                map.insert("socials_for_friends".into(), kept);
            }
        }
        // Published to everyone, never private: its point is that a sender's app (a stranger's
        // included) can say "Ann accepts files only from friends." before sending.
        map.insert("accepts_files".into(), self.accepts_files_of(name));
        Ok(Some(map))
    }

    /// The links `name` keeps for friends (a link set's text, `{}` for none or no profile row):
    /// for their own copy and for someone holding their friendship pass, never for a copy that
    /// leaves the server (2026-11-29, humanity_protocol::profile_links).
    pub fn socials_for_friends_of(&self, name: &str) -> Result<String, rusqlite::Error> {
        self.with_read_conn(|conn| {
            use rusqlite::OptionalExtension;
            conn.query_row("SELECT socials_for_friends FROM profiles WHERE name = ?1 COLLATE NOCASE", params![name], |row| row.get::<_, String>(0))
                .optional()
                .map(|kept| kept.filter(|t| !t.trim().is_empty()).unwrap_or_else(|| "{}".to_string()))
        })
    }

    /// One person's "I'm live" time (see [`Self::live_times`]).
    pub fn live_time_of(&self, name: &str) -> Option<u64> {
        let socials = self.with_read_conn(|conn| conn.query_row("SELECT socials FROM profiles WHERE name = ?1 COLLATE NOCASE", params![name], |row| row.get::<_, Option<String>>(0)));
        profile_links::parse(&socials.ok().flatten()?).live
    }

    /// Each person's "I'm live" time from their PUBLIC link set (2026-11-29), by name in lower case,
    /// for the member list (`MemberRow::live`): only rows whose public set says live, read in one
    /// query. The apps decide whether it still shows (`profile_links::live_shown`); a friends-only
    /// live time never reaches the list.
    pub fn live_times(&self) -> Result<std::collections::HashMap<String, u64>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let mut stmt = conn.prepare("SELECT name, socials FROM profiles WHERE socials LIKE '%\"live\"%'")?;
            let rows = stmt.query_map([], |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)))?;
            let mut out = std::collections::HashMap::new();
            for row in rows {
                let (name, socials) = row?;
                if let Some(at) = profile_links::parse(&socials).live {
                    out.insert(name.to_lowercase(), at);
                }
            }
            Ok(out)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The word stored in `name`'s profile row, read straight from the column (no default filled
    /// in, which `accepts_files_of` would do and so hide a missing column or row).
    fn column(db: &Storage, name: &str) -> Result<Option<String>, rusqlite::Error> {
        db.with_read_conn(|c| {
            use rusqlite::OptionalExtension;
            c.query_row("SELECT accepts_files FROM profiles WHERE name = ?1 COLLATE NOCASE", params![name], |r| r.get(0))
                .optional()
        })
    }

    /// THE RELAY READS A PRIVACY MAP ONE WAY, the way the copy for other servers is built
    /// (`core::profile_copy::kept_for_friends`, BUG-191): a field is kept for friends when its
    /// value is the word "private", even when another value in the map is not a word (a map no app
    /// writes now, but a row saved before the save checked for it may hold one); any other word,
    /// or a map that is not an object, leaves it public. The member lookup (`public_field`) and
    /// the chat profile (`get_public_profile`) both read it so, and a friend still sees the field.
    ///
    /// Seen red 2026-10-12 with the map parsed as words only again (`HashMap<String, String>` in
    /// `public_field`): "a map holding a number still keeps the location for friends"
    /// (left "Lisbon", right "").
    #[test]
    fn the_relay_reads_a_privacy_map_one_way() {
        let with_a_number = r#"{"location":"private","since":2019}"#;
        assert_eq!(public_field(with_a_number, "location", "Lisbon"), "", "a map holding a number still keeps the location for friends");
        assert_eq!(public_field(with_a_number, "pronouns", "she"), "she");
        for map in [r#"{"location":"friends"}"#, "[]", "not json", ""] {
            assert_eq!(public_field(map, "location", "Lisbon"), "Lisbon", "{map:?} keeps nothing");
        }

        let db = Storage::open_temp("privacy_one_way");
        db.save_profile_extended("Ann", "hi", "{}", "", "", "she", "Lisbon", "", with_a_number, None, None).unwrap();
        let shown = db.get_public_profile("Ann", false).unwrap().expect("a profile");
        assert_eq!((shown.get("location"), shown.get("pronouns").map(String::as_str)), (None, Some("she")), "the chat profile reads it the same way: {shown:?}");
        let to_a_friend = db.get_public_profile("Ann", true).unwrap().expect("a profile");
        assert_eq!(to_a_friend.get("location").map(String::as_str), Some("Lisbon"), "a friend sees it");
    }

    /// BUG-046's rule for a new column on a live table: a database from before `accepts_files`
    /// (its profiles table as v0.1485.1 left it, with a row) opens, gains the column, and the
    /// row it held reads "friends"; a save then sets and keeps the word as on a fresh database.
    ///
    /// Seen red 2026-10-11 with the `accepts_files` ALTER taken out of `Storage::open`: "a
    /// database from before accepts_files has no accepts_files column after a restart: no such
    /// column: accepts_files".
    #[test]
    fn an_older_database_gains_accepts_files_with_the_default() {
        let path = humanity_core::test_temp::db("accepts_files_mig");
        {
            let conn = rusqlite::Connection::open(&*path).expect("raw open");
            conn.execute_batch(
                "CREATE TABLE profiles (
                    name    TEXT PRIMARY KEY COLLATE NOCASE,
                    bio     TEXT NOT NULL DEFAULT '',
                    socials TEXT NOT NULL DEFAULT '{}',
                    avatar_url TEXT NOT NULL DEFAULT '',
                    banner_url  TEXT NOT NULL DEFAULT '',
                    pronouns    TEXT NOT NULL DEFAULT '',
                    location    TEXT NOT NULL DEFAULT '',
                    website     TEXT NOT NULL DEFAULT '',
                    privacy     TEXT NOT NULL DEFAULT '{}'
                );
                INSERT INTO profiles (name, bio) VALUES ('Ann', 'from before');",
            )
            .expect("seed the old profiles table");
        }

        let db = Storage::open(&path).expect("a database from before accepts_files opens");
        let ann = column(&db, "Ann")
            .unwrap_or_else(|e| panic!("a database from before accepts_files has no accepts_files column after a restart: {e}"));
        assert_eq!(ann.as_deref(), Some("friends"), "the row it held reads the default");
        assert_eq!(db.get_profile("Ann").unwrap().map(|p| p.0).as_deref(), Some("from before"), "and keeps what it had");

        let stored = db.save_profile_extended("Ann", "now", "{}", "", "", "", "", "", "{}", Some("anyone"), None).unwrap();
        assert_eq!(stored, "anyone");
        db.save_profile_extended("Ann", "again", "{}", "", "", "", "", "", "{}", None, None).unwrap();
        assert_eq!(column(&db, "Ann").unwrap().as_deref(), Some("anyone"));
    }

    /// EVERY PATH THAT RELEASES A NAME TAKES ITS PROFILE WITH IT (2026-11-29, the critic's review):
    /// /name-release (`release_name`), /gc (`garbage_collect_names`), a kick by key or by name
    /// (`delete_registered_name`, `delete_registered_names_by_name`) each leave no profile and no
    /// status under the name, so the next person to register it gets none of the last owner's
    /// location, privacy map, links kept for friends or status text. A name still held by another key
    /// keeps its profile: revoking a device (`revoke_device`, which never takes the caller's own key,
    /// so the name always keeps a holder) leaves it to the device that revoked, and takes the revoked
    /// device's link codes.
    ///
    /// Seen red 2026-11-29 with the `tidy_released_name` call taken out of `release_name`:
    /// "/name-release left the profile for the next owner" failed.
    #[test]
    fn every_path_that_releases_a_name_takes_its_profile_with_it() {
        let db = Storage::open_temp("release_takes_profile");
        let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
        let fill = |name: &str, key: &str| {
            db.register_name(name, key).unwrap();
            db.save_profile_extended(name, "mine", "{}", "", "", "", "Lisbon", "", r#"{"location":"private"}"#, None, Some(friends)).unwrap();
            db.save_user_status(name, "busy", "at the dentist").unwrap();
        };
        let gone = |name: &str, path: &str| {
            assert!(db.get_profile_extended(name).unwrap().is_none(), "{path} left the profile for the next owner");
            assert!(db.load_user_status(name).unwrap().is_none(), "{path} left the status text for the next owner");
            assert_eq!(db.socials_for_friends_of(name).unwrap(), "{}", "{path}: nothing kept for friends left");
            db.register_name(name, "next_owner_key").unwrap();
            assert!(db.get_profile_extended(name).unwrap().is_none(), "{path}: the next owner starts with no profile");
        };
        fill("Ann", "ann_key");
        db.release_name("Ann").unwrap();
        gone("Ann", "/name-release");
        fill("Bo", "bo_key");
        assert!(db.garbage_collect_names(90).unwrap().contains(&"Bo".to_string()), "test setup: /gc takes Bo's inactive name");
        gone("Bo", "/gc");
        fill("Cy", "cy_key");
        db.delete_registered_name("cy_key").unwrap();
        gone("Cy", "a kick by key");
        fill("Di", "di_key");
        db.delete_registered_names_by_name("Di").unwrap();
        gone("Di", "a kick by name");
        fill("Ed", "ed_key");
        db.register_name("Ed", "ed_phone").unwrap();
        let code = db.create_link_code("Ed", "ed_key").unwrap().expect("test setup: Ed's laptop holds the name");
        assert_eq!(db.revoke_device("ed_phone", "Ed", "ed_key").unwrap(), crate::relay::storage::Revoked::Keys(vec!["ed_key".to_string()]));
        assert!(db.get_profile_extended("Ed").unwrap().is_some(), "revoking a device leaves the profile to the device that revoked it");
        assert_eq!(db.redeem_link_code(&code, "someone_key").unwrap(), None, "the revoked device's link code links nothing");

        fill("Flo", "flo_laptop");
        db.register_name("Flo", "flo_phone").unwrap();
        db.delete_registered_name("flo_laptop").unwrap();
        assert!(db.get_profile_extended("Flo").unwrap().is_some(), "a name still held by her phone keeps its profile");
    }

    /// AN ACCOUNT ERASE TAKES THE PROFILE AND STATUS OF EVERY NAME ONLY THE KEY HELD (2026-11-29,
    /// the second and third critics' reviews). Both erases, a person's own and an admin's, go
    /// through handlers/account_erase.rs `carry_out` to `delete_account`, which deleted the profile
    /// and status of the one name it was given, even while another key (her phone) still held it,
    /// and every registration of the key: a second name the key held kept its profile (private
    /// location and links kept for friends included) and status text for whoever took it next, and
    /// a link code made for it stayed redeemable. Now every name, the given one too, loses them only
    /// where no other key holds it; erasing the last holder takes them.
    ///
    /// Seen red 2026-11-29 with the `tidy_released_name` loop taken out of `delete_account_in`:
    /// "the erase left the second name's profile for the next owner". And with the holder check
    /// taken out of the erase's deletes: "the given name, which her phone still holds, keeps its
    /// profile" failed.
    #[test]
    fn an_erase_takes_the_profile_of_every_name_the_key_held() {
        let db = Storage::open_temp("erase_takes_every_name");
        let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
        let fill = |name: &str, key: &str| {
            db.register_name(name, key).unwrap();
            db.save_profile_extended(name, "mine", "{}", "", "", "", "Lisbon", "", r#"{"location":"private"}"#, None, Some(friends)).unwrap();
            db.save_user_status(name, "busy", "at the dentist").unwrap();
        };
        fill("Ann", "ann_key");
        db.register_name("Ann", "ann_phone").unwrap();
        fill("AnnArt", "ann_key");
        fill("Duo", "ann_key");
        db.register_name("Duo", "bea_key").unwrap();
        let code = db.create_link_code("AnnArt", "ann_key").unwrap().expect("test setup: Ann holds AnnArt");

        let uploads = humanity_core::test_temp::dir("erase_names_uploads");
        let members = humanity_core::test_temp::dir("erase_names_members");
        let resume = humanity_core::test_temp::dir("erase_names_resume");
        let waiting = humanity_core::test_temp::dir("erase_names_waiting");
        let folders = crate::relay::storage::files::Folders { uploads: &uploads, members: &members, resume: &resume, waiting: &waiting };
        let receipt = db.delete_account_in("ann_key", "Ann", folders);
        assert!(!receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{receipt:?}");

        assert!(db.get_profile_extended("Ann").unwrap().is_some(), "the given name, which her phone still holds, keeps its profile");
        assert!(db.load_user_status("Ann").unwrap().is_some(), "and its status");
        assert!(db.get_profile_extended("AnnArt").unwrap().is_none(), "the erase left the second name's profile for the next owner");
        assert!(db.load_user_status("AnnArt").unwrap().is_none(), "the erase left the second name's status text for the next owner");
        assert_eq!(db.socials_for_friends_of("AnnArt").unwrap(), "{}", "nothing kept for friends left under the second name");
        assert_eq!(db.redeem_link_code(&code, "next_device").unwrap(), None, "a code made for the second name links nothing after the erase");
        assert!(db.get_profile_extended("Duo").unwrap().is_some(), "a name Bea still holds keeps its profile");

        let folders = crate::relay::storage::files::Folders { uploads: &uploads, members: &members, resume: &resume, waiting: &waiting };
        let receipt = db.delete_account_in("ann_phone", "Ann", folders);
        assert!(!receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{receipt:?}");
        assert!(db.get_profile_extended("Ann").unwrap().is_none() && db.load_user_status("Ann").unwrap().is_none(), "erasing its last holder takes them");
    }

    /// A SAVE AFTER THE NAME IS RELEASED KEEPS NOTHING (2026-11-29, the second critic's review): the
    /// relay's save checked the name was the key's, then wrote, and an admin's release or a revoke in
    /// between left the profile the release had just taken, for the name's next holder to find.
    /// `save_profile_as` checks inside the write. Nobody else's key saves under the name either.
    ///
    /// Seen red 2026-11-29 with the hold check taken out of `save_profile_as`: "a save after the
    /// release recreated the profile" failed (left Saved, right NotHolder).
    #[test]
    fn a_save_after_the_name_is_released_keeps_nothing() {
        let db = Storage::open_temp("save_after_release");
        let links = LinksSent { socials: "{}", socials_for_friends: Some(r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#), base: None };
        let save = |key: &str| db.save_profile_as(key, "Ann", "mine", "", "", "", "Lisbon", "", "{}", None, links, 0).unwrap();
        db.register_name("Ann", "ann_key").unwrap();
        assert!(matches!(save("ann_key"), ProfileSave::Saved { .. }), "test setup: hers to save");
        db.release_name("Ann").unwrap();
        assert_eq!(save("ann_key"), ProfileSave::NotHolder, "a save after the release recreated the profile");
        assert!(db.get_profile_extended("Ann").unwrap().is_none(), "nothing kept under the released name");
        db.register_name("Ann", "bea_key").unwrap();
        assert_eq!(save("ann_key"), ProfileSave::NotHolder, "nor once someone else holds it");
        assert!(db.get_profile_extended("Ann").unwrap().is_none(), "Bea starts with none");
    }

    /// NOTHING IS KEPT UNDER A PLACEHOLDER NAME (2026-11-29, the second and third critics' reviews):
    /// a database holding rows under "Player", "DesktopUser_1234" or "desktopuser_5678" from before
    /// the fix (a registration `/link` made, the profile row everyone signed in under it shared, a
    /// link code, a status) loses them when it opens, and keeps everything under a real name,
    /// "Player2" and "DesktopUser_x" included (not placeholders). The placeholder test ignores case
    /// as the deletes do. With the switch `REMOVE_PLACEHOLDER_ROWS_ON_OPEN` off, nothing is removed.
    ///
    /// Seen red 2026-11-29 with the `remove_placeholder_names` call taken out of `Storage::open`:
    /// "a registration under Player survives opening the database". And with "DesktopUser_" matched
    /// case-sensitively again: "a registration under desktopuser_5678 survives opening the database".
    #[test]
    fn opening_the_database_removes_what_is_kept_under_a_placeholder_name() {
        let path = humanity_core::test_temp::db("placeholder_rows");
        {
            let db = Storage::open(&path).expect("first open");
            let friends = r#"{"links":[{"url":"https://www.facebook.com/someone"}]}"#;
            for (name, key) in [("Player", "k1"), ("DesktopUser_1234", "k2"), ("Ann", "k3"), ("Player2", "k4"), ("DesktopUser_x", "k5"), ("desktopuser_5678", "k6")] {
                db.register_name(name, key).unwrap();
                db.save_user_status(name, "busy", "away").unwrap();
                db.save_profile_extended(name, "mine", "{}", "", "", "", "Lisbon", "", r#"{"location":"private"}"#, None, Some(friends)).unwrap();
                db.with_conn(|c| c.execute("INSERT INTO link_codes (code, name, created_by, created_at, expires_at) VALUES (?1, ?2, ?3, 0, 9999999999999)", params![format!("C0DE{key}"), name, key])).unwrap();
            }
        }
        let db = Storage::open(&path).expect("reopen");
        let count = |table: &str, name: &str| db.with_conn(|c| c.query_row(&format!("SELECT COUNT(*) FROM {table} WHERE name = ?1"), params![name], |r| r.get::<_, i64>(0))).unwrap();
        let left = if REMOVE_PLACEHOLDER_ROWS_ON_OPEN { 0 } else { 1 };
        for name in ["Player", "DesktopUser_1234", "desktopuser_5678"] {
            assert_eq!(count("registered_names", name), left, "a registration under {name} survives opening the database");
            assert_eq!(count("profiles", name), left, "the shared profile under {name} survives");
            assert_eq!(count("link_codes", name), left, "a link code under {name} survives");
            assert_eq!(count("user_status", name), left, "a status under {name} survives");
        }
        for name in ["Ann", "Player2", "DesktopUser_x"] {
            assert_eq!((count("registered_names", name), count("profiles", name), count("link_codes", name), count("user_status", name)), (1, 1, 1, 1), "{name} keeps everything");
        }
        for name in ["desktopuser_1234", "DESKTOPUSER_9", "DesktopUser_0042"] {
            assert!(crate::relay::handlers::live_conns::is_placeholder_name(name), "{name} is a placeholder, whatever its case");
        }
        assert!(!crate::relay::handlers::live_conns::is_placeholder_name("desktopuser_"), "no digits: a real name");
    }

    /// BUG-046's rule for the links kept for friends (2026-11-29): a database from before
    /// `socials_for_friends` (its profiles table as v0.1575 left it, with a row holding links in
    /// the old shape) opens and gains the column; the row reads as no links kept for friends and
    /// as no public links (the old shape is no link set), so its live time is none; a save then
    /// keeps both sets, and a later save that does not send the friends' set keeps it.
    ///
    /// Seen red 2026-11-29 with the `socials_for_friends` ALTER taken out of `Storage::open`: "a
    /// database from before socials_for_friends cannot read it: no such column: socials_for_friends".
    #[test]
    fn an_older_database_gains_the_links_kept_for_friends() {
        let path = humanity_core::test_temp::db("socials_for_friends_mig");
        {
            let conn = rusqlite::Connection::open(&*path).expect("raw open");
            conn.execute_batch(
                "CREATE TABLE profiles (
                    name    TEXT PRIMARY KEY COLLATE NOCASE,
                    bio     TEXT NOT NULL DEFAULT '',
                    socials TEXT NOT NULL DEFAULT '{}',
                    avatar_url TEXT NOT NULL DEFAULT '',
                    banner_url  TEXT NOT NULL DEFAULT '',
                    pronouns    TEXT NOT NULL DEFAULT '',
                    location    TEXT NOT NULL DEFAULT '',
                    website     TEXT NOT NULL DEFAULT '',
                    privacy     TEXT NOT NULL DEFAULT '{}',
                    accepts_files TEXT NOT NULL DEFAULT 'friends'
                );
                INSERT INTO profiles (name, bio, socials) VALUES ('Ann', 'from before', '{\"github\":\"ann\",\"live\":5}');",
            )
            .expect("seed the old profiles table");
        }

        let db = Storage::open(&path).expect("a database from before socials_for_friends opens");
        let kept = db
            .socials_for_friends_of("Ann")
            .unwrap_or_else(|e| panic!("a database from before socials_for_friends cannot read it: {e}"));
        assert_eq!(kept, "{}", "the row it held keeps nothing for friends");
        assert!(db.live_times().unwrap().is_empty(), "the old shape is no link set, so no live time");
        assert_eq!(db.get_profile("Ann").unwrap().map(|p| p.0).as_deref(), Some("from before"), "and keeps what it had");

        let public = r#"{"links":[{"url":"https://www.twitch.tv/ann","stream":true}],"live":1764400000000}"#;
        let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
        db.save_profile_extended("Ann", "now", public, "", "", "", "", "", "{}", None, Some(friends)).unwrap();
        assert_eq!(db.socials_for_friends_of("Ann").unwrap(), friends);
        assert_eq!(db.live_times().unwrap().get("ann"), Some(&1_764_400_000_000), "the public live time, by name in lower case");
        db.save_profile_extended("Ann", "again", public, "", "", "", "", "", "{}", None, None).unwrap();
        assert_eq!(db.socials_for_friends_of("Ann").unwrap(), friends, "not sent: kept");
        assert!(db.save_profile_extended("Ann", "bad", public, "", "", "", "", "", "{}", None, Some(r#"{"github":"ann"}"#)).is_err(), "a set the rule refuses is not saved");
        assert_eq!(db.socials_for_friends_of("Ann").unwrap(), friends, "and changes nothing");
    }

    /// The storage itself refuses a word that is not one of the three, and changes nothing (the
    /// relay's handler refuses it first, with a notice; this is the floor under it). A save that
    /// does not send the field keeps the stored word, and a person new to the table gets the
    /// default; someone with no row at all reads as the default.
    ///
    /// Seen red 2026-10-11 with the word check taken out of `save_profile_extended`: "a word
    /// that is not one of the three is refused: \"everyone\"" (the save stored it).
    #[test]
    fn only_the_three_words_are_stored_and_not_sending_one_keeps_it() {
        let db = Storage::open_temp("accepts_files_words");
        assert_eq!(db.accepts_files_of("Bo"), "friends", "no row reads as the default");
        assert_eq!(db.save_profile_extended("Bo", "b", "{}", "", "", "", "", "", "{}", None, None).unwrap(), "friends", "a new row takes the default");
        for word in ["nobody", "anyone", "friends"] {
            assert_eq!(db.save_profile_extended("Bo", "b", "{}", "", "", "", "", "", "{}", Some(word), None).unwrap(), word);
            assert_eq!(db.accepts_files_of("Bo"), word);
        }
        db.save_profile_extended("Bo", "b", "{}", "", "", "", "", "", "{}", Some("nobody"), None).unwrap();
        for bad in ["everyone", "Friends", " anyone", ""] {
            assert!(
                db.save_profile_extended("Bo", "changed", "{}", "", "", "", "", "", "{}", Some(bad), None).is_err(),
                "a word that is not one of the three is refused: {bad:?}"
            );
        }
        assert_eq!(db.accepts_files_of("Bo"), "nobody", "and nothing changed");
        assert_eq!(db.get_profile("Bo").unwrap().map(|p| p.0).as_deref(), Some("b"));
        assert_eq!(db.save_profile_extended("Bo", "c", "{}", "", "", "", "", "", "{}", None, None).unwrap(), "nobody", "not sent keeps it");
    }

    /// The person's export lists who they accept files from (in their profile row), and their
    /// erase takes it with the row: afterwards their name reads as the default and nothing of the
    /// row is left. Another person's word stays.
    ///
    /// Seen red 2026-10-11 with the export's profile grab narrowed to `SELECT name, bio, socials`:
    /// "the export lists who they accept files from: null"; and with the profiles DELETE in
    /// `delete_account` made to match no row: "the erase clears it: Some(\"nobody\")".
    #[test]
    fn the_export_lists_accepts_files_and_the_erase_clears_it() {
        let db = Storage::open_temp("accepts_files_account");
        db.register_name("Cy", "c1c1").unwrap();
        db.register_name("Di", "d1d1").unwrap();
        db.save_profile_extended("Cy", "hi", "{}", "", "", "", "", "", "{}", Some("nobody"), None).unwrap();
        db.save_profile_extended("Di", "hey", "{}", "", "", "", "", "", "{}", Some("anyone"), None).unwrap();

        let export = db.export_account("c1c1", "Cy");
        let profile = export["profile"].as_array().cloned().unwrap_or_default();
        assert_eq!(profile.len(), 1, "the export has their profile row: {export}");
        assert_eq!(profile[0]["accepts_files"], "nobody", "the export lists who they accept files from: {}", profile[0]["accepts_files"]);

        let receipt = db.delete_account("c1c1", "Cy");
        assert!(!receipt.iter().any(|(l, _)| l.ends_with("_FAILED")), "{receipt:?}");
        assert_eq!(column(&db, "Cy").unwrap(), None, "the erase clears it: {:?}", column(&db, "Cy").unwrap());
        assert_eq!(db.accepts_files_of("Cy"), "friends", "their name reads as the default afterwards");
        assert_eq!(db.accepts_files_of("Di"), "anyone", "another person's word stays");
    }
}
