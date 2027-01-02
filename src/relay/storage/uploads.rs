//! Server storage for uploaded files (`user_uploads`): each upload on its shelf (chat media,
//! Shared Files, Media), the per-person cap that prunes old chat media, and the shared files.
//! Shared files and Media uploads are outside that cap; the caller deletes pruned files from disk.
use super::Storage;
use rusqlite::params;

/// One row of the public shared-file library (v0.675).
#[derive(Debug, Clone, serde::Serialize)]
pub struct SharedUpload {
    /// Stored filename under data/uploads/ (timestamp-mangled; the URL part).
    pub filename: String,
    /// The uploader's original filename (what humans should see).
    pub original_name: String,
    pub size_bytes: i64,
    pub uploaded_at: i64,
    pub uploader_key: String,
    /// Display name resolved from server_members ('' if unknown).
    pub uploader_name: String,
}

/// The stored names of the uploads a person's own profile here shows: its picture and its banner, under each name their
/// key holds.
fn names_in_profile(conn: &rusqlite::Connection, public_key: &str) -> Result<Vec<String>, rusqlite::Error> {
    let mut stmt = conn.prepare(
        "SELECT p.avatar_url || ' ' || p.banner_url FROM profiles p JOIN registered_names r ON r.name = p.name COLLATE NOCASE WHERE r.public_key = ?1",
    )?;
    let links = stmt.query_map(params![public_key], |row| row.get::<_, String>(0))?.filter_map(|r| r.ok());
    Ok(links.flat_map(|l| upload_names_in(&l)).collect())
}

