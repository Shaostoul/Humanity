//! The copy of a person's profile that other servers keep (BUG-191, 2026-10-12,
//! docs/design/bug-191-profile-copies-plan.md sections 3.1 to 3.4): what it may hold, the words
//! its owner's app signs, the limits the sending and the receiving server both hold it to, when a
//! server asks a device for one, and the time on it.
//!
//! One function per rule, used by the relay (handlers/profile.rs, handlers/federation.rs and
//! storage/signed_profiles.rs) and by the desktop app (`native` includes `relay`). The website's
//! twin is web/shared/profile-copy.js; the shared fixture scripts/tests/fixtures/profile-copy-v1.json,
//! written by `write_the_profile_copy_fixture` in profile_copy_tests.rs from fixed seeds, holds the
//! two to the same bytes.
//!
//! THE PRIVACY RULE. The copy is the profile as anyone may see it:
//! - name, bio, avatar, banner and links always;
//! - pronouns, location and website blank when the person keeps them for friends;
//! - every field blank (a "withdrawal") when the person is unlisted, which is everyone whose
//!   privacy map does not say `"directory": "listed"` (they ticked the box): nobody is listed
//!   until they choose to be (BUG-241, 2026-11-03, safe by default).
//!
//! A field kept for friends never leaves the server, signed or not. `accepts_files` is never in
//! the copy: it is this server's setting.
//!
//! WHY THE APP SIGNS AFTER THE SAVE, not inside it: the relay cleans the bio and trims the other
//! fields, and an app would have to repeat that byte for byte to sign the same words. Instead the
//! relay sends each of the person's devices its own complete copy of what it stored, and a device
//! that is asked (`sign_now`) signs the public copy of exactly that.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::pq_crypto::{derive_dilithium_seed, verify_dilithium, DilithiumKeypair, DILITHIUM_PK_LEN, DILITHIUM_SIG_LEN};

/// The fields a person may keep for friends: `"private"` under the field's name in their privacy
/// map. Blank in the copy for other servers when kept.
pub const FIELDS_FOR_FRIENDS: [&str; 3] = ["pronouns", "location", "website"];

/// The domain line that opens the signed words (2026-11-21, D7 of the signed-requests round 2):
/// `hum/profile/v1`, a signing domain line like every other preimage's, so no chat message can be
/// signed into a profile copy's words (a chat text that begins with a domain line is never signed
/// and is refused; crates/humanity-protocol/src/signed_request.rs `starts_with_signing_domain`).
/// Until then the words opened with `profile_v1`, outside the `hum/` domains, so a chat line
/// beginning `profile_v1` then a newline was signed in the very shape of a copy's words.
pub const COPY_TAG: &str = "hum/profile/v1";

/// The longest bio, in characters (after the relay's clean-up), the same on both apps and both
/// servers. Was `msg_handlers::BIO_MAX_CHARS` until 2026-10-12.
pub const BIO_MAX_CHARS: usize = 280;
/// The longest name, in bytes (names are ASCII: letters, digits, `_` and `-`).
pub const NAME_MAX_BYTES: usize = 24;
/// Each link set (a JSON object, profile_links.rs), in bytes: the public `socials` and the
/// `socials_for_friends` alike. 1,024 until 2026-11-29, when the links became one place for every
/// account a person has elsewhere (operator: "I have a lot of social media accounts").
pub const LINKS_MAX_BYTES: usize = 2_048;
/// An avatar or banner link, in bytes.
pub const PICTURE_LINK_MAX_BYTES: usize = 512;
/// The website link, in bytes.
pub const WEBSITE_MAX_BYTES: usize = 256;
/// Pronouns, in characters.
pub const PRONOUNS_MAX_CHARS: usize = 64;
/// Location, in characters.
pub const LOCATION_MAX_CHARS: usize = 128;

/// A person's key as it appears in a copy: a Dilithium3 public key in lowercase hex.
pub const KEY_HEX_LEN: usize = DILITHIUM_PK_LEN * 2;
/// A copy's signature: a Dilithium3 signature in lowercase hex.
pub const SIGNATURE_HEX_LEN: usize = DILITHIUM_SIG_LEN * 2;

/// How far ahead of a server's clock a copy may be dated and still be kept: a day, for clocks that
/// drift. Without an upper bound a copy dated far ahead would win every later save until the wall
/// clock caught up (the audit of 2026-06-12).
pub const MAX_AHEAD_MS: u64 = 24 * 60 * 60 * 1000;

