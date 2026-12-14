// Answers to an organisation's events: Going, Maybe and Can't go (organisations rung 3e, 2026-12-13,
// docs/design/organisations.md section 8c.2). The website's twin of the desktop's
// crates/humanity-protocol/src/org_answers.rs, held to the same bytes by the `answers` part of
// scripts/tests/fixtures/org-note-v1.json (scripts/tests/org-answers-web.test.js).
//
// A LIGHT ITEM, NOT A SIGNED ENTRY: one answer per member per event would use the log's 10,000
// changes in a few years, so an answer rides in the organisation's sealed note beside `objects` and
// `passes`, as `"rsvp": [{"at", "event", "n", "say"}]`; the sealed message's own signed `from` says
// whose it is. `n` numbers the event's occurrences (0 for a one-off), the same in every time zone.
//
// READ STRICTLY, THE SAME AS THE DESKTOP (readList; the class of BUG-516 and BUG-517): an array of at
// most NOTE_MAX items, each an object holding exactly at, event, n and say; event 32 lowercase hex, n
// and at whole numbers from 0 to 2^53 - 1 however written, say "yes", "maybe" or "no". One item read
// otherwise refuses the whole list.
//
// TAKEN (take) only from a current member of my copy (after the note's entries are merged) or my own
// key; anything else is dropped and never set aside. Per member, event and occurrence the larger `at`
// wins, then the larger word in byte order. RIDING ON THE PASS NOTE TO A NEWCOMER (coming): a member's
// answers to occurrences not ended ride in the note carrying their pass, no extra note. COUNTED AND
// NAMED (tally) by the directory's rules.

import { memberOf, names, directoryFor, didFor } from './org-log.js';

// The calendar's rules, put on globalThis by /shared/calendar-event.js, which org-log.js imports.
const CAL = globalThis.HosCalendarEvent;

export const NOTE_MAX = 512;
export const PER_MEMBER_MAX = 512;
/** The three answers, in the order the card offers them. */
export const SAYS = ['yes', 'maybe', 'no'];
const KEYS = ['at', 'event', 'n', 'say'];
const own = (o, k) => Object.prototype.hasOwnProperty.call(o, k);
const isWhole = (x) => Number.isSafeInteger(x) && x >= 0;
const isId = (s) => typeof s === 'string' && /^[0-9a-f]{32}$/.test(s);
const sameBytes = (a, b) => a.length === b.length && a.every((x, i) => x === b[i]);

/** An answer as the note carries it (keys in byte order, as the desktop writes them). */
export function rsvpJson(r) { return { at: r.at, event: r.event, n: r.n, say: r.say }; }

/** One answer read strictly, or null. */
export function fromJson(v) {
  if (!v || typeof v !== 'object' || Array.isArray(v)) return null;
  const keys = Object.keys(v);
  if (keys.length !== KEYS.length || !KEYS.every((k) => own(v, k))) return null;
  if (!isId(v.event) || !isWhole(v.n) || !isWhole(v.at) || typeof v.say !== 'string' || !SAYS.includes(v.say)) return null;
  return { event: v.event, n: v.n, say: v.say, at: v.at };
}

/** A note's `rsvp` value read strictly: the answers, or null (absent, or refused whole). */
export function readList(v) {
  if (!Array.isArray(v) || v.length > NOTE_MAX) return null;
  const out = [];
  for (const x of v) {
    const r = fromJson(x);
    if (!r) return null;
    out.push(r);
  }
  return out;
}

/** The answers a note's text carries (none when it carries none, its list is refused, or it does not read). */
export function ofNote(noteText) {
  const a = noteText.indexOf('{'); const z = noteText.lastIndexOf('}');
  if (a < 0 || z < a) return [];
  let v;
  try { v = JSON.parse(noteText.slice(a, z + 1)); } catch (_e) { return []; }
  if (!v || typeof v !== 'object' || Array.isArray(v) || !own(v, 'rsvp')) return [];
  return readList(v.rsvp) || [];
}

/** A note's text with `answers` added as `"rsvp"` (after `objects` and any `passes`). */
export function withAnswers(noteText, answers) {
  if (!answers || !answers.length) return noteText;
  const z = noteText.lastIndexOf('}');
  if (z < 0) return noteText;
  return noteText.slice(0, z) + ',"rsvp":' + JSON.stringify(answers.map(rsvpJson)) + '}';
}

/** Whether `r` wins over an answer kept as (say, at): the larger at, then the larger word. */
export function beats(r, say, at) { return r.at > at || (r.at === at && r.say > say); }

/** `answers` with `more` added, one per event and occurrence, the winner kept. */
export function merged(answers, more) {
  const out = [];
  for (const r of [...(answers || []), ...(more || [])]) {
    const i = out.findIndex((x) => x.event === r.event && x.n === r.n);
    if (i < 0) out.push(Object.assign({}, r));
    else if (beats(r, out[i].say, out[i].at)) out[i] = Object.assign({}, r);
  }
  return out;
}

