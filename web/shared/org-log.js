// org-log.js: organisations on the website (rung 1, 2026-11-14, docs/design/organisations.md).
//
// The twin of crates/humanity-protocol/src/org.rs: the founding (`org_v1`), the signed log of
// changes (`org_entry_v1`), the fold every app computes the same way, the directory and the audit
// log as one reader may see them, the invitation's proof chain and the carried text. Both fold the
// frozen log scripts/tests/fixtures/org-log-v1.json to the state recorded beside it
// (scripts/tests/org-log-web.test.js; org::tests on the desktop side).
//
// Pure: crypto is injected (`{ blake3, pqVerify, sign }`), as in pq-object.js, so Node tests run
// it with the vendored noble bundle and the page with the browser's.
//
// Rung 3c (2026-12-10, section 8c.2 of the design): the `event` and `announce` changes, enforced by
// `calendar.edit` and `announce.post`, folded into `state.events` and `state.announcements`, a field
// over its limit refused as `over_limit`. The same rules, in the same order, as org.rs.
//
// BUG-516 (2026-12-10): both apps read the same signed bytes the same way, or neither reads them. A
// payload must be exactly the canonical encoding of what it holds (decodeCanonicalCborStrict); an
// object's fields are read by submissionFields as org.rs object_from_json reads them; a carried text
// is refused for what serde_json refuses. scripts/tests/fixtures/org-canonical-v1.json holds the cases.

import { cborText, cborBytes, cborMap, cborUint, cborArray, decodeCanonicalCborStrict, encodeObjectCanonical } from './canonical-cbor.js';
import { buildSignedObject } from './pq-object.js';

export const FOUNDING_TYPE = 'org_v1';
export const ENTRY_TYPE = 'org_entry_v1';
export const BUNDLE_VERSION = 1;
export const MAX_ENTRIES = 10000;
export const FUTURE_SLACK_MS = 5 * 60 * 1000;
export const PREV_MAX = 16;
export const OWNER = 'owner';
export const ADMIN = 'admin';
export const MEMBER = 'member';
export const TOP_RANK = 100;
export const LIMITS = { name: 80, about: 500, roleName: 40, roleId: 32, listingName: 60, perms: 64, roles: 64 };
// Rung 3c: an event's or an announcement's id is 32 lowercase hex digits; the rest are characters.
export const ITEM_LIMITS = { idHex: 32, title: 120, place: 200, details: 2000, announce: 4000 };
// The latest `at` or `until` an event may name (org.rs TIME_MAX): every such number is exact here.
export const TIME_MAX = Number.MAX_SAFE_INTEGER;
// The rung whose fold this is: data/orgs/roles.json's `enforced_from` up to it is ENFORCED.
export const FOLD_RUNG = 3;

export const PERM = {
  INVITE: 'members.invite',
  REMOVE: 'members.remove',
  ASSIGN: 'roles.assign',
  DEFINE: 'roles.define',
  SETTINGS: 'org.settings',
  SEE_ALL: 'directory.see_all',
  CALENDAR: 'calendar.edit',
  ANNOUNCE: 'announce.post',
};
export const ENFORCED = Object.values(PERM);

const DIRECTORY = ['members', 'organisers', 'public'];
const LISTING = ['members', 'organisers'];
const REPEAT = ['daily', 'weekly', 'monthly', 'yearly'];
// CBOR's `true` (major type 7, simple value 21): the one boolean an entry writes.
const CBOR_TRUE = new Uint8Array([0xf5]);

// ── Text checks (the same as org.rs) ──

function chars(s) { return [...s].length; }
// Rust's str::trim: Unicode White_Space at both ends. JS's own trim also strips U+FEFF (a byte-order
// mark, not White_Space), so a name of only that mark was blank here and a name in Rust (BUG-516).
function trimWs(s) { return s.replace(/^\p{White_Space}+|\p{White_Space}+$/gu, ''); }
function plain(s, max) {
  // Rust's char::is_control: Unicode general category Cc.
  return typeof s === 'string' && chars(s) <= max && !/\p{Cc}/u.test(s);
}
// No control character but line breaks and tabs (an event's details, an announcement's text).
function lines(s, max) {
  return typeof s === 'string' && chars(s) <= max && !/[^\P{Cc}\n\t]/u.test(s);
}
const isItemId = (s) => typeof s === 'string' && /^[0-9a-f]{32}$/.test(s);

/** Whether `s` is a real date written YYYY-MM-DD (the Gregorian calendar), as org.rs is_date. */
export function isDate(s) {
  if (typeof s !== 'string' || !/^[0-9]{4}-[0-9]{2}-[0-9]{2}$/.test(s)) return false;
  const y = Number(s.slice(0, 4)); const m = Number(s.slice(5, 7)); const d = Number(s.slice(8, 10));
  const leap = (y % 4 === 0 && y % 100 !== 0) || y % 400 === 0;
  const days = [31, leap ? 29 : 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][m - 1];
  return days !== undefined && d >= 1 && d <= days;
}