/// The stored names of the uploads a message's text links (`/uploads/<name>`, alone or inside a
/// full address), in order, each once. A name is what a stored name can hold (letters, digits,
/// `_`, `-`, `.`), a sentence's last dot taken off; anything else ends it. The message-delete road
/// (2026-11-06, [`Storage::forget_chat_files_of_deleted_message`]) reads them.
pub fn upload_names_in(text: &str) -> Vec<String> {
    const LINK: &str = "/uploads/";
    let mut names: Vec<String> = Vec::new();
    let mut rest = text;
    while let Some(at) = rest.find(LINK) {
        rest = &rest[at + LINK.len()..];
        let len = rest.find(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-' || c == '.')).unwrap_or(rest.len());
        let name = rest[..len].trim_end_matches('.');
        if !name.is_empty() && !name.starts_with('.') && super::files::bare_name(name) && !names.iter().any(|n| n == name) {
            names.push(name.to_string());
        }
        rest = &rest[len..];
    }
    names
}

impl Storage {
    // ── Upload tracking (per-user media FIFO + the shared-file library) ──

    /// Record a new upload for `public_key` and FIFO-prune so at most
    /// `max_per_user` NON-shared uploads are retained (oldest deleted).
    /// Returns the filenames of pruned uploads so the caller can delete them
    /// from disk. `max_per_user` comes from server_settings.max_uploads_per_user
    /// (was a hardcoded 4 before v0.237). Clamped to >= 1 defensively.
    ///
    /// `shared` (v0.675): shared files enter the public library (GET
    /// /api/uploads) and are EXEMPT from this FIFO -- a shared .blend must not
    /// vanish because its uploader posted four chat photos. The server-wide
    /// disk cap (checked at upload time) still bounds total storage. It is the
    /// shelf: false/0 chat media (this FIFO), true/1 the Shared Files library,
    /// 2 a Media upload (`storage::files::MEDIA_SHELF`, 2026-10-11: out of this
    /// FIFO and out of the Shared Files list, held to the Media budget instead).
    /// Bind `poster`'s stored file `filename` to the chat `room` it was just posted in
    /// (BUG-282, relay/upload_rooms.rs): a file not yet bound takes the room, and a room that reads
    /// at Anyone (`public`) takes it whatever it had. Only the poster's own file is bound, so
    /// linking someone else's address binds nothing.
    pub fn bind_upload_room(&self, poster: &str, filename: &str, room: &str, public: bool) -> Result<(), rusqlite::Error> {
        self.with_conn(|conn| {
            conn.execute(
                "UPDATE user_uploads SET room = ?3 WHERE filename = ?2 AND public_key = ?1 AND (room = '' OR ?4)",
                params![poster, filename, room, public],
            )?;
            Ok(())
        })
    }

    /// The chat room a stored file is bound to, if it is bound to one.
    pub fn upload_room(&self, filename: &str) -> Option<String> {
        self.with_read_conn(|conn| {
            conn.query_row("SELECT room FROM user_uploads WHERE filename = ?1 AND room <> '' LIMIT 1", params![filename], |r| r.get::<_, String>(0))
        })
        .ok()
    }

    /// The key of the member whose fingerprint (`did_fp`, hex of BLAKE3(key)[..16]) is `fp`.
    pub fn member_key_by_fingerprint(&self, fp: &str) -> Option<String> {
        self.with_read_conn(|conn| {
            conn.query_row("SELECT public_key FROM server_members WHERE did_fp = ?1 LIMIT 1", params![fp], |r| r.get::<_, String>(0))
        })
        .ok()
    }

    pub fn record_upload(
        &self,
        public_key: &str,
        filename: &str,
        max_per_user: i64,
        shared: impl Into<i64>,
        original_name: &str,
        size_bytes: i64,
    ) -> Result<Vec<String>, rusqlite::Error> {
        self.record_upload_with_poster(public_key, filename, max_per_user, shared, original_name, size_bytes, 0)
    }

    /// [`Self::record_upload`] for a video stored with its poster picture beside it
    /// (`poster_bytes`, its size; 0 for none), in the same row (2026-11-06, docs/design/
    /// media-player.md, "Rung 2: the poster picture"). The keep-N FIFO counts the video once; a
    /// pruned video's poster picture goes with its file (files.rs `delete_pruned`).
    #[allow(clippy::too_many_arguments)]
    pub fn record_upload_with_poster(
        &self,
        public_key: &str,
        filename: &str,
        max_per_user: i64,
        shared: impl Into<i64>,
        original_name: &str,
        size_bytes: i64,
        poster_bytes: i64,
    ) -> Result<Vec<String>, rusqlite::Error> {
        let max_per_user = max_per_user.max(1);
        let shared: i64 = shared.into();
        self.with_conn(|conn| {
            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap_or_default()
                .as_millis() as i64;

            // Insert the new upload record.
            conn.execute(
                "INSERT INTO user_uploads (public_key, filename, uploaded_at, shared, original_name, size_bytes, poster_bytes)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![public_key, filename, now, shared, original_name, size_bytes, poster_bytes.max(0)],
            )?;

            // This key's NON-shared uploads, newest first (the media-FIFO population). Files from private
            // conversations (`.enc`, storage/private_files.rs) are not in it (B5, 2026-10-11): they
            // would push out the person's own room posts, and the room posts would delete the
            // files their DMs point at. Their lifetime and the role's held limit bound them.
            // Nor is the picture or the banner of their own profile, for as long as it stands there
            // (2027-01-02): a few photos in the chat must never take somebody's picture away.
            let in_profile = names_in_profile(conn, public_key)?;
            let mut stmt = conn.prepare(
                "SELECT id, filename FROM user_uploads
                 WHERE public_key = ?1 AND shared = 0 AND LOWER(filename) NOT LIKE '%.enc' ORDER BY id DESC",
            )?;
            let rows: Vec<(i64, String)> = stmt.query_map(params![public_key], |row| Ok((row.get(0)?, row.get(1)?)))?.filter_map(|r| r.ok()).collect();
            let mut to_delete = Vec::new();
            for (id, fname) in rows.into_iter().filter(|(_, f)| !in_profile.contains(f)).skip(max_per_user as usize) {
                conn.execute("DELETE FROM user_uploads WHERE id = ?1", params![id])?;
                to_delete.push(fname);
            }
            to_delete.reverse(); // the oldest first
            Ok(to_delete)
        })
    }

    /// The size of the poster picture kept beside the upload `filename` (0: none, or no such row).
    pub fn poster_bytes_of(&self, filename: &str) -> i64 {
        self.with_read_conn(|conn| {
            conn.query_row("SELECT COALESCE(MAX(poster_bytes), 0) FROM user_uploads WHERE filename = ?1", params![filename], |r| r.get(0))
        })
        .unwrap_or(0)
    }

    /// A message by `author` that linked the chat files `names` was deleted (2026-11-06): forget
    /// each of them that is `author`'s own chat file (the chat shelf, 0; never a Shared File, a
    /// Media upload or a private conversation's `.enc`) and that no remaining message links, and
    /// answer their names, for the caller to delete them (and their poster pictures) from disk.
    /// Before this a deleted message's video stayed at its address until the keep-N limit pushed
    /// it out. Called after the message's row is gone, so its own link no longer counts.
    pub fn forget_chat_files_of_deleted_message(&self, author: &str, names: &[String]) -> Result<Vec<String>, rusqlite::Error> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        self.with_conn(|conn| {
            let mut gone = Vec::new();
            for name in names {
                if !super::files::bare_name(name) || name.to_ascii_lowercase().ends_with(".enc") || gone.contains(name) {
                    continue;
                }
                let link = format!("/uploads/{name}");
                let n = conn.execute(
                    "DELETE FROM user_uploads
                     WHERE filename = ?1 AND public_key = ?2 AND shared = 0
                       AND NOT EXISTS (SELECT 1 FROM messages WHERE instr(content, ?3) > 0)",
                    params![name, author, link],
                )?;
                if n > 0 {
                    gone.push(name.clone());
                }
            }
            Ok(gone)
        })
    }

    /// The message by `author` whose words were `content` was deleted: delete the chat files only it
    /// linked ([`Self::forget_chat_files_of_deleted_message`]), rows and files, each video's poster
    /// picture with its file (`Folders::delete`). How many files went. A failure is logged, never
    /// fatal: the message is gone either way.
    pub fn delete_files_of_deleted_message_in(&self, author: &str, content: &str, folders: super::files::Folders) -> usize {
        let names = upload_names_in(content);
        match self.forget_chat_files_of_deleted_message(author, &names) {
            Ok(gone) => {
                for name in &gone {
                    folders.delete(name);
                }
                if !gone.is_empty() {
                    tracing::info!("Message deleted: removed {} chat file(s) only it linked", gone.len());
                }
                gone.len()
            }
            Err(e) => {
                tracing::error!("Message deleted, but its chat files could not be looked up: {e}");
                0
            }
        }
    }

    /// Many messages left at once (the retention sweep, an admin's channel clear; BUG-256,
    /// 2026-11-06): `departed` is each one's (author, words), read before the delete. Forget each
    /// file they linked that is its author's own chat file (shelf 0, never an `.enc`) and that no
    /// remaining message links, and answer the names, for the caller to delete them from disk.
    /// Called after the messages' rows are gone. Batch-shaped for a sweep of thousands: the
    /// candidates are gathered first, the remaining messages that link any upload are read in ONE
    /// pass (not one search per file), and each candidate costs one keyed delete.
    pub fn forget_chat_files_of_deleted_messages(&self, departed: &[(String, String)]) -> Result<Vec<String>, rusqlite::Error> {
        // name -> the authors whose departed messages linked it.
        let mut candidates: std::collections::BTreeMap<String, Vec<String>> = std::collections::BTreeMap::new();
        for (author, words) in departed {
            for name in upload_names_in(words) {
                if !super::files::bare_name(&name) || name.to_ascii_lowercase().ends_with(".enc") {
                    continue;
                }
                let authors = candidates.entry(name).or_default();
                if !authors.contains(author) {
                    authors.push(author.clone());
                }
            }
        }
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        self.with_conn(|conn| {
            // One pass over the remaining messages that link any upload at all.
            {
                let mut stmt = conn.prepare("SELECT content FROM messages WHERE instr(content, '/uploads/') > 0")?;
                let mut rows = stmt.query([])?;
                while let Some(row) = rows.next()? {
                    let words: String = row.get(0)?;
                    // A link to `name`, or to anything whose name starts with it, keeps it: the
                    // same rule as the one-message delete's `instr(content, '/uploads/<name>')`.
                    for linked in upload_names_in(&words) {
                        candidates.retain(|name, _| !linked.starts_with(name.as_str()));
                    }
                    if candidates.is_empty() {
                        break;
                    }
                }
            }
            let mut gone = Vec::new();
            for (name, authors) in &candidates {
                for author in authors {
                    let n = conn.execute(
                        "DELETE FROM user_uploads WHERE filename = ?1 AND public_key = ?2 AND shared = 0",
                        params![name, author],
                    )?;
                    if n > 0 && !gone.contains(name) {
                        gone.push(name.clone());
                    }
                }
            }
            Ok(gone)
        })
    }

    /// Many messages left at once: delete the chat files only they linked
    /// ([`Self::forget_chat_files_of_deleted_messages`]), rows and files, each video's poster
    /// picture with its file. How many files went. A failure is logged, never fatal: the messages
    /// are gone either way.
    pub fn delete_files_of_deleted_messages_in(&self, departed: &[(String, String)], folders: super::files::Folders) -> usize {
        match self.forget_chat_files_of_deleted_messages(departed) {
            Ok(gone) => {
                for name in &gone {
                    folders.delete(name);
                }
                if !gone.is_empty() {
                    tracing::info!("Messages removed: deleted {} chat file(s) only they linked", gone.len());
                }
                gone.len()
            }
            Err(e) => {
                tracing::error!("Messages removed, but their chat files could not be looked up: {e}");
                0
            }
        }
    }

    /// Get the number of uploads for a user (all kinds).
    pub fn get_upload_count(&self, public_key: &str) -> Result<i64, rusqlite::Error> {
        self.with_conn(|conn| {
            conn.query_row(
                "SELECT COUNT(*) FROM user_uploads WHERE public_key = ?1",
                params![public_key],
                |row| row.get(0),
            )
        })
    }

    /// The public shared-file library (v0.675): newest first, optional
    /// case-insensitive name filter, uploader display name resolved from
    /// server_members where known. Only `shared = 1` rows are visible --
    /// ordinary chat media stays unlisted (reachable only by whoever was given
    /// its URL, exactly as before this feature).
    /// Remove a shared upload by its stored `filename`. Allowed when the
    /// requester OWNS the upload, or `is_admin` is true (the server owner
    /// curating the public library -- the operator's stated need to add AND
    /// remove files people can download). Returns:
    ///   Ok(Some(filename)) -> row deleted; caller unlinks the disk file.
    ///   Ok(None)           -> no such shared upload, or not the owner and
    ///                         not admin (caller returns 404/403 accordingly
    ///                         via `shared_upload_owner`).
    /// v0.709.
    pub fn delete_shared_upload(
        &self,
        filename: &str,
        requester_key: &str,
        is_admin: bool,
    ) -> Result<Option<String>, rusqlite::Error> {
        self.with_conn(|conn| {
            let owner: Option<String> = conn
                .query_row(
                    "SELECT public_key FROM user_uploads WHERE filename = ?1 AND shared = 1",
                    params![filename],
                    |row| row.get(0),
                )
                .ok();
            let owner = match owner {
                Some(o) => o,
                None => return Ok(None), // not a known shared upload
            };
            if !is_admin && owner != requester_key {
                return Ok(None); // not authorized to remove someone else's file
            }
            conn.execute(
                "DELETE FROM user_uploads WHERE filename = ?1",
                params![filename],
            )?;
            // A shared file published on the Media page leaves it too, picks and all: the file
            // is gone, so the item would point at nothing (2026-10-11, storage/files.rs).
            conn.execute(
                "DELETE FROM media_picks WHERE item_id IN (SELECT id FROM media_items WHERE upload_filename = ?1)",
                params![filename],
            )?;
            conn.execute("DELETE FROM media_items WHERE upload_filename = ?1", params![filename])?;
            Ok(Some(filename.to_string()))
        })
    }

    pub fn list_shared_uploads(
        &self,
        limit: i64,
        search: Option<&str>,
    ) -> Result<Vec<SharedUpload>, rusqlite::Error> {
        let limit = limit.clamp(1, 500);
        self.with_conn(|conn| {
            let like = search
                .filter(|s| !s.trim().is_empty())
                .map(|s| format!("%{}%", s.trim().to_lowercase()))
                .unwrap_or_else(|| "%".to_string());
            let mut stmt = conn.prepare(
                "SELECT u.filename, u.original_name, u.size_bytes, u.uploaded_at,
                        u.public_key, COALESCE(m.name, '')
                 FROM user_uploads u
                 LEFT JOIN server_members m ON m.public_key = u.public_key
                 WHERE u.shared = 1
                   AND (LOWER(u.original_name) LIKE ?1 OR LOWER(u.filename) LIKE ?1)
                 ORDER BY u.id DESC LIMIT ?2",
            )?;
            let rows = stmt
                .query_map(params![like, limit], |row| {
                    Ok(SharedUpload {
                        filename: row.get(0)?,
                        original_name: row.get(1)?,
                        size_bytes: row.get(2)?,
                        uploaded_at: row.get(3)?,
                        uploader_key: row.get(4)?,
                        uploader_name: row.get(5)?,
                    })
                })?
                .filter_map(|r| r.ok())
                .collect();
            Ok(rows)
        })
    }
}