// ── The book: one organisation's answers as this browser keeps them ──
const keyOf = (did, event, n) => did + '\n' + event + '\n' + n;
const cmp = (a, b) => (a < b ? -1 : a > b ? 1 : 0);
/** Entries [{who, event, n, say, at}] in the desktop's order: by member, event, then occurrence. */
function entries(book) {
  return [...book.answers.values()].sort((a, b) => cmp(a.who, b.who) || cmp(a.event, b.event) || a.n - b.n);
}

export function newBook() { return { answers: new Map() }; }

/** Keep `r` from member `did` when it wins over what is kept: true when it changed anything. Past
 *  PER_MEMBER_MAX for that member, their oldest answer goes. */
export function keep(book, did, r) {
  const k = keyOf(did, r.event, r.n);
  const have = book.answers.get(k);
  if (have && !beats(r, have.say, have.at)) return false;
  book.answers.set(k, { who: did, event: r.event, n: r.n, say: r.say, at: r.at });
  const theirs = entries(book).filter((x) => x.who === did);
  if (theirs.length > PER_MEMBER_MAX) {
    let oldest = theirs[0];
    for (const x of theirs) if (x.at < oldest.at) oldest = x; // the first in order among the oldest
    book.answers.delete(keyOf(oldest.who, oldest.event, oldest.n));
  }
  return true;
}

/** The answer member `did` gave to occurrence `n` of `event`: {say, at}, or null. */
export function of(book, did, event, n) {
  const x = book.answers.get(keyOf(did, event, n));
  return x ? { say: x.say, at: x.at } : null;
}

/** Every answer member `did` gave, as a note carries them. */
export function answersOf(book, did) { return entries(book).filter((x) => x.who === did).map((x) => ({ event: x.event, n: x.n, say: x.say, at: x.at })); }

/** The kept shape (each answer with the member's id as `who`). */
export function bookToJson(book) { return entries(book).map((x) => Object.assign(rsvpJson(x), { who: x.who })); }

/** A book from its kept shape; an item that does not read is left out. */
export function bookFromJson(v) {
  const book = newBook();
  for (const item of Array.isArray(v) ? v : []) {
    if (!item || typeof item !== 'object' || typeof item.who !== 'string') continue;
    const bare = Object.assign({}, item);
    delete bare.who;
    const r = fromJson(bare);
    if (r) keep(book, item.who, r);
  }
  return book;
}

/** Take the answers a note from `from` carried into `book`, my copy of the organisation folding to
 *  `st` once the note's entries are merged (null: it does not fold). Taken from my own key (`me`) or
 *  a current member only. How many changed what is kept. */
export function take(book, st, me, from, answers, blake3) {
  if (!answers || !answers.length) return 0;
  let did;
  if (sameBytes(from, me)) did = didFor(me, blake3);
  else {
    const m = st ? memberOf(st, from) : null;
    if (!m) return 0;
    did = m.did;
  }
  let changed = 0;
  for (const r of answers) if (keep(book, did, r)) changed++;
  return changed;
}

/** The number of the first occurrence of `e` (an event record) not ended by `nowMs`, a month ahead
 *  then a year past that, as Coming up looks (calendar-orgs.js comingUp); null when none is left.
 *  `zone`: the reader's offset function (CAL.localOffsetSecs when not given). */
export function firstOpen(e, nowMs, zone) {
  const z = zone || CAL.localOffsetSecs;
  const today = CAL.localDay(nowMs, z);
  const notEnded = (o) => (o.start !== undefined ? Math.max(o.end, o.start + 1) > nowMs : o.last_day >= today);
  for (const [from, to] of [[today, today + 31], [today + 32, today + 400]]) {
    const o = CAL.occurrences(e, from, to, z).find(notEnded);
    if (o) return o.n;
  }
  return null;
}

/** The answers of member `did` that ride on their pass note to a newcomer: to an event of `st` not
 *  called off, for its first occurrence not ended by `nowMs` or a later one. */
export function coming(st, book, did, nowMs, zone) {
  const first = new Map();
  return answersOf(book, did).filter((r) => {
    if (!first.has(r.event)) {
      const rec = st.events.get(r.event);
      first.set(r.event, rec && !rec.event.cancelled ? firstOpen(rec.event, nowMs, zone) : null);
    }
    const n = first.get(r.event);
    return n !== null && r.n >= n;
  });
}

/** The answers of st's current members to occurrence `n` of `event`, as `viewer` may see them:
 *  {yes, maybe, no, who: [{say, shown}]}, shown {did, name, role} or {private: true}. */
export function tally(st, book, event, n, viewer) {
  const readable = !directoryFor(st, viewer).refused;
  const out = { yes: 0, maybe: 0, no: 0, who: [] };
  for (const x of entries(book)) {
    if (x.event !== event || x.n !== n) continue;
    const m = st.members.get(x.who);
    if (!m) continue;
    out[x.say]++;
    out.who.push({ say: x.say, shown: readable && names(st, viewer, m) ? { did: m.did, name: m.name, role: m.role } : { private: true } });
  }
  return out;
}