/** What makes an event unreadable (the field's name), or null: the fold refuses it as malformed. */
export function eventShapeProblem(ev) {
  if (!isItemId(ev.id)) return 'id';
  if (!plain(ev.title, Infinity)) return 'title';
  const hasDay = ev.day != null; const hasAt = ev.at != null;
  if (hasDay && !hasAt) {
    if (!isDate(ev.day) || ev.until != null || (ev.last_day != null && (!isDate(ev.last_day) || ev.last_day < ev.day))) return 'when';
  } else if (hasAt && !hasDay) {
    if (ev.last_day != null || ev.at > TIME_MAX || !(ev.until != null && ev.until > ev.at && ev.until <= TIME_MAX)) return 'when';
  } else return 'when';
  if (ev.repeat_until != null && (ev.repeat == null || !isDate(ev.repeat_until) || (hasDay && ev.repeat_until < ev.day))) return 'repeat';
  if (ev.place != null && !plain(ev.place, Infinity)) return 'place';
  if (ev.details != null && !lines(ev.details, Infinity)) return 'details';
  if (ev.color != null && !/^#[0-9a-fA-F]{6}$/.test(ev.color)) return 'color';
  return null;
}

/** Which field is empty where words are needed or over its limit, or null: refused as over_limit. */
export function eventLimitProblem(ev) {
  if (!ev.title || chars(ev.title) > ITEM_LIMITS.title) return 'title';
  if (ev.place != null && chars(ev.place) > ITEM_LIMITS.place) return 'place';
  if (ev.details != null && chars(ev.details) > ITEM_LIMITS.details) return 'details';
  return null;
}

/** Everything wrong with an event, its shape first, or null: what the page checks before signing. */
export function eventProblem(ev) { return eventShapeProblem(ev) || eventLimitProblem(ev); }

/** Everything wrong with an announcement: 'id' or 'text' (malformed), 'text_limit' (over_limit), or null. */
export function announceProblem(id, text) {
  if (!isItemId(id)) return 'id';
  if (!lines(text, Infinity)) return 'text';
  if (!text || chars(text) > ITEM_LIMITS.announce) return 'text_limit';
  return null;
}

function roleIdOk(id) { return typeof id === 'string' && id.length >= 1 && id.length <= LIMITS.roleId && /^[a-z0-9_]+$/.test(id); }
function permIdOk(p) { return typeof p === 'string' && p.length >= 1 && p.length <= 48 && /^[a-z0-9_.]+$/.test(p); }
export function isBuiltIn(id) { return id === OWNER || id === ADMIN || id === MEMBER; }

export function roleProblem(r) {
  if (!r || !roleIdOk(r.id)) return 'role_id';
  if (!plain(r.name, LIMITS.roleName)) return 'role_name';
  if (!Number.isInteger(r.rank) || r.rank < 0 || r.rank > TOP_RANK) return 'role_rank';
  if (!Array.isArray(r.perms) || r.perms.length > LIMITS.perms || !r.perms.every(permIdOk)) return 'role_perms';
  if (new Set(r.perms).size !== r.perms.length) return 'role_perms';
  return null;
}

export function foundingProblem(f) {
  if (!plain(f.name, LIMITS.name) || !trimWs(f.name)) return 'name';
  if (!plain(f.about, LIMITS.about)) return 'about';
  if (!Array.isArray(f.roles) || !f.roles.length || f.roles.length > LIMITS.roles) return 'roles';
  const ids = new Set();
  for (const r of f.roles) {
    const p = roleProblem(r);
    if (p) return p;
    if (ids.has(r.id)) return 'roles';
    ids.add(r.id);
    if (r.id !== OWNER && r.rank >= TOP_RANK) return 'role_rank';
  }
  const owner = f.roles.find((r) => r.id === OWNER);
  if (!owner || owner.rank !== TOP_RANK) return 'owner';
  if (!ids.has(MEMBER) || !ids.has(ADMIN)) return 'roles';
  return null;
}

/** The starting roles and permission ids from data/orgs/roles.json's parsed JSON. */
export function roleBookFrom(json) {
  const permissions = (json.permissions || []).map((p) => p.id);
  const roles = (json.roles || []).map((r) => ({ id: r.id, name: '', rank: r.rank, perms: r.perms.slice() }));
  for (const r of roles) {
    const bad = r.perms.find((p) => !permissions.includes(p));
    if (bad) throw new Error(`roles.json: role ${r.id} names ${bad}, which is not in permissions`);
  }
  return { roles, permissions };
}

// ── Encoding ──

function roleCbor(r) {
  return cborMap([
    [cborText('id'), cborText(r.id)],
    [cborText('name'), cborText(r.name)],
    [cborText('perms'), cborArray(r.perms.map((p) => cborText(p)))],
    [cborText('rank'), cborUint(r.rank)],
  ]);
}

export function foundingPayload(f) {
  return cborMap([
    [cborText('about'), cborText(f.about)],
    [cborText('directory'), cborText(f.directory)],
    [cborText('name'), cborText(f.name)],
    [cborText('roles'), cborArray(f.roles.map(roleCbor))],
  ]);
}

/** An act as `{act: 'invite', who: Uint8Array, role, until}` and so on (the wire words). */
export function actPayload(a) {
  const e = [[cborText('act'), cborText(a.act)]];
  const t = (k, v) => e.push([cborText(k), cborText(v)]);
  switch (a.act) {
    case 'invite': e.push([cborText('who'), cborBytes(a.who)]); t('role', a.role); e.push([cborText('until'), cborUint(a.until)]); break;
    case 'withdraw': case 'accept': t('invite', a.invite); break;
    case 'remove': e.push([cborText('who'), cborBytes(a.who)]); break;
    case 'leave': break;
    case 'assign': e.push([cborText('who'), cborBytes(a.who)]); t('role', a.role); break;
    case 'role_set': e.push([cborText('role'), roleCbor(a.role)]); break;
    case 'role_drop': t('role', a.role); break;
    case 'listing': t('name', a.name); t('level', a.level); break;
    case 'settings':
      if (a.name != null) t('name', a.name);
      if (a.about != null) t('about', a.about);
      if (a.directory != null) t('directory', a.directory);
      break;
    case 'transfer': e.push([cborText('who'), cborBytes(a.who)]); e.push([cborText('until'), cborUint(a.until)]); break;
    case 'accept_transfer': t('transfer', a.transfer); break;
    case 'event': e.push([cborText('event'), eventCbor(a.event)]); break;
    case 'announce': t('id', a.id); t('text', a.text); if (a.withdrawn) e.push([cborText('withdrawn'), CBOR_TRUE]); break;
    default: throw new Error(`org-log: unknown act ${a.act}`);
  }
  return cborMap(e);
}

// An event's CBOR map (org.rs event_value): the fields it has, `cancelled` only when true.
function eventCbor(ev) {
  const e = [[cborText('id'), cborText(ev.id)], [cborText('title'), cborText(ev.title)]];
  for (const k of ['day', 'last_day', 'repeat_until', 'place', 'details', 'color', 'repeat']) if (ev[k] != null) e.push([cborText(k), cborText(ev[k])]);
  for (const k of ['at', 'until']) if (ev[k] != null) e.push([cborText(k), cborUint(ev[k])]);
  if (ev.cancelled) e.push([cborText('cancelled'), CBOR_TRUE]);
  return cborMap(e);
}

/** Sign a founding. `{ objectId (the organisation's id), submission }`. */
export async function buildFounding(f, { authorPublicKey, sign, blake3, createdAt }) {
  const p = foundingProblem(f);
  if (p) throw new Error(`founding: ${p}`);
  return buildSignedObject({ objectType: FOUNDING_TYPE, payload: foundingPayload(f), authorPublicKey, sign, blake3, createdAt: createdAt ?? Date.now() });
}

/** Sign one change to organisation `orgId`, following `prev` (the heads of the signer's log, `state.heads`; written sorted). */
export async function buildEntry(orgId, act, { authorPublicKey, sign, blake3, createdAt, prev }) {
  const after = [...new Set(prev || [])].sort();
  if (after.length > PREV_MAX) throw new Error('org-log: prev: too many');
  return buildSignedObject({ objectType: ENTRY_TYPE, payload: actPayload(act), references: [orgId, ...after], authorPublicKey, sign, blake3, createdAt: createdAt ?? Date.now() });
}

// ── Decoding ──

function num(v) { return typeof v === 'bigint' ? Number(v) : v; }
function isUint(v) { return (typeof v === 'number' && Number.isInteger(v) && v >= 0) || (typeof v === 'bigint' && v >= 0n); }

function roleFrom(v) {
  if (!v || typeof v !== 'object' || !Array.isArray(v.perms) || typeof v.id !== 'string' || typeof v.name !== 'string' || !isUint(v.rank)) return null;
  if (!v.perms.every((p) => typeof p === 'string')) return null;
  const r = { id: v.id, name: v.name, rank: num(v.rank), perms: v.perms.slice() };
  return roleProblem(r) ? null : r;
}

// An optional field of a decoded map: undefined when absent, the value when `ok` takes it, BAD when
// it is there but of another type (the entry is then malformed, as org.rs `optional`).
const BAD = Symbol('bad');
function opt(m, k, ok) { return !Object.prototype.hasOwnProperty.call(m, k) ? undefined : (ok(m[k]) ? m[k] : BAD); }
const isStr = (x) => typeof x === 'string';
// A whole number the decoder gave as a Number (it gives a BigInt only past 2^53 - 1: over TIME_MAX).
const isNum = (x) => typeof x === 'number' && Number.isInteger(x) && x >= 0;

const EVENT_TEXT = ['day', 'last_day', 'repeat_until', 'place', 'details', 'color'];
// The event a payload's `event` map holds, with only the fields it has and `cancelled` always, or
// null when a field is of the wrong type or the shape is not acceptable (org.rs event_from).
function eventFrom(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v) || v instanceof Uint8Array) return null;
  const id = opt(v, 'id', isStr); const title = opt(v, 'title', isStr);
  if (id === undefined || id === BAD || title === undefined || title === BAD) return null;
  const ev = { id, title };
  for (const k of EVENT_TEXT) { const x = opt(v, k, isStr); if (x === BAD) return null; if (x !== undefined) ev[k] = x; }
  for (const k of ['at', 'until']) { const x = opt(v, k, isNum); if (x === BAD) return null; if (x !== undefined) ev[k] = x; }
  const repeat = opt(v, 'repeat', (x) => REPEAT.includes(x));
  const cancelled = opt(v, 'cancelled', (x) => typeof x === 'boolean');
  if (repeat === BAD || cancelled === BAD) return null;
  if (repeat !== undefined) ev.repeat = repeat;
  ev.cancelled = cancelled === true;
  return eventShapeProblem(ev) ? null : ev;
}