/// The profile as anyone may see it, exactly as its owner's app signs it. Field order is the order
/// of the signed words.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct PublicCopy {
    /// This server's display name for the person. Empty only in a withdrawal.
    pub name: String,
    pub bio: String,
    pub avatar_url: String,
    pub banner_url: String,
    /// The links, as the JSON text stored (never re-serialized: key order is part of the words).
    pub socials: String,
    pub pronouns: String,
    pub location: String,
    pub website: String,
}

// ── Reading the privacy map (one rule, both sides) ──

/// The privacy map as an object, or None when the text is not a JSON object by the strict JSON
/// rule (then nothing is kept for friends and the person is not listed). Strict (BUG-517,
/// 2026-12-13): it decides which fields each app signs into a copy, and the website read a map
/// with a key named twice, a number with a fraction or a lone surrogate where serde_json refused or
/// read it otherwise; the relay's save refuses a map that does not read so (handlers/profile.rs),
/// so no stored map is unreadable. web/shared/profile-copy.js `mapOf` is its twin, both held by
/// scripts/tests/fixtures/profile-copy-strict-v1.json.
fn map_of(privacy: &str) -> Option<serde_json::Map<String, Value>> {
    match super::strict_json::parse(privacy) {
        Ok(Value::Object(map)) => Some(map),
        _ => None,
    }
}

/// The word under `"directory"` in a person's privacy map when they list themselves in a server's
/// public member directory: the only word that lists (BUG-241, 2026-11-03). Both apps write it
/// when the box is ticked (desktop pages/own_profile.rs `privacy_with_directory`, website
/// web/shared/privacy-tiers.js `setDirectory` and web/pages/profile.html), and the relay's
/// directory query reads it (storage/members.rs `MEMBER_DIR_VISIBLE`).
pub const DIRECTORY_LISTED: &str = "listed";
/// The word both apps write when the box is unticked. Any map without [`DIRECTORY_LISTED`] is
/// unlisted, this word or not; writing it says the person chose.
pub const DIRECTORY_UNLISTED: &str = "unlisted";

/// Is the person listed: `map["directory"]` is the string `"listed"`. Nothing else lists: no key
/// (they never chose, or a profile saved before 2026-11-03, when choosing listed took the key
/// out), any other word, a value that is not a word, a map that is not an object. Safe by default
/// (BUG-241): a person is in the public directory only once they chose to be.
pub fn listed(privacy: &str) -> bool {
    map_of(privacy).is_some_and(|m| m.get("directory").and_then(Value::as_str) == Some(DIRECTORY_LISTED))
}

/// Is the person unlisted: not [`listed`].
pub fn unlisted(privacy: &str) -> bool {
    !listed(privacy)
}

/// Does the person keep `field` for friends: `map[field]` is the string `"private"`. Any other
/// value, a value that is not a string, or a map that is not an object leaves it public. (The
/// relay's older reading parsed the map as words only, so ONE value that was not a string made
/// every field public.)
pub fn kept_for_friends(privacy: &str, field: &str) -> bool {
    map_of(privacy).is_some_and(|m| m.get(field).and_then(Value::as_str) == Some("private"))
}

// ── The copy ──

/// The withdrawal: what an unlisted person's copy is. Every field empty, the name included, links
/// `"{}"`. It replaces every copy already passed on.
pub fn withdrawal() -> PublicCopy {
    PublicCopy { socials: "{}".to_string(), ..PublicCopy::default() }
}

/// Is this copy a withdrawal. A real name is never empty (the relay refuses an empty name at sign
/// in), so the empty name is the mark.
pub fn is_withdrawal(c: &PublicCopy) -> bool {
    c.name.is_empty()
}

/// The copy for other servers of what this server stored: unlisted gives the withdrawal;
/// otherwise the exact stored text of every field, links blank read as `"{}"`, and each of
/// [`FIELDS_FOR_FRIENDS`] blank when the person keeps it for friends. No trimming and no
/// reformatting: the input is what the server stored, which the person's own copy carries.
#[allow(clippy::too_many_arguments)]
pub fn public_copy(
    name: &str,
    bio: &str,
    avatar_url: &str,
    banner_url: &str,
    socials: &str,
    pronouns: &str,
    location: &str,
    website: &str,
    privacy: &str,
) -> PublicCopy {
    if unlisted(privacy) {
        return withdrawal();
    }
    let shown = |field: &str, value: &str| if kept_for_friends(privacy, field) { String::new() } else { value.to_string() };
    PublicCopy {
        name: name.to_string(),
        bio: bio.to_string(),
        avatar_url: avatar_url.to_string(),
        banner_url: banner_url.to_string(),
        socials: if socials.is_empty() { "{}".to_string() } else { socials.to_string() },
        pronouns: shown("pronouns", pronouns),
        location: shown("location", location),
        website: shown("website", website),
    }
}

