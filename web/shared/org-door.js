// The organisation door on the website (rung 0, 2026-12-09; docs/reference/research/2026-12-08-org-round8/
// design.md, section 3, D1 to D5): the twin of the desktop's src/gui/org_door.rs, with no socket, so
// scripts/tests/org-door-web.test.js can hold the two to the same answers. web/pages/orgs-app.js
// talks to the relay with it; the relay's half is src/relay/handlers/door.rs.
//
// A PASS: "this member's notes of this organisation may come into my mailbox until day N, whatever my
// message settings", signed with my Dilithium3 key (ML-DSA-65) over
//   hum/org-pass/v1\n{aud}\n{issuer hex}\n{grantee hex}\n{serial}\n{until}
// and written {"v":1,"aud","serial","until","sig"} (crates/humanity-protocol/src/pq_crypto.rs
// build_org_pass; scripts/tests/fixtures/org-pass-v1.json is one, and this page's is that one byte
// for byte but for `sig`, which window.pqSignMessage makes hedged: design v16). Its serial is the
// first 16 bytes of BLAKE3 keyed with derive_key("hum/org-pass-serial/v1", seed) over
// lp(organisation id) || lp(grantee hex), the same on every device of mine; a removal row's tag the
// same with "hum/org-pass-tag/v1" over lp(keeping entry id) || lp(grantee hex). lp = a 4-byte
// big-endian length, then the bytes. `today` is always the RELAY's day (its dm_batch states it).
//
// Organisation states are web/shared/org-log.js folds: members a Map by did, invites a Map by id,
// log lines {entryId, actor, act, refused}, keys as Uint8Array.

export const DOMAIN = 'hum/org-pass/v1';
export const VERSION = 1;
export const SERIAL_CONTEXT = 'hum/org-pass-serial/v1';
export const TAG_CONTEXT = 'hum/org-pass-tag/v1';
export const ALL = 'all';
export const DAYS = 180;
export const INVITE_DAYS = 30;
export const SLACK_DAYS = 7;
export const MAX_LEN = 8192;
export const RENEW_UNDER_DAYS = DAYS / 2;
export const RESEND_DAYS = 7;
export const ROWS_MAX = 4096;
export const RESERVE_BYTES = 64 * 1024 * 1024;
export const DAY_BUDGET = 256 * 1024 * 1024;
export const READ_EVERY_MS = 24 * 60 * 60 * 1000;

const enc = new TextEncoder();
const HEX32 = /^[0-9a-f]{32}$/;

function hex(u8) { let s = ''; for (let i = 0; i < u8.length; i++) s += u8[i].toString(16).padStart(2, '0'); return s; }
function eq(a, b) { if (!a || !b || a.length !== b.length) return false; for (let i = 0; i < a.length; i++) if (a[i] !== b[i]) return false; return true; }
function b64(u8) { let s = ''; for (let i = 0; i < u8.length; i++) s += String.fromCharCode(u8[i]); return btoa(s); }
function unb64(s) { const b = atob(s); const u = new Uint8Array(b.length); for (let i = 0; i < b.length; i++) u[i] = b.charCodeAt(i); return u; }
function unhex(h) { const a = new Uint8Array(h.length / 2); for (let i = 0; i < a.length; i++) a[i] = parseInt(h.substr(i * 2, 2), 16); return a; }

/** lp(a) || lp(b), each a 4-byte big-endian length then its UTF-8 bytes. */
function lpTwo(a, b) {
  const A = enc.encode(a); const B = enc.encode(b);
  const out = new Uint8Array(8 + A.length + B.length);
  const dv = new DataView(out.buffer);
  dv.setUint32(0, A.length);
  out.set(A, 4);
  dv.setUint32(4 + A.length, B.length);
  out.set(B, 8 + A.length);
  return out;
}