// The payload's map, or null when its bytes are not exactly the canonical encoding of what they hold
// (BUG-516, org.rs payload_map): the founding is then dropped, a change refused as malformed, as on
// the desktop. The plain decoder kept the last of two repeated keys where Rust kept the first, read a
// float64 as a whole number where Rust refused it, and stripped a leading byte-order mark.
function payloadOf(sub) {
  try {
    const v = decodeCanonicalCborStrict(b64d(sub.payload_b64));
    return v && typeof v === 'object' && !Array.isArray(v) && !(v instanceof Uint8Array) ? v : null;
  } catch (_e) { return null; }
}

export function parseFounding(sub) {
  if (sub.object_type !== FOUNDING_TYPE) return null;
  const m = payloadOf(sub);
  if (!m || typeof m.name !== 'string' || typeof m.about !== 'string' || !DIRECTORY.includes(m.directory) || !Array.isArray(m.roles)) return null;
  const roles = m.roles.map(roleFrom);
  if (roles.some((r) => !r)) return null;
  const f = { name: m.name, about: m.about, directory: m.directory, roles };
  return foundingProblem(f) ? null : f;
}

export function parseAct(sub) {
  const m = payloadOf(sub);
  if (!m || typeof m.act !== 'string') return null;
  const s = (k) => (typeof m[k] === 'string' ? m[k] : null);
  const b = (k) => (m[k] instanceof Uint8Array ? m[k] : null);
  switch (m.act) {
    case 'invite': return b('who') && s('role') != null && isUint(m.until) ? { act: 'invite', who: b('who'), role: s('role'), until: num(m.until) } : null;
    case 'withdraw': case 'accept': return s('invite') != null ? { act: m.act, invite: s('invite') } : null;
    case 'remove': return b('who') ? { act: 'remove', who: b('who') } : null;
    case 'leave': return { act: 'leave' };
    case 'assign': return b('who') && s('role') != null ? { act: 'assign', who: b('who'), role: s('role') } : null;
    case 'role_set': { const r = roleFrom(m.role); return r ? { act: 'role_set', role: r } : null; }
    case 'role_drop': return s('role') != null ? { act: 'role_drop', role: s('role') } : null;
    case 'listing':
      if (s('name') == null || !plain(m.name, LIMITS.listingName) || !LISTING.includes(m.level)) return null;
      return { act: 'listing', name: m.name, level: m.level };
    case 'settings': {
      const name = s('name'); const about = s('about');
      const directory = m.directory === undefined ? null : (DIRECTORY.includes(m.directory) ? m.directory : undefined);
      if (directory === undefined) return null;
      if (name != null && (!trimWs(name) || !plain(name, LIMITS.name))) return null;
      if (about != null && !plain(about, LIMITS.about)) return null;
      if (name == null && about == null && directory == null) return null;
      return { act: 'settings', name, about, directory };
    }
    case 'transfer': return b('who') && isUint(m.until) ? { act: 'transfer', who: b('who'), until: num(m.until) } : null;
    case 'accept_transfer': return s('transfer') != null ? { act: 'accept_transfer', transfer: s('transfer') } : null;
    // Rung 3c. Only the shape here (unreadable: malformed); the limits are the fold's, by name.
    case 'event': { const ev = eventFrom(m.event); return ev ? { act: 'event', event: ev } : null; }
    case 'announce': {
      const withdrawn = opt(m, 'withdrawn', (x) => typeof x === 'boolean');
      if (s('id') == null || s('text') == null || withdrawn === BAD) return null;
      const p = announceProblem(m.id, m.text);
      if (p === 'id' || p === 'text') return null;
      return { act: 'announce', id: m.id, text: m.text, withdrawn: withdrawn === true };
    }
    default: return null;
  }
}