#[cfg(test)]
mod shared_library_tests {
    use super::super::Storage;

    fn make_test_storage() -> Storage {
        Storage::open_temp("uploads_test")
    }

    /// Shared files are exempt from the per-user media FIFO: posting many chat
    /// photos must never prune a shared .blend (the review-grade failure this
    /// design exists to prevent).
    #[test]
    fn shared_files_survive_the_media_fifo() {
        let db = make_test_storage();
        db.record_upload("alice", "1_case.blend", 2, true, "phone_case.blend", 1000)
            .expect("shared upload records");
        // Five non-shared images against a keep-2 FIFO: three prunes expected,
        // never the shared file.
        let mut pruned_all = Vec::new();
        for i in 0..5 {
            let f = format!("{}_photo.png", i + 2);
            let pruned = db.record_upload("alice", &f, 2, false, "photo.png", 10).expect("records");
            pruned_all.extend(pruned);
        }
        assert_eq!(pruned_all.len(), 3, "keep-2 FIFO pruned the excess images");
        assert!(
            !pruned_all.iter().any(|f| f.contains("blend")),
            "the shared file must NEVER be FIFO-pruned: {pruned_all:?}"
        );
        let listed = db.list_shared_uploads(50, None).expect("list");
        assert_eq!(listed.len(), 1);
        assert_eq!(listed[0].original_name, "phone_case.blend");
    }