/** My serial and tag keys, from the 32-byte seed (noble's `blake3`). Derived once; the seed is dropped. */
export function passKeys(seed, blake3) {
  const k = (ctx) => blake3.create({ context: enc.encode(ctx), dkLen: 32 }).update(seed).digest();
  return { serial: k(SERIAL_CONTEXT), tag: k(TAG_CONTEXT) };
}
function keyed(key, a, b, blake3) { return hex(blake3.create({ key }).update(lpTwo(a, b.toLowerCase())).digest().slice(0, 16)); }
/** The serial of my pass for `grantee` (key hex, or ALL) in organisation `org`. */
export function serialOf(keys, org, grantee, blake3) { return keyed(keys.serial, org, grantee, blake3); }
/** The tag of my removal row for `grantee`, naming `entry` (the entry that keeps them out). */
export function tagOf(keys, entry, grantee, blake3) { return keyed(keys.tag, entry, grantee, blake3); }

export function preimage(aud, issuer, grantee, serial, until) { return `${DOMAIN}\n${aud}\n${issuer}\n${grantee}\n${serial}\n${until}`; }

function windowOk(until, today, slack) { return Number.isInteger(until) && until >= today && until - today <= DAYS + slack; }
function fieldOk(s) { return typeof s === 'string' && s.length > 0 && !/[\r\n]/.test(s); }