// ── Bytes ──

export function b64d(s) {
  const bin = atob(s);
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}
export function hex(u8) { return [...u8].map((x) => x.toString(16).padStart(2, '0')).join(''); }
function sameBytes(a, b) { if (a.length !== b.length) return false; for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false; return true; }

const B58 = '123456789ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz';
function base58(bytes) {
  let n = 0n;
  for (const x of bytes) n = (n << 8n) | BigInt(x);
  let out = '';
  while (n > 0n) { out = B58[Number(n % 58n)] + out; n /= 58n; }
  for (const x of bytes) { if (x !== 0) break; out = '1' + out; }
  return out || '1';
}
/** `did:hum:<base58(BLAKE3(key)[..16])>`, as crates/humanity-protocol/src/did.rs. */
export function didFor(key, blake3) { return 'did:hum:' + base58(blake3(key).slice(0, 16)); }

function b64e(u8) { let s = ''; for (let i = 0; i < u8.length; i++) s += String.fromCharCode(u8[i]); return btoa(s); }
// Text a Rust string can hold: no unpaired surrogate (serde_json refuses one; TextEncoder would write
// it as U+FFFD, so a text naming U+D800 would sign the same as one naming U+FFFD).
const wellFormed = (x) => typeof x === 'string' && !/\p{Cs}/u.test(x);
// A whole number 0 to 2^53 - 1, however the JSON wrote it (org.rs json_uint: `1.0` is `1` there too).
const isWhole = (x) => Number.isSafeInteger(x) && x >= 0;
// Standard base64 in its one form (padded, no spaces or line breaks, nothing in the unused bits),
// what Rust's decoder takes; atob alone takes more. The bytes, or null.
function b64Strict(x) {
  if (!wellFormed(x)) return null;
  try { const u8 = b64d(x); return b64e(u8) === x ? u8 : null; } catch (_e) { return null; }
}

/**
 * The signed-object fields of a submission, read the one way both apps read them (org.rs
 * object_from_json), or null. The id and the signature are worked out over the canonical encoding of
 * these fields, so a field the two apps read differently gave one object two ids, or a signature that
 * checked in one app only (BUG-516: no defaults, a number written `1.0` is `1`, nothing past 2^53 - 1,
 * base64 in its one form, `space_id`, `channel_id` and `created_at` absent, null or of their kind).
 */
export function submissionFields(sub) {
  if (!sub || typeof sub !== 'object' || Array.isArray(sub)) return null;
  const absent = (k) => sub[k] === undefined || sub[k] === null;
  const optText = (k) => (absent(k) ? null : wellFormed(sub[k]) ? sub[k] : BAD);
  const f = {
    protocol_version: isWhole(sub.protocol_version) ? sub.protocol_version : BAD,
    object_type: wellFormed(sub.object_type) ? sub.object_type : BAD,
    space_id: optText('space_id'),
    channel_id: optText('channel_id'),
    author_public_key: b64Strict(sub.author_public_key_b64) || BAD,
    created_at: absent('created_at') ? null : isWhole(sub.created_at) ? sub.created_at : BAD,
    references: Array.isArray(sub.references) && sub.references.every(wellFormed) ? sub.references.slice() : BAD,
    payload_schema_version: isWhole(sub.payload_schema_version) ? sub.payload_schema_version : BAD,
    payload_encoding: wellFormed(sub.payload_encoding) ? sub.payload_encoding : BAD,
    payload: b64Strict(sub.payload_b64) || BAD,
    signature: b64Strict(sub.signature_b64) || BAD,
  };
  return Object.values(f).includes(BAD) ? null : f;
}

/** The object id of a submission (BLAKE3 of its canonical bytes); throws when it cannot be read. */
export function objectIdOf(sub, blake3) {
  const f = submissionFields(sub);
  if (!f) throw new Error('org-log: an object that cannot be read');
  return hex(blake3(encodeObjectCanonical(f)));
}