    /// Your picture and banner stay for as long as your profile shows them, however many photos you post; the one you
    /// put in their place lets them go, and nobody else's profile keeps a file of yours.
    #[test]
    fn the_picture_in_your_profile_survives_the_media_fifo() {
        let db = make_test_storage();
        for (name, key) in [("Ann", "ann_key"), ("Bea", "bea_key")] {
            db.register_name(name, key).unwrap();
        }
        let shows = |name: &str, avatar: &str, banner: &str| {
            db.with_conn(|c| c.execute("INSERT OR REPLACE INTO profiles (name, avatar_url, banner_url) VALUES (?1, ?2, ?3)", params![name, avatar, banner])).unwrap();
        };
        let post = |from: i32, n: i32| -> Vec<String> {
            (from..from + n).flat_map(|i| db.record_upload("ann_key", &format!("{i}_photo.png"), 2, false, "photo.png", 10).unwrap()).collect()
        };
        for f in ["face.jpg", "wide.jpg", "bea_likes.jpg"] {
            db.record_upload("ann_key", f, 9, false, f, 10).unwrap();
        }
        shows("ann", "https://here.example/uploads/face.jpg", "https://here.example/uploads/wide.jpg");
        shows("Bea", "https://here.example/uploads/bea_likes.jpg", "");
        assert_eq!(post(1, 4), ["bea_likes.jpg", "1_photo.png", "2_photo.png"], "the photos go, the oldest first, and never your own picture or banner");
        shows("ann", "https://elsewhere.example/new.jpg", "https://here.example/uploads/wide.jpg");
        assert_eq!(post(5, 1), ["face.jpg", "3_photo.png"], "the picture you replaced goes with the next upload");
    }