/** Mint my pass (`sign(bytes)` gives the Dilithium3 signature). Null when the check would refuse it. */
export async function buildPass(sign, { aud, me, grantee, serial, until, today }) {
  if (!fieldOk(aud) || /["\\]/.test(aud) || !fieldOk(me) || !fieldOk(grantee) || !HEX32.test(serial) || !windowOk(until, today, 0)) return null;
  const sig = await sign(enc.encode(preimage(aud, me, grantee, serial, until)));
  if (!sig) return null;
  return `{"v":${VERSION},"aud":"${aud}","serial":"${serial}","until":${until},"sig":"${b64(sig)}"}`;
}

/** A pass's audience, serial, last day and signature, unchecked; null when it is not the v1 shape. */
export function parsePass(text) {
  if (typeof text !== 'string' || text.length > MAX_LEN) return null;
  let v;
  try { v = JSON.parse(text); } catch (_e) { return null; }
  if (!v || v.v !== VERSION || typeof v.aud !== 'string' || typeof v.serial !== 'string' || !Number.isInteger(v.until) || typeof v.sig !== 'string') return null;
  if (!HEX32.test(v.serial)) return null;
  return { aud: v.aud, serial: v.serial, until: v.until, sig: v.sig };
}

/** Did `issuer` give `grantee` this pass, and is it good on `today`? `{aud, serial, until}` or null. */
export async function verifyPass(issuer, grantee, text, today, pqVerify) {
  const p = parsePass(text);
  if (!p || !fieldOk(issuer) || !fieldOk(grantee) || !windowOk(p.until, today, SLACK_DAYS)) return null;
  let ok = false;
  try { ok = await pqVerify(unhex(issuer), enc.encode(preimage(p.aud, issuer, grantee, p.serial, p.until)), unb64(p.sig)); } catch (_e) { ok = false; }
  return ok ? { aud: p.aud, serial: p.serial, until: p.until } : null;
}

// ── Passes carried in a note: the bundle gains `passes` (rung 2's reader ignores it) ──

export function withPasses(noteText, passes) {
  if (!passes || !passes.length) return noteText;
  const z = noteText.lastIndexOf('}');
  if (z < 0) return noteText;
  const list = passes.map((p) => { const o = { pass: p.pass }; if (p.from) o.from = p.from; if (p.to) o.to = p.to; return o; });
  return noteText.slice(0, z) + ',"passes":' + JSON.stringify(list) + '}';
}
export function passesOf(noteText) {
  const a = noteText.indexOf('{'); const z = noteText.lastIndexOf('}');
  if (a < 0 || z < a) return [];
  let v;
  try { v = JSON.parse(noteText.slice(a, z + 1)); } catch (_e) { return []; }
  return (Array.isArray(v.passes) ? v.passes : []).filter((p) => p && typeof p.pass === 'string').slice(0, 64)
    .map((p) => ({ pass: p.pass, from: typeof p.from === 'string' ? p.from : null, to: typeof p.to === 'string' ? p.to : null }));
}

// ── The record (one per identity; the JSON is the desktop's DoorRecord, v 1) ──

const k2 = (o, w) => o + '|' + w;
/** The record's key for (organisation, key hex or ALL). */
export const pairKey = k2;
const split = (k) => { const i = k.indexOf('|'); return [k.slice(0, i), k.slice(i + 1)]; };

// `off`: (org, key or ALL) turned off: each member's own switch, and the whole organisation's, a row of
// its own under the serial of ALL (D5, *Kinds*: turning ALL back on deletes only that row, BUG-497).
// `confirmed`: a Map of switches the relay was seen holding to that row's org_until (BUG-496: one
// missing after that day lapsed at the relay and is written again, never read as turned back on).
export function newRecord() {
  return { given: new Map(), held: new Map(), off: new Set(), confirmed: new Map(), unswitch: new Set(), owed: new Map(), lost: new Set(), marks: new Map(), forward: new Map() };
}
export function recordToJson(r) {
  const pairs = (s) => [...s].map((k) => { const [org, who] = split(k); return { org, who }; });
  return {
    v: 1,
    given: [...r.given].map(([k, g]) => { const [org, who] = split(k); return { org, who, serial: g.serial, until: g.until, pass: g.pass, sent_day: g.sentDay, used: g.used }; }),
    held: [...r.held].map(([k, h]) => { const [org, who] = split(k); return { org, who, serial: h.serial, until: h.until, pass: h.pass }; }),
    off: pairs(r.off),
    confirmed: [...r.confirmed].map(([k, until]) => { const [org, who] = split(k); return { org, who, until }; }),
    unswitch: pairs(r.unswitch),
    owed: [...r.owed].map(([k, days]) => { const [org, who] = split(k); return { org, who, days }; }),
    lost: pairs(r.lost),
    marks: [...r.marks].map(([serial, m]) => ({ serial, org: m.org, who: m.who, pending: m.pending, named: m.named })),
    forward: [...r.forward].map(([k, ps]) => { const [org, who] = split(k); return { org, who, passes: ps }; }),
  };
}
export function recordFromJson(v) {
  if (!v || v.v !== 1) return null;
  const r = newRecord();
  const list = (k) => (Array.isArray(v[k]) ? v[k] : []).filter((x) => x && typeof x.org === 'string' && typeof x.who === 'string');
  for (const g of list('given')) if (typeof g.serial === 'string' && Number.isInteger(g.until) && typeof g.pass === 'string') r.given.set(k2(g.org, g.who), { serial: g.serial, until: g.until, pass: g.pass, sentDay: Number(g.sent_day) || 0, used: !!g.used });
  for (const h of list('held')) if (typeof h.serial === 'string' && Number.isInteger(h.until) && typeof h.pass === 'string') r.held.set(k2(h.org, h.who), { serial: h.serial, until: h.until, pass: h.pass });
  for (const name of ['off', 'unswitch', 'lost']) for (const p of list(name)) r[name].add(k2(p.org, p.who));
  for (const p of list('confirmed')) r.confirmed.set(k2(p.org, p.who), Number.isInteger(p.until) ? p.until : 0);
  for (const o of list('owed')) if (Number.isInteger(o.days)) r.owed.set(k2(o.org, o.who), o.days);
  for (const m of list('marks')) if (typeof m.serial === 'string') r.marks.set(m.serial, { org: m.org, who: m.who, pending: !!m.pending, named: Array.isArray(m.named) ? m.named.filter((x) => typeof x === 'string') : [] });
  for (const f of list('forward')) if (Array.isArray(f.passes) && f.passes.length) r.forward.set(k2(f.org, f.who), f.passes);
  return r;
}

export function isOff(r, org, who) { return r.off.has(k2(org, ALL)) || r.off.has(k2(org, who)); }

/**
 * Turn the door off (`off`) or on for `who` (a member's key hex, or ALL for the whole organisation) in
 * `org`. The switch is one row: the member's own, or the organisation's under the serial of ALL (D5,
 * *Kinds*), so turning ALL back on deletes only that row and a member turned off one by one stays off
 * (BUG-497). Returns the frame's parts: [owner of the serial, true for cert_revoke / false for
 * cert_restore]. The desktop's DoorRecord::set_switch.
 */
export function setSwitch(r, org, who, off) {
  const k = k2(org, who);
  r.confirmed.delete(k);
  if (off) { r.unswitch.delete(k); r.off.add(k); } else { r.off.delete(k); r.unswitch.add(k); }
  return [who, off];
}
export function heldFor(r, org, issuer, today) { const h = r.held.get(k2(org, issuer)); return h && h.until >= today ? h : null; }
export function owe(r, org, who, days) { const k = k2(org, who); r.owed.set(k, Math.max(r.owed.get(k) || 0, days)); }
/** Keep a pass `from` gave me, checked with me as grantee on the relay's `today`. False when it does not check. */
export async function keepHeld(r, org, from, me, pass, today, pqVerify) {
  const p = await verifyPass(from, me, pass, today, pqVerify);
  if (!p) return false;
  const k = k2(org, from);
  const had = r.held.get(k);
  if (!had || had.until < p.until) r.held.set(k, { pass, serial: p.serial, until: p.until });
  return true;
}
/** A door note of `who` came through `serial` with `until`: the pass I gave them is used. */
export function used(r, org, who, serial, until) { const g = r.given.get(k2(org, who)); if (g && g.serial === serial && until >= g.until) g.used = true; }

// ── Membership (D4, D5): leaving withdraws nothing ──

const memberOf = (st, key) => st.members.get(st.did(key)) || null;
export function isMember(st, key) { return !!memberOf(st, key); }
function left(st, key) {
  for (let i = st.log.length - 1; i >= 0; i--) {
    const l = st.log[i];
    if (l.refused || !eq(l.actor, key) || !l.act) continue;
    if (l.act.act === 'leave') return true;
    if (l.act.act === 'accept') return false;
  }
  return false;
}
function everJoined(st, key) { return eq(st.founder, key) || st.log.some((l) => eq(l.actor, key) && l.act && l.act.act === 'accept'); }
export function isLost(st, key) { return !isMember(st, key) && everJoined(st, key) && !left(st, key); }
/** Every key the history knows: members, the founder, everyone whose acceptance it holds. Map hex -> key. */
function knownKeys(st) {
  const out = new Map();
  for (const m of st.members.values()) out.set(hex(m.key), m.key);
  out.set(hex(st.founder), st.founder);
  for (const l of st.log) if (l.act && l.act.act === 'accept') out.set(hex(l.actor), l.actor);
  return out;
}
/** Whether `key` appears anywhere in the history (signer or subject of an entry, or founder). */
function seen(st, key) { return eq(st.founder, key) || st.log.some((l) => eq(l.actor, key) || (l.subject && eq(l.subject, key))); }
/**
 * The keys (beside me) lost in `after` and not lost in `before` (D5), over every key `after` knows,
 * "even when it stores the joining and the loss together" (BUG-501: only keys current in `before`
 * were looked at, so a member whose joining and removal arrived in one merge kept an open door).
 */
export function turnedLost(before, after, me) {
  if (!isMember(before, me) && !isMember(after, me)) return [];
  return [...knownKeys(after).values()].filter((k) => !eq(k, me) && isLost(after, k) && !isLost(before, k)).sort((a, b) => (hex(a) < hex(b) ? -1 : 1));
}
const against = (a, key) => !!a && (a.act === 'remove' || a.act === 'assign') && eq(a.who, key);
/**
 * The KEEPING ENTRIES of `key` in `st` (D5), newest stored first (`stored`: entry ids in the order this
 * browser stored them; ids it lacks count as oldest; with `stored` empty the fold's order stands in).
 * The desktop's keeping_entries, exactly D5's list (BUG-495): a loss in force (an applied removal of
 * the key after its last applied joining, or an applied withdrawal of the invitation of an acceptance
 * of its after that); for an acceptance voided by its invitation or inviter, the inviter's applied
 * removals and reassignments; and a void of a void, to any depth.
 */
export function keepingEntries(st, key, stored = []) {
  if (!isLost(st, key)) return [];
  let joined = -1;
  for (let i = st.log.length - 1; i >= 0; i--) { const l = st.log[i]; if (!l.refused && eq(l.actor, key) && l.act && l.act.act === 'accept') { joined = i; break; } }
  const from = joined >= 0 ? joined + 1 : (eq(st.founder, key) ? 1 : 0);
  const later = st.log.slice(from);
  const accepts = later.filter((l) => eq(l.actor, key) && l.act && l.act.act === 'accept').map((l) => [l.act.invite, l.refused]);
  const keep = new Set();
  for (const l of later) {
    if (l.refused || !l.act) continue;
    if ((l.act.act === 'remove' && eq(l.act.who, key)) || (l.act.act === 'withdraw' && accepts.some(([i]) => i === l.act.invite))) keep.add(l.entryId);
  }
  for (const [invite, why] of accepts) {
    if (why === 'voided') {
      for (const l of st.log) if (!l.refused && against(l.act, key)) keep.add(l.entryId);
      continue;
    }
    if (why !== 'no_such_invite' && why !== 'inviter_cannot') continue;
    const line = st.log.find((l) => l.entryId === invite);
    if (!line) continue;
    for (const l of st.log) if (!l.refused && against(l.act, line.actor)) keep.add(l.entryId);
  }
  const actorOf = (id) => { const l = st.log.find((x) => x.entryId === id); return l ? l.actor : null; };
  const stopping = new Set(['voided', 'not_a_member', 'lacks_permission', 'rank_too_low']);
  const todo = [...keep];
  while (todo.length) {
    const signer = actorOf(todo.pop());
    if (!signer) continue;
    for (const d of st.log) {
      if (!d.refused || !stopping.has(d.refused) || !against(d.act, signer)) continue;
      for (const l of st.log) if (!l.refused && against(l.act, d.actor) && !keep.has(l.entryId)) { keep.add(l.entryId); todo.push(l.entryId); }
    }
  }
  const atStored = new Map(stored.map((id, i) => [id, i + 1]));
  const atFold = new Map(st.log.map((l, i) => [l.entryId, i]));
  const rank = (id) => (stored.length ? (atStored.get(id) || 0) : (atFold.get(id) || 0));
  return [...keep].sort((a, b) => rank(b) - rank(a) || (a < b ? -1 : 1));
}

const openInvites = (st, now) => [...st.invites.values()].filter((i) => !i.used && !i.withdrawn && i.until >= now);
const openTransfer = (st, now) => (st.transfers ? [...st.transfers.values()].find((t) => !t.used && !t.withdrawn && t.until >= now) : null) || null;

/**
 * The gate for a door note (D3): from `from` (key hex) carrying organisation `org`'s note, which came
 * through pass serial `pass` (null: a self-copy), into my fold `st` of it (null: not held; the
 * member's fold where I am a member, else the invitation's fold). 'take', ['drop', why] or
 * 'drop_mark' (its sender lost membership here: mark the serial). The desktop's gate: taken only from
 * my own key, a current member (or an open invitee or handover recipient), or a key my copy has never
 * seen; a key that left or whose joining was refused is dropped (BUG-498). Before I am a member, only
 * while an invitation for me stands, and only from its inviter, a member in my stored copy, or my
 * forwarder (a member whose pass I hold).
 */
export function gate(r, keys, me, org, st, from, pass, now, blake3) {
  if (from === me) return 'take';
  if (!pass) return ['drop', 'no_pass'];
  if (serialOf(keys, org, from, blake3) !== pass) return ['drop', 'another_org'];
  if (isOff(r, org, from)) return ['drop', 'switched_off'];
  if (!st) return ['drop', 'not_held'];
  const meB = unhex(me); const fromB = unhex(from);
  if (isMember(st, meB)) {
    if (isMember(st, fromB) || openInvites(st, now).some((i) => eq(i.who, fromB)) || (openTransfer(st, now) && eq(openTransfer(st, now).who, fromB))) return 'take';
    if (isLost(st, fromB)) return 'drop_mark';
    return seen(st, fromB) ? ['drop', 'not_a_member'] : 'take';
  }
  const invited = openInvites(st, now).some((i) => eq(i.who, meB)) || (!everJoined(st, meB) && [...st.invites.values()].some((i) => eq(i.who, meB) && !i.withdrawn));
  if (!invited) return ['drop', 'not_a_member'];
  const inviter = [...st.invites.values()].some((i) => eq(i.who, meB) && eq(i.by, fromB));
  return inviter || isMember(st, fromB) || r.held.has(k2(org, from)) ? 'take' : ['drop', 'not_from_the_organisation'];
}

/**
 * The gate for an organisation note that came by the ORDINARY path, with no pass (BUG-492; the
 * desktop's ordinary_gate): a note from a sender I turned off (or of an organisation I turned off for
 * everyone) is dropped, and so is one from a key that lost membership in my copy while I am a member
 * there. Everything else goes on to rung 2's judge.
 */
export function ordinaryGate(r, me, org, st, from, now) {
  if (from === me) return 'take';
  if (isOff(r, org, from)) return ['drop', 'switched_off'];
  if (!st) return 'take';
  const meB = unhex(me); const fromB = unhex(from);
  const back = openInvites(st, now).some((i) => eq(i.who, fromB)) || (openTransfer(st, now) && eq(openTransfer(st, now).who, fromB));
  if (isMember(st, meB) && !back && isLost(st, fromB)) return 'drop_mark';
  return 'take';
}

/**
 * One switch against the rows (the desktop's switch_state): a switch held off with no row is written,
 * unless the relay held it before and its day is still ahead (another device of mine turned it back
 * on); one missing after its day lapsed at the relay and is written again (BUG-496).
 */
function switchState(r, plan, org, who, s, row, today) {
  const k = k2(org, who);
  if (row && row.org === 'switch' && r.unswitch.has(k)) { plan.restore.push([s, 'switch']); return; }
  if (row && row.org === 'switch') {
    r.off.add(k);
    r.confirmed.set(k, row.org_until);
    if (row.org_until - today < RENEW_UNDER_DAYS) plan.revoke.push([s, 'switch', null]);
    return;
  }
  if (row) { r.unswitch.delete(k); return; }
  if (r.off.has(k)) {
    const until = r.confirmed.get(k);
    r.confirmed.delete(k);
    if (until != null && today <= until) r.off.delete(k); else plan.revoke.push([s, 'switch', null]);
    return;
  }
  r.unswitch.delete(k);
}

/**
 * What a read of my rows leads to (D5, *Reconciling*): the desktop's reconcile. `orgs` is [[id, fold]]
 * for each organisation held, `rows` the relay's cert_rows (`{serial, org, org_until, tag}`), `today`
 * its day, `stored` a Map of organisation id to its entry ids in the order this browser stored them
 * (for naming the newest keeping entry; one missing falls back to the fold's order). Returns
 * {revoke: [[serial, kind, tag]], restore: [[serial, kind]], blocked: Set, mint: [[org, who, days]],
 * resend: [[org, who]]}.
 */
export function reconcile(r, keys, me, orgs, rows, today, blake3, stored = new Map()) {
  const plan = { revoke: [], restore: [], blocked: new Set(), mint: [], resend: [] };
  const meB = unhex(me);
  const bySerial = new Map(rows.map((x) => [x.serial, x]));
  let rowCount = rows.length;
  for (const [org, st] of orgs) {
    if (!isMember(st, meB)) continue;
    const ids = st.log.map((l) => l.entryId);
    const order = stored.get(org) || [];
    const keySet = new Map();
    for (const m of st.members.values()) keySet.set(hex(m.key), m.key);
    for (const l of st.log) if (l.act && l.act.act === 'accept') keySet.set(hex(l.actor), l.actor);
    keySet.delete(me);
    const allS = serialOf(keys, org, ALL, blake3);
    switchState(r, plan, org, ALL, allS, bySerial.get(allS), today);
    for (const [who, key] of [...keySet].sort((a, b) => (a[0] < b[0] ? -1 : 1))) {
      const s = serialOf(keys, org, who, blake3);
      const lost = isLost(st, key);
      const k = k2(org, who);
      const row = bySerial.get(s);
      if (!row || row.org === 'switch') switchState(r, plan, org, who, s, row, today);
      if (row && row.org === 'switch') {
        plan.blocked.add(s);
      } else if (row && row.org === 'removal') {
        r.lost.delete(k);
        if (lost) plan.blocked.add(s);
        else if (row.tag && ids.some((id) => tagOf(keys, id, who, blake3) === row.tag)) plan.restore.push([s, 'removal']);
        else plan.blocked.add(s);
        const m = r.marks.get(s);
        if (m) m.pending = false;
      } else {
        if (lost && r.lost.delete(k)) {
          const entry = keepingEntries(st, key, order)[0];
          if (entry) { plan.revoke.push([s, 'removal', tagOf(keys, entry, who, blake3)]); rowCount++; plan.blocked.add(s); }
        }
        const m = r.marks.get(s);
        if (m && m.pending) {
          m.pending = false;
          if (lost && rowCount < ROWS_MAX) {
            const entry = keepingEntries(st, key, order).find((e) => !m.named.includes(e));
            if (entry) { m.named.push(entry); plan.revoke.push([s, 'removal', tagOf(keys, entry, who, blake3)]); rowCount++; plan.blocked.add(s); }
          }
        }
      }
      if (lost || !isMember(st, key) || plan.blocked.has(s) || isOff(r, org, who)) continue;
      const g = r.given.get(k);
      if (g && g.serial === s && g.until - today >= RENEW_UNDER_DAYS) {
        if (!g.used && today - g.sentDay >= RESEND_DAYS) plan.resend.push([org, who]);
      } else plan.mint.push([org, who, DAYS]);
    }
  }
  return plan;
}

/** The frames a plan sends: cert_revoke (with `org` and, for a removal, its `tag`) and cert_restore. */
export function planFrames(plan) {
  const out = plan.revoke.map(([serial, kind, tag]) => (tag ? { type: 'cert_revoke', serial, org: kind, tag } : { type: 'cert_revoke', serial, org: kind }));
  for (const [serial, kind] of plan.restore) out.push({ type: 'cert_restore', serial, org: kind });
  return out;
}

/** The forwarder for a newcomer's passes (D4): the inviter first, else any member whose pass I hold. */
export function forwarder(r, org, st, me, today) {
  let inviter = null;
  for (let i = st.log.length - 1; i >= 0 && !inviter; i--) {
    const l = st.log[i];
    if (l.act && l.act.act === 'accept' && eq(l.actor, me)) { const inv = st.invites.get(l.act.invite); if (inv) inviter = hex(inv.by); }
  }
  if (inviter && heldFor(r, org, inviter, today) && isMember(st, unhex(inviter))) return inviter;
  for (const m of st.members.values()) { const k = hex(m.key); if (!eq(m.key, me) && heldFor(r, org, k, today)) return k; }
  return null;
}

/** Whether my rows are read now: not yet on this connection, asked for, or a day since the last. */
export function readDue(live, nowMs, every = READ_EVERY_MS) { return !!live.ask || !live.askedAt || nowMs - live.askedAt >= every; }
/**
 * Whether histories and answers wait (D4, *A reserve*): less than the reserve is left of the day's
 * allowance (the relay's own, `live.budget`, stated in every dm_batch as door_day_mib, BUG-499; else
 * `fallback`), or it is spent. The reserve is 64 MiB, or a quarter of an allowance under 256 MiB.
 */
export function inReserve(live, today, fallback = DAY_BUDGET) {
  const budget = live.budget || fallback;
  const reserve = Math.min(RESERVE_BYTES, Math.floor(budget / 4));
  return live.budgetOut === today || (!!live.spent && live.spent[0] === today && live.spent[1] + reserve > budget);
}
