// ── profile-copy.js ───────────────────────────────────────────────────────
// The copy of my profile that other servers keep (BUG-191, 2026-10-12,
// docs/design/bug-191-profile-copies-plan.md sections 3.1 to 3.4 and 3.11).
// The website's twin of the relay's crates/humanity-protocol/src/profile_copy.rs, held to it
// byte for byte by scripts/tests/profile-copy-web.test.js (which reads the
// Rust constants and the pinned words out of that file) and by the shared
// fixture scripts/tests/fixtures/profile-copy-v1.json (made by the Rust
// builder, read by both apps' tests).
//
// How it is used: when the server I am signed in to sends me my own complete
// copy of my profile with `sign_now: true`, the chat (web/chat/chat-profile.js
// signProfileCopy) builds the PUBLIC copy of exactly what the server stored,
// signs these words with my Dilithium3 key, and sends one
// {"type":"profile_sign","at":...,"signature":"..."}. The server checks the
// signature over the copy it rebuilds itself, keeps it, and passes it on to
// the servers it is linked with.
//
// THE PRIVACY RULE. The copy is my profile as anyone may see it:
//   - name, bio, avatar, banner and the public links (`socials`) always; the links kept for
//     friends (`socials_for_friends`, /shared/profile-links.js) are in no copy;
//   - pronouns, location and website blank when I keep them for friends
//     (`"private"` under the field's name in my privacy map);
//   - every field blank (a "withdrawal") when I am unlisted: unless my privacy
//     map says `"directory": "listed"` (I ticked the box), which nobody has
//     until they choose (BUG-241, 2026-11-03, safe by default).
// A field kept for friends never leaves the server, signed or not.
//
// The words signed, as UTF-8:
//   hum/profile/v1\n{key}\n{name}\n{bio}\n{avatar_url}\n{banner_url}\n{socials}\n
//   {pronouns}\n{location}\n{website}\n{at}
// `at` in decimal milliseconds. No field but the bio may hold a line break, so
// the words split one way only. Nothing is trimmed or re-serialized: the links
// are the JSON text the server stored, in its own key order.
//
// Limits are counted the way the relay counts them: the bio, pronouns and
// location in characters (Unicode code points, not JS .length, which counts a
// character outside the Basic Multilingual Plane twice); the links, avatar,
// banner and website in UTF-8 bytes; only "\n" is refused in a one-line field.
//
// A classic script in the browser (window.HosProfileCopy) and a CommonJS
// module under Node (the tests), the way profile-changes.js is. Load after
// /shared/strict-json.js and before chat-profile.js.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  /** The fields a person may keep for friends. Must match the Rust list. */
  const FIELDS_FOR_FRIENDS = ['pronouns', 'location', 'website'];
  /**
   * The domain line that opens the signed words (2026-11-21): a signing domain line like every
   * other preimage's, so no chat message can be signed into a copy's words (the chat refuses a text
   * that begins with one). Was 'profile_v1', outside the hum/ domains.
   */
  const COPY_TAG = 'hum/profile/v1';
  /** The longest bio, in characters. */
  const BIO_MAX_CHARS = 280;
  /** Each link set (a JSON object, /shared/profile-links.js), in bytes. 1,024 until 2026-11-29. */
  const LINKS_MAX_BYTES = 2048;
  /** An avatar or banner link, in bytes. */
  const PICTURE_LINK_MAX_BYTES = 512;
  /** The website link, in bytes. */
  const WEBSITE_MAX_BYTES = 256;
  /** Pronouns, in characters. */
  const PRONOUNS_MAX_CHARS = 64;
  /** Location, in characters. */
  const LOCATION_MAX_CHARS = 128;
  /** A person's key in a copy: a Dilithium3 public key (1,952 bytes) in lowercase hex. */
  const KEY_HEX_LEN = 1952 * 2;
  /** A copy's signature: a Dilithium3 signature (3,309 bytes) in lowercase hex. */
  const SIGNATURE_HEX_LEN = 3309 * 2;
  /** How far ahead of a server's clock a copy may be dated and still be kept: a day. */
  const MAX_AHEAD_MS = 24 * 60 * 60 * 1000;

  /** A field's text: a string as it is, anything else (an absent field) blank. */
  const text = (v) => (typeof v === 'string' ? v : '');
  const own = (m, k) => (Object.prototype.hasOwnProperty.call(m, k) ? m[k] : undefined);

  /**
   * The privacy map as an object, or null when the text is not a JSON object by the strict JSON rule
   * (/shared/strict-json.js: no key twice, whole numbers written as whole numbers, Unicode, at most
   * 16 deep), the relay's `map_of` (BUG-517, 2026-12-13). JSON.parse read maps serde_json refuses
   * (an escaped lone surrogate, 1e400, nesting past 128), so for one stored text this page listed a
   * person and signed their whole copy while the desktop signed a withdrawal; a map that does not
   * read lists nobody and keeps nothing (the relay's save refuses such a map, so none is stored).
   */
  function mapOf(privacyText) {
    if (typeof privacyText !== 'string') return null;
    const v = ((root && root.HosStrictJson) || require('./strict-json.js')).tryParse(privacyText);
    return v && typeof v === 'object' && !Array.isArray(v) ? v : null;
  }

  /**
   * The word under "directory" in my privacy map when I list myself in a server's public member
   * directory: the only word that lists (BUG-241, 2026-11-03). The relay's DIRECTORY_LISTED.
   */
  const DIRECTORY_LISTED = 'listed';
  /** The word both apps write when the box is unticked (the relay's DIRECTORY_UNLISTED). */
  const DIRECTORY_UNLISTED = 'unlisted';

  /**
   * Am I listed: the map's "directory" is the string "listed". Nothing else lists: no key (never
   * chose, or a profile saved before 2026-11-03, when choosing listed took the key out), any
   * other word, a value that is not a string, a map that is not an object. Safe by default.
   */
  function listed(privacyText) {
    const m = mapOf(privacyText);
    return !!m && own(m, 'directory') === DIRECTORY_LISTED;
  }

  /** Am I unlisted: not listed. */
  function unlisted(privacyText) {
    return !listed(privacyText);
  }

  /**
   * Do I keep `field` for friends: the map's value for it is the string
   * "private". Any other value, a value that is not a string, or a map that is
   * not an object leaves it public.
   */
  function keptForFriends(privacyText, field) {
    const m = mapOf(privacyText);
    return !!m && own(m, field) === 'private';
  }

  /** The withdrawal: what an unlisted person's copy is. Every field empty, links "{}". */
  function withdrawal() {
    return { name: '', bio: '', avatar_url: '', banner_url: '', socials: '{}', pronouns: '', location: '', website: '' };
  }

  /** Is this copy a withdrawal (a real name is never empty). */
  function isWithdrawal(c) {
    return !!c && text(c.name) === '';
  }

  /**
   * The copy for other servers of my own copy `p` (a profile_data frame, or
   * anything with its field names), under my privacy map's text. `name` is the
   * own copy's name exactly. Unlisted gives the withdrawal; otherwise every
   * field as the server stored it, links blank read as "{}", and each of
   * FIELDS_FOR_FRIENDS blank when kept for friends. No trimming.
   */
  function publicCopy(name, p, privacyText) {
    if (unlisted(privacyText)) return withdrawal();
    const f = p && typeof p === 'object' ? p : {};
    const shown = (field) => (keptForFriends(privacyText, field) ? '' : text(f[field]));
    const socials = text(f.socials);
    return {
      name: text(name),
      bio: text(f.bio),
      avatar_url: text(f.avatar_url),
      banner_url: text(f.banner_url),
      socials: socials === '' ? '{}' : socials,
      pronouns: shown('pronouns'),
      location: shown('location'),
      website: shown('website'),
    };
  }

  /** The words a copy's signature covers (sign their UTF-8 bytes). Byte for byte the relay's `copy_text`. */
  function copyText(publicKey, c, at) {
    return `${COPY_TAG}\n${publicKey}\n${c.name}\n${c.bio}\n${c.avatar_url}\n${c.banner_url}\n${c.socials}\n`
      + `${c.pronouns}\n${c.location}\n${c.website}\n${String(at)}`;
  }

  /** A time in milliseconds as given, or 0 for none (absent, not a number, negative). */
  const ms = (v) => (typeof v === 'number' && Number.isFinite(v) && v > 0 ? Math.floor(v) : 0);
  const plusOne = (v) => (v >= Number.MAX_SAFE_INTEGER ? Number.MAX_SAFE_INTEGER : v + 1);

  /**
   * The time to put on the next copy signed for a server: after the clock
   * (`nowMs`), after the copy that server holds (`signedAt`, from the own
   * copy; 0 for none) and after the last one this page signed for it
   * (`lastHere`; 0 for none). So a device whose clock runs fast no longer wins
   * every later edit.
   */
  function nextCopyTime(nowMs, signedAt, lastHere) {
    return Math.max(ms(nowMs), plusOne(ms(signedAt)), plusOne(ms(lastHere)));
  }

  // ── The limits (the relay's `within_limits`) ──

  /** Characters as the relay counts them: Unicode code points. */
  function chars(s) {
    return Array.from(s).length;
  }

  /** The length of `s` in UTF-8 bytes (a lone surrogate counts as the 3 bytes of its replacement). */
  function utf8Bytes(s) {
    let n = 0;
    for (const ch of s) {
      const cp = ch.codePointAt(0);
      n += cp < 0x80 ? 1 : cp < 0x800 ? 2 : cp < 0x10000 ? 3 : 4;
    }
    return n;
  }

  const isLowerHex = (s) => /^[0-9a-f]*$/.test(s);

  /** Is `key` a key as copies carry it: 3,904 lowercase hex characters. */
  function isKeyText(key) {
    return typeof key === 'string' && key.length === KEY_HEX_LEN && isLowerHex(key);
  }

  /** Is `sig` a copy's signature as it travels: 6,618 lowercase hex characters. */
  function isSignatureText(sig) {
    return typeof sig === 'string' && sig.length === SIGNATURE_HEX_LEN && isLowerHex(sig);
  }

  /**
   * The link-set rules (/shared/profile-links.js, the twin of profile_links.rs): the browser's
   * window.HosProfileLinks (loaded before this script), or the module beside this one under Node.
   */
  function linkRules() {
    if (root && root.HosProfileLinks) return root.HosProfileLinks;
    if (typeof require === 'function') {
      try { return require('./profile-links.js'); } catch (e) { return null; }
    }
    return null;
  }

  /** The name rules (/shared/names.js): the page's, loaded before this script, or the file beside it
   *  under Node. */
  function nameRules() {
    if (root && root.HosNames) return root.HosNames;
    return typeof require === 'function' ? require('./names.js') : null;
  }

  /**
   * Is the text one link set a save keeps (2026-11-29, profile_copy.rs fields_refusal; until then
   * any JSON object). Without the rules nothing passes, so nothing over the relay's rules is signed.
   */
  function linksOk(s) {
    const L = linkRules();
    return !!L && utf8Bytes(s) <= LINKS_MAX_BYTES && L.refusal(s) === null;
  }

  /** The field half of `withinLimits`: the save's own limits, so a copy a save would refuse is never signed. */
  function fieldsWithinLimits(c) {
    if (!c || typeof c !== 'object') return false;
    const keys = ['name', 'bio', 'avatar_url', 'banner_url', 'socials', 'pronouns', 'location', 'website'];
    if (!keys.every((k) => typeof c[k] === 'string')) return false;
    if (isWithdrawal(c)) {
      const w = withdrawal();
      return keys.every((k) => c[k] === w[k]);
    }
    const N = nameRules();
    const nameOk = !!N && N.check(c.name) === '';
    const bioOk = chars(c.bio) <= BIO_MAX_CHARS && !/[<>]/.test(c.bio);
    const socialsOk = linksOk(c.socials);
    const linkOk = (s, max) => utf8Bytes(s) <= max && (s === '' || s.startsWith('https://'));
    const picturesOk = linkOk(c.avatar_url, PICTURE_LINK_MAX_BYTES)
      && linkOk(c.banner_url, PICTURE_LINK_MAX_BYTES)
      && linkOk(c.website, WEBSITE_MAX_BYTES);
    const wordsOk = chars(c.pronouns) <= PRONOUNS_MAX_CHARS && chars(c.location) <= LOCATION_MAX_CHARS;
    const oneLine = [c.name, c.avatar_url, c.banner_url, c.socials, c.pronouns, c.location, c.website]
      .every((s) => !s.includes('\n'));
    return nameOk && bioOk && socialsOk && picturesOk && wordsOk && oneLine;
  }

  /** Does a copy of `publicKey`'s profile keep the save's own limits (the relay's `within_limits`). */
  function withinLimits(publicKey, c) {
    return isKeyText(publicKey) && fieldsWithinLimits(c);
  }

  const api = {
    FIELDS_FOR_FRIENDS, COPY_TAG, BIO_MAX_CHARS, LINKS_MAX_BYTES, PICTURE_LINK_MAX_BYTES,
    WEBSITE_MAX_BYTES, PRONOUNS_MAX_CHARS, LOCATION_MAX_CHARS, KEY_HEX_LEN, SIGNATURE_HEX_LEN, MAX_AHEAD_MS,
    DIRECTORY_LISTED, DIRECTORY_UNLISTED, listed, unlisted, keptForFriends, withdrawal, isWithdrawal, publicCopy, copyText, nextCopyTime,
    chars, utf8Bytes, isKeyText, isSignatureText, fieldsWithinLimits, withinLimits,
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  if (root) root.HosProfileCopy = api;
})(typeof window !== 'undefined' ? window : null);
