// ── block.js ──────────────────────────────────────────────────────────────
// The block list (docs/design/blocking-and-safe-mode.md 10d): the people this
// person has blocked, the same on every device that holds their recovery phrase,
// a new one included (2026-12-24, BUG-437). The desktop app's twin of this file
// is src/net/block_list.rs, whose top says what the list is, where it lives and
// who can read it; the two must read each other's lists
// (scripts/tests/fixtures/block-list-v2.json, held by a test in each).
// web/chat/chat-dm-store.js keeps the marks on this device, and
// web/chat/chat-privacy.js acts on them and exchanges them with the server.
//
// In short: one mark for each person ever blocked, `[blocked, unblocked, name]`,
// the two being when that was last done (ms, 0 for never), under an id made from
// their key. The later of the two decides (blocked, when both are the same). Two
// copies are joined person by person, each date the later one, so a server that
// hands out an old copy undoes nothing. A server keeps a copy sealed under a
// key from the recovery phrase (/chat/pq.js pqBlockListKey) and cannot read it.
//
// A classic script in the browser (its names land on window), a CommonJS
// module under Node. Load before chat-dm-store.js; /shared/blake3.js may come later.
// ──────────────────────────────────────────────────────────────────────────
(function (root) {
  'use strict';

  // An identity key as the relay and both clients write it: lowercase hex.
  // (A Dilithium3 public key is 3904 hex characters; the floor keeps out
  // anything that is plainly not a key, the ceiling anything absurd.)
  const BLOCK_KEY_RE = /^[0-9a-f]{16,8192}$/;
  // How many people a server's copy names, the longest name kept (in bytes), and how much of the
  // start of a key an id begins with. As src/net/block_list.rs has them.
  const SENT_MOST = 600;
  const NAME_MOST = 32;
  const LEAD = 8;

  const utf8 = (text) => new TextEncoder().encode(text);

  /** A word by its key: the page's own i18n, or the English table where there is none (the tests). */
  function say(key, vars) {
    if (root.i18n && typeof root.i18n.t === 'function') return root.i18n.t(key, vars);
    let cur = root.HOS_I18N_EN;
    if (!cur && typeof module === 'object' && module && module.exports) cur = require('../../data/i18n/en.json');
    for (const part of key.split('.')) cur = cur && typeof cur === 'object' ? cur[part] : undefined;
    if (typeof cur !== 'string') return key;
    return cur.replace(/\{\{(\w+)\}\}/g, (m, name) => (vars && vars[name] !== undefined ? String(vars[name]) : m));
  }

  /** An identity key as it is compared (lowercase hex), or null when it is not one. */
  function blockKeyNorm(key) {
    if (typeof key !== 'string') return null;
    const k = key.trim().toLowerCase();
    return BLOCK_KEY_RE.test(k) ? k : null;
  }

  /**
   * The person `key` belongs to, as the list names them: the start of the key, then the first 32
   * characters of the BLAKE3 hash of the whole key, which decides (anybody can make a key that
   * starts like another's). Null when it is not a key.
   */
  function idOf(key) {
    const k = blockKeyNorm(key);
    if (!k) return null;
    const blake3 = root.HosBlake3 || require('./blake3.js');
    return k.slice(0, LEAD) + blake3.toHex(blake3.hash(utf8(k))).slice(0, 32);
  }

  const isOn = (mark) => !!mark && mark[0] >= mark[1];
  const latest = (mark) => Math.max(mark[0], mark[1]);

  /** When `key` was blocked, or null. Asked for every message drawn, so a key is hashed only when
   *  somebody on the list has one that starts the same. */
  function blockedAt(marks, key) {
    const k = blockKeyNorm(key);
    if (!k || !Object.keys(marks).some((id) => id.startsWith(k.slice(0, LEAD)))) return null;
    const mark = marks[idOf(k)];
    return isOn(mark) ? mark[0] : null;
  }

  /** Is `key` blocked, or were they at any time since `ts`? What I gave them before that is no longer
   *  given, unblocked since or not. */
  function blockedSince(marks, key, ts) {
    const mark = marks[idOf(key)];
    return isOn(mark) || (!!mark && mark[0] >= ts);
  }

  /** `now`, or just after the last block of `key` when a device whose clock runs ahead made that one:
   *  the date of what I give them now, which blockedSince would take for older than it is. */
  function afterBlock(marks, key, now) {
    const mark = marks[idOf(key)];
    return mark ? Math.max(now, mark[0] + 1) : now;
  }

  /**
   * Block or unblock the person listed as `id`. False when nothing changed: blocking somebody
   * blocked already keeps the first date. A change is dated after the ones known, even by a clock that
   * runs behind, and an Unblock leaves the date of the block, or an old copy would undo either.
   */
  function set(marks, id, blocked, name, now) {
    if (!id || isOn(marks[id]) === blocked) return false;
    const [wasBlocked, wasLifted] = marks[id] || [0, 0];
    let kept = '';
    for (const c of blocked ? String(name || '').replace(/[\p{Cc}\p{Cs}"\\]/gu, '').trim() : '') {
      if (utf8(kept + c).length > NAME_MOST) break;
      kept += c;
    }
    const at = Math.max(now, wasBlocked + 1, wasLifted + 1);
    marks[id] = blocked ? [at, wasLifted, kept] : [wasBlocked, at, kept];
    return true;
  }

  /** Unblock the person listed as `id`, by whichever marks they have: somebody the desktop app met in a server's world has two, by
   *  their key and by the server's code for them, with one date and one name (src/net/block_list.rs). False when they were not blocked. */
  function unblock(marks, id, now) {
    const mark = marks[id];
    if (!isOn(mark)) return false;
    const theirs = ([other, m]) => other === id || (mark[2] !== '' && isOn(m) && m[0] === mark[0] && m[2] === mark[2]);
    for (const [other] of Object.entries(marks).filter(theirs)) set(marks, other, false, '', now);
    return true;
  }

  /** Does `mark` know something later than `other`, of the same person? Never decided by the name: two
   *  devices that blocked somebody in the same millisecond under two names would send each other theirs
   *  for ever. */
  const later = (mark, other) => !other || mark[0] > other[0] || mark[1] > other[1];

  /** Take in what is later in `theirs`. True when `marks` changed. */
  function join(marks, theirs) {
    let changed = false;
    for (const [id, mark] of Object.entries(theirs)) {
      const mine = marks[id] || [0, 0, ''];
      if (!later(mark, marks[id])) continue;
      const joined = [Math.max(mark[0], mine[0]), Math.max(mark[1], mine[1]), mark[0] > mine[0] ? mark[2] : mine[2]];
      if (!isOn(joined)) joined[2] = '';
      marks[id] = joined;
      changed = true;
    }
    return changed;
  }

  /** Everyone blocked, newest first and each once: [{id, name, ts}], the name empty where none was known. */
  function people(marks) {
    return Object.entries(marks)
      .filter(([, mark]) => isOn(mark))
      .map(([id, mark]) => ({ id, name: mark[2], ts: mark[0] }))
      .sort((a, b) => b.ts - a.ts || (a.id < b.id ? -1 : 1))
      .filter((p, i, all) => !p.name || i === all.findIndex((q) => q.ts === p.ts && q.name === p.name));
  }

  /**
   * The text of the copy a server holding `held` is owed, or null when it lacks nothing: the people
   * changed last, with spaces to the next power of two, so its size does not say how many.
   */
  function owed(marks, held) {
    const sent = Object.entries(marks).sort(([a, x], [b, y]) => latest(y) - latest(x) || (a < b ? -1 : 1)).slice(0, SENT_MOST);
    if (!sent.some(([id, mark]) => later(mark, held[id]))) return null;
    const text = JSON.stringify(Object.fromEntries(sent));
    const length = utf8(text).length;
    let size = 1024;
    while (size < length) size *= 2;
    return text + ' '.repeat(size - length);
  }

  /** The marks of a list's text, or null when it is no list. One mark that is not as this version
   *  writes them is skipped, never the list with it. */
  function read(text) {
    try {
      const marks = JSON.parse(text);
      const fine = ([id, m]) => /^[0-9a-f]{40}$/.test(id) && Array.isArray(m) && m.length === 3
        && [m[0], m[1]].every((at) => Number.isSafeInteger(at) && at >= 0) && typeof m[2] === 'string';
      return marks && typeof marks === 'object' && !Array.isArray(marks) ? Object.fromEntries(Object.entries(marks).filter(fine)) : null;
    } catch { return null; }
  }

  /** A copy as a server keeps it: the base64 of a random nonce (12 bytes) and the sealed text. */
  async function seal(key, text) {
    const nonce = crypto.getRandomValues(new Uint8Array(12));
    const sealed = new Uint8Array(await crypto.subtle.encrypt({ name: 'AES-GCM', iv: nonce }, key, utf8(text)));
    let out = '';
    for (const part of [nonce, sealed]) for (const byte of part) out += String.fromCharCode(byte);
    return btoa(out);
  }

  /** The marks of a server's copy: none when it holds none (null), and null when it does not open. */
  async function open(key, data) {
    if (data === null) return {};
    try {
      const raw = Uint8Array.from(atob(data), (c) => c.charCodeAt(0));
      const text = await crypto.subtle.decrypt({ name: 'AES-GCM', iv: raw.slice(0, 12) }, key, raw.slice(12));
      return read(new TextDecoder().decode(text));
    } catch { return null; }
  }

  const api = {
    // The one line a block shows (10d), and its unblock twin: by key (data/i18n/en.json), read when
    // shown, never once at load, so choosing another language changes them.
    get BLOCKED_LINE() { return say('chat.safety.blocked_line'); },
    get UNBLOCKED_LINE() { return say('chat.safety.unblocked_line'); },
    blockKeyNorm,
    HosBlockList: { SENT_MOST, idOf, isOn, blockedAt, blockedSince, afterBlock, set, unblock, join, people, owed, read, seal, open },
  };
  if (typeof module === 'object' && module && module.exports) module.exports = api;
  // The getters themselves go on window (Object.assign would read each word once, now).
  else Object.defineProperties(root, Object.getOwnPropertyDescriptors(api));
})(typeof globalThis !== 'undefined' ? globalThis : this);