const DILITHIUM_PK_LEN = 1952;
const DILITHIUM_SIG_LEN = 3309;
// Whether the fields' signature checks, as org.rs Object::verify_signature: over the canonical
// encoding with the signature zero-filled. Worked out here from the fields read once (pq-object.js
// verifyObjectSubmission reads the submission again with defaults, and refused an empty payload
// that Rust's check takes, so one change was malformed on the desktop and dropped here).
async function signatureChecks(f, pqVerify) {
  if (f.author_public_key.length !== DILITHIUM_PK_LEN || f.signature.length !== DILITHIUM_SIG_LEN) return false;
  try {
    return !!(await pqVerify(f.author_public_key, encodeObjectCanonical({ ...f, signature: new Uint8Array(DILITHIUM_SIG_LEN) }), f.signature));
  } catch (_e) { return false; }
}

// ── The carried text ──

export function bundleText(orgId, subs) { return JSON.stringify({ hum_org: BUNDLE_VERSION, org: orgId, objects: subs }); }

/** The most arrays and objects a carried text may nest (org.rs BUNDLE_MAX_NESTING). */
export const BUNDLE_MAX_NESTING = 32;
function nestingOk(v, nesting) {
  if (nesting > BUNDLE_MAX_NESTING) return false;
  if (Array.isArray(v)) return v.every((x) => nestingOk(x, nesting + 1));
  if (v && typeof v === 'object') return Object.values(v).every((x) => nestingOk(x, nesting + 1));
  return true;
}

/**
 * `{org, objects}` from a carried text (surrounding words ignored), or `{error}`: the same word as
 * org.rs parse_bundle gives (BUG-516). `no_bundle` also for what serde_json refuses and JSON.parse
 * takes (an unpaired surrogate, a number past a double's range) and for nesting past
 * BUNDLE_MAX_NESTING; `unreadable` when any one object is not read by submissionFields, so the whole
 * text is refused, as on the desktop.
 */
export function parseBundle(text) {
  const a = text.indexOf('{'); const z = text.lastIndexOf('}');
  if (a < 0 || z < a) return { error: 'no_bundle' };
  let v;
  const serdeReads = (k, x) => {
    if (!wellFormed(k) || (typeof x === 'string' && !wellFormed(x)) || (typeof x === 'number' && !Number.isFinite(x))) throw new Error('not JSON serde_json reads');
    return x;
  };
  try { v = JSON.parse(text.slice(a, z + 1), serdeReads); } catch (_e) { return { error: 'no_bundle' }; }
  if (!nestingOk(v, 0)) return { error: 'no_bundle' };
  if (!v || v.hum_org !== BUNDLE_VERSION) return { error: 'bundle_version' };
  if (typeof v.org !== 'string' || !/^[0-9a-f]{64}$/i.test(v.org) || !Array.isArray(v.objects)) return { error: 'no_bundle' };
  if (v.objects.length > MAX_ENTRIES + 1) return { error: 'too_many' };
  if (!v.objects.every((s) => submissionFields(s))) return { error: 'unreadable' };
  return { org: v.org, objects: v.objects };
}

/** Merge `incoming` into `log` (both arrays of submissions) by object id; how many were new. */
export function merge(orgId, log, incoming, blake3) {
  const have = new Set(log.map((s) => objectIdOf(s, blake3)));
  let added = 0;
  for (const s of incoming) {
    const belongs = s.object_type === FOUNDING_TYPE || (s.object_type === ENTRY_TYPE && (s.references || [])[0] === orgId);
    if (!belongs || log.length > MAX_ENTRIES) continue;
    let id;
    try { id = objectIdOf(s, blake3); } catch (_e) { continue; }
    if (s.object_type === FOUNDING_TYPE && id !== orgId) continue;
    if (!have.has(id)) { have.add(id); log.push(s); added++; }
  }
  return added;
}

// ── The fold ──

/** What an entry follows (`references[1..]`), or null when that list is not acceptable. */
export function prevOf(sub) {
  const refs = sub.references || [];
  const prev = refs.slice(1);
  if (prev.length > PREV_MAX) return null;
  const seen = new Set();
  for (const p of prev) {
    if (typeof p !== 'string' || !/^[0-9a-f]{64}$/.test(p) || p === refs[0] || seen.has(p)) return null;
    seen.add(p);
  }
  return prev;
}

/**
 * Fold the submissions of organisation `orgId` into its state, as every app does. Returns
 * `{ state }` or `{ error: 'no_founding' }`. `deps` = `{ blake3, pqVerify }`. Rung 2, as
 * crates/humanity-protocol/src/org.rs `fold`: an entry following one not here is held; the rest
 * apply in an order keeping each after what it follows (ties by created_at, then object id); each
 * applied checkpoint voids the entries of the person it took a role from that came before it unseen.
 */
export async function fold(orgId, subs, nowMs, deps) { return foldAs(orgId, subs, nowMs, deps, true); }

/** The fold of part of a log (an invitation): an entry following one not here is placed by what is here. */
export async function foldInvitation(orgId, subs, nowMs, deps) { return foldAs(orgId, subs, nowMs, deps, false); }

/** The smallest of `ready` by (at, id), removed: a binary heap kept as an array. */
function heapPush(h, x) {
  h.push(x);
  let i = h.length - 1;
  while (i > 0) { const p = (i - 1) >> 1; if (!before(h[i], h[p])) break; [h[i], h[p]] = [h[p], h[i]]; i = p; }
}
function heapPop(h) {
  const top = h[0]; const last = h.pop();
  if (h.length) {
    h[0] = last; let i = 0;
    for (;;) {
      const l = 2 * i + 1; const r = l + 1; let m = i;
      if (l < h.length && before(h[l], h[m])) m = l;
      if (r < h.length && before(h[r], h[m])) m = r;
      if (m === i) break;
      [h[i], h[m]] = [h[m], h[i]]; i = m;
    }
  }
  return top;
}
// Rust orders by (created_at, object_id) through a BTreeSet: numbers, then hex strings.
function before(a, b) { return a.at < b.at || (a.at === b.at && a.id < b.id); }