    /// Only shared=1 rows are listed (chat media stays unlisted), and the
    /// search filter matches the ORIGINAL name case-insensitively.
    #[test]
    fn library_lists_only_shared_and_search_filters() {
        let db = make_test_storage();
        db.record_upload("bob", "1_bushing.stl", 4, true, "Car_Bushing_v2.stl", 500).unwrap();
        db.record_upload("bob", "2_secret.png", 4, false, "secret.png", 10).unwrap();
        db.record_upload("bob", "3_case.blend", 4, true, "phone_case.blend", 900).unwrap();

        let all = db.list_shared_uploads(50, None).unwrap();
        assert_eq!(all.len(), 2, "unshared chat media must not be listed");
        assert!(all.iter().all(|u| u.original_name != "secret.png"));

        let hits = db.list_shared_uploads(50, Some("bushing")).unwrap();
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].original_name, "Car_Bushing_v2.stl");
        assert_eq!(hits[0].uploader_key, "bob");
    }

    /// Startup must survive a LIVE (pre-v0.675) database where user_uploads
    /// already exists without the shared/original_name/size_bytes columns.
    /// This is exactly what killed the v0.675.0 deploy: the (shared, id) index
    /// sat in the main schema batch, which runs BEFORE the ALTER block adds the
    /// column on an existing DB, so the whole batch aborted and the relay died
    /// with exit status 3. Fresh-DB tests (all the ones above) cannot see this.
    #[test]
    fn opens_a_pre_v0675_database_and_migrates_it() {
        let path = humanity_core::test_temp::db("uploads_mig");

        // Build the OLD table shape + a pre-existing row, like the live DB.
        {
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute_batch(
                "CREATE TABLE user_uploads (
                    id          INTEGER PRIMARY KEY AUTOINCREMENT,
                    public_key  TEXT NOT NULL,
                    filename    TEXT NOT NULL,
                    uploaded_at INTEGER NOT NULL
                );
                INSERT INTO user_uploads (public_key, filename, uploaded_at)
                    VALUES ('carol', 'old_photo.png', 1);",
            )
            .expect("seed old-shape table");
        }

        // The line that crashed in production:
        let db = Storage::open(&path).expect("startup must survive a pre-v0.675 DB");

        // Old row is intact, defaulted unshared, and the new paths work on it.
        assert_eq!(db.get_upload_count("carol").unwrap(), 1);
        assert!(db.list_shared_uploads(50, None).unwrap().is_empty());
        db.record_upload("carol", "1_case.blend", 4, true, "case.blend", 42).unwrap();
        assert_eq!(db.list_shared_uploads(50, None).unwrap().len(), 1);
    }

    /// Removing a shared file: the owner can remove their own; a non-owner
    /// cannot; an admin can remove anyone's; a missing file yields None.
    #[test]
    fn delete_shared_upload_owner_and_admin_rules() {
        let db = make_test_storage();
        db.record_upload("alice", "1_a.blend", 2, true, "a.blend", 10).unwrap();
        db.record_upload("bob", "2_b.stl", 2, true, "b.stl", 10).unwrap();
        assert_eq!(db.list_shared_uploads(50, None).unwrap().len(), 2);

        // A non-owner, non-admin cannot remove alice's file.
        assert_eq!(db.delete_shared_upload("1_a.blend", "mallory", false).unwrap(), None);
        assert_eq!(db.list_shared_uploads(50, None).unwrap().len(), 2);

        // The owner removes their own.
        assert_eq!(
            db.delete_shared_upload("1_a.blend", "alice", false).unwrap(),
            Some("1_a.blend".to_string())
        );
        assert_eq!(db.list_shared_uploads(50, None).unwrap().len(), 1);

        // An admin removes bob's file even though not the owner.
        assert_eq!(
            db.delete_shared_upload("2_b.stl", "operator", true).unwrap(),
            Some("2_b.stl".to_string())
        );
        assert!(db.list_shared_uploads(50, None).unwrap().is_empty());

        // A file that does not exist yields None (caller -> 403/404).
        assert_eq!(db.delete_shared_upload("3_ghost.obj", "operator", true).unwrap(), None);
    }

    /// STARTUP SURVIVES A DATABASE FROM BEFORE POSTER PICTURES (2026-11-06, BUG-046's rule): a
    /// live `user_uploads` without `poster_bytes` opens, its old row reads as having no picture,
    /// and a video with one is recorded with its size.
    ///
    /// Seen red 2026-11-06 with the ALTER line for `poster_bytes` taken out of `Storage::open`:
    /// "startup must survive a DB from before poster pictures" held (the CREATE is a no-op there),
    /// and `record_upload_with_poster` failed: "table user_uploads has no column named
    /// poster_bytes".
    #[test]
    fn opens_a_database_from_before_poster_pictures_and_migrates_it() {
        let path = humanity_core::test_temp::db("uploads_poster_mig");
        {
            let conn = rusqlite::Connection::open(&path).expect("raw open");
            conn.execute_batch(
                "CREATE TABLE user_uploads (
                    id            INTEGER PRIMARY KEY AUTOINCREMENT,
                    public_key    TEXT NOT NULL,
                    filename      TEXT NOT NULL,
                    uploaded_at   INTEGER NOT NULL,
                    shared        INTEGER NOT NULL DEFAULT 0,
                    original_name TEXT NOT NULL DEFAULT '',
                    size_bytes    INTEGER NOT NULL DEFAULT 0
                );
                INSERT INTO user_uploads (public_key, filename, uploaded_at, shared, original_name, size_bytes)
                    VALUES ('carol', '1_old_clip.mp4', 1, 0, 'old_clip.mp4', 4096);",
            )
            .expect("seed the shape before poster pictures");
        }
        let db = Storage::open(&path).expect("startup must survive a DB from before poster pictures");
        assert_eq!(db.poster_bytes_of("1_old_clip.mp4"), 0, "an old video has no poster picture");
        db.record_upload_with_poster("carol", "2_new_clip.mp4", 4, 0, "new_clip.mp4", 4096, 31_000).unwrap();
        assert_eq!(db.poster_bytes_of("2_new_clip.mp4"), 31_000, "a new one is recorded with its picture's size");
    }

    /// THE UPLOADS A MESSAGE LINKS, as its delete reads them: a bare address, a full one, one at the
    /// end of a sentence, one inside markdown, each once; never a hidden name or a folder escape.
    ///
    /// Seen red 2026-11-06 with the sentence's last dot kept: "left: [\"1_clip.mp4.\", \"2_b-c.webm\",
    /// \"3_pic.png\", \"1_clip.mp4\"]" (the first read with its dot, so the same file twice).
    #[test]
    fn the_uploads_a_message_links_are_read_from_its_words() {
        let text = "see /uploads/1_clip.mp4. and https://hum.example/uploads/2_b-c.webm ![x](/uploads/3_pic.png) \
                    again /uploads/1_clip.mp4 and /uploads/.incoming-x and /uploads/../etc and /uploads/";
        assert_eq!(super::upload_names_in(text), vec!["1_clip.mp4", "2_b-c.webm", "3_pic.png"]);
        assert!(super::upload_names_in("no files here").is_empty());
    }
}
