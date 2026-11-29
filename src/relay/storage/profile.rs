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

/// Remove the profile kept under `name` once no key is registered to it any more (2026-11-29, the
/// critic's review): every path that releases a name (an admin's /name-release, /gc's inactive
/// names, a kick, a revoked last device) calls this, so the next person to take the name never
/// receives the last owner's profile, its location, privacy map and links kept for friends included.
/// Account erase removes it too (storage/account.rs). A name still registered to a key keeps it.
pub(crate) fn drop_unowned_profile(conn: &rusqlite::Connection, name: &str) -> Result<usize, rusqlite::Error> {
    conn.execute(
        "DELETE FROM profiles WHERE name = ?1 COLLATE NOCASE
         AND NOT EXISTS (SELECT 1 FROM registered_names WHERE name = ?1 COLLATE NOCASE)",
        params![name],
    )
}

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
        if accepts_files.is_some_and(|w| accepts_files_word(w).is_none()) {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        // Text a person writes is limited in characters (bytes until 2026-10-11, which refused
        // Greek, Hindi or Japanese, or emoji, well under the limit); links and maps stay in bytes.
        if bio.chars().count() > 280 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        // Both link sets in their one shape (humanity_protocol::profile_links, 2026-11-29: until then
        // any JSON of at most 1,024 bytes). Not sent, the friends set keeps what is stored.
        if profile_links::refusal(socials).is_some() || socials_for_friends.is_some_and(|t| profile_links::refusal(t).is_some()) {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        if avatar_url.len() > 512 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        if banner_url.len() > 512 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        if pronouns.chars().count() > 64 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        if location.chars().count() > 128 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        if website.len() > 256 { return Err(rusqlite::Error::QueryReturnedNoRows); }
        if privacy.len() > 512 || serde_json::from_str::<serde_json::Value>(privacy).is_err() {
            return Err(rusqlite::Error::QueryReturnedNoRows);
        }
        self.with_conn(|conn| {
            // ?10 or ?12 NULL (not sent): a new row takes the default, an existing row keeps its
            // word or its friends' links (in the DO UPDATE, a bare column name is the row as it was).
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
            conn.query_row(
                "SELECT accepts_files FROM profiles WHERE name = ?1 COLLATE NOCASE",
                params![name],
                |row| row.get::<_, String>(0),
            )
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

    /// Each person's "I'm live" time from their PUBLIC link set (2026-11-29), by name in lower case,
    /// for the member list (`UserInfo::live`): only rows whose public set says live, read in one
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
    /// (`delete_registered_name`, `delete_registered_names_by_name`) and revoking the last device
    /// (`revoke_device`) each leave no profile under the name, so the next person to register it gets
    /// none of the last owner's location, privacy map or links kept for friends. A name still held
    /// by another key keeps its profile.
    ///
    /// Seen red 2026-11-29 with the `drop_unowned_profile` call taken out of `release_name`:
    /// "/name-release left the profile for the next owner" failed.
    #[test]
    fn every_path_that_releases_a_name_takes_its_profile_with_it() {
        let db = Storage::open_temp("release_takes_profile");
        let friends = r#"{"links":[{"url":"https://www.facebook.com/ann"}]}"#;
        let fill = |name: &str, key: &str| {
            db.register_name(name, key).unwrap();
            db.save_profile_extended(name, "mine", "{}", "", "", "", "Lisbon", "", r#"{"location":"private"}"#, None, Some(friends)).unwrap();
        };
        let gone = |name: &str, path: &str| {
            assert!(db.get_profile_extended(name).unwrap().is_none(), "{path} left the profile for the next owner");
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
        db.revoke_device("Ed", "ed_k").unwrap();
        gone("Ed", "revoking the last device");

        fill("Flo", "flo_laptop");
        db.register_name("Flo", "flo_phone").unwrap();
        db.delete_registered_name("flo_laptop").unwrap();
        assert!(db.get_profile_extended("Flo").unwrap().is_some(), "a name still held by her phone keeps its profile");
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