/// The value of one of [`FIELDS_FOR_FRIENDS`] in a copy.
fn field_of<'a>(c: &'a PublicCopy, field: &str) -> &'a str {
    match field {
        "pronouns" => &c.pronouns,
        "location" => &c.location,
        "website" => &c.website,
        _ => "",
    }
}

// ── The words signed ──

/// The words a copy's signature covers, as UTF-8 bytes:
/// `hum/profile/v1\n{public_key}\n{name}\n{bio}\n{avatar_url}\n{banner_url}\n{socials}\n{pronouns}\n{location}\n{website}\n{at}`,
/// `at` in decimal milliseconds. Not ambiguous: no field but the bio may hold a line break
/// ([`within_limits`]), so the words split one way only (the last eight lines and the two after
/// the tag are fixed; the bio is the rest). Was federation.rs `canonical_profile_message`.
pub fn copy_text(public_key: &str, c: &PublicCopy, at: u64) -> String {
    format!(
        "{COPY_TAG}\n{public_key}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{}\n{at}",
        c.name, c.bio, c.avatar_url, c.banner_url, c.socials, c.pronouns, c.location, c.website
    )
}

/// Sign a copy with the identity of `seed32` (the person's 32-byte recovery seed, from which the
/// Dilithium3 key is derived as for every other signature they make): lowercase hex, 6,618
/// characters. ML-DSA signing here is deterministic, which is what lets the shared fixture pin it.
pub fn sign_copy(seed32: &[u8], public_key: &str, c: &PublicCopy, at: u64) -> String {
    let keypair = DilithiumKeypair::from_seed(&derive_dilithium_seed(seed32));
    hex::encode(keypair.sign(copy_text(public_key, c, at).as_bytes()))
}

/// Is `key` a person's key as copies carry it: 3,904 LOWERCASE hex characters. One spelling only,
/// because `signed_profiles` is keyed by the text: an upper-case spelling of the same key would be
/// a second row for the same person.
pub fn is_key_text(key: &str) -> bool {
    key.len() == KEY_HEX_LEN && is_lower_hex(key)
}

/// Is `sig` a copy's signature as it travels: 6,618 lowercase hex characters.
pub fn is_signature_text(sig: &str) -> bool {
    sig.len() == SIGNATURE_HEX_LEN && is_lower_hex(sig)
}

fn is_lower_hex(s: &str) -> bool {
    s.bytes().all(|b| matches!(b, b'0'..=b'9' | b'a'..=b'f'))
}

/// Does `signature` sign this copy of `public_key`'s profile, dated `at`. Checks the key's and the
/// signature's one spelling and the Dilithium3 signature only, not the limits ([`within_limits`]
/// is separate, so a receiver can say which failed). CPU-bound: the relay runs it off the async
/// pool. The key's spelling since BUG-517 (2026-12-13): an upper-case key verified here (hex
/// decodes either case) and the check rested on every caller testing [`is_key_text`] first.
pub fn verify_copy(public_key: &str, c: &PublicCopy, at: u64, signature: &str) -> bool {
    if !is_key_text(public_key) || !is_signature_text(signature) {
        return false;
    }
    let (Ok(key), Ok(sig)) = (hex::decode(public_key), hex::decode(signature)) else {
        return false;
    };
    verify_dilithium(&key, copy_text(public_key, c, at).as_bytes(), &sig).is_ok()
}

// ── The limits ──

/// Does a copy keep the save's own limits, with `public_key` a key as copies carry it. Checked by
/// the server that asks for a copy and by every server that receives one: a copy a save would
/// refuse is never kept.
pub fn within_limits(public_key: &str, c: &PublicCopy) -> bool {
    limits_refusal(public_key, c).is_none()
}