function causalOrder(entries, held) {
  const left = new Map(); const followers = new Map(); const ready = [];
  for (const [id, e] of entries) {
    if (held.has(id)) continue;
    const prev = (e.prev || []).filter((p) => entries.has(p));
    left.set(id, prev.length);
    for (const p of prev) { if (!followers.has(p)) followers.set(p, []); followers.get(p).push(id); }
    if (!prev.length) heapPush(ready, { at: e.at, id });
  }
  const order = [];
  while (ready.length) {
    const { id } = heapPop(ready);
    order.push(id);
    for (const f of followers.get(id) || []) {
      if (!left.has(f)) continue;
      const n = left.get(f) - 1; left.set(f, n);
      if (n === 0) heapPush(ready, { at: entries.get(f).at, id: f });
    }
  }
  return order;
}

function causalPast(entries, from) {
  const past = new Set();
  const stack = [...((entries.get(from) || {}).prev || [])];
  while (stack.length) {
    const id = stack.pop();
    const e = entries.get(id);
    if (!e || past.has(id)) continue;
    past.add(id);
    for (const p of e.prev || []) stack.push(p);
  }
  return past;
}

async function foldAs(orgId, subs, nowMs, deps, hold) {
  const { blake3, pqVerify } = deps;
  let founding = null;
  const entries = new Map();
  let dropped = 0; let waiting = 0;
  for (const s of subs) {
    // Read once (BUG-516): the id, the signature check and the fold all use these fields.
    const fl = submissionFields(s);
    if (!fl) { dropped++; continue; }
    const id = hex(blake3(encodeObjectCanonical(fl)));
    if (fl.object_type === FOUNDING_TYPE && id === orgId && !founding) {
      const f = (await signatureChecks(fl, pqVerify)) ? parseFounding(s) : null;
      if (f && fl.created_at != null) founding = { sub: s, f, key: fl.author_public_key, at: fl.created_at }; else dropped++;
    } else if (fl.object_type === ENTRY_TYPE && fl.references[0] === orgId) {
      if (fl.created_at == null) { dropped++; continue; }
      if (entries.has(id)) continue;
      if (!(await signatureChecks(fl, pqVerify))) { dropped++; continue; }
      if (fl.created_at > nowMs + FUTURE_SLACK_MS) { waiting++; continue; }
      entries.set(id, { at: fl.created_at, id, sub: s, key: fl.author_public_key, prev: prevOf(s) });
    } else if (fl.object_type !== FOUNDING_TYPE) {
      dropped++;
    }
    if (entries.size > MAX_ENTRIES) break;
  }
  if (!founding) return { error: 'no_founding' };
  // Held: an entry that follows one not here, or one itself held, waits.
  const held = new Set();
  for (let more = hold; more;) {
    more = false;
    for (const [id, e] of entries) {
      if (!held.has(id) && e.prev && e.prev.some((q) => !entries.has(q) || held.has(q))) { held.add(id); more = true; }
    }
  }
  const order = causalOrder(entries, held);
  const pos = new Map(order.map((id, i) => [id, i]));
  const voided = new Set();
  for (;;) {
    const { st, checkpoints } = run(orgId, founding, entries, order, voided, { held: held.size, waiting, dropped }, blake3);
    if (!hold) return { state: st };
    const more = new Set();
    for (const [r, who] of checkpoints) {
      const past = causalPast(entries, r);
      const at = pos.get(r);
      for (const id of order.slice(0, at)) {
        if (!past.has(id) && sameBytes(entries.get(id).key, who) && !voided.has(id)) more.add(id);
      }
    }
    if (!more.size) return { state: st };
    for (const id of more) voided.add(id);
  }
}

function run(orgId, founding, entries, order, voided, counts, blake3) {
  const did = (k) => didFor(k, blake3);
  const foundedAt = founding.at;
  const st = {
    orgId, foundedAt, founder: founding.key, name: founding.f.name, about: founding.f.about,
    directory: founding.f.directory, roles: founding.f.roles.map((r) => ({ ...r, perms: r.perms.slice() })),
    members: new Map(), invites: new Map(), transfers: new Map(), events: new Map(), announcements: new Map(), log: [], heads: [],
    held: counts.held, waiting: counts.waiting, dropped: counts.dropped, did,
  };
  st.members.set(did(founding.key), { key: founding.key, did: did(founding.key), role: OWNER, name: null, listing: 'members', joinedAt: foundedAt, standing: new Set() });
  st.log.push({ entryId: orgId, at: foundedAt, actor: founding.key, act: null, subject: null, refused: null });
  const leftAt = new Map();
  const roleSupport = new Map();
  const checkpoints = [];
  for (const id of order) {
    const e = entries.get(id);
    const act = parseAct(e.sub);
    let subject = null;
    if (act && (act.act === 'invite' || act.act === 'remove' || act.act === 'assign' || act.act === 'transfer')) subject = act.who;
    else if (act && (act.act === 'accept' || act.act === 'leave' || act.act === 'listing' || act.act === 'accept_transfer')) subject = e.key;
    let refused = null;
    if (!act || !e.prev) refused = 'malformed';
    else if (e.at < foundedAt) refused = 'before_founding';
    else if (voided.has(id)) refused = 'voided';
    else refused = apply(st, leftAt, roleSupport, checkpoints, e.id, e.at, e.key, act);
    st.log.push({ entryId: e.id, at: e.at, actor: e.key, act, subject, refused });
  }
  // The heads: applied entries no applied entry follows, the latest PREV_MAX of them.
  const applied = st.log.slice(1).filter((l) => !l.refused).map((l) => l.entryId);
  const followed = new Set();
  for (const id of applied) for (const p of entries.get(id).prev || []) followed.add(p);
  const heads = applied.filter((id) => !followed.has(id)).map((id) => ({ at: entries.get(id).at, id }));
  heads.sort((a, b) => (before(a, b) ? -1 : before(b, a) ? 1 : 0));
  st.heads = heads.slice(Math.max(0, heads.length - PREV_MAX)).map((h) => h.id).sort();
  return { st, checkpoints };
}

