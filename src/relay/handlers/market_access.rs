//! Whose offers this server's market shows and takes: nobody's who is banned or muted here, for as
//! long as that lasts (operator, 2026-12-22; docs/design/market-directory.md, "Who is kept out").
//!
//! **Left out**: the shops and offers of the directory (signed objects), the ordinary listings and the
//! game's sell orders. The lists ask in their own SQL (storage/marketplace.rs [`KEPT_OUT`]), so whoever
//! is kept out takes no place on a page; a shop or an offer read by its id asks [`hides`]. Nothing is
//! deleted: lifting the ban or the mute brings all of it back.
//!
//! **Turned away**: what they send here from now on ([`refusal`], [`object_refusal`]), told why. They may
//! still take an offer down. What a linked server passes on is stored and passed on as before, only not
//! shown here: a ban is this server's, and the next server decides for itself.
//!
//! A vote, an account recovery and every other signed object are asked nothing.
//!
//! [`KEPT_OUT`]: crate::relay::storage::KEPT_OUT

use crate::relay::handlers::mute;
use crate::relay::storage::{MARKET_OBJECTS, SignedObjectRecord, Storage};
use humanity_protocol::object::Object;

/// What a banned person is told when they send the market something.
pub const BANNED: &str = "You are banned from this server, so its market leaves out what you offer and takes nothing new from you.";

/// What a muted person is told when they send the market something.
pub const MUTED: &str = "You are muted on this server, so its market leaves out what you offer and takes nothing new from you. Write to one of its admins or moderators to ask about it.";

/// Why the market takes nothing from `key`, in the words they are told; None when it does.
pub fn refusal(db: &Storage, key: &str) -> Option<&'static str> {
    if db.is_banned(key).unwrap_or(true) {
        return Some(BANNED);
    }
    mute::muted(db, key).then_some(MUTED)
}

/// Why `object`, sent straight to this server, is turned away; None for whatever is no shop or offer,
/// and for one that takes a shop or an offer down.
pub fn object_refusal(db: &Storage, object: &Object) -> Option<&'static str> {
    if !MARKET_OBJECTS.contains(&object.object_type.as_str()) || takes_down(object) {
        return None;
    }
    refusal(db, &hex::encode(&object.author_public_key))
}

/// Whether `rec` is a shop or an offer the market leaves out.
pub fn hides(db: &Storage, rec: &SignedObjectRecord) -> bool {
    MARKET_OBJECTS.contains(&rec.object_type.as_str()) && refusal(db, &hex::encode(&rec.author_pubkey)).is_some()
}

/// Whether the shop or offer in `object` is one taken down: a shop closed, an offer withdrawn.
fn takes_down(object: &Object) -> bool {
    let Ok(ciborium::Value::Map(rows)) = humanity_protocol::encoding::from_canonical_bytes(&object.payload) else {
        return false;
    };
    rows.iter().any(|(k, v)| k.as_text() == Some("status") && matches!(v.as_text(), Some("closed" | "withdrawn")))
}

#[cfg(test)]
#[path = "market_access_tests.rs"]
mod tests;
