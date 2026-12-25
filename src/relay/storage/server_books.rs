//! A server's books, as its owner published them (2026-12-22, docs/design/money-page.md): the newest
//! signed version, whole, and nothing else. The shape, the limits and the rule that a published line
//! stays are the shared ones, `humanity_protocol::server_books`; here is who may publish and what a new
//! version is checked against.
//!
//! THE ONE DOOR. A version comes in as a signed object, from the owner's app (`POST /api/v2/objects`) or
//! from a linked server, and both reach [`Storage::put_server_books`] through `put_signed_object`, which
//! has checked the signature by then. It is kept only when:
//! - its writer holds THIS server's owner role now. Not an admin, not a moderator, and not the owner of
//!   the server that passed it on: a linked server run by somebody else can send its books and they are
//!   refused here;
//! - it is newer than the version kept, and not dated ahead of this server's clock;
//! - every line of the kept version is still in it as it was, or marked with a date
//!   (`server_books::refusal_after`).
//! So two linked servers with one owner show the same books, written once, and a line that was public is
//! never quietly changed on either.
//!
//! WHERE. A table of its own, one row for each owner, never `signed_objects`: that store keeps every
//! object it is given, for good, and lists them to anyone. Served by `GET /api/server-books`
//! (src/relay/server_books.rs) while its writer is still the owner. A server that changes hands starts
//! with no books: the new owner writes their own.

use humanity_protocol::object::{object_from_json, object_to_json, Object};
use humanity_protocol::server_books::{day_of_ms, read, refusal_after, Books, Problem};
use rusqlite::{params, OptionalExtension, TransactionBehavior};

use super::Storage;

/// How far ahead of this server's clock a version may be dated (the owner's computer may run a little
/// fast), in milliseconds.
pub const CLOCK_AHEAD_MS: u64 = 10 * 60 * 1000;

/// What every refusal says first: the marker `post_object` answers by (api_v2_objects.rs).
pub const REFUSED: &str = "books refused";
/// What the refusal of anyone but the owner says after it, answered as 403.
pub const NOT_THE_OWNER: &str = "only this server's owner can publish its books";

/// Why a version was not kept.
#[derive(Debug)]
pub enum BooksRefusal {
    NotOwner,
    /// Dated ahead of this server's clock.
    Ahead,
    /// Not newer than the version kept.
    Older,
    /// A line that is not right, or a published line that is gone or changed.
    Problem(Problem),
    Db(rusqlite::Error),
}

impl From<rusqlite::Error> for BooksRefusal {
    fn from(e: rusqlite::Error) -> Self {
        Self::Db(e)
    }
}

impl std::fmt::Display for BooksRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotOwner => write!(f, "{REFUSED}: {NOT_THE_OWNER}"),
            Self::Ahead => write!(f, "{REFUSED}: they are dated ahead of this server's clock; check this computer's clock"),
            Self::Older => write!(f, "{REFUSED}: a newer version is already published here"),
            Self::Problem(p) => write!(f, "{REFUSED}: {p}"),
            Self::Db(e) => write!(f, "storage: {e}"),
        }
    }
}

/// The version kept for `author`: when it was published and the object, or None. A row this code cannot
/// read (it wrote every one, so only a damaged file has one) counts as none, with a log line.
fn kept(conn: &rusqlite::Connection, author: &str) -> Result<Option<(u64, Object)>, rusqlite::Error> {
    let row: Option<(i64, String)> = conn
        .query_row("SELECT published_at, object FROM server_books WHERE author_key = ?1", params![author], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()?;
    let Some((at, text)) = row else { return Ok(None) };
    match serde_json::from_str(&text).map_err(|e| e.to_string()).and_then(|v| object_from_json(&v)) {
        Ok(o) => Ok(Some((at.max(0) as u64, o))),
        Err(e) => {
            tracing::error!("server_books: the kept version does not read ({e})");
            Ok(None)
        }
    }
}

impl Storage {
    /// Keep a new version of this server's books: Ok(true) when it was, Ok(false) when it is the very
    /// version kept already (so it is not passed on again). `put_signed_object` calls it with the
    /// signature checked; nothing else may.
    pub(super) fn put_server_books(&self, object: &Object, now_ms: u64) -> Result<bool, BooksRefusal> {
        let author = hex::encode(&object.author_public_key);
        if !self.is_owner(&author) {
            return Err(BooksRefusal::NotOwner);
        }
        let (books, at) = read(object).map_err(BooksRefusal::Problem)?;
        if at > now_ms + CLOCK_AHEAD_MS {
            return Err(BooksRefusal::Ahead);
        }
        let text = object_to_json(object).to_string();
        self.with_conn_mut(|conn| {
            // One transaction from the read to the write: two versions arriving at once are taken in turn.
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            if let Some((was_at, was)) = kept(&tx, &author)? {
                if was.signature == object.signature && was.payload == object.payload {
                    return Ok(false);
                }
                if at <= was_at {
                    return Err(BooksRefusal::Older);
                }
                // The kept version was right on its own day, so it reads; if a later build's limits were
                // lower and it did not, there would be nothing to hold the new one to.
                let old: Books = read(&was).map(|(b, _)| b).unwrap_or_default();
                if let Some(p) = refusal_after(&old, day_of_ms(was_at), &books, day_of_ms(at)) {
                    return Err(BooksRefusal::Problem(p));
                }
            }
            tx.execute(
                "INSERT INTO server_books (author_key, published_at, object) VALUES (?1, ?2, ?3)
                 ON CONFLICT(author_key) DO UPDATE SET published_at = ?2, object = ?3",
                params![author, at as i64, text],
            )?;
            tx.commit()?;
            Ok(true)
        })
    }

    /// This server's books as its owner signed them, or None when the owner has published none. A
    /// version whose writer no longer holds the owner role is not served.
    pub fn server_books(&self) -> Result<Option<Object>, rusqlite::Error> {
        self.with_read_conn(|conn| {
            let author: Option<String> = conn
                .query_row(
                    "SELECT b.author_key FROM server_books b JOIN user_roles r ON r.public_key = b.author_key
                     WHERE r.role = 'owner' ORDER BY b.published_at DESC LIMIT 1",
                    [],
                    |r| r.get(0),
                )
                .optional()?;
            match author {
                Some(a) => Ok(kept(conn, &a)?.map(|(_, o)| o)),
                None => Ok(None),
            }
        })
    }
}

#[cfg(test)]
#[path = "server_books_tests.rs"]
mod tests;