export function roleOf(st, id) { return st.roles.find((r) => r.id === id) || null; }
export function memberOf(st, key) { return st.members.get(st.did(key)) || null; }
export function rankOf(st, key) { const m = memberOf(st, key); const r = m && roleOf(st, m.role); return r ? r.rank : null; }
export function can(st, key, p) { const m = memberOf(st, key); const r = m && roleOf(st, m.role); return !!(r && r.perms.includes(p)); }
export function openInvites(st, nowMs) { return [...st.invites.values()].filter((i) => !i.used && !i.withdrawn && i.until >= nowMs); }
/** The handover open at `nowMs`, or null (a newer one replaces an older one). */
export function openTransfer(st, nowMs) { return [...st.transfers.values()].find((t) => !t.used && !t.withdrawn && t.until >= nowMs) || null; }
/** The owner's key (exactly one member holds the owner role). */
export function ownerOf(st) { const m = [...st.members.values()].find((x) => x.role === OWNER); return m ? m.key : null; }
/**
 * How many of the log's MAX_ENTRIES changes this copy holds (the Settings line, rung 3c): every entry
 * kept, applied or not, held, waiting, or dropped for a broken signature (org.rs changes_used).
 */
export function changesUsed(st) { return st.log.length - 1 + st.held + st.waiting + st.dropped; }

function supportOf(st, key) { const m = memberOf(st, key); return new Set(m ? m.standing : []); }

function apply(st, leftAt, roleSupport, checkpoints, id, at, actor, a) {
  const actorDid = st.did(actor);
  const actorRank = rankOf(st, actor);
  if (a.act !== 'accept' && actorRank == null) return 'not_a_member';
  const ar = actorRank ?? 0;
  const need = (p) => (can(st, actor, p) ? null : 'lacks_permission');
  let r;
  switch (a.act) {
    case 'invite': {
      if ((r = need(PERM.INVITE))) return r;
      const role = roleOf(st, a.role);
      if (!role) return 'no_such_role';
      if (role.rank >= ar) return 'rank_too_low';
      if (memberOf(st, a.who)) return 'already_member';
      st.invites.set(id, { id, who: a.who, whoDid: st.did(a.who), role: a.role, until: a.until, by: actor, at, support: supportOf(st, actor), used: false, withdrawn: false });
      return null;
    }
    case 'withdraw': {
      // The field names the entry withdrawn: an invitation, or (rung 2) a handover.
      const tr = st.transfers.get(a.invite);
      if (tr) {
        if (!sameBytes(tr.by, actor)) return 'owner_only';
        if (tr.used) return 'handover_closed';
        tr.withdrawn = true;
        return null;
      }
      const inv = st.invites.get(a.invite);
      if (!inv) return 'no_such_invite';
      if (!sameBytes(inv.by, actor) && (r = need(PERM.INVITE))) return r;
      if (inv.used) return 'invite_used';
      inv.withdrawn = true;
      return null;
    }
    case 'accept': {
      const inv = st.invites.get(a.invite);
      if (!inv) return 'no_such_invite';
      if (!sameBytes(inv.who, actor)) return 'not_the_invitee';
      if (inv.used) return 'invite_used';
      if (inv.withdrawn) return 'invite_withdrawn';
      if (at > inv.until) return 'invite_expired';
      if (memberOf(st, actor)) return 'already_member';
      if (leftAt.has(actorDid) && leftAt.get(actorDid) >= inv.at) return 'removed_since';
      const role = roleOf(st, inv.role) ? inv.role : MEMBER;
      const roleRank = roleOf(st, role)?.rank ?? 0;
      const byRank = rankOf(st, inv.by);
      if (!(byRank != null && can(st, inv.by, PERM.INVITE) && roleRank < byRank)) return 'inviter_cannot';
      const standing = new Set(inv.support);
      standing.add(inv.id); standing.add(id);
      for (const x of roleSupport.get(role) || []) standing.add(x);
      inv.used = true;
      st.members.set(actorDid, { key: actor, did: actorDid, role, name: null, listing: 'members', joinedAt: at, standing });
      return null;
    }
    case 'remove': {
      if ((r = need(PERM.REMOVE))) return r;
      const t = memberOf(st, a.who);
      if (!t) return 'not_a_member';
      if (t.role === OWNER) return 'owner_stays';
      if ((rankOf(st, a.who) ?? 0) >= ar) return 'rank_too_low';
      st.members.delete(t.did); leftAt.set(t.did, at);
      checkpoints.push([id, a.who]);
      return null;
    }
    case 'leave': {
      const m = memberOf(st, actor);
      if (!m) return 'not_a_member';
      if (m.role === OWNER) return 'owner_stays';
      st.members.delete(actorDid); leftAt.set(actorDid, at);
      return null;
    }
    case 'assign': {
      if ((r = need(PERM.ASSIGN))) return r;
      const t = memberOf(st, a.who);
      if (!t) return 'not_a_member';
      const role = roleOf(st, a.role);
      if (!role) return 'no_such_role';
      if (t.role === OWNER) return 'owner_stays';
      const oldRank = rankOf(st, a.who) ?? 0;
      if (role.rank >= ar || oldRank >= ar) return 'rank_too_low';
      // A demotion is a checkpoint: what they signed that the demoter had not seen is void.
      if (role.rank < oldRank) checkpoints.push([id, a.who]);
      const standing = new Set(t.standing);
      for (const x of supportOf(st, actor)) standing.add(x);
      standing.add(id);
      for (const x of roleSupport.get(a.role) || []) standing.add(x);
      t.role = a.role; t.standing = standing;
      return null;
    }
    case 'role_set': {
      if ((r = need(PERM.DEFINE))) return r;
      if (isBuiltIn(a.role.id)) return 'built_in_role';
      if (a.role.rank >= ar) return 'rank_too_low';
      const old = roleOf(st, a.role.id);
      if (old) { if (old.rank >= ar) return 'rank_too_low'; } else if (st.roles.length >= LIMITS.roles) return 'malformed';
      if (a.role.perms.some((p) => !can(st, actor, p))) return 'lacks_permission';
      const support = supportOf(st, actor); support.add(id);
      const had = roleSupport.get(a.role.id) || new Set();
      for (const x of support) had.add(x);
      roleSupport.set(a.role.id, had);
      const copy = { ...a.role, perms: a.role.perms.slice() };
      const i = st.roles.findIndex((x) => x.id === a.role.id);
      if (i >= 0) st.roles[i] = copy; else st.roles.push(copy);
      return null;
    }
    case 'role_drop': {
      if ((r = need(PERM.DEFINE))) return r;
      if (isBuiltIn(a.role)) return 'built_in_role';
      const role = roleOf(st, a.role);
      if (!role) return 'no_such_role';
      if (role.rank >= ar) return 'rank_too_low';
      st.roles = st.roles.filter((x) => x.id !== a.role);
      roleSupport.delete(a.role);
      for (const m of st.members.values()) if (m.role === a.role) m.role = MEMBER;
      return null;
    }
    case 'listing': {
      const m = st.members.get(actorDid);
      if (!m) return 'not_a_member';
      m.name = trimWs(a.name) ? trimWs(a.name) : null;
      m.listing = a.level;
      return null;
    }
    case 'settings': {
      if ((r = need(PERM.SETTINGS))) return r;
      if (a.name != null) st.name = trimWs(a.name);
      if (a.about != null) st.about = a.about;
      if (a.directory != null) st.directory = a.directory;
      return null;
    }
    case 'transfer': {
      const m = memberOf(st, actor);
      if (!m || m.role !== OWNER) return 'owner_only';
      if (sameBytes(a.who, actor)) return 'malformed';
      if (!memberOf(st, a.who)) return 'not_a_member';
      const support = supportOf(st, actor);
      // A newer handover replaces any still open.
      for (const x of st.transfers.values()) if (!x.used) x.withdrawn = true;
      st.transfers.set(id, { id, who: a.who, until: a.until, by: actor, at, support, used: false, withdrawn: false });
      return null;
    }
    case 'accept_transfer': {
      const tr = st.transfers.get(a.transfer);
      if (!tr) return 'no_such_handover';
      if (!sameBytes(tr.who, actor)) return 'not_the_recipient';
      if (tr.used || tr.withdrawn || at > tr.until) return 'handover_closed';
      // The owner role moves only from the owner: both signatures, the offer and this, stand.
      const giver = memberOf(st, tr.by);
      if (!giver || giver.role !== OWNER) return 'owner_only';
      const heir = memberOf(st, actor);
      if (!heir) return 'not_a_member';
      heir.role = OWNER;
      for (const x of tr.support) heir.standing.add(x);
      heir.standing.add(tr.id); heir.standing.add(id);
      giver.role = ADMIN;
      giver.standing.add(tr.id); giver.standing.add(id);
      tr.used = true;
      // The handover is a checkpoint for the giver, as a demotion is.
      checkpoints.push([id, tr.by]);
      return null;
    }
    case 'event': {
      if ((r = need(PERM.CALENDAR))) return r;
      if (eventLimitProblem(a.event)) return 'over_limit';
      // The first applied entry with an id adds the event; each later one replaces every field.
      const had = st.events.get(a.event.id);
      st.events.set(a.event.id, { event: { ...a.event }, by: actor, at, entry: id, firstAt: had ? had.firstAt : at });
      return null;
    }
    case 'announce': {
      if ((r = need(PERM.ANNOUNCE))) return r;
      if (announceProblem(a.id, a.text)) return 'over_limit';
      const had = st.announcements.get(a.id);
      st.announcements.set(a.id, { id: a.id, text: a.text, withdrawn: a.withdrawn, by: actor, at, entry: id, firstAt: had ? had.firstAt : at });
      return null;
    }
    default: return 'malformed';
  }
}