/// Which limit a copy breaks, in a few words for a server's log, or None when it keeps them all
/// ([`within_limits`]): "the key" when `public_key` is not a key as copies carry it, else the
/// field [`fields_refusal`] names. So a receiver's log says WHICH (2026-11-27: public.guide logged
/// "over the limits or the signature did not verify" for a copy that broke no limit at all).
pub fn limits_refusal(public_key: &str, c: &PublicCopy) -> Option<&'static str> {
    if !is_key_text(public_key) {
        return Some("the key is not a person's key as copies carry it");
    }
    fields_refusal(c)
}

/// The field half of [`within_limits`]:
/// - the name is empty (a withdrawal) or 1 to 24 of `A-Z a-z 0-9 _ -`;
/// - a withdrawal has every other field empty and links `"{}"`;
/// - the bio is at most 280 characters and holds no `<` or `>` (the save removes both);
/// - links are one link set (profile_links.rs `refusal`): a JSON object of at most 2,048 bytes;
/// - avatar and banner at most 512 bytes, website at most 256, each empty or `https://...`;
/// - pronouns at most 64 characters, location at most 128;
/// - no line break (`\n`) in any field but the bio.
pub fn fields_within_limits(c: &PublicCopy) -> bool {
    fields_refusal(c).is_none()
}

/// The first rule of [`fields_within_limits`] a copy breaks, in a few words, or None.
pub fn fields_refusal(c: &PublicCopy) -> Option<&'static str> {
    if is_withdrawal(c) {
        return (*c != withdrawal()).then_some("a withdrawal carries a field");
    }
    let one_line = [&c.name, &c.avatar_url, &c.banner_url, &c.socials, &c.pronouns, &c.location, &c.website]
        .iter()
        .all(|s| !s.contains('\n'));
    if !one_line {
        return Some("a line break outside the bio");
    }
    if c.name.len() > NAME_MAX_BYTES || !c.name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-') {
        // Never empty here: an empty name is a withdrawal, checked above.
        return Some("the name is longer than 24 bytes or holds a character other than letters, digits, _ or -");
    }
    if c.bio.chars().count() > BIO_MAX_CHARS || c.bio.contains(['<', '>']) {
        return Some("the bio");
    }
    // The public link set, in the one shape both apps write (profile_links.rs, 2026-11-29: until
    // then any JSON object of at most 1,024 bytes).
    if crate::profile_links::refusal(&c.socials).is_some() {
        return Some("the links");
    }
    let link_ok = |s: &str, max: usize| s.len() <= max && (s.is_empty() || s.starts_with("https://"));
    if !(link_ok(&c.avatar_url, PICTURE_LINK_MAX_BYTES) && link_ok(&c.banner_url, PICTURE_LINK_MAX_BYTES) && link_ok(&c.website, WEBSITE_MAX_BYTES)) {
        return Some("a picture link or the website");
    }
    if c.pronouns.chars().count() > PRONOUNS_MAX_CHARS || c.location.chars().count() > LOCATION_MAX_CHARS {
        return Some("the pronouns or the location");
    }
    None
}

// ── Asking ──

/// Does the copy held here show more than the person allows here now: it is not a withdrawal, and
/// either the person is unlisted here or a field they keep for friends here is not blank in it.
pub fn exposes(held: &PublicCopy, privacy: &str) -> bool {
    if is_withdrawal(held) {
        return false;
    }
    unlisted(privacy)
        || FIELDS_FOR_FRIENDS.iter().any(|f| kept_for_friends(privacy, f) && !field_of(held, f).is_empty())
}

/// [`exposes`], or the held copy shows public links the person no longer shows here (`now_socials`,
/// their public link set as stored here): a link since moved to friends only or removed, or an
/// "I'm live" since turned off (profile_links.rs `links_exposed`; the critic's review of 2026-11-29).
pub fn exposes_now(held: &PublicCopy, privacy: &str, now_socials: &str) -> bool {
    exposes(held, privacy) || (!is_withdrawal(held) && crate::profile_links::links_exposed(&held.socials, now_socials))
}

/// Should this server ask a device to sign its public copy now. `held` is the copy this server
/// holds for the device's key (from any server), `now` the public copy of what is stored here,
/// `just_saved` whether this is the echo of a save. Never when `now` is over the limits. Otherwise:
/// - no copy held here: only after a save, and never to send a withdrawal nobody needs;
/// - `now` is a withdrawal: when the held copy is not one;
/// - just saved: when the held copy differs from `now`;
/// - otherwise (a connect, or the person's own request): only when the held copy shows more than
///   allowed here ([`exposes_now`], its public links included since 2026-11-29), so a device that connects never pushes an older profile over a newer save
///   made on another server, but always narrows what is out there.
pub fn sign_wanted(held: Option<&PublicCopy>, now: &PublicCopy, just_saved: bool, privacy: &str) -> bool {
    if !fields_within_limits(now) {
        return false;
    }
    match held {
        None => just_saved && !is_withdrawal(now),
        Some(h) if is_withdrawal(now) => !is_withdrawal(h),
        Some(h) if just_saved => h != now,
        Some(h) => exposes_now(h, privacy, &now.socials),
    }
}

