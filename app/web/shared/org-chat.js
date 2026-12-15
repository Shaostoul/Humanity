// An organisation's chat (organisations rung 3g, 2026-12-14, docs/design/organisations.md section
// 8c.2): the `say` light item of an organisation's note, its strict reader, who a line is taken from,
// and the lines one browser keeps. The website's twin of the desktop's
// crates/humanity-protocol/src/org_chat.rs, held to the same answers by the `say` part of
// scripts/tests/fixtures/org-note-v1.json (scripts/tests/org-chat-web.test.js).
//
// A LIGHT ITEM, NOT A SIGNED ENTRY: hundreds of lines a day would use the log's 10,000 changes in a
// month, so a line rides in the organisation's sealed note beside `objects`, `passes` and `rsvp`, as
// `"say": [{"id", "re"?, "text", "ts"}]`; the sealed message's own signed `from` says whose it is.
//
// READ STRICTLY, THE SAME AS THE DESKTOP (readList; the class of BUG-516 and BUG-517): an array of at
// most NOTE_MAX items, each an object holding id, text and ts and perhaps re, nothing else; id and re
// 32 lowercase hex, ts a whole number from 0 to 2^53 - 1 however written, text 1 to TEXT_MAX
// characters with no control character but the line break and the tab, and no unpaired surrogate
// (the desktop's JSON reader refuses one). One item read otherwise refuses the whole list.
//
// TAKEN (take) only from a current member of my copy (after the note's entries are merged) or my own
// key; anything else is dropped and never set aside. Kept once by sender and id, listed by the
// writer's date, then sender and id, so every device shows one order. A newcomer gets no earlier
// lines: a line goes only to the members of the writer's copy when it is written.

import { memberOf, didFor, names, directoryFor } from './org-log.js';

export const NOTE_MAX = 512;
export const TEXT_MAX = 2000;
const KEYS = ['id', 'text', 'ts'];
const own = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
const isWhole = (x) => Number.isSafeInteger(x) && x >= 0;
const isId = (s) => typeof s === 'string' && /^[0-9a-f]{32}$/.test(s);
const sameBytes = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);
// Unicode's control characters (Cc) but the tab and the line break (calendar.rs has_control).
const CONTROL_BUT_LINES = /[\u0000-\u0008\u000B-\u001F\u007F-\u009F]/;
const LONE = /\p{Cs}/u;
const chars = (s) => Array.from(s).length;

/** What is wrong with a line's words, or null: 'empty', 'control' or 'too_long'. */
export function textProblem(text) {
  if (typeof text !== 'string' || text === '') return 'empty';
  if (CONTROL_BUT_LINES.test(text) || LONE.test(text)) return 'control';
  if (chars(text) > TEXT_MAX) return 'too_long';
  return null;
}

/** A line as the note carries it (keys in byte order, as the desktop writes them). */
export function lineJson(l) {
  const out = { id: l.id };
  if (l.re) out.re = l.re;
  out.text = l.text;
  out.ts = l.ts;
  return out;
}

/** A new line of mine, dated `ts`, with a random id; {error} with textProblem's word. */
export function newLine(text, ts, re) {
  const p = textProblem(text);
  if (p) return { error: p };
  if (re !== undefined && re !== null && !isId(re)) return { error: 're' };
  const bytes = globalThis.crypto.getRandomValues(new Uint8Array(16));
  const id = Array.from(bytes, (b) => b.toString(16).padStart(2, '0')).join('');
  return re ? { id, ts, text, re } : { id, ts, text };
}

/** One line read strictly, or null. */
export function fromJson(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const keys = Object.keys(v);
  if (!KEYS.every((k) => own(v, k)) || !keys.every((k) => KEYS.includes(k) || k === 're')) return null;
  if (!isId(v.id) || !isWhole(v.ts) || textProblem(v.text)) return null;
  if (own(v, 're') && !isId(v.re)) return null;
  const l = { id: v.id, ts: v.ts, text: v.text };
  if (own(v, 're')) l.re = v.re;
  return l;
}