// ── What a reader may see ──

function names(st, viewer, m) { return m.listing === 'members' || sameBytes(m.key, viewer) || can(st, viewer, PERM.SEE_ALL); }

function shown(st, viewer, key) {
  const m = memberOf(st, key);
  if (m && !names(st, viewer, m)) return { private: true };
  if (m) return { did: m.did, name: m.name, role: m.role };
  return { did: st.did(key), name: null, role: null };
}

/** `{ named: [{did, name, role}], private }` or `{ refused: 'not_a_member' | 'organisers_only' }`. */
export function directoryFor(st, viewer) {
  const member = !!memberOf(st, viewer);
  if (st.directory === 'members' && !member) return { refused: 'not_a_member' };
  if (st.directory === 'organisers' && !member) return { refused: 'not_a_member' };
  if (st.directory === 'organisers' && !can(st, viewer, PERM.SEE_ALL)) return { refused: 'organisers_only' };
  const named = []; let priv = 0;
  const ordered = [...st.members.values()].sort((a, b) => (a.did < b.did ? -1 : a.did > b.did ? 1 : 0));
  for (const m of ordered) {
    if (names(st, viewer, m)) named.push({ did: m.did, name: m.name, role: m.role }); else priv++;
  }
  return { named, private: priv };
}

/** Newest first: `[{line, actor, subject}]`, or `{ refused: 'not_a_member' }`. */
export function auditLogFor(st, viewer) {
  if (!memberOf(st, viewer)) return { refused: 'not_a_member' };
  return { lines: st.log.slice().reverse().map((l) => ({ line: l, actor: shown(st, viewer, l.actor), subject: l.subject ? shown(st, viewer, l.subject) : null })) };
}

/** The text an invitation carries: the founding, the invite and its proof chain, nothing else. */
export function inviteBundle(st, subs, inviteId, blake3) {
  const inv = st.invites.get(inviteId);
  if (!inv) return null;
  const want = new Set(inv.support); want.add(inviteId); want.add(st.orgId);
  return bundleText(st.orgId, subs.filter((s) => want.has(objectIdOf(s, blake3))));
}