/// Is the copy held here the same as `now` but for the name: the person changed their name and
/// nothing else. Never of a withdrawal, which a change of name must not undo.
pub fn only_the_name_differs(held: &PublicCopy, now: &PublicCopy) -> bool {
    !is_withdrawal(held) && !is_withdrawal(now) && held.name != now.name && PublicCopy { name: now.name.clone(), ..held.clone() } == *now
}

// ── The time on a copy ──

/// The time a device puts on the next copy it signs for a server: after the clock, after the copy
/// that server holds (`signed_at`, from the own copy; 0 for none) and after the last one this
/// device signed for it in this run (`last_here`; 0 for none). Saturating. So a device whose clock
/// runs fast no longer wins every later edit: the next edit from any device is dated after it (the
/// friendship choice notes' rule, src/net/dm_store.rs).
pub fn next_copy_time(now_ms: u64, signed_at: u64, last_here: u64) -> u64 {
    now_ms.max(signed_at.saturating_add(1)).max(last_here.saturating_add(1))
}

/// The pinned words, kept in THIS file because the website's test (scripts/tests/
/// profile-copy-web.test.js, the friend-pass.test.js way) reads `PINNED_COPY` and the expected
/// literal out of it and holds web/shared/profile-copy.js `copyText` to them.
#[cfg(test)]
mod pinned {
    use super::*;

    /// The copy the pin signs: a bio with a line break and a letter outside ASCII, links in an
    /// order a re-serializer would change, a field left blank.
    const PINNED_COPY: &str = r#"{"name":"Ann","bio":"Γεια!\nline two","avatar_url":"https://ann.example/a.png","banner_url":"","socials":"{\"github\":\"ann\",\"discord\":\"ann#1\"}","pronouns":"she/her","location":"Lisbon","website":"https://ann.example"}"#;

    /// THE SIGNED WORDS ARE PINNED: the field order, the tag, one `\n` between fields, the bio's
    /// own line break kept, the links as stored, `at` in decimal milliseconds.
    /// Seen red 2026-10-12 with location and website swapped in `copy_text`: left
    /// `"profile_v1\nab12\nAnn\nΓεια!\nline two\nhttps://ann.example/a.png\n\n{\"github\":\"ann\",\"discord\":\"ann#1\"}\nshe/her\nhttps://ann.example\nLisbon\n1760000000001"`,
    /// right `"...\nshe/her\nLisbon\nhttps://ann.example\n1760000000001"`.
    #[test]
    fn the_copy_text_is_pinned() {
        let c: PublicCopy = serde_json::from_str(PINNED_COPY).expect("the pinned copy is JSON");
        assert_eq!(
            copy_text("ab12", &c, 1_760_000_000_001),
            "hum/profile/v1\nab12\nAnn\nΓεια!\nline two\nhttps://ann.example/a.png\n\n{\"github\":\"ann\",\"discord\":\"ann#1\"}\nshe/her\nLisbon\nhttps://ann.example\n1760000000001"
        );
    }

    /// D7: a copy's words open with a signing domain line, so no chat text can be signed into them.
    /// Red evidence (2026-11-21, with the old `profile_v1` tag): "a chat text produces a copy's
    /// words" failed, the text `profile_v1\nab12\n...` being one the chat signs.
    #[test]
    fn no_chat_text_signs_a_copy() {
        let c: PublicCopy = serde_json::from_str(PINNED_COPY).expect("the pinned copy is JSON");
        let words = copy_text("ab12", &c, 1_760_000_000_001);
        let chat_text = words.strip_suffix("\n1760000000001").expect("the time ends the words");
        assert!(crate::signed_request::starts_with_signing_domain(chat_text), "a chat text produces a copy's words: {chat_text:?}");
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "profile_copy_fixtures.rs"]
pub mod fixtures;

#[cfg(test)]
#[path = "profile_copy_tests.rs"]
pub(crate) mod tests;