/** A note's `say` value read strictly: the lines, or null (absent, or refused whole). */
export function readList(v) {
  if (!Array.isArray(v) || v.length > NOTE_MAX) return null;
  const out = [];
  for (const x of v) {
    const l = fromJson(x);
    if (!l) return null;
    out.push(l);
  }
  return out;
}

/** The lines a note's text carries (none when it carries none, its list is refused, or it does not read). */
export function ofNote(noteText) {
  const a = noteText.indexOf('{'); const z = noteText.lastIndexOf('}');
  if (a < 0 || z < a) return [];
  let v;
  try { v = JSON.parse(noteText.slice(a, z + 1)); } catch (_e) { return []; }
  if (!v || typeof v !== 'object' || Array.isArray(v) || !own(v, 'say')) return [];
  return readList(v.say) || [];
}

/** A note's text with `lines` added as `"say"` (after objects, passes and rsvp). */
export function withLines(noteText, lines) {
  if (!lines || !lines.length) return noteText;
  const z = noteText.lastIndexOf('}');
  if (z < 0) return noteText;
  return noteText.slice(0, z) + ',"say":' + JSON.stringify(lines.map(lineJson)) + '}';
}

/** `lines` with `more` added, each id once, in the order written. */
export function merged(lines, more) {
  const out = (lines || []).slice();
  for (const l of more || []) if (!out.some((x) => x.id === l.id)) out.push(l);
  return out;
}

// ── One organisation's lines as this browser keeps them ──
const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
const order = (x, y) => x.line.ts - y.line.ts || cmp(x.from, y.from) || cmp(x.line.id, y.line.id);

export function newChat() { return { lines: [], seen: new Set() }; }

/** Keep `k` ({from, line, got}) unless a line of that sender with that id is kept; true when new. */
export function keep(chat, k) {
  const key = k.from + '\n' + k.line.id;
  if (chat.seen.has(key)) return false;
  chat.seen.add(key);
  let at = chat.lines.length;
  while (at > 0 && order(chat.lines[at - 1], k) > 0) at--;
  chat.lines.splice(at, 0, k);
  return true;
}

/** The kept shape of one line (one record of the organisation's lines). */
export function keptJson(org, k) { return { org, from: k.from, got: k.got, line: lineJson(k.line) }; }

/** A kept line and its organisation from the kept shape: {org, kept}, or null. */
export function keptFromJson(v) {
  if (!v || typeof v !== 'object' || typeof v.org !== 'string') return null;
  if (typeof v.from !== 'string' || !v.from.startsWith('did:hum:') || v.from.length > 64 || !isWhole(v.got)) return null;
  const line = fromJson(v.line);
  return line ? { org: v.org, kept: { from: v.from, line, got: v.got } } : null;
}

/** How `viewer` sees the writer `from` (a did) of a line: named ({did, name, role}) when it is me,
 *  or the directory is readable to me and names them; {private: true} otherwise; a former member,
 *  no longer in the copy, by their id alone. The desktop's `writer`. */
export function writer(st, viewer, from) {
  const readable = !directoryFor(st, viewer).refused;
  const m = st.members.get(from);
  if (!m) return { did: from, name: null, role: null };
  if (sameBytes(m.key, viewer) || (readable && names(st, viewer, m))) return { did: m.did, name: m.name, role: m.role };
  return { private: true };
}

/** Take the lines a note from `from` carried into `chat`, my copy folding to `st` once the note's
 *  entries are merged (null: it does not fold). Taken from my own key (`me`) or a current member
 *  only. The lines newly kept. */
export function take(chat, st, me, from, lines, got, blake3) {
  if (!lines || !lines.length) return [];
  let who;
  if (sameBytes(from, me)) who = didFor(me, blake3);
  else {
    const m = st ? memberOf(st, from) : null;
    if (!m) return [];
    who = m.did;
  }
  const out = [];
  for (const line of lines) {
    const k = { from: who, line, got };
    if (keep(chat, k)) out.push(k);
  }
  return out;
}
